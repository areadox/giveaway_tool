//! Starten aus OBS heraus.
//!
//! - Nur eine Instanz: läuft das Tool schon, holt ein zweiter Start nur das
//!   Fenster nach vorne und beendet sich.
//! - Link `cybergiveaway://start` (Windows: Registry unter HKCU, Linux:
//!   .desktop-Datei) – damit kann ein Knopf im OBS-Dock das Programm starten.
//! - Neben der .exe: `obs-dock-start.html` (Start-Dock, das OBS auch ohne
//!   laufendes Tool laden kann) und `obs-cybergiveaway.lua` (OBS-Skript, das
//!   das Tool mit OBS startet).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

pub const SCHEME: &str = "cybergiveaway";
pub const DOCK_FILE: &str = "obs-dock-start.html";
pub const LUA_FILE: &str = "obs-cybergiveaway.lua";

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
        .and_then(|r| r.into_json::<serde_json::Value>().ok());
    let running = hello.is_some_and(|v| v["app"] == "CyberGiveaway");
    if running && show {
        let _ = agent
            .post(&format!("http://127.0.0.1:{port}/api/show"))
            .call();
    }
    running
}

/// Alles für den Start aus OBS einrichten (im Hintergrund, Fehler sind egal).
pub fn setup(app_dir: PathBuf, port: u16, english: bool) {
    std::thread::spawn(move || {
        let Ok(exe) = std::env::current_exe() else { return };
        register_scheme(&exe);
        write_if_changed(&app_dir.join(DOCK_FILE), &dock_html(port, english));
        write_if_changed(&app_dir.join(LUA_FILE), &lua_script(&exe, english));
    });
}

fn write_if_changed(path: &Path, content: &str) {
    if std::fs::read_to_string(path).ok().as_deref() != Some(content) {
        let _ = std::fs::write(path, content);
    }
}

/// `cybergiveaway://` beim System anmelden (ohne Adminrechte).
#[cfg(windows)]
fn register_scheme(exe: &Path) {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let key = format!(r"HKCU\Software\Classes\{SCHEME}");
    let command = format!("\"{}\" \"%1\"", exe.display());
    // nur schreiben, wenn sich der Pfad geändert hat
    let current = std::process::Command::new("reg")
        .args(["query", &format!(r"{key}\shell\open\command"), "/ve"])
        .creation_flags(NO_WINDOW)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    if current.contains(&command) {
        return;
    }
    for args in [
        vec!["add", key.as_str(), "/ve", "/d", "URL:Cyber Giveaway", "/f"],
        vec!["add", key.as_str(), "/v", "URL Protocol", "/d", "", "/f"],
    ] {
        let _ = std::process::Command::new("reg").args(&args).creation_flags(NO_WINDOW).status();
    }
    let _ = std::process::Command::new("reg")
        .args(["add", &format!(r"{key}\shell\open\command"), "/ve", "/d", &command, "/f"])
        .creation_flags(NO_WINDOW)
        .status();
}

#[cfg(target_os = "linux")]
fn register_scheme(exe: &Path) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else { return };
    let dir = home.join(".local/share/applications");
    let file = dir.join("cybergiveaway-url.desktop");
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Cyber Giveaway\nExec=\"{}\" %u\nNoDisplay=true\nMimeType=x-scheme-handler/{SCHEME};\n",
        exe.display()
    );
    if std::fs::read_to_string(&file).ok().as_deref() == Some(content.as_str()) {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    if std::fs::write(&file, content).is_ok() {
        let _ = std::process::Command::new("xdg-mime")
            .args(["default", "cybergiveaway-url.desktop", &format!("x-scheme-handler/{SCHEME}")])
            .status();
    }
}

/// macOS: Links brauchen ein App-Bundle – dort hilft das OBS-Skript.
#[cfg(not(any(windows, target_os = "linux")))]
fn register_scheme(_exe: &Path) {}

/// Start-Dock für OBS: lädt auch ohne laufendes Tool und wechselt zum Dock,
/// sobald das Tool antwortet.
pub fn dock_html(port: u16, en: bool) -> String {
    let (lang, title, wait, btn, hint, retry) = if en {
        (
            "en",
            "Cyber Giveaway is not running",
            "Waiting for the giveaway tool …",
            "Start giveaway tool",
            "The dock opens by itself as soon as the tool is running. If the button does nothing: start CyberGiveaway yourself, or let OBS start it (Tools → Scripts → obs-cybergiveaway.lua).",
            "Try again",
        )
    } else {
        (
            "de",
            "Cyber Giveaway läuft nicht",
            "Warte auf das Giveaway-Tool …",
            "Giveaway-Tool starten",
            "Das Dock öffnet sich von selbst, sobald das Tool läuft. Tut sich beim Klick nichts: CyberGiveaway selbst starten oder von OBS starten lassen (Werkzeuge → Skripte → obs-cybergiveaway.lua).",
            "Erneut prüfen",
        )
    };
    format!(
        r##"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Cyber Giveaway</title>
<style>
:root{{--bg:#14112e;--panel:#1b1740;--line:#3a3170;--decker:#2ee6c5;--text:#e8e3ff;--muted:#9a93c9;color-scheme:dark}}
*{{box-sizing:border-box}}
html,body{{margin:0;min-height:100%;background:var(--bg);color:var(--text);font:500 14px/1.4 "Bahnschrift","Segoe UI",sans-serif}}
main{{padding:16px;display:flex;flex-direction:column;gap:12px;max-width:420px}}
h1{{font-size:15px;margin:0;letter-spacing:.04em}}
p{{margin:0;color:var(--muted);font-size:12.5px}}
.state{{display:flex;align-items:center;gap:8px;font-size:12.5px;color:var(--muted)}}
.state::before{{content:"";width:8px;height:8px;border-radius:50%;background:#ff5a36;animation:p 1.4s ease-in-out infinite}}
@keyframes p{{50%{{opacity:.35}}}}
a.btn,button{{display:block;text-align:center;text-decoration:none;font:inherit;font-weight:700;padding:12px;border-radius:3px;cursor:pointer}}
a.btn{{background:var(--decker);color:#0e0b26;border:1px solid var(--decker)}}
button{{background:var(--panel);color:var(--text);border:1px solid var(--line)}}
@media (prefers-reduced-motion:reduce){{.state::before{{animation:none}}}}
</style>
</head>
<body>
<main>
  <h1>// CYBER GIVEAWAY</h1>
  <div class="state">{title}</div>
  <a class="btn" href="{SCHEME}://start" target="_blank" id="start">▶ {btn}</a>
  <p id="wait">{wait}</p>
  <p>{hint}</p>
  <button type="button" id="retry">{retry}</button>
</main>
<script>
// Läuft das Tool, sofort zum richtigen Dock wechseln.
const PORT={port};
let done=false;
function check(){{
  if(done)return;
  fetch(`http://127.0.0.1:${{PORT}}/api/hello`,{{mode:'no-cors',cache:'no-store'}})
    .then(()=>{{done=true;location.replace(`http://localhost:${{PORT}}/dock`);}})
    .catch(()=>{{}});
}}
document.getElementById('retry').addEventListener('click',check);
document.getElementById('start').addEventListener('click',()=>{{let n=0;const t=setInterval(()=>{{check();if(done||++n>30)clearInterval(t);}},700);}});
check();setInterval(check,2000);
</script>
</body>
</html>
"##
    )
}

/// OBS-Skript (Lua): startet das Tool mit OBS bzw. per Knopf.
pub fn lua_script(exe: &Path, en: bool) -> String {
    let exe = exe.display().to_string();
    let (desc, auto, tray, button) = if en {
        (
            "Cyber Giveaway: starts the giveaway tool together with OBS. If it is already running, nothing happens.",
            "Start with OBS",
            "Start in the tray (window hidden)",
            "Start giveaway tool now",
        )
    } else {
        (
            "Cyber Giveaway: startet das Giveaway-Tool zusammen mit OBS. Läuft es schon, passiert nichts.",
            "Mit OBS starten",
            "Im Tray starten (Fenster ausgeblendet)",
            "Giveaway-Tool jetzt starten",
        )
    };
    format!(
        r#"-- Cyber Giveaway – OBS-Skript (wird vom Giveaway-Tool erzeugt)
-- In OBS: Werkzeuge → Skripte → + → diese Datei wählen.
obs = obslua

local EXE = [==[{exe}]==]
local autostart = true
local in_tray = true

local function launch()
  local args = in_tray and "--tray" or ""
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
  obs.obs_properties_add_button(p, "start", "{button}", function() launch() return false end)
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
  if autostart then launch() end
end
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_dock_und_skript() {
        let h = dock_html(8766, false);
        assert!(h.contains("cybergiveaway://start") && h.contains("const PORT=8766;"));
        assert!(h.contains("Giveaway-Tool starten"));
        assert!(dock_html(9000, true).contains("Start giveaway tool"));
        let l = lua_script(Path::new(r"C:\Tools\Cyber Giveaway\CyberGiveaway.exe"), false);
        assert!(l.contains(r"local EXE = [==[C:\Tools\Cyber Giveaway\CyberGiveaway.exe]==]"));
        assert!(l.contains("Mit OBS starten"));
    }

    #[test]
    fn keine_instanz_auf_freiem_port() {
        assert!(!already_running(1, false));
    }
}
