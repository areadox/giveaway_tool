//! Starten aus OBS heraus.
//!
//! - Nur eine Instanz: läuft das Tool schon, holt ein zweiter Start nur das
//!   Fenster nach vorne und beendet sich.
//! - `obs-cybergiveaway.lua` (OBS-Skript): startet das Tool mit OBS und
//!   meldet das Tastenkürzel `cybergiveaway_start` an.
//! - `obs-dock-start.html` (Start-Dock): lädt in OBS auch ohne laufendes Tool.
//!   Der Knopf „Giveaway-Tool starten“ löst über den WebSocket-Server von OBS
//!   (obs-websocket 5) das Tastenkürzel aus – OBS-Docks öffnen keine
//!   Programm-Links, daher dieser Weg.
//! - Port und Passwort des OBS-WebSocket-Servers liest das Tool aus der
//!   OBS-Konfiguration.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

pub const DOCK_FILE: &str = "obs-dock-start.html";
pub const LUA_FILE: &str = "obs-cybergiveaway.lua";
/// Name des Tastenkürzels, das das OBS-Skript anmeldet
pub const HOTKEY: &str = "cybergiveaway_start";

type ShowFn = Box<dyn Fn() + Send + Sync>;
static SHOW: OnceLock<ShowFn> = OnceLock::new();

/// Wie das Fenster nach vorne geholt wird (setzt die Oberfläche beim Start).
pub fn set_show_handler(f: ShowFn) {
    let _ = SHOW.set(f);
}

/// Fenster nach vorne holen (Aufruf vom zweiten Start oder aus dem Dock).
pub fn show_window() {
    if let Some(f) = SHOW.get() {
        f();
    }
}

/// Wurde das Programm mit `--tray` gestartet (z. B. vom OBS-Skript)?
pub fn tray_arg() -> bool {
    std::env::args().any(|a| a == "--tray")
}

/// Läuft schon ein Cyber Giveaway auf diesem Port? Dann ggf. dessen Fenster zeigen.
pub fn already_running(port: u16, show: bool) -> bool {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(700))
        .build();
    let hello = agent
        .get(&format!("http://127.0.0.1:{port}/api/hello"))
        .call()
        .ok()
        .and_then(|r| r.into_json::<Value>().ok());
    let running = hello.is_some_and(|v| v["app"] == "CyberGiveaway");
    if running && show {
        let _ = agent
            .post(&format!("http://127.0.0.1:{port}/api/show"))
            .call();
    }
    running
}

/// Einstellungen des OBS-WebSocket-Servers (obs-websocket 5)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ObsWs {
    /// Konfiguration von OBS gefunden
    pub found: bool,
    pub enabled: bool,
    pub port: u16,
    /// leer, wenn OBS kein Passwort verlangt
    pub password: String,
}

impl ObsWs {
    pub fn to_json(&self) -> Value {
        json!({"found": self.found, "enabled": self.enabled, "port": self.port, "password": self.password})
    }
}

/// Ordner der OBS-Einstellungen
fn obs_config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("obs-studio"))
}

/// Port und Passwort aus der OBS-Konfiguration lesen – neuere OBS-Versionen
/// (obs-websocket ab 5.4) in `plugin_config/obs-websocket/config.json`,
/// ältere im Abschnitt `[OBSWebSocket]` der `global.ini`.
pub fn obs_ws() -> ObsWs {
    let Some(dir) = obs_config_dir() else {
        return ObsWs { port: 4455, ..Default::default() };
    };
    if let Some(v) = std::fs::read_to_string(dir.join("plugin_config/obs-websocket/config.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    {
        return parse_obs_ws(&v);
    }
    std::fs::read_to_string(dir.join("global.ini"))
        .ok()
        .and_then(|t| parse_global_ini(&t))
        .unwrap_or(ObsWs { port: 4455, ..Default::default() })
}

/// `[OBSWebSocket]` aus der global.ini (obs-websocket 5.0 bis 5.3)
pub fn parse_global_ini(text: &str) -> Option<ObsWs> {
    let mut in_section = false;
    let mut found = false;
    let mut map = std::collections::HashMap::new();
    for line in text.lines() {
        let l = line.trim().trim_start_matches('\u{feff}');
        if l.starts_with('[') {
            in_section = l.eq_ignore_ascii_case("[OBSWebSocket]");
            found |= in_section;
            continue;
        }
        if in_section {
            if let Some((k, v)) = l.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    if !found {
        return None;
    }
    let get = |k: &str| map.get(k).map(String::as_str);
    let yes = |k: &str, d: bool| get(k).map_or(d, |v| v.eq_ignore_ascii_case("true") || v == "1");
    Some(ObsWs {
        found: true,
        enabled: yes("ServerEnabled", false),
        port: get("ServerPort").and_then(|p| p.parse().ok()).unwrap_or(4455),
        password: if yes("AuthRequired", true) { get("ServerPassword").unwrap_or("").to_string() } else { String::new() },
    })
}

pub fn parse_obs_ws(v: &Value) -> ObsWs {
    let auth = v["auth_required"].as_bool().unwrap_or(true);
    ObsWs {
        found: true,
        enabled: v["server_enabled"].as_bool().unwrap_or(false),
        port: v["server_port"].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(4455),
        password: if auth { v["server_password"].as_str().unwrap_or("").to_string() } else { String::new() },
    }
}

/// Alles für den Start aus OBS einrichten (im Hintergrund, Fehler sind egal).
pub fn setup(app_dir: PathBuf, port: u16, english: bool) {
    std::thread::spawn(move || {
        let Ok(exe) = std::env::current_exe() else { return };
        remove_old_scheme();
        write_if_changed(&app_dir.join(DOCK_FILE), &dock_html(port, english, &obs_ws()));
        write_if_changed(&app_dir.join(LUA_FILE), &lua_script(&exe, english));
    });
}

fn write_if_changed(path: &Path, content: &str) {
    if std::fs::read_to_string(path).ok().as_deref() != Some(content) {
        let _ = std::fs::write(path, content);
    }
}

/// 0.0.22 hatte einen Link `cybergiveaway://` angemeldet – OBS-Docks können
/// ihn nicht öffnen, deshalb wieder entfernen.
fn remove_old_scheme() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let key = r"HKCU\Software\Classes\cybergiveaway";
        let exists = std::process::Command::new("reg")
            .args(["query", key])
            .creation_flags(NO_WINDOW)
            .status()
            .is_ok_and(|s| s.success());
        if exists {
            let _ = std::process::Command::new("reg")
                .args(["delete", key, "/f"])
                .creation_flags(NO_WINDOW)
                .status();
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(home) = std::env::var_os("HOME") {
        let _ = std::fs::remove_file(
            PathBuf::from(home).join(".local/share/applications/cybergiveaway-url.desktop"),
        );
    }
}

/// Gemeinsames JavaScript: Tastenkürzel über den OBS-WebSocket-Server auslösen.
/// Fehler: "noobs" (kein Server), "auth" (Passwort), "noscript" (Skript fehlt).
pub const OBS_START_JS: &str = r#"
async function cgSha(s){const b=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(s));return btoa(String.fromCharCode(...new Uint8Array(b)));}
function cgObsStart(port,password){
  return new Promise((resolve,reject)=>{
    let ws;try{ws=new WebSocket(`ws://127.0.0.1:${port}`);}catch(e){reject(new Error('noobs'));return;}
    let done=false;const fin=(err)=>{if(done)return;done=true;clearTimeout(t);try{ws.close()}catch(e){}err?reject(err):resolve();};
    const t=setTimeout(()=>fin(new Error('noobs')),5000);
    ws.onerror=()=>fin(new Error('noobs'));
    ws.onclose=e=>fin(new Error(e.code===4009?'auth':'noobs'));
    ws.onmessage=async ev=>{
      let m;try{m=JSON.parse(ev.data)}catch(e){return}
      if(m.op===0){
        const d={rpcVersion:1};const a=m.d&&m.d.authentication;
        if(a){if(!password){fin(new Error('auth'));return;}
          d.authentication=await cgSha((await cgSha(password+a.salt))+a.challenge);}
        ws.send(JSON.stringify({op:1,d}));
      }else if(m.op===2){
        ws.send(JSON.stringify({op:6,d:{requestType:'TriggerHotkeyByName',requestId:'cg',requestData:{hotkeyName:'cybergiveaway_start'}}}));
      }else if(m.op===7){
        const st=m.d.requestStatus||{};
        fin(st.result?null:new Error(st.code===600?'noscript':'fail'));
      }
    };
  });
}
"#;

/// Start-Dock für OBS: lädt auch ohne laufendes Tool und wechselt zum Dock,
/// sobald das Tool antwortet.
pub fn dock_html(port: u16, en: bool, obs: &ObsWs) -> String {
    let tx = |de: &'static str, e: &'static str| if en { e } else { de };
    let texts = json!({
        "noobs": tx("Der WebSocket-Server von OBS ist aus. In OBS: Werkzeuge → WebSocket-Server-Einstellungen → „WebSocket-Server aktivieren“ anhaken.",
                    "The OBS WebSocket server is off. In OBS: Tools → WebSocket Server Settings → tick “Enable WebSocket server”."),
        "auth": tx("OBS verlangt ein anderes WebSocket-Passwort. Bitte unten eintragen (Werkzeuge → WebSocket-Server-Einstellungen → Verbindungsinformationen anzeigen).",
                   "OBS wants a different WebSocket password. Please enter it below (Tools → WebSocket Server Settings → Show Connect Info)."),
        "noscript": tx("Das OBS-Skript fehlt: Werkzeuge → Skripte → + → obs-cybergiveaway.lua (liegt neben CyberGiveaway).",
                       "The OBS script is missing: Tools → Scripts → + → obs-cybergiveaway.lua (next to CyberGiveaway)."),
        "fail": tx("OBS konnte das Tool nicht starten.", "OBS could not start the tool."),
        "starting": tx("Wird gestartet …", "Starting …"),
    });
    let cfg = json!({"port": port, "obs": obs.to_json(), "t": texts});
    format!(
        r##"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Cyber Giveaway</title>
<style>
:root{{--bg:#14112e;--panel:#1b1740;--line:#3a3170;--field:#0f0c26;--decker:#2ee6c5;--glitch:#ff5a36;--gold:#ffd166;--text:#e8e3ff;--muted:#9a93c9;color-scheme:dark}}
*{{box-sizing:border-box}}
html,body{{margin:0;min-height:100%;background:var(--bg);color:var(--text);font:500 14px/1.4 "Bahnschrift","Segoe UI",sans-serif}}
main{{padding:16px;display:flex;flex-direction:column;gap:12px;max-width:420px}}
h1{{font-size:15px;margin:0;letter-spacing:.04em}}
p{{margin:0;color:var(--muted);font-size:12.5px}}
.state{{display:flex;align-items:center;gap:8px;font-size:12.5px;color:var(--muted)}}
.state::before{{content:"";width:8px;height:8px;border-radius:50%;background:var(--glitch);animation:p 1.4s ease-in-out infinite}}
@keyframes p{{50%{{opacity:.35}}}}
button{{display:block;width:100%;font:inherit;font-weight:700;padding:12px;border-radius:3px;cursor:pointer}}
#start{{background:var(--decker);color:#0e0b26;border:1px solid var(--decker)}}
#start:disabled{{opacity:.6;cursor:wait}}
#retry{{background:var(--panel);color:var(--text);border:1px solid var(--line)}}
#msg{{color:var(--gold)}}
#msg.err{{color:var(--glitch)}}
#pwrow{{display:flex;gap:6px}}
#pwrow[hidden]{{display:none}}
#pw{{flex:1;min-width:0;background:var(--field);color:var(--text);border:1px solid var(--line);border-radius:3px;padding:8px;font:inherit}}
#pwok{{width:auto;padding:8px 12px;background:var(--panel);color:var(--text);border:1px solid var(--line)}}
@media (prefers-reduced-motion:reduce){{.state::before{{animation:none}}}}
</style>
</head>
<body>
<main>
  <h1>// CYBER GIVEAWAY</h1>
  <div class="state">{title}</div>
  <button type="button" id="start">▶ {btn}</button>
  <p id="msg" role="status"></p>
  <div id="pwrow" hidden><input id="pw" type="password" placeholder="{pwph}" autocomplete="off"><button type="button" id="pwok">OK</button></div>
  <p>{hint}</p>
  <button type="button" id="retry">{retry}</button>
</main>
<script>
const CFG={cfg};
{js}
let done=false;
function check(){{
  if(done)return;
  fetch(`http://127.0.0.1:${{CFG.port}}/api/hello`,{{mode:'no-cors',cache:'no-store'}})
    .then(()=>{{done=true;location.replace(`http://localhost:${{CFG.port}}/dock`);}})
    .catch(()=>{{}});
}}
const msg=(t,err)=>{{const m=document.getElementById('msg');m.textContent=t||'';m.className=err?'err':'';}};
function savedPw(){{try{{return localStorage.getItem('cg_obs_pw')}}catch(e){{return null}}}}
async function start(){{
  const b=document.getElementById('start');b.disabled=true;msg(CFG.t.starting);
  try{{
    await cgObsStart(CFG.obs.port||4455,savedPw()??CFG.obs.password);
    let n=0;const t=setInterval(()=>{{check();if(done||++n>40){{clearInterval(t);b.disabled=false;}}}},500);
  }}catch(e){{
    b.disabled=false;msg(CFG.t[e.message]||CFG.t.fail,true);
    document.getElementById('pwrow').hidden=e.message!=='auth';
  }}
}}
document.getElementById('start').addEventListener('click',start);
document.getElementById('pwok').addEventListener('click',()=>{{
  try{{localStorage.setItem('cg_obs_pw',document.getElementById('pw').value)}}catch(e){{}}
  document.getElementById('pwrow').hidden=true;start();
}});
document.getElementById('retry').addEventListener('click',check);
check();setInterval(check,2000);
</script>
</body>
</html>
"##,
        lang = if en { "en" } else { "de" },
        title = tx("Cyber Giveaway läuft nicht", "Cyber Giveaway is not running"),
        btn = tx("Giveaway-Tool starten", "Start giveaway tool"),
        pwph = tx("OBS-WebSocket-Passwort", "OBS WebSocket password"),
        hint = tx(
            "Der Knopf startet das Tool über OBS (OBS-Skript obs-cybergiveaway.lua und WebSocket-Server von OBS). Das Dock wechselt von selbst, sobald das Tool läuft.",
            "The button starts the tool through OBS (OBS script obs-cybergiveaway.lua and the OBS WebSocket server). The dock switches by itself as soon as the tool is running."
        ),
        retry = tx("Erneut prüfen", "Try again"),
        cfg = cfg,
        js = OBS_START_JS,
    )
}

/// OBS-Skript (Lua): startet das Tool mit OBS, per Knopf oder per Tastenkürzel
/// (das Start-Dock löst das Kürzel über den WebSocket-Server aus).
pub fn lua_script(exe: &Path, en: bool) -> String {
    let exe = exe.display().to_string();
    let (desc, auto, tray, button, hotkey) = if en {
        (
            "Cyber Giveaway: starts the giveaway tool together with OBS and from the start dock. If it is already running, its window comes to the front.",
            "Start with OBS",
            "Start in the tray (window hidden)",
            "Start giveaway tool now",
            "Start Cyber Giveaway",
        )
    } else {
        (
            "Cyber Giveaway: startet das Giveaway-Tool mit OBS und aus dem Start-Dock. Läuft es schon, kommt sein Fenster nach vorne.",
            "Mit OBS starten",
            "Im Tray starten (Fenster ausgeblendet)",
            "Giveaway-Tool jetzt starten",
            "Cyber Giveaway starten",
        )
    };
    format!(
        r#"-- Cyber Giveaway – OBS-Skript (wird vom Giveaway-Tool erzeugt)
-- In OBS: Werkzeuge → Skripte → + → diese Datei wählen.
obs = obslua

local EXE = [==[{exe}]==]
local autostart = true
local in_tray = true
local hotkey_id = nil

local function launch(args)
  if package.config:sub(1, 1) == "\\" then
    -- Windows: ohne Konsolenfenster über ShellExecuteW starten
    local ok, ffi = pcall(require, "ffi")
    if ok then
      pcall(ffi.cdef, [[
        int MultiByteToWideChar(unsigned int cp, unsigned long flags, const char* s, int n, wchar_t* w, int wn);
        void* ShellExecuteW(void* hwnd, const wchar_t* op, const wchar_t* file, const wchar_t* params, const wchar_t* dir, int show);
      ]])
      local function w(s)
        local n = ffi.C.MultiByteToWideChar(65001, 0, s, -1, nil, 0)
        local buf = ffi.new("wchar_t[?]", n)
        ffi.C.MultiByteToWideChar(65001, 0, s, -1, buf, n)
        return buf
      end
      local shell32 = ffi.load("shell32")
      local dir = EXE:match("^(.*)[/\\]") or ""
      shell32.ShellExecuteW(nil, w("open"), w(EXE), w(args), w(dir), 1)
      return
    end
    os.execute('start "" "' .. EXE .. '" ' .. args)
  else
    os.execute('"' .. EXE .. '" ' .. args .. ' >/dev/null 2>&1 &')
  end
end

function script_description()
  return "{desc}"
end

function script_properties()
  local p = obs.obs_properties_create()
  obs.obs_properties_add_bool(p, "autostart", "{auto}")
  obs.obs_properties_add_bool(p, "in_tray", "{tray}")
  obs.obs_properties_add_button(p, "start", "{button}", function() launch("") return false end)
  return p
end

function script_defaults(s)
  obs.obs_data_set_default_bool(s, "autostart", true)
  obs.obs_data_set_default_bool(s, "in_tray", true)
end

function script_update(s)
  autostart = obs.obs_data_get_bool(s, "autostart")
  in_tray = obs.obs_data_get_bool(s, "in_tray")
end

function script_load(s)
  script_update(s)
  -- Tastenkürzel: das Start-Dock löst es über den WebSocket-Server aus
  hotkey_id = obs.obs_hotkey_register_frontend("{hotkey_name}", "{hotkey}", function(pressed)
    if pressed then launch("") end
  end)
  if autostart then launch(in_tray and "--tray" or "") end
end

function script_unload()
  if hotkey_id ~= nil then obs.obs_hotkey_unregister(hotkey_id) end
end
"#,
        hotkey_name = HOTKEY,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_dock_und_skript() {
        let obs = ObsWs { found: true, enabled: true, port: 4455, password: "pw".into() };
        let h = dock_html(8766, false, &obs);
        assert!(h.contains("Giveaway-Tool starten") && h.contains("\"port\":8766"));
        assert!(h.contains("TriggerHotkeyByName") && h.contains(HOTKEY));
        assert!(!h.contains("cybergiveaway://"));
        assert!(dock_html(9000, true, &obs).contains("Start giveaway tool"));
        let l = lua_script(Path::new(r"C:\Tools\Cyber Giveaway\CyberGiveaway.exe"), false);
        assert!(l.contains(r"local EXE = [==[C:\Tools\Cyber Giveaway\CyberGiveaway.exe]==]"));
        assert!(l.contains("obs_hotkey_register_frontend(\"cybergiveaway_start\""));
    }

    #[test]
    fn obs_websocket_einstellungen() {
        let v = json!({"server_enabled": true, "server_port": 4456, "auth_required": true, "server_password": "abc"});
        assert_eq!(parse_obs_ws(&v), ObsWs { found: true, enabled: true, port: 4456, password: "abc".into() });
        let v = json!({"server_enabled": false, "auth_required": false, "server_password": "abc"});
        let o = parse_obs_ws(&v);
        assert_eq!((o.enabled, o.port, o.password.as_str()), (false, 4455, ""));
    }

    #[test]
    fn obs_websocket_aus_global_ini() {
        let ini = "[General]\nFirstRun=true\n\n[OBSWebSocket]\nFirstLoad=false\nServerEnabled=true\nServerPort=4460\nAuthRequired=true\nServerPassword=e05iO09\n[Other]\nServerPort=1\n";
        assert_eq!(parse_global_ini(ini), Some(ObsWs { found: true, enabled: true, port: 4460, password: "e05iO09".into() }));
        assert_eq!(parse_global_ini("[General]\nX=1"), None);
        let no_auth = parse_global_ini("[OBSWebSocket]\nServerEnabled=false\nAuthRequired=false\nServerPassword=x").unwrap();
        assert_eq!((no_auth.enabled, no_auth.password.as_str()), (false, ""));
    }

    #[test]
    fn keine_instanz_auf_freiem_port() {
        assert!(!already_running(1, false));
    }
}
