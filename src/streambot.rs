//! Verbindung zum Streambot-Server (areadox/streamer-hilfen) oder zu Streamer.bot.
//!
//! Beide sprechen dasselbe WebSocket-Protokoll: `Hello` mit optionaler
//! Passwort-Challenge, `Authenticate`, `Subscribe`, Ereignisse als
//! `{"event":{"source","type"},"data":…}`.
//!
//! Darüber laufen wahlweise
//! - der Chat (lesen über `Twitch.ChatMessage`, senden mit `SendMessage`),
//! - Code-Trigger bei Giveaway-Ereignissen (`ExecuteCodeTrigger`, Namen `giveaway_…`),
//! - Steuerbefehle aus Actions: `General.Custom` mit `{"giveaway": "breach"}`
//!   (z. B. per „JSON an Overlays“ bzw. `CPH.WebsocketBroadcastJson`).
//!
//! Der Streambot-Server kann mehr als Streamer.bot: Das Tool stellt sich mit `ToolAnmelden` vor
//! (Karte im Tab „Dienste“) und holt sich mit `GetSpielnamen` die EVE-Piloten, die Zuschauer dort
//! eingetragen haben. Solange das läuft, ruht der eigene EVE-Befehl. Mit `GiveawayPreise` bekommt
//! er Preisliste und EVE-Assets, damit man die Preise auch dort bearbeiten kann, mit
//! `ToolEinstellungen` die Einstellungen (siehe `server_settings`).

use crate::engine::{DockCmd, Inbound, Tone};
use base64::Engine as _;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// Einstellungen der Verbindung (aus der Konfiguration)
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub url: String,
    pub password: String,
    /// Chat über den Server lesen und senden
    pub chat: bool,
    /// als Bot-Konto senden (der Server nimmt sonst den Kanal)
    pub bot: bool,
    /// Steuerbefehle aus `General.Custom` annehmen
    pub control: bool,
    /// Kanal aus den Einstellungen (falls der Server keinen meldet)
    pub channel: String,
}

/// EVE-Dienst des Servers (EVE-Modul seiner Offline-Tools)
#[derive(Clone, Debug, PartialEq)]
pub struct ServerEve {
    /// Damit tragen sich Zuschauer ein, leer = im Server abgewählt
    pub command: String,
    /// (Twitch-Login, Pilot)
    pub names: Vec<(String, String)>,
}

/// Was an den Server geht
enum Out {
    Say(String),
    Trigger(String, Value),
    /// Preise und EVE-Assets, nur für den Streambot-Server
    Prizes(Value),
    /// Einstellungen, ebenso
    Settings(Value),
}

pub struct Streambot {
    tx: Sender<Out>,
    stop: Arc<AtomicBool>,
    connected: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    pub settings: Settings,
}

/// Erlaubte Steuerbefehle aus dem Server – keine Einstellungen, keine Logins.
pub const REMOTE_CMDS: &[&str] = &[
    "toggle", "breach", "reset", "claim", "reroll", "auto", "prizes", "winners", "loadassets",
];

impl Streambot {
    pub fn start(settings: Settings, inbound: Sender<Inbound>) -> Self {
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let connected = Arc::new(AtomicBool::new(false));
        let handle = {
            let (s, stop, connected) = (settings.clone(), stop.clone(), connected.clone());
            std::thread::Builder::new()
                .name("streambot".into())
                .spawn(move || run(s, rx, inbound, stop, connected))
                .ok()
        };
        Self { tx, stop, connected, handle, settings }
    }

    pub fn connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    /// Chatnachricht über den Server senden
    pub fn say(&self, text: impl Into<String>) {
        let _ = self.tx.send(Out::Say(text.into()));
    }

    /// Code-Trigger im Server auslösen
    pub fn trigger(&self, name: &str, args: Value) {
        let _ = self.tx.send(Out::Trigger(name.to_string(), args));
    }

    /// Preisliste und EVE-Assets melden (siehe `Engine::report_prizes`)
    pub fn prizes(&self, v: Value) {
        let _ = self.tx.send(Out::Prizes(v));
    }

    /// Einstellungen melden (siehe `Engine::report_settings`)
    pub fn settings(&self, v: Value) {
        let _ = self.tx.send(Out::Settings(v));
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        crate::chat::set_connected(false, "");
    }
}

impl Drop for Streambot {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Antwort auf die Passwort-Challenge wie bei Streamer.bot:
/// base64(sha256(base64(sha256(passwort + salt)) + challenge))
pub fn auth_answer(password: &str, salt: &str, challenge: &str) -> String {
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let secret = b64(&Sha256::digest(format!("{password}{salt}").as_bytes()));
    b64(&Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

/// Adresse prüfen und vervollständigen (`192.168.0.49:8080` → `ws://192.168.0.49:8080/`)
pub fn normalize_url(url: &str) -> Result<String, String> {
    let u = url.trim();
    if u.is_empty() {
        return Err(t!("Adresse des Streambot-Servers fehlt"));
    }
    if u.starts_with("wss://") {
        return Err(t!("wss:// wird nicht unterstützt – bitte ws:// verwenden"));
    }
    let u = if u.starts_with("ws://") { u.to_string() } else { format!("ws://{u}") };
    let rest = &u["ws://".len()..];
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || host.contains(' ') {
        return Err(t!("Ungültige Adresse: {u}", u = u));
    }
    Ok(if rest.contains('/') { u } else { format!("{u}/") })
}

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

fn log(inbound: &Sender<Inbound>, text: String, tone: Tone) {
    let _ = inbound.send(Inbound::Log(text, tone));
}

fn run(
    s: Settings,
    rx: Receiver<Out>,
    inbound: Sender<Inbound>,
    stop: Arc<AtomicBool>,
    connected: Arc<AtomicBool>,
) {
    let url = match normalize_url(&s.url) {
        Ok(u) => u,
        Err(e) => {
            log(&inbound, t!("Streambot-Server: {e}", e = e), Tone::Red);
            return;
        }
    };
    let mut wait = Duration::from_secs(2);
    let mut last_error = String::new();
    while !stop.load(Ordering::Relaxed) {
        let result = session(&s, &url, &rx, &inbound, &stop, &connected);
        let was_connected = connected.swap(false, Ordering::Relaxed);
        if s.chat {
            crate::chat::set_connected(false, "");
        }
        if was_connected {
            let _ = inbound.send(Inbound::ServerEve(None));
            let _ = inbound.send(Inbound::ServerPrizes(false));
            let _ = inbound.send(Inbound::ServerSettings(false));
        }
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let msg = match result {
            Ok(()) => t!("Verbindung geschlossen"),
            Err(e) => e,
        };
        if was_connected || msg != last_error {
            log(
                &inbound,
                t!("Streambot-Server getrennt: {e}. Neuer Versuch …", e = msg),
                Tone::Red,
            );
        }
        if was_connected {
            wait = Duration::from_secs(2);
        }
        last_error = msg;
        // Wartezeit, dabei auf Stopp achten; Nachrichten in der Zwischenzeit verwerfen
        let until = Instant::now() + wait;
        while Instant::now() < until && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
            while rx.try_recv().is_ok() {}
        }
        wait = (wait * 2).min(Duration::from_secs(30));
    }
}

fn read_json(ws: &mut Ws, deadline: Instant) -> Result<Option<Value>, String> {
    loop {
        match ws.read() {
            Ok(Message::Text(t)) => return Ok(serde_json::from_str(t.as_str()).ok()),
            Ok(Message::Close(_)) => return Err(t!("Verbindung geschlossen")),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                if Instant::now() >= deadline {
                    return Ok(None);
                }
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Auf die Antwort mit dieser `id` warten (Ereignisse dazwischen werden verarbeitet).
fn wait_reply(
    ws: &mut Ws,
    id: &str,
    s: &Settings,
    inbound: &Sender<Inbound>,
) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        match read_json(ws, deadline)? {
            Some(v) if v["id"] == id => return Ok(v),
            Some(v) => handle_event(&v, s, inbound),
            None => return Err(t!("keine Antwort vom Server")),
        }
    }
}

fn session(
    s: &Settings,
    url: &str,
    rx: &Receiver<Out>,
    inbound: &Sender<Inbound>,
    stop: &AtomicBool,
    connected: &AtomicBool,
) -> Result<(), String> {
    // Verbindung mit Zeitlimit aufbauen
    let rest = &url["ws://".len()..];
    let hostport = rest.split('/').next().unwrap_or("");
    let hostport = if hostport.contains(':') { hostport.to_string() } else { format!("{hostport}:80") };
    let addr = std::net::ToSocketAddrs::to_socket_addrs(&hostport)
        .map_err(|e| t!("Adresse nicht auflösbar: {e}", e = e))?
        .next()
        .ok_or_else(|| t!("Adresse nicht auflösbar: {e}", e = hostport))?;
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| t!("nicht erreichbar ({addr}): {e}", addr = addr, e = e))?;
    tcp.set_read_timeout(Some(Duration::from_secs(8))).ok();
    let (mut ws, _) = tungstenite::client::client(url, MaybeTlsStream::Plain(tcp))
        .map_err(|e| t!("WebSocket-Handshake fehlgeschlagen: {e}", e = e))?;

    // Hello
    let hello = read_json(&mut ws, Instant::now() + Duration::from_secs(8))?
        .ok_or_else(|| t!("kein Hello vom Server"))?;
    if hello["status"] == "error" {
        return Err(hello["error"].as_str().unwrap_or("Fehler").to_string());
    }
    if let Some(auth) = hello.get("authentication").filter(|a| a.is_object()) {
        if s.password.is_empty() {
            return Err(t!("Der Server verlangt ein WebSocket-Passwort"));
        }
        let answer = auth_answer(
            &s.password,
            auth["salt"].as_str().unwrap_or(""),
            auth["challenge"].as_str().unwrap_or(""),
        );
        send(&mut ws, json!({"request": "Authenticate", "id": "auth", "authentication": answer}))?;
        let r = wait_reply(&mut ws, "auth", s, inbound)?;
        if r["status"] != "ok" {
            return Err(t!("Anmeldung abgelehnt – WebSocket-Passwort prüfen"));
        }
    }

    // Ereignisse abonnieren
    let mut events = serde_json::Map::new();
    if s.chat {
        events.insert(
            "Twitch".into(),
            json!(["ChatMessage", "ChatMessageDeleted", "ChatCleared", "ChatUserCleared"]),
        );
    }
    if s.control {
        events.insert("General".into(), json!(["Custom"]));
    }
    if !events.is_empty() {
        send(&mut ws, json!({"request": "Subscribe", "id": "sub", "events": events}))?;
        let r = wait_reply(&mut ws, "sub", s, inbound)?;
        if r["status"] != "ok" {
            return Err(r["error"].as_str().unwrap_or("Subscribe").to_string());
        }
    }

    // Kanalname (für das Chat-Dock)
    let mut channel = s.channel.clone();
    send(&mut ws, json!({"request": "GetBroadcaster", "id": "bc"}))?;
    if let Ok(r) = wait_reply(&mut ws, "bc", s, inbound) {
        let b = &r["platforms"]["twitch"];
        for k in ["broadcastUserName", "login", "userLogin", "name", "broadcastUser"] {
            if let Some(n) = b[k].as_str().filter(|n| !n.is_empty()) {
                channel = n.to_lowercase();
                break;
            }
        }
    }
    // Vorstellen; Streamer.bot und ältere Server kennen das nicht, dann bleibt alles beim Alten
    send(
        &mut ws,
        json!({"request": "ToolAnmelden", "id": "tool", "tool": "giveaway_tool",
            "name": "Giveaway-Tool", "version": crate::update::VERSION}),
    )?;
    if wait_reply(&mut ws, "tool", s, inbound).is_ok_and(|r| r["status"] == "ok") {
        send(
            &mut ws,
            json!({"request": "Subscribe", "id": "sub2", "events": {"Offline": ["Spielnamen"]}}),
        )?;
        send(&mut ws, eve_request())?;
        let _ = inbound.send(Inbound::ServerPrizes(true));
        let _ = inbound.send(Inbound::ServerSettings(true));
    }
    let name = hello["info"]["name"].as_str().unwrap_or("Streambot").to_string();
    connected.store(true, Ordering::Relaxed);
    if s.chat {
        crate::chat::set_connected(true, &channel);
    }
    log(
        inbound,
        if channel.is_empty() {
            t!("Mit Streambot-Server verbunden ({name}).", name = name)
        } else {
            t!("Mit Streambot-Server verbunden ({name}, Kanal #{ch}).", name = name, ch = channel)
        },
        Tone::Green,
    );

    if let MaybeTlsStream::Plain(t) = ws.get_mut() {
        t.set_read_timeout(Some(Duration::from_millis(150))).ok();
    }
    let mut next_id = 0u64;
    let mut ping = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            let _ = ws.close(None);
            return Ok(());
        }
        // Ausgehendes
        loop {
            match rx.try_recv() {
                Ok(out) => {
                    next_id += 1;
                    let msg = match out {
                        Out::Say(text) => json!({
                            "request": "SendMessage", "id": format!("m{next_id}"),
                            "platform": "twitch", "bot": s.bot, "message": text,
                        }),
                        Out::Trigger(name, args) => json!({
                            "request": "ExecuteCodeTrigger", "id": format!("t{next_id}"),
                            "triggerName": name, "args": args,
                        }),
                        Out::Prizes(mut v) => {
                            v["request"] = json!("GiveawayPreise");
                            v["id"] = json!(PRIZES_ID);
                            v
                        }
                        Out::Settings(mut v) => {
                            v["request"] = json!("ToolEinstellungen");
                            v["id"] = json!(SETTINGS_ID);
                            v
                        }
                    };
                    send(&mut ws, msg)?;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        if ping.elapsed() > Duration::from_secs(30) {
            ws.send(Message::Ping(Vec::new().into())).map_err(|e| e.to_string())?;
            ping = Instant::now();
        }
        match read_json(&mut ws, Instant::now())? {
            Some(v) => {
                if v["event"]["source"] == "Offline" && v["event"]["type"] == "Spielnamen" {
                    send(&mut ws, eve_request())?;
                } else if v["id"] == EVE_ID {
                    let _ = inbound.send(Inbound::ServerEve(server_eve(&v)));
                } else if v["id"] == PRIZES_ID {
                    // Ältere Server kennen die Preise nicht
                    if v["status"] != "ok" {
                        let _ = inbound.send(Inbound::ServerPrizes(false));
                    }
                } else if v["id"] == SETTINGS_ID {
                    if v["status"] != "ok" {
                        let _ = inbound.send(Inbound::ServerSettings(false));
                    }
                } else if v.get("event").is_some() {
                    handle_event(&v, s, inbound);
                } else if v["status"] == "error" {
                    let what = v["id"].as_str().unwrap_or("");
                    let err = v["error"].as_str().unwrap_or("Fehler");
                    let text = if what.starts_with('m') {
                        t!("Streambot-Server: Chatnachricht nicht gesendet ({e})", e = err)
                    } else {
                        t!("Streambot-Server: {e}", e = err)
                    };
                    log(inbound, text, Tone::Red);
                }
            }
            None => {}
        }
    }
}

fn send(ws: &mut Ws, v: Value) -> Result<(), String> {
    ws.send(Message::Text(v.to_string().into()))
        .map_err(|e| e.to_string())
}

const EVE_ID: &str = "eve";
const PRIZES_ID: &str = "preise";
const SETTINGS_ID: &str = "einstellungen";

fn eve_request() -> Value {
    json!({"request": "GetSpielnamen", "id": EVE_ID, "spiel": "eve"})
}

/// Antwort auf [`eve_request`]; `None`, wenn das EVE-Modul im Server fehlt oder aus ist.
fn server_eve(v: &Value) -> Option<ServerEve> {
    if v["status"] != "ok" || v["an"] != true {
        return None;
    }
    let names = v["namen"].as_array().into_iter().flatten().filter_map(|x| {
        let text = |k: &str| x[k].as_str().map(str::trim).filter(|t| !t.is_empty());
        Some((crate::db::clean_login(text("login")?), text("name")?.to_string()))
    });
    Some(ServerEve {
        command: v["befehl"].as_str().unwrap_or("").to_string(),
        names: names.collect(),
    })
}

/// Ein Ereignis vom Server verarbeiten
pub fn handle_event(v: &Value, s: &Settings, inbound: &Sender<Inbound>) {
    let source = v["event"]["source"].as_str().unwrap_or("");
    let kind = v["event"]["type"].as_str().unwrap_or("");
    let data = &v["data"];
    match (source, kind) {
        ("Twitch", "ChatMessage") if s.chat => {
            if let Some((user, text, line)) = chat_line(data) {
                crate::chat::push_line(line);
                let _ = inbound.send(Inbound::Chat { user, msg: text });
            }
        }
        ("Twitch", "ChatMessageDeleted") if s.chat => {
            if let Some(id) = data["message_id"].as_str().or(data["msgId"].as_str()) {
                crate::chat::delete_message(id);
            }
        }
        ("Twitch", "ChatUserCleared") if s.chat => {
            let user = data["target_user_login"]
                .as_str()
                .or(data["userName"].as_str())
                .map(str::to_lowercase);
            crate::chat::clear(user);
        }
        ("Twitch", "ChatCleared") if s.chat => crate::chat::clear(None),
        // schickt der Server nur an dieses Programm, wenn jemand dort angemeldet etwas ändert
        ("Tools", "EinstellungenAendern") => {
            if let (Some(nr), Value::Object(values)) = (data["nr"].as_u64(), &data["werte"]) {
                let _ = inbound.send(Inbound::SettingsChange { nr, values: values.clone() });
            }
        }
        ("General", "Custom") if s.control => {
            if let Some(cmd) = remote_cmd(data) {
                let _ = inbound.send(Inbound::Dock(cmd, None));
            }
        }
        _ => {}
    }
}

/// `{"giveaway": "breach"}` oder `{"giveaway": {"cmd": "claim", "login": "x"}}`
pub fn remote_cmd(data: &Value) -> Option<DockCmd> {
    let g = data.get("giveaway")?;
    let v = match g {
        Value::String(c) => json!({ "cmd": c.trim().to_lowercase() }),
        Value::Object(_) => g.clone(),
        _ => return None,
    };
    let cmd = v["cmd"].as_str()?.to_lowercase();
    if !REMOTE_CMDS.contains(&cmd.as_str()) {
        return None;
    }
    let mut v = v;
    v["cmd"] = json!(cmd);
    serde_json::from_value(v).ok()
}

/// Chatnachricht aus `Twitch.ChatMessage` → (Login, Text, Zeile fürs Chat-Dock)
pub fn chat_line(data: &Value) -> Option<(String, String, Value)> {
    let m = &data["message"];
    let login = m["username"]
        .as_str()
        .or(data["user"]["login"].as_str())?
        .to_lowercase();
    let text = m["message"].as_str().or(data["text"].as_str())?.to_string();
    let name = m["displayName"].as_str().filter(|n| !n.is_empty()).unwrap_or(&login).to_string();
    let badges: Vec<String> = m["badges"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|b| b["set_id"].as_str().or(b["name"].as_str()))
                .filter(|b| matches!(*b, "broadcaster" | "moderator" | "vip" | "subscriber" | "founder"))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    // Emotes wie bei IRC: "id:start-ende/…" (Positionen in Zeichen)
    let mut emotes: Vec<String> = Vec::new();
    if let Some(frags) = m["fragments"].as_array() {
        let mut pos = 0usize;
        for f in frags {
            let t = f["text"].as_str().unwrap_or("");
            let len = t.chars().count();
            if f["type"] == "emote" && len > 0 {
                if let Some(id) = f["emote"]["id"].as_str() {
                    emotes.push(format!("{id}:{}-{}", pos, pos + len - 1));
                }
            }
            pos += len;
        }
    }
    let color = m["color"].as_str().filter(|c| !c.is_empty());
    let line = json!({
        "id": m["msgId"].as_str(),
        "user": login,
        "name": name,
        "color": color,
        "badges": badges,
        "emotes": if emotes.is_empty() { Value::Null } else { json!(emotes.join("/")) },
        "text": text,
        "action": false,
        "ts": chrono::Local::now().format("%H:%M").to_string(),
    });
    Some((login, text, line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwort_antwort_wie_streamerbot() {
        // gleiche Rechnung wie im Server (sha256_b64(sha256_b64(pw + salt) + challenge))
        let a = auth_answer("geheim", "c2FsdA==", "Y2hhbGxlbmdl");
        assert_eq!(a.len(), 44);
        assert_eq!(a, auth_answer("geheim", "c2FsdA==", "Y2hhbGxlbmdl"));
        assert_ne!(a, auth_answer("falsch", "c2FsdA==", "Y2hhbGxlbmdl"));
    }

    #[test]
    fn adresse() {
        assert_eq!(normalize_url("192.168.0.49:8080").unwrap(), "ws://192.168.0.49:8080/");
        assert_eq!(
            normalize_url(" ws://192.168.0.49:8080/u/areadox ").unwrap(),
            "ws://192.168.0.49:8080/u/areadox"
        );
        assert!(normalize_url("").is_err());
        assert!(normalize_url("wss://x").is_err());
    }

    #[test]
    fn chatnachricht() {
        let d = json!({"message": {"msgId": "m1", "username": "Anna", "displayName": "Anna",
            "message": "hi Kappa", "color": "#FF0000",
            "badges": [{"set_id": "moderator", "id": "1"}, {"set_id": "glitchcon", "id": "1"}],
            "fragments": [{"type": "text", "text": "hi "}, {"type": "emote", "text": "Kappa", "emote": {"id": "25"}}]}});
        let (login, text, line) = chat_line(&d).unwrap();
        assert_eq!((login.as_str(), text.as_str()), ("anna", "hi Kappa"));
        assert_eq!(line["emotes"], "25:3-7");
        assert_eq!(line["badges"], json!(["moderator"]));
        assert_eq!(line["id"], "m1");
    }

    #[test]
    fn eve_vom_server() {
        let v = json!({"id": "eve", "status": "ok", "an": true, "befehl": "!ichbin",
            "namen": [{"login": "Anna", "name": "Pilot A"}, {"login": "", "name": "x"}]});
        let e = server_eve(&v).unwrap();
        assert_eq!(e.command, "!ichbin");
        assert_eq!(e.names, vec![("anna".to_string(), "Pilot A".to_string())]);
        assert!(server_eve(&json!({"id": "eve", "status": "ok", "an": false, "namen": []})).is_none());
        assert!(server_eve(&json!({"id": "eve", "status": "error", "error": "x"})).is_none());
    }

    #[test]
    fn steuerbefehle() {
        assert!(matches!(remote_cmd(&json!({"giveaway": "Breach"})), Some(DockCmd::Breach { .. })));
        assert!(matches!(remote_cmd(&json!({"giveaway": "reset"})), Some(DockCmd::Reset)));
        assert!(matches!(
            remote_cmd(&json!({"giveaway": {"cmd": "claim", "login": "anna"}})),
            Some(DockCmd::Claim { .. })
        ));
        let Some(DockCmd::Prizes { prizes, text }) = remote_cmd(&json!({"giveaway": {"cmd": "prizes",
            "prizes": [{"name": "Gila", "quantity": 2, "type_id": 17715, "item_id": 5}], "text": ""}}))
        else {
            panic!("Preise")
        };
        assert_eq!((prizes[0].name.as_str(), prizes[0].item_id, text.as_str()), ("Gila", Some(5), ""));
        assert!(matches!(remote_cmd(&json!({"giveaway": "loadassets"})), Some(DockCmd::LoadAssets)));
        // Einstellungen und Anmeldungen dürfen nicht über Actions kommen
        assert!(remote_cmd(&json!({"giveaway": "ssologout"})).is_none());
        assert!(remote_cmd(&json!({"giveaway": "ssoconnect"})).is_none());
        assert!(remote_cmd(&json!({"giveaway": {"cmd": "settings", "settings": {}}})).is_none());
        assert!(remote_cmd(&json!({"andere": 1})).is_none());
    }
}
