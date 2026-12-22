//! Konfiguration (`config.json` neben der .exe) – kompatibel zur Python-Version.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub const PLACEHOLDER_CHANNEL: &str = "dein_kanalname";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub channel: String,
    pub bot_username: String,
    pub oauth_token: String,
    pub keyword: String,
    pub web_port: u16,
    pub timer_duration: String,
    pub win_message: String,
    pub open_message: String,
    pub close_message: String,
    pub sound: bool,
    /// Wo die Sounds laufen: "obs" (Overlay-Browserquelle) oder "system"
    pub sound_output: String,
    pub eve_enabled: bool,
    pub eve_command: String,
    /// Dauer des simulierten Matrix-Runs in Sekunden (neu in der Rust-Version).
    pub hack_duration: f64,
    /// Name des Deckers im Overlay; leer = Twitch-Channel (neu in der Rust-Version).
    pub decker_name: String,
    /// EVE-Charakternamen im Overlay durch „[EVE-NAME]“ ersetzen und keine Porträts zeigen.
    pub hide_eve_names: bool,
    /// Auto-Giveaway: öffnet nach `auto_interval` selbst ein Giveaway und
    /// beginnt nach dem Abschluss von vorn.
    pub auto_enabled: bool,
    /// Pause bis zum nächsten Giveaway (mm:ss oder Minuten).
    pub auto_interval: String,
    /// Wie lange der Gewinner im Auto-Modus stehen bleibt (Sekunden).
    pub auto_winner_hold: f64,
    /// Gewinner-Anzeige im Overlay nach so vielen Sekunden ausblenden
    /// (normaler Modus; 0 = bleibt bis START/RESET).
    pub winner_hide: f64,
    /// Claim: Gewinner müssen den Gewinn im Chat bestätigen, sonst wird neu gezogen.
    pub claim_enabled: bool,
    /// Chatbefehl zum Bestätigen (z. B. !claim)
    pub claim_command: String,
    /// Zeit zum Bestätigen in Sekunden
    pub claim_seconds: u32,
    /// Anzahl der Gewinner pro Giveaway.
    pub winners: u32,
    /// Freitext, was es zu gewinnen gibt (überschreibt die Kurzfassung der Preisliste).
    pub prize_text: String,
    /// Preisliste: Gewinner 1 bekommt Preis 1 usw.
    pub prizes: Vec<crate::prize::Prize>,
    /// Client-ID der eigenen EVE-Developer-App (für den Asset-Abruf).
    pub eve_sso_client_id: String,
    /// Refresh-Token der EVE-Anmeldung (wie das OAuth-Token: nicht weitergeben).
    pub eve_sso_refresh_token: String,
    pub eve_sso_character_id: Option<i64>,
    pub eve_sso_character_name: String,
    /// Zusätzlich den Scope für Strukturnamen anfragen (muss in der EVE-App eingetragen sein).
    pub eve_sso_structures: bool,
    /// Beim Start nur das Tray-Symbol zeigen (Linux: minimiert starten).
    pub start_in_tray: bool,
    /// Das X des Fensters schließt in den Tray statt das Programm zu beenden (Windows).
    pub close_to_tray: bool,
    /// Große Teilnahme-Anzeige („Host-Zugang offen“) im Overlay zeigen.
    /// Aus, wenn die kleine Timer-Anzeige (/timer) genutzt wird.
    pub overlay_show_open: bool,
    /// Sprache von Programm, Dock, Overlay und Chat: "de" oder "en"
    pub language: String,
    /// Design für Overlay und Timer-Anzeige (Ordnername, z. B. "shadowrun", "eve").
    pub theme: String,
    /// Chatbefehle für Spielnamen anderer Spiele (EVE hat `eve_command`).
    pub games: Vec<GameCmd>,
    /// Chat-Dock: automatische Wiederholung nur, wenn seit dem letzten Senden
    /// mindestens so viele Nachrichten anderer im Chat kamen (0 = immer)
    pub chat_repeat_min_lines: u32,
    /// Streambot-Server (areadox/streamer-hilfen) bzw. Streamer.bot per WebSocket
    pub streambot_enabled: bool,
    /// z. B. ws://192.168.0.49:8080/u/areadox
    pub streambot_url: String,
    /// WebSocket-Passwort (wird nie im Dock angezeigt)
    pub streambot_password: String,
    /// Chat über den Server lesen und senden (statt direkt mit Twitch)
    pub streambot_chat: bool,
    /// als Bot-Konto senden (sonst Kanal-Konto)
    pub streambot_bot: bool,
    /// Code-Trigger bei Giveaway-Ereignissen auslösen
    pub streambot_triggers: bool,
    /// Steuerbefehle aus Actions annehmen (General.Custom mit "giveaway")
    pub streambot_control: bool,
    /// Blizzard-API für WoW-Charaktere (develop.battle.net)
    pub wow_client_id: String,
    pub wow_client_secret: String,
    /// eu | us | kr | tw
    pub wow_region: String,
    /// Realm, wenn im Chat keiner angegeben ist
    pub wow_realm: String,
    /// Beim Start auf GitHub nach einer neuen Version suchen
    pub update_check: bool,
    /// Unbekannte Schlüssel bleiben beim Speichern erhalten.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Standard-Chattexte je Sprache: (Start, Ende, Gewinner).
pub fn default_messages(lang: &str) -> [&'static str; 3] {
    if lang == "en" {
        [
            "🔓 Giveaway open! Type {keyword} to enter.",
            "🔒 Giveaway closed. Good luck!",
            "🎉 BREACH SUCCESSFUL! Winner: @{winner} - congratulations!",
        ]
    } else {
        [
            "🔓 Giveaway geöffnet! Schreibe {keyword}, um teilzunehmen.",
            "🔒 Giveaway geschlossen. Viel Glück!",
            "🎉 BREACH ERFOLGREICH! Gewinner: @{winner} - herzlichen Glückwunsch!",
        ]
    }
}

impl Config {
    /// Sprache wechseln; unveränderte Standard-Chattexte wechseln mit.
    /// Werte auf das bringen, was das Programm tatsächlich verwendet –
    /// damit Anzeige, Einstellungen und Verhalten übereinstimmen.
    pub fn sanitize(&mut self) {
        self.claim_seconds = self.claim_seconds.clamp(10, 3600);
        if !self.winner_hide.is_finite() || self.winner_hide < 0.0 {
            self.winner_hide = 0.0;
        } else if self.winner_hide > 0.0 {
            self.winner_hide = self.winner_hide.clamp(3.0, 3600.0);
        }
        if let Ok(u) = crate::streambot::normalize_url(&self.streambot_url) {
            self.streambot_url = u;
        }
        if self.sound_output != "system" {
            self.sound_output = "obs".into();
        }
    }

    /// Einstellungen für die Streambot-Verbindung, wenn eingeschaltet
    pub fn streambot(&self) -> Option<crate::streambot::Settings> {
        self.streambot_enabled.then(|| crate::streambot::Settings {
            url: self.streambot_url.trim().to_string(),
            password: self.streambot_password.clone(),
            chat: self.streambot_chat,
            bot: self.streambot_bot,
            control: self.streambot_control,
            channel: self.channel_clean(),
        })
    }

    /// Twitch-IRC direkt nutzen? (nicht, wenn der Chat über den Streambot-Server läuft)
    pub fn irc_active(&self) -> bool {
        self.channel_configured() && !(self.streambot_enabled && self.streambot_chat)
    }

    /// Claim-Befehl (leer → „!claim“), klein geschrieben
    pub fn claim_command_or_default(&self) -> String {
        let c = self.claim_command.trim().to_lowercase();
        if c.is_empty() { "!claim".into() } else { c }
    }

    pub fn switch_language(&mut self, lang: &str) {
        let lang = if lang == "en" { "en" } else { "de" };
        if self.language == lang {
            return;
        }
        let old = default_messages(&self.language);
        let new = default_messages(lang);
        for (m, (o, n)) in [&mut self.open_message, &mut self.close_message, &mut self.win_message]
            .into_iter()
            .zip(old.iter().zip(new.iter()))
        {
            if m.trim() == *o || m.trim().is_empty() {
                *m = n.to_string();
            }
        }
        self.language = lang.into();
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            channel: PLACEHOLDER_CHANNEL.into(),
            bot_username: String::new(),
            oauth_token: String::new(),
            keyword: "!join".into(),
            web_port: 8766,
            timer_duration: "5:00".into(),
            win_message: "🎉 BREACH ERFOLGREICH! Gewinner: @{winner} - herzlichen Glückwunsch!"
                .into(),
            open_message: "🔓 Giveaway geöffnet! Schreibe {keyword}, um teilzunehmen.".into(),
            close_message: "🔒 Giveaway geschlossen. Viel Glück!".into(),
            sound: true,
            sound_output: "obs".into(),
            eve_enabled: false,
            eve_command: "!eve".into(),
            hack_duration: 30.0,
            hide_eve_names: false,
            auto_enabled: false,
            auto_interval: "30:00".into(),
            auto_winner_hold: 20.0,
            winner_hide: 60.0,
            claim_enabled: false,
            claim_command: "!claim".into(),
            claim_seconds: 60,
            winners: 1,
            prize_text: String::new(),
            prizes: Vec::new(),
            eve_sso_client_id: String::new(),
            eve_sso_refresh_token: String::new(),
            eve_sso_character_id: None,
            eve_sso_character_name: String::new(),
            eve_sso_structures: false,
            start_in_tray: true,
            close_to_tray: true,
            overlay_show_open: true,
            language: "de".into(),
            theme: crate::themes::DEFAULT_ID.into(),
            games: default_games(),
            chat_repeat_min_lines: 0,
            streambot_enabled: false,
            streambot_url: "ws://127.0.0.1:8080/".into(),
            streambot_password: String::new(),
            streambot_chat: true,
            streambot_bot: true,
            streambot_triggers: true,
            streambot_control: true,
            wow_client_id: String::new(),
            wow_client_secret: String::new(),
            wow_region: "eu".into(),
            wow_realm: String::new(),
            update_check: true,
            decker_name: String::new(),
            extra: Map::new(),
        }
    }
}

impl Config {
    pub fn channel_clean(&self) -> String {
        self.channel.trim().trim_start_matches('#').to_lowercase()
    }

    pub fn channel_configured(&self) -> bool {
        let c = self.channel_clean();
        !c.is_empty() && c != PLACEHOLDER_CHANNEL
    }

    pub fn keyword_or_default(&self) -> String {
        let k = self.keyword.trim();
        if k.is_empty() {
            "!join".into()
        } else {
            k.to_string()
        }
    }

    /// Spiele samt Befehl als Text („wow !wow WoW-Charakter“, je Zeile).
    pub fn games_text(&self) -> String {
        self.games
            .iter()
            .map(|g| {
                format!("{} {} {}", g.game, g.command, g.label)
                    .trim()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn wow_ready(&self) -> bool {
        !self.wow_client_id.trim().is_empty() && !self.wow_client_secret.trim().is_empty()
    }

    pub fn eve_command_or_default(&self) -> String {
        let k = self.eve_command.trim();
        if k.is_empty() {
            "!eve".into()
        } else {
            k.to_string()
        }
    }

    pub fn needs_setup(&self) -> bool {
        !self.channel_configured() || self.oauth_token.trim().is_empty()
    }

    pub fn decker(&self) -> String {
        let d = self.decker_name.trim();
        if !d.is_empty() {
            return d.to_string();
        }
        let c = self.channel_clean();
        if c.is_empty() || c == PLACEHOLDER_CHANNEL {
            "NULLSEKTOR".into()
        } else {
            c
        }
    }
}

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    app_dir().join("config.json")
}

pub fn db_path() -> PathBuf {
    app_dir().join("giveaway.db")
}

/// Lädt die Konfiguration; fehlende oder kaputte Datei → Standardwerte.
pub fn load(path: &Path) -> Config {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Config::default();
    };
    // Erst als freies JSON lesen, damit falsche Typen einzelner Felder
    // (z. B. web_port als String) nicht die ganze Datei verwerfen.
    let Ok(Value::Object(mut map)) = serde_json::from_str::<Value>(&text) else {
        return Config::default();
    };
    // Entfernte Einstellungen (eve2twitch wird nicht mehr gebraucht)
    for k in ["eve_api_url", "eve_api_key", "eve2twitch_bot_name"] {
        map.remove(k);
    }
    // Fehlende Chattexte in der eingestellten Sprache ergänzen
    let lang = map.get("language").and_then(Value::as_str).unwrap_or("de").to_string();
    for (k, m) in ["open_message", "close_message", "win_message"]
        .into_iter()
        .zip(default_messages(&lang))
    {
        map.entry(k).or_insert_with(|| Value::String(m.into()));
    }
    let defaults = serde_json::to_value(Config::default()).unwrap_or(Value::Null);
    if let Value::Object(def) = defaults {
        for (k, dv) in def {
            let ok = match (map.get(&k), &dv) {
                (None, _) => false,
                (Some(Value::String(_)), Value::String(_)) => true,
                (Some(Value::Bool(_)), Value::Bool(_)) => true,
                (Some(Value::Number(_)), Value::Number(_)) => true,
                (Some(Value::Array(_)), Value::Array(_)) => true,
                (Some(Value::Number(_) | Value::Null), Value::Null) => true,
                (Some(Value::String(s)), Value::Number(_)) => {
                    if let Ok(n) = s.trim().parse::<f64>() {
                        map.insert(k.clone(), serde_json::json!(n));
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };
            if !ok {
                map.insert(k, dv);
            }
        }
    }
    // web_port als Ganzzahl erzwingen
    if let Some(p) = map.get("web_port").and_then(Value::as_f64) {
        map.insert(
            "web_port".into(),
            serde_json::json!(p.clamp(1.0, 65535.0) as u16),
        );
    }
    let mut c: Config = serde_json::from_value(Value::Object(map)).unwrap_or_default();
    c.sanitize();
    c
}

pub fn save(path: &Path, cfg: &Config) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(cfg).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// Giveaway-Dauer: „mm:ss“ oder Minuten (auch „2,5“). 0 = manuelles Ende.
pub fn parse_duration(value: &str) -> Result<u64, String> {
    let text = value.trim();
    if text.is_empty() {
        return Err("Dauer fehlt".into());
    }
    if text.contains(':') {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() != 2
            || !parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        {
            return Err("Format muss mm:ss sein".into());
        }
        let m: u64 = parts[0]
            .parse()
            .map_err(|_| "Format muss mm:ss sein".to_string())?;
        let s: u64 = parts[1]
            .parse()
            .map_err(|_| "Format muss mm:ss sein".to_string())?;
        if s > 59 {
            return Err(t!("Sekunden müssen zwischen 00 und 59 liegen"));
        }
        return Ok(m * 60 + s);
    }
    let minutes: f64 = text
        .replace(',', ".")
        .parse()
        .map_err(|_| t!("Ungültige Zahl"))?;
    if !minutes.is_finite() || minutes < 0.0 {
        return Err(t!("Minuten müssen eine nicht-negative Zahl sein"));
    }
    Ok((minutes * 60.0).round() as u64)
}

pub fn format_clock(seconds: f64) -> String {
    let s = seconds.max(0.0).ceil() as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn englisch_ohne_chattexte_bekommt_englische_standardtexte() {
        let dir = std::env::temp_dir().join(format!("cg_lang_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.json");
        std::fs::write(&p, r#"{"language":"en","eve_api_key":"x"}"#).unwrap();
        let c = load(&p);
        assert_eq!(c.open_message, default_messages("en")[0]);
        // Werte werden auf das gebracht, was das Programm verwendet
        std::fs::write(&p, r#"{"claim_seconds":3,"winner_hide":1,"sound_output":"x"}"#).unwrap();
        let c = load(&p);
        assert_eq!((c.claim_seconds, c.winner_hide, c.sound_output.as_str()), (10, 3.0, "obs"));
        let mut d = c.clone();
        d.switch_language("de");
        assert_eq!(d.win_message, default_messages("de")[2]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration("5:00").unwrap(), 300);
        assert_eq!(parse_duration("2,5").unwrap(), 150);
        assert_eq!(parse_duration("0").unwrap(), 0);
        assert!(parse_duration("1:75").is_err());
        assert!(parse_duration("abc").is_err());
        assert_eq!(format_clock(61.2), "01:02");
    }

    #[test]
    fn loads_python_config() {
        let dir = std::env::temp_dir().join(format!("cg-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.json");
        std::fs::write(
            &p,
            r#"{"channel":"areadox","keyword":"!hack","web_port":"8766","sound":false,"foo":1}"#,
        )
        .unwrap();
        let c = load(&p);
        assert_eq!(c.channel, "areadox");
        assert_eq!(c.keyword, "!hack");
        assert_eq!(c.web_port, 8766);
        assert!(!c.sound);
        assert_eq!(c.hack_duration, 30.0);
        assert!(c.extra.contains_key("foo"));
        assert_eq!(c.winners, 1);
    }

    #[test]
    fn keeps_prizes_and_sso() {
        let dir = std::env::temp_dir().join(format!("cg-test-p-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.json");
        let mut c = Config::default();
        c.winners = 3;
        c.prizes = vec![crate::prize::Prize {
            name: "Gila".into(),
            quantity: 1,
            type_id: Some(17715),
            ..Default::default()
        }];
        c.eve_sso_character_id = Some(2112625428);
        save(&p, &c).unwrap();
        let back = load(&p);
        assert_eq!(back.winners, 3);
        assert_eq!(back.prizes, c.prizes);
        assert_eq!(back.eve_sso_character_id, Some(2112625428));
    }
}

/// Ein Spiel mit eigenem Spielnamen-Befehl im Chat.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GameCmd {
    /// Kennung (z. B. "wow", "palia"); Designs verweisen mit `ign_game` darauf
    pub game: String,
    /// Chatbefehl, z. B. "!wow"
    pub command: String,
    /// Bezeichnung für Anzeige und Chat, z. B. "WoW-Charakter"
    pub label: String,
}

pub fn default_games() -> Vec<GameCmd> {
    vec![
        GameCmd {
            game: "wow".into(),
            command: "!wow".into(),
            label: "WoW-Charakter".into(),
        },
        GameCmd {
            game: "palia".into(),
            command: "!palia".into(),
            label: "Palia-Name".into(),
        },
    ]
}

/// Liest „id !befehl Bezeichnung“ je Zeile. `eve` ist reserviert (hat eigenen Befehl).
pub fn parse_games(text: &str) -> Result<Vec<GameCmd>, String> {
    let mut out: Vec<GameCmd> = vec![];
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.splitn(3, char::is_whitespace);
        let game = it.next().unwrap_or("").trim().to_lowercase();
        let command = it.next().unwrap_or("").trim().to_lowercase();
        let label = it.next().unwrap_or("").trim().to_string();
        let z = i + 1;
        if game.is_empty()
            || !game
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!(
                "Spielnamen Zeile {z}: Kennung nur aus a–z, 0–9, - und _"
            ));
        }
        if game == "eve" {
            return Err(format!(
                "Spielnamen Zeile {z}: EVE hat einen eigenen Befehl (EVE-Einstellungen)"
            ));
        }
        if command.len() < 2 || command.contains(char::is_whitespace) {
            return Err(format!(
                "Spielnamen Zeile {z}: Befehl fehlt (z. B. !{game})"
            ));
        }
        if out.iter().any(|g| g.game == game || g.command == command) {
            return Err(format!("Spielnamen Zeile {z}: {game} / {command} doppelt"));
        }
        let label = if label.is_empty() {
            format!("{game}-Name")
        } else {
            label
        };
        out.push(GameCmd {
            game,
            command,
            label,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod games_tests {
    use super::*;
    #[test]
    fn parse() {
        let g = parse_games("wow !wow WoW-Charakter\n\n# Kommentar\npalia !Palia\n").unwrap();
        assert_eq!(g.len(), 2);
        assert_eq!(g[1].command, "!palia");
        assert_eq!(g[1].label, "palia-Name");
        assert!(parse_games("eve !e x").is_err());
        assert!(parse_games("wow !wow\nwow !w").is_err());
        assert!(parse_games("w o w").is_err(), "Befehl zu kurz");
        let c = Config::default();
        assert_eq!(parse_games(&c.games_text()).unwrap(), c.games);
    }
}
