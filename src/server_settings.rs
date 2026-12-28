//! Einstellungen, die man auf dem Streambot-Server im Reiter des Tools ändern kann (`ToolEinstellungen`).
//!
//! Nur was hier steht, geht zum Server, und nur das nimmt das Tool von dort an. Die Kennungen sind die
//! Feldnamen von [`SettingsPatch`]. Anmeldungen, Schlüssel, der Kanal, der Port und die Verbindung zum
//! Server selbst bleiben im Programm; der Server erfährt höchstens, ob ein Schlüssel eingetragen ist.

use crate::config::Config;
use crate::engine::SettingsPatch;
use crate::i18n::both;
use crate::themes;
use serde_json::{json, Map, Value};

fn field(id: &str, name: &str, kind: &str, value: Value) -> Value {
    json!({ "id": id, "name": both(name), "art": kind, "wert": value })
}

/// Angaben ergänzen, z. B. `min`
fn with(mut f: Value, extra: Value) -> Value {
    if let (Some(f), Value::Object(e)) = (f.as_object_mut(), extra) {
        f.extend(e);
    }
    f
}

fn hint(f: Value, text: &str) -> Value {
    with(f, json!({ "hilfe": both(text) }))
}

fn text(id: &str, name: &str, value: &str) -> Value {
    field(id, name, "text", json!(value))
}

fn switch(id: &str, name: &str, value: bool) -> Value {
    field(id, name, "schalter", json!(value))
}

fn seconds(id: &str, name: &str, value: f64, min: f64, max: f64) -> Value {
    with(field(id, name, "zahl", json!(value)), json!({ "min": min, "max": max, "einheit": "s" }))
}

fn choice(id: &str, name: &str, value: &str, options: Vec<(String, Value)>) -> Value {
    let options: Vec<Value> = options.into_iter().map(|(id, name)| json!({ "id": id, "name": name })).collect();
    with(field(id, name, "auswahl", json!(value)), json!({ "optionen": options }))
}

fn group(title: &str, fields: Vec<Value>) -> Value {
    json!({ "titel": both(title), "felder": fields })
}

/// `eve_from_server`: die EVE-Piloten kommen vom Server, dann ruht der eigene Befehl
pub fn describe(c: &Config, eve_from_server: bool) -> Value {
    let theme_id = themes::registry().get(&c.theme).info.id.clone();
    let designs = themes::registry().list().into_iter().map(|(id, name, _)| (id, json!(name))).collect();
    let regions = crate::wow::REGIONS.iter().map(|r| (r.to_string(), json!(r.to_uppercase()))).collect();
    let mut games = Vec::new();
    if !eve_from_server {
        games.push(switch("eve_enabled", "EVE-Modus", c.eve_enabled));
        games.push(text("eve_command", "EVE-Befehl", &c.eve_command));
    }
    games.extend([
        switch("hide_eve_names", "EVE-Namen im Overlay verbergen", c.hide_eve_names),
        hint(
            field("games_text", "Spielnamen anderer Spiele", "mehrzeilig", json!(c.games_text())),
            "Je Zeile: Kennung, Befehl, Bezeichnung, z. B. „wow !wow WoW-Charakter“",
        ),
        choice("wow_region", "WoW: Region", &c.wow_region, regions),
        hint(text("wow_realm", "WoW: Standard-Realm", &c.wow_realm), "Wenn im Chat nur „!wow Name“ steht"),
        with(
            field("wow_client_secret", "WoW: Blizzard Client-Secret", "geheim", Value::Null),
            json!({ "gesetzt": c.wow_ready() }),
        ),
    ]);
    json!([
        group("Giveaway", vec![
            text("keyword", "Teilnahme-Keyword", &c.keyword),
            hint(text("timer_duration", "Giveaway-Dauer (mm:ss oder Minuten)", &c.timer_duration), "0 = manuelles Ende"),
            seconds("hack_duration", "Dauer der Auslosung", c.hack_duration, 8.0, 600.0),
            hint(seconds("winner_hide", "Gewinner ausblenden", c.winner_hide, 0.0, 3600.0), "0 = bleibt bis START/RESET"),
        ]),
        group("Gewinn bestätigen (Claim)", vec![
            hint(
                switch("claim_enabled", "Gewinner müssen den Gewinn im Chat bestätigen", c.claim_enabled),
                "Wer nicht rechtzeitig bestätigt, wird automatisch ersetzt – neu gezogen aus den übrigen Teilnehmern.",
            ),
            text("claim_command", "Claim-Befehl", &c.claim_command),
            seconds("claim_seconds", "Claim-Zeit", c.claim_seconds as f64, 10.0, 3600.0),
        ]),
        group("Auto-Giveaway", vec![
            hint(
                switch("auto_enabled", "Giveaways selbst öffnen und danach von vorn beginnen", c.auto_enabled),
                "Braucht eine Giveaway-Dauer größer als 0.",
            ),
            hint(text("auto_interval", "Pause bis zum nächsten Giveaway", &c.auto_interval), "mm:ss oder Minuten, z. B. 30:00"),
            seconds("auto_winner_hold", "Gewinner-Anzeige im Auto-Modus", c.auto_winner_hold, 3.0, 3600.0),
        ]),
        group("Chattexte", vec![
            hint(text("open_message", "Chattext bei Start", &c.open_message), "Platzhalter {keyword}"),
            text("close_message", "Chattext bei Ende", &c.close_message),
            hint(text("win_message", "Chattext Gewinner", &c.win_message), "Platzhalter {winner}"),
        ]),
        group("Overlay und Ton", vec![
            choice("theme", "Design", &theme_id, designs),
            hint(text("decker_name", "Decker-Name im Overlay", &c.decker_name), "Leer = Twitch-Channel"),
            hint(
                switch("overlay_show_open", "große Teilnahme-Anzeige zeigen", c.overlay_show_open),
                "Aus, wenn du die kleine Timer-Anzeige (/timer) nutzt.",
            ),
            switch("sound", "Sound", c.sound),
            choice("sound_output", "Sound-Ausgabe", &c.sound_output, vec![
                ("obs".into(), both("über OBS (Overlay)")),
                ("system".into(), both("über das System")),
            ]),
        ]),
        group("Spielnamen", games),
        group("Programm", vec![
            choice("language", "Sprache / Language", &c.language, vec![
                ("de".into(), json!("Deutsch")),
                ("en".into(), json!("English")),
            ]),
            switch("start_in_tray", "nur im Tray starten (Linux: minimiert)", c.start_in_tray),
            switch("close_to_tray", "Fenster schließt in den Tray (Windows)", c.close_to_tray),
            switch("update_check", "Beim Start nach neuer Version suchen", c.update_check),
            with(
                field("oauth_token", "OAuth-Token", "geheim", Value::Null),
                json!({ "gesetzt": !c.oauth_token.trim().is_empty() }),
            ),
        ]),
    ])
}

/// Geänderte Werte vom Server auf die Konfiguration anwenden
pub fn apply(c: &Config, eve_from_server: bool, values: &Map<String, Value>) -> Result<Config, String> {
    let known = describe(c, eve_from_server);
    let known: Vec<(&str, &str)> = known
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["felder"].as_array().into_iter().flatten())
        .filter_map(|f| Some((f["id"].as_str()?, f["art"].as_str()?)))
        .collect();
    let mut patch = Map::new();
    for (id, v) in values {
        match known.iter().find(|(k, _)| k == id) {
            Some((_, kind)) if *kind != "geheim" => {}
            _ => return Err(t!("Unbekannte Einstellung: {id}", id = id)),
        }
        // Zahlen kommen aus dem Browser, dort gibt es nur Kommazahlen
        let whole = v.as_f64().filter(|_| id == "claim_seconds").map(|n| json!(n.round().max(0.0) as u32));
        patch.insert(id.clone(), whole.unwrap_or_else(|| v.clone()));
    }
    let patch: SettingsPatch = serde_json::from_value(Value::Object(patch)).map_err(|e| e.to_string())?;
    patch.apply_to(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beschreibung_ist_uebersetzt_und_ohne_geheimnisse() {
        let mut c = Config::default();
        c.oauth_token = "oauth:GEHEIM".into();
        c.streambot_password = "GEHEIM".into();
        c.eve_sso_refresh_token = "GEHEIM".into();
        c.wow_client_id = "id".into();
        c.wow_client_secret = "GEHEIM".into();
        let d = describe(&c, false);
        assert!(!d.to_string().contains("GEHEIM"));
        for g in d.as_array().unwrap() {
            let fields = g["felder"].as_array().unwrap();
            let names = fields.iter().flat_map(|f| [&f["name"], &f["hilfe"]]).filter(|n| n.is_object());
            for n in names.chain([&g["titel"]]) {
                let de = n["de"].as_str().unwrap();
                assert!(crate::i18n::has_en(de) || de == n["en"] && ["Giveaway", "Sound", "Sprache / Language", "OAuth-Token"].contains(&de), "{de}");
            }
        }
    }

    #[test]
    fn nur_bekannte_einstellungen() {
        let c = Config::default();
        let try_ = |v: Value| apply(&c, false, v.as_object().unwrap());
        let n = try_(json!({ "keyword": "!los", "claim_seconds": 45.0, "winner_hide": 12, "theme": "eve" })).unwrap();
        assert_eq!((n.keyword.as_str(), n.claim_seconds, n.winner_hide, n.theme.as_str()), ("!los", 45, 12.0, "eve"));
        for id in ["oauth_token", "wow_client_secret", "streambot_url", "streambot_password", "channel", "web_port", "prizes"] {
            assert!(try_(json!({ id: "x" })).is_err(), "{id}");
        }
        assert!(try_(json!({ "hack_duration": 2 })).is_err());
        assert!(try_(json!({ "sound": "ja" })).is_err());
        assert!(apply(&c, true, json!({ "eve_enabled": true }).as_object().unwrap()).is_err());
    }
}
