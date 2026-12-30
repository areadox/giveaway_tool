//! OBS-Overlay: kleiner Webserver (axum) mit WebSocket-Statusstrom.
//!
//! Routen: `/` Overlay, `/test` Demo-Modus, `/timer` Timer-Anzeige,
//! `/ws` Live-Status, `/api/demo` Demo-Run, `/dock` Bedien-Dock für OBS
//! (`/ws/dock`, `POST /api/dock`), `/chat` Chat-Dock (`/ws/chat`) – die Docks
//! nur vom selben PC aus.

use crate::engine::{DockCmd, Inbound};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Json, Response};
use axum::routing::get;
use axum::Router;
use std::net::SocketAddr;
use std::sync::mpsc;
use std::time::Duration;
use tokio::sync::{oneshot, watch};

pub const OVERLAY_HTML: &str = include_str!("../assets/overlay.html");
pub const TIMER_HTML: &str = include_str!("../assets/timer.html");
pub const DOCK_HTML: &str = include_str!("../assets/dock.html");
pub const CHAT_HTML: &str = include_str!("../assets/chat.html");

#[derive(Clone)]
struct AppState {
    rx: watch::Receiver<String>,
    dock_rx: watch::Receiver<String>,
    cmd: mpsc::Sender<Inbound>,
    decker: String,
}

pub struct OverlayServer {
    pub port: Option<u16>,
    pub error: Option<String>,
    tx: Option<watch::Sender<String>>,
    dock_tx: Option<watch::Sender<String>>,
    shutdown: Option<oneshot::Sender<()>>,
    done: Option<mpsc::Receiver<()>>,
}

impl OverlayServer {
    pub fn start(
        requested: u16,
        initial: String,
        initial_dock: String,
        decker: String,
        cmd: mpsc::Sender<Inbound>,
    ) -> Self {
        let (tx, rx) = watch::channel(initial);
        let (dock_tx, dock_rx) = watch::channel(initial_dock);
        let (ready_tx, ready_rx) = mpsc::channel::<Result<u16, String>>();
        let (sd_tx, sd_rx) = oneshot::channel::<()>();
        let (done_tx, done_rx) = mpsc::channel::<()>();
        let spawned = std::thread::Builder::new()
            .name("overlay-web".into())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                };
                rt.block_on(async move {
                    let mut bound = None;
                    let mut last_err = String::new();
                    let end = requested.saturating_add(9);
                    for p in requested..=end {
                        match tokio::net::TcpListener::bind(("0.0.0.0", p)).await {
                            Ok(l) => {
                                bound = Some((l, p));
                                break;
                            }
                            Err(e) => last_err = e.to_string(),
                        }
                    }
                    let Some((listener, port)) = bound else {
                        let _ = ready_tx.send(Err(t!("Kein freier Port in {requested}..{end}: {last_err}", requested = requested, end = end, last_err = last_err)));
                        return;
                    };
                    let _ = ready_tx.send(Ok(port));
                    let app = Router::new()
                        .route("/", get(index))
                        .route("/test", get(index))
                        .route("/timer", get(timer))
                        .route("/api/theme", get(theme_info))
                        .route("/i18n/en.json", get(i18n_en))
                        .route("/api/hello", get(hello))
                        .route("/api/show", axum::routing::post(show_window))
                        .route("/api/obsws", get(obs_ws))
                        .route("/obs-start.js", get(obs_start_js))
                        .route("/theme/{file}", get(theme_css))
                        .route("/ws", get(ws_handler))
                        .route("/api/demo", get(demo))
                        .route("/dock", get(dock_page))
                        .route("/ws/dock", get(dock_ws))
                        .route("/chat", get(chat_page))
                        .route("/ws/chat", get(chat_ws))
                        .route("/api/dock", axum::routing::post(dock_cmd))
                        .route("/eve/callback", get(eve_callback))
                        .with_state(AppState {
                            rx,
                            dock_rx,
                            cmd,
                            decker,
                        });
                    let _ = axum::serve(
                        listener,
                        app.into_make_service_with_connect_info::<SocketAddr>(),
                    )
                    .with_graceful_shutdown(async {
                        let _ = sd_rx.await;
                    })
                    .await;
                });
                rt.shutdown_timeout(Duration::from_millis(500));
                let _ = done_tx.send(());
            });
        let (port, error) = match spawned {
            Err(e) => (None, Some(e.to_string())),
            Ok(_) => match ready_rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Ok(p)) => (Some(p), None),
                Ok(Err(e)) => (None, Some(e)),
                Err(_) => (None, Some(t!("Webserver startet nicht (Timeout)").into())),
            },
        };
        Self {
            port,
            error,
            tx: Some(tx),
            dock_tx: Some(dock_tx),
            shutdown: Some(sd_tx),
            done: Some(done_rx),
        }
    }

    pub fn publish(&self, json: String) {
        if let Some(tx) = &self.tx {
            tx.send_replace(json);
        }
    }

    pub fn publish_dock(&self, json: String) {
        if let Some(tx) = &self.dock_tx {
            tx.send_replace(json);
        }
    }

    /// Stoppt den Server und wartet kurz, bis der Port frei ist.
    pub fn stop(&mut self) {
        // Sender fallen lassen → alle WebSocket-Schleifen enden
        self.tx = None;
        self.dock_tx = None;
        if let Some(sd) = self.shutdown.take() {
            let _ = sd.send(());
        }
        if let Some(done) = self.done.take() {
            let _ = done.recv_timeout(Duration::from_secs(3));
        }
    }
}

impl Drop for OverlayServer {
    fn drop(&mut self) {
        self.tx = None;
        self.dock_tx = None;
        if let Some(sd) = self.shutdown.take() {
            let _ = sd.send(());
        }
    }
}

async fn index() -> impl IntoResponse {
    ([("Cache-Control", "no-store")], Html(OVERLAY_HTML))
}

async fn timer() -> impl IntoResponse {
    ([("Cache-Control", "no-store")], Html(TIMER_HTML))
}

/// Design aus `?theme=` oder – ohne Angabe – das eingestellte Design (aus dem Overlay-Status).
fn pick_theme(st: &AppState, q: Option<&str>) -> std::sync::Arc<crate::themes::Theme> {
    let id = match q.filter(|s| !s.is_empty()) {
        Some(id) => id.to_string(),
        None => serde_json::from_str::<serde_json::Value>(&st.rx.borrow())
            .ok()
            .and_then(|v| v.get("theme").and_then(|t| t.as_str()).map(str::to_string))
            .unwrap_or_default(),
    };
    crate::themes::registry().get(&id)
}

#[derive(serde::Deserialize)]
struct ThemeQuery {
    id: Option<String>,
}

/// Beschriftungen, Form und Schrift eines Designs (für Overlay und Timer).
async fn theme_info(
    State(st): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<ThemeQuery>,
) -> impl IntoResponse {
    let t = pick_theme(&st, q.id.as_deref());
    ([("Cache-Control", "no-store")], Json(t.info.clone()))
}

/// Wörterbuch Deutsch → Englisch für das Dock.
/// Erkennung „läuft schon“ (zweiter Start, Start-Dock in OBS)
async fn hello() -> impl IntoResponse {
    (
        [("Cache-Control", "no-store"), ("Access-Control-Allow-Origin", "*")],
        Json(serde_json::json!({"app": "CyberGiveaway", "version": env!("CARGO_PKG_VERSION")})),
    )
}

/// Fenster nach vorne holen – nur vom selben PC
async fn show_window(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    crate::launcher::show_window();
    StatusCode::NO_CONTENT.into_response()
}

/// Port/Passwort des OBS-WebSocket-Servers für den Startknopf im Dock – nur vom selben PC
async fn obs_ws(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    ([("Cache-Control", "no-store")], Json(crate::launcher::obs_ws().to_json())).into_response()
}

async fn obs_start_js() -> impl IntoResponse {
    (
        [("Content-Type", "application/javascript; charset=utf-8"), ("Cache-Control", "no-store")],
        crate::launcher::OBS_START_JS,
    )
}

async fn i18n_en() -> impl IntoResponse {
    (
        [("Content-Type", "application/json; charset=utf-8"), ("Cache-Control", "no-store")],
        crate::i18n::EN_JSON,
    )
}

/// `/theme/<id>.css` – Farben und Formen des Designs.
async fn theme_css(axum::extract::Path(file): axum::extract::Path<String>) -> Response {
    let Some(id) = file.strip_suffix(".css") else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let t = crate::themes::registry().get(id);
    (
        [
            ("Content-Type", "text/css; charset=utf-8"),
            ("Cache-Control", "no-store"),
        ],
        t.css.clone(),
    )
        .into_response()
}

#[derive(serde::Deserialize)]
struct DemoQuery {
    winners: Option<usize>,
    theme: Option<String>,
}

/// Demo-Run mit Fantasienamen; `?winners=3` zeigt mehrere Gewinner mit Beispielpreisen.
async fn demo(
    State(st): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<DemoQuery>,
) -> impl IntoResponse {
    use rand::seq::SliceRandom;
    let theme = pick_theme(&st, q.theme.as_deref());
    let lx = &theme.lexicon;
    let mut names: Vec<String> = [
        "netghost",
        "chromefox",
        "datawitch",
        "ratbyte",
        "zeroday",
        "neonsamurai",
        "glitchkid",
        "trollrigger",
        "streetsam",
        "wageslave",
        "elfdecker",
        "dwarfrigger",
        "ghostwire",
        "redsamurai",
        "smoothop",
        "jackpoint",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if lx.list("demo_names").len() >= 4 {
        names = lx.list("demo_names").to_vec();
    }
    let n = q.winners.unwrap_or(1).clamp(1, names.len());
    let mut rng = rand::thread_rng();
    let winners: Vec<String> = names.choose_multiple(&mut rng, n).cloned().collect();
    let decker = if st.decker.trim().is_empty() {
        "DEMO-DECKER".to_string()
    } else {
        st.decker.clone()
    };
    let frames = crate::games::generate(
        &theme.info.game,
        &mut rng,
        crate::matrix::RunSetup {
            participants: &names,
            winners: &winners,
            decker: &decker,
            duration: 30.0,
            lexicon: lx,
        },
    );
    // Beispielpreise mit echten EVE-Typ-IDs (für die Item-Icons)
    let samples = [
        ("Gila", 1u64, 17715i64),
        ("Ishtar", 1, 12005),
        ("PLEX", 500, 44992),
        ("Nanite Repair Paste", 1500, 28668),
        ("Rifter", 3, 587),
    ];
    // Designs ohne EVE-Bezug bringen eigene Beispielpreise mit (ohne Icons)
    let own = lx.list("demo_prizes");
    let prizes: Vec<crate::prize::Prize> = if own.is_empty() {
        samples
            .iter()
            .cycle()
            .take(n)
            .map(|(name, q, t)| crate::prize::Prize {
                name: (*name).into(),
                quantity: *q,
                type_id: Some(*t),
                ..Default::default()
            })
            .collect()
    } else {
        own.iter()
            .cycle()
            .take(n)
            .map(|name| crate::prize::Prize {
                name: name.clone(),
                quantity: 1,
                ..Default::default()
            })
            .collect()
    };
    let list: Vec<serde_json::Value> = winners
        .iter()
        .enumerate()
        .map(|(i, w)| {
            // Beispiel-Spielname passend zum Design (WoW, Palia, …)
            let ign = match theme.info.ign_game.as_str() {
                "eve" => serde_json::Value::Null,
                "wow" => serde_json::json!({"game": "wow", "label": "WoW-Charakter", "name": format!("{}-Blackrock", capitalize(w)),
                    "sub": ([t!("Stufe 80 Magier · <Nachtwache>"), t!("Stufe 80 Paladin"), t!("Stufe 72 Jäger · <Sturmwind Rangers>")][i % 3]), "portrait": null}),
                g => serde_json::json!({"game": g, "label": "Spielname", "name": capitalize(w), "sub": null, "portrait": null}),
            };
            serde_json::json!({
                "login": w,
                "eve": null,
                "ign": ign,
                "prize": crate::prize::for_winner(&prizes, "", i),
            })
        })
        .collect();
    Json(serde_json::json!({
        "participants": names,
        "frames": frames,
        "winners": list,
        "prize": crate::prize::summary(&prizes, ""),
    }))
}

// ------------------------------------------------------------ Dock

fn forbidden() -> String {
    t!("Das Bedien-Dock ist nur auf dem PC erreichbar, auf dem das Giveaway-Tool läuft.")
}

/// Fremde Webseiten dürfen keine Befehle schicken: Origin muss lokal sein.
fn local_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let host = origin.split("://").nth(1).unwrap_or("");
    let host = host.rsplit_once(':').map_or(host, |(h, _)| h);
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

async fn dock_page(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    ([("Cache-Control", "no-store")], Html(DOCK_HTML)).into_response()
}

async fn chat_page(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    ([("Cache-Control", "no-store")], Html(CHAT_HTML)).into_response()
}

async fn chat_ws(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if !addr.ip().is_loopback() || !local_origin(&headers) {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    ws.on_upgrade(chat_client).into_response()
}

/// Chatverlauf und danach jede neue Nachricht an das Chat-Dock
async fn chat_client(mut socket: WebSocket) {
    use tokio::sync::broadcast::error::RecvError;
    let (snap, mut rx) = crate::chat::subscribe();
    if socket.send(Message::Text(snap.into())).await.is_err() {
        return;
    }
    let mut ping = tokio::time::interval(Duration::from_secs(25));
    loop {
        tokio::select! {
            got = rx.recv() => {
                let msg = match got {
                    Ok(m) => m,
                    // zu langsam gelesen: Verlauf neu schicken
                    Err(RecvError::Lagged(_)) => crate::chat::subscribe().0,
                    Err(RecvError::Closed) => break,
                };
                if socket.send(Message::Text(msg.into())).await.is_err() { break; }
            }
            incoming = socket.recv() => {
                match incoming {
                    None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                    _ => {}
                }
            }
            _ = ping.tick() => {
                if socket.send(Message::Ping(Vec::new().into())).await.is_err() { break; }
            }
        }
    }
}

async fn dock_ws(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    State(st): State<AppState>,
) -> Response {
    if !addr.ip().is_loopback() || !local_origin(&headers) {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    ws.on_upgrade(move |socket| client(socket, st.dock_rx))
        .into_response()
}

async fn dock_cmd(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    State(st): State<AppState>,
    Json(cmd): Json<DockCmd>,
) -> Response {
    if !addr.ip().is_loopback() || !local_origin(&headers) {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    let (tx, rx) = mpsc::channel();
    if st.cmd.send(Inbound::Dock(cmd, Some(tx))).is_err() {
        return (StatusCode::SERVICE_UNAVAILABLE, t!("Giveaway-Tool beendet")).into_response();
    }
    // Auf die Antwort der Engine warten (läuft in eigenem Thread)
    let reply = tokio::task::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(10))).await;
    match reply {
        Ok(Ok(Ok(data))) => Json(serde_json::json!({ "ok": true, "data": data })).into_response(),
        Ok(Ok(Err(e))) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": e })),
        )
            .into_response(),
        _ => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(serde_json::json!({ "ok": false, "error": t!("Keine Antwort vom Giveaway-Tool") })),
        )
            .into_response(),
    }
}

#[derive(serde::Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

fn callback_page(title: impl AsRef<str>, text: impl AsRef<str>) -> Html<String> {
    let (title, text) = (title.as_ref(), text.as_ref());
    Html(format!(
        r#"<!doctype html><html lang="de"><meta charset="utf-8"><title>{title}</title>
<body style="font:16px/1.5 system-ui,sans-serif;background:#14112e;color:#e8e3ff;display:grid;place-items:center;height:100vh;margin:0">
<div style="max-width:460px;padding:24px;border:1px solid #3a3170;border-left:3px solid #2ee6c5;background:#1b1740">
<h1 style="font-size:20px;margin:0 0 8px">{title}</h1><p style="margin:0;color:#9a93c9">{text}</p></div></body></html>"#
    ))
}

/// Rückkehr von der EVE-Anmeldung (nur vom selben PC).
async fn eve_callback(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(st): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<CallbackQuery>,
) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, forbidden()).into_response();
    }
    if let Some(err) = q.error {
        if err == "invalid_scope" {
            let _ = st.cmd.send(Inbound::Log(
                t!("EVE-Anmeldung: Scope fehlt in der EVE-App (siehe Browserfenster).").into(),
                crate::engine::Tone::Red,
            ));
            return callback_page(
                t!("Scope fehlt in deiner EVE-App"),
                t!("Das Tool hat einen Scope angefragt, der in deiner App auf developers.eveonline.com nicht eingetragen ist. \
                 Entweder dort <b>esi-universe.read_structures.v1</b> ergänzen oder im Tool unter \
                 Einstellungen → Preise den Haken „Strukturnamen“ entfernen. Danach erneut „Mit EVE verbinden“."),
            )
            .into_response();
        }
        let detail = q.error_description.unwrap_or(err);
        return callback_page(
            t!("Anmeldung abgebrochen"),
            &t!("EVE meldet: {a1}", a1 = html_escape(&detail)),
        )
        .into_response();
    }
    match (q.code, q.state) {
        (Some(code), Some(state)) => {
            let _ = st.cmd.send(Inbound::SsoCode { code, state });
            callback_page(
                t!("Anmeldung empfangen"),
                t!("Das Giveaway-Tool lädt jetzt deine Assets. Du kannst dieses Fenster schließen."),
            )
            .into_response()
        }
        _ => callback_page(
            t!("Anmeldung unvollständig"),
            t!("Es kam kein Code von EVE zurück. Bitte im Tool erneut verbinden."),
        )
        .into_response(),
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

async fn ws_handler(ws: WebSocketUpgrade, State(st): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| client(socket, st.rx))
}

async fn client(mut socket: WebSocket, mut rx: watch::Receiver<String>) {
    let first = rx.borrow_and_update().clone();
    if socket.send(Message::Text(first.into())).await.is_err() {
        return;
    }
    let mut sfx = crate::sound::obs_events().subscribe();
    let mut ping = tokio::time::interval(Duration::from_secs(25));
    loop {
        tokio::select! {
            got = sfx.recv() => {
                match got {
                    Ok(m) => if socket.send(Message::Text(m.into())).await.is_err() { break; },
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
            changed = rx.changed() => {
                if changed.is_err() { break; }
                let msg = rx.borrow_and_update().clone();
                if socket.send(Message::Text(msg.into())).await.is_err() { break; }
            }
            incoming = socket.recv() => {
                match incoming {
                    None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                    _ => {}
                }
            }
            _ = ping.tick() => {
                if socket.send(Message::Ping(Vec::new().into())).await.is_err() { break; }
            }
        }
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}
