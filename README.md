# Cyber Giveaway

🇩🇪 Deutsch · [🇬🇧 English](README.en.md)

Twitch-Giveaway-Tool für **Areadox Gaming** mit OBS-Overlay. Zuschauer treten per Chat-Befehl bei. Die Auslosung läuft als kleines Spiel im Overlay – je nach Design als Matrix-Run im Stil von *Shadowrun* (Standard), als EVE-Data-Site, Schatzsuche, Rätsel-Gewölbe oder Anime-Bosskampf.

Rust-Neuimplementierung der früheren Python-Version (`CyberGiveaway.exe`). `config.json` und `giveaway.db` der alten Version können direkt weiterverwendet werden.

Aktuelle Version: **0.0.23** (Releases: siehe [GitHub](https://github.com/areadox/giveaway_tool/releases))

## Funktionen

- **Teilnahme per Chat:** Keyword (z. B. `!hack`) während der offenen Phase. Bots (StreamElements, Moobot, Nightbot) werden ignoriert, doppelte Teilnahmen zählen nicht.
- **Countdown:** als `mm:ss` oder in Minuten (`0` = manuelles Ende), mit Chat-Warnungen bei 60 und 10 Sekunden. Läuft er ab, startet der Run automatisch.
- **Auto-Giveaway (abschaltbar):** Nach einer einstellbaren Pause öffnet das Tool selbst ein Giveaway. Ist es abgeschlossen, bleibt der Gewinner eine Weile stehen, dann beginnt der Countdown von vorn. Gibt es keine Teilnehmer, geht der Kreislauf einfach weiter. Ein manueller START zwischendurch ist jederzeit möglich.
- **Matrix-Run (Shadowrun-Stil):**
  - W6-Würfelpools, Erfolg bei 5 oder 6, Patzer und kritische Patzer, Limits
  - Matrixwahrnehmung, Eiliges Hacken oder Brute Force für 3 Marken
  - IC-Kampfrunden (Patrouillen-IC, Killer-IC, Schwarzes IC, Blaster, Teerbaby, Säure, Aufspür-IC, Absturz-IC, selten eine Spinne) mit Datenspikes
  - Overwatch-Wert bis zur GOD-Konvergenz bei 40, Matrix- und geistiger Zustandsmonitor, Edge (Sechser explodieren), Datenbomben, Link-Sperre beim Ausstöpseln
  - Heiß-Sim oder Kalt-Sim, zufälliger Host mit Stufe und ASDF-Attributen
  - Teilnehmerregister wird dekodiert, bis nur der Gewinner übrig ist
- **Designs für verschiedene Spiele:** Overlay und Timer-Anzeige gibt es in mehreren Designs, jeweils mit eigenem Look (Farben, Schrift, Formen), eigenen Begriffen und einem **eigenen Ablauf**, der zum Spiel passt. Auswahl unter *Einstellungen → Design* oder im Dock; „Vorschau“ zeigt einen Demo-Run.
  - **Shadowrun – Matrix-Run** (Standard): der Würfel-Run wie oben
  - **EVE Online – Data-Site:** das Hacking-Minispiel aus EVE: Ein Virus mit Kohärenz und Stärke öffnet Knoten auf einem Sechseck-Raster (Zahlen zeigen die Entfernung zum Systemkern), kämpft gegen Firewall, Anti-Virus, Wiederherstellungsknoten und Virus-Unterdrücker, nutzt Hilfsprogramme (Kernel Rot, Selbstreparatur, Polymorpher Schild, Secondary Vector), knackt den Systemkern; danach fliegt der Loot heraus und wird eingesammelt
  - **WoW-Stil – Schatzkammer:** der steinerne Wächter stellt ein Rätsel (falsche Antworten lösen Fallen aus), dann Runenschloss und Feuerschalen in der richtigen Reihenfolge; ist die Kammer offen, würfeln alle auf Bedarf (1–100)
  - **Palia-Stil – Schatzsuche:** helles Cozy-Design mit Dorfkarte: Hinweise einsammeln, das Suchgebiet schrumpft, graben mit Heiß/Kalt-Anzeige, Schatzkiste heben, Lose ziehen
  - **Anime – Bosskampf:** Verwandlung, Spezialattacken mit Cut-ins, drei Formen des Bosses, die Namen der Teilnehmer laden die Freundschaftsleiste, ultimative Technik, Schicksalskarten
  - Die Gewinner stehen bei allen Abläufen vorher fair fest; der Ablauf ist nur die Inszenierung.
  - Eigene Designs siehe [Eigene Designs](#eigene-designs)
- **Mehrere Gewinner:** Die Anzahl ist im Programmfenster, im Dock und unter *Einstellungen → Preise* einstellbar. Gezogen wird ohne Doppelte. Gibt es weniger Teilnehmer als Gewinner, gewinnen alle.
- **Preise:** eine Beschreibung („Was gibt es zu gewinnen?“) und/oder eine Preisliste. Mit Liste bekommt Gewinner 1 Preis 1, Gewinner 2 Preis 2 usw. (Reihenfolge per ▲/▼); ohne Liste gilt die Beschreibung für alle. Der Preis erscheint im Overlay, in der Timer-Anzeige, im Dock, im Chat und im Verlauf.
- **Preise aus den EVE-Assets:** Nach der EVE-Anmeldung lädt das Tool deine Assets mit Icon, Menge und Ort (Station/Struktur, Container, Schiff), durchsuchbar; ein Klick markiert ein Item als Preis. Einrichtung siehe unten.
- **Fairness:** Die Gewinner werden vor dem Run gleichverteilt per Zufall gezogen. Der Run ist nur Inszenierung und endet immer erfolgreich.
- **OBS-Overlay** (Browserquelle, transparent):
  - `http://localhost:8766` live
  - `http://localhost:8766/test` Demo-Schleife zum Einrichten (`/test?winners=3` zeigt mehrere Gewinner mit Beispielpreisen, `/test?theme=eve` ein bestimmtes Design)
  - `http://localhost:8766/dock` Bedien-Dock für OBS (siehe unten)
  - `http://localhost:8766/timer` kleine Timer-Anzeige (z. B. 520 × 110): Countdown bis zum nächsten Giveaway, offene Teilnahme mit Keyword, laufender Run, Gewinner; Vorschau mit `/timer?demo=1` (auch `&theme=…`). Bei ausgeschaltetem Auto-Giveaway ist sie nur während eines Giveaways sichtbar.
  - Wer nur die Timer-Anzeige nutzt, kann die große Teilnahme-Anzeige („Host-Zugang offen“) im Overlay abschalten (`overlay_show_open`, im Programm und im Dock). Matrix-Run und Gewinner erscheinen weiterhin.
  - `?view=graph` nur Host und Würfel, `?view=log` nur Charakterbogen und Protokoll, `?hide=1` blendet den Verbindungshinweis aus
- **Sprache:** Deutsch oder Englisch (`language`, im Programm unter Einstellungen und im Dock). Gilt für Programmfenster, Dock, Overlay, Timer, alle Designs und Abläufe sowie die Standard-Chattexte; eigene Chattexte bleiben unverändert.
- **Chat-Bot:** Start-, End- und Gewinnernachricht über einen Bot-Account (OAuth-Token).
- **Claim (abschaltbar):** Gewinner müssen ihren Gewinn innerhalb einer einstellbaren Zeit mit `!claim` im Chat bestätigen. Overlay, Timer-Anzeige (Leiste läuft ab), Programm (CLAIM-ZEIT) und Dock (große Uhr mit Balken) zeigen den Countdown. Wer nicht rechtzeitig bestätigt, wird automatisch ersetzt – neu gezogen aus den übrigen Teilnehmern, mit demselben Preis. Von Hand geht es per „✓ Bestätigen“ (z. B. wenn jemand im Voice-Chat zusagt) oder „↻ Neu ziehen“. Im Verlauf landen nur angenommene Gewinne. Nach dem Neuziehen markiert auch die Auslosung im Overlay den neuen Gewinner (Teilnehmerliste und Run-Log: „NACHGEZOGEN“). Die Claim-Zeit liegt zwischen 10 und 3600 Sekunden; kleinere Werte werden beim Speichern auf 10 gesetzt.
- **Gewinner ausblenden:** Auch im normalen Modus verschwindet die Gewinner-Anzeige im Overlay nach einer einstellbaren Zeit (Standard 60 s, 0 = bleibt bis START/RESET). Mit Claim beginnt die Zeit erst, wenn alle bestätigt haben. Im Auto-Modus gilt weiter die Auto-Einstellung.
- **Sound über OBS:** Die Soundeffekte laufen standardmäßig über die Overlay-Browserquelle statt über die PC-Lautsprecher. In OBS bei der Browserquelle **„Audio über OBS steuern“** anhaken – dann lässt sich die Lautstärke im Mixer regeln, stummschalten oder auf eigene Spuren legen. Klick- und Fehlertöne der Bedienung gehen nicht in den Stream. Wahlweise weiter „über das System“ (Einstellung `sound_output`). `?sound=0` an der Overlay-URL schaltet die Töne in dieser einen Quelle ab.
- **Streambot-Server:** Verbindung zum eigenen [Streambot-Server](https://github.com/areadox/streamer-hilfen/tree/main/streambot-server) (oder zu Streamer.bot) per WebSocket – Chat lesen und senden ohne OAuth-Token im Tool, Code-Trigger bei Giveaway-Ereignissen für eigene Actions, Steuerung aus Actions (z. B. Stream Deck). Siehe [Streambot-Server](#streambot-server).
- **Chat-Dock für OBS** (`/chat`): Twitch-Chat live mitlesen und über den Bot schreiben. Jede gesendete Nachricht wird gespeichert und lässt sich per Klick erneut senden, anheften oder automatisch alle X Minuten wiederholen.
- **EVE-Online-Modus (optional):**
  - `!eve Charaktername` verknüpft einen Twitch-Account mit einem EVE-Charakter (Prüfung über ESI)
  - Gewinnt ein registrierter Spieler, zeigt das Overlay sein EVE-Porträt mit Charaktername sowie Corp- und Allianz-Ticker; das Programmfenster zeigt das Porträt beim Gewinner und in der Datenbank
  - Fehlende Charakter-IDs werden automatisch über ESI ergänzt, für ältere Einträge per Knopf „Fehlende IDs ergänzen“
  - Optional lassen sich EVE-Namen und Porträts im Overlay verbergen (`hide_eve_names`), dann erscheint `[EVE-NAME]` (gilt auch für die Spielnamen anderer Spiele)
- **Spielnamen für andere Spiele:** Zuschauer hinterlegen zusätzlich zu EVE ihren Namen für weitere Spiele, z. B. `!wow Thrall-Blackrock` oder `!palia Name`. Welcher Name beim Gewinner erscheint (Overlay, Programm, Dock), legt das Design fest: EVE und Shadowrun zeigen den EVE-Charakter, der WoW-Stil den WoW-Charakter, der Palia-Stil den Palia-Namen. Hat ein Zuschauer keinen passenden Namen, erscheint nur sein Twitch-Name. Weitere Spiele lassen sich unter *Einstellungen → Chat & Spiele* (oder im Dock) mit einer Zeile `kennung !befehl Bezeichnung` ergänzen; eigene Designs wählen das Spiel mit `"ign_game"` in der `theme.json`. Alle Spielnamen stehen unter *Einstellungen → Spielnamen* und lassen sich dort löschen.
- **WoW mit Charakterbild:** Mit einem kostenlosen Blizzard-API-Zugang prüft `!wow Name-Realm` den Charakter und zeigt Bild, Stufe, Klasse und Gilde. Einrichtung: auf [develop.battle.net](https://develop.battle.net) anmelden → *API Access* → Client anlegen (Redirect-URL beliebig, z. B. `http://localhost`) → Client-ID und Secret unter *Einstellungen → Chat & Spiele* eintragen, Region wählen und optional einen Standard-Realm. Ohne Zugang wird der Name ungeprüft gespeichert. Das Secret erscheint nie im Dock.
- **Updates:** Beim Start sucht das Programm auf GitHub nach einer neueren Version (abschaltbar). Ist eine da, erscheint oben im Programmfenster und im Dock „Jetzt aktualisieren“: Das Programm lädt die neue Version, tauscht sich selbst aus und startet neu. Einstellungen, Datenbank und eigene Designs bleiben erhalten. Während eines laufenden Giveaways wird nicht aktualisiert. Prüfen von Hand: *Einstellungen → Updates → Jetzt prüfen*.
- **Datenbank:** Zuordnungen anlegen, bearbeiten, löschen und als CSV exportieren; Verlauf aller Gewinner mit Preis.

## Installation

Alle Downloads liegen unter [Releases](https://github.com/areadox/giveaway_tool/releases/latest).

**Windows**
1. `CyberGiveaway-windows-x64.zip` herunterladen und in einen eigenen Ordner entpacken (oder nur `CyberGiveaway-windows-x64.exe` in einen eigenen Ordner legen).
2. Optional `config.json` und `giveaway.db` der alten Version in denselben Ordner kopieren.
3. Die `.exe` starten. Beim ersten Start öffnen sich die Einstellungen.

**Linux** (x86-64, glibc 2.35 oder neuer, z. B. Ubuntu 22.04+, Debian 12+, Fedora 36+)
1. `CyberGiveaway-linux-x64.tar.gz` herunterladen und entpacken: `tar xzf CyberGiveaway-linux-x64.tar.gz`
2. Im Ordner `CyberGiveaway` starten: `./CyberGiveaway` (beim einzelnen Programm `CyberGiveaway-linux-x64` vorher `chmod +x CyberGiveaway-linux-x64`).
3. Benötigt eine grafische Sitzung (X11 oder Wayland). Ohne Fenster nur den Overlay-Server: `./CyberGiveaway --headless`. Soundeffekte laufen über die OBS-Browserquelle (die Einstellung „über das System“ gibt es nur unter Windows).

**OBS:** eine **Browserquelle** mit `http://localhost:8766` anlegen (1920 × 1080) und **„Audio über OBS steuern“** anhaken – darüber laufen die Soundeffekte.

Optionen an der Overlay-URL (mit `&` kombinierbar, z. B. `http://localhost:8766/?hide=1&sound=0`):

| Option | Wirkung |
|---|---|
| `?hide=1` | blendet den Hinweis „Overlay verbunden – wartet …“ unten links aus |
| `?sound=0` | keine Soundeffekte aus dieser Browserquelle |

Konfiguration und Datenbank liegen immer neben dem Programm.

## Tray (Infobereich)

Unter Windows startet das Programm standardmäßig nur als Symbol im Tray (Infobereich der Taskleiste) – der Giveaway läuft im Hintergrund, bedient wird über das OBS-Dock.

- **Doppelklick** (oder Linksklick) auf das Symbol öffnet das Programmfenster.
- **Rechtsklick** öffnet das Menü: Fenster anzeigen, Bedien-Dock im Browser öffnen, Overlay-Demo öffnen, Beenden.
- Das **X** des Fensters blendet es nur aus; beendet wird über „Beenden“ im Tray-Menü.

Beides lässt sich unter *Einstellungen* bzw. im Dock abschalten (`start_in_tray`, `close_to_tray`). Beim allerersten Start (noch kein Kanal/Token eingetragen) öffnet sich immer das Fenster mit den Einstellungen. Unter Linux gibt es kein Tray-Symbol; dort startet das Programm mit `start_in_tray` minimiert.

## Bedienung

| Knopf | Wirkung |
|---|---|
| **START** | öffnet die Teilnahme und startet den Countdown |
| **STOP & AUSLOSEN** | schließt die Teilnahme und startet die Auslosung |
| **BREACH** | startet den Run sofort mit dem aktuellen Pool |
| **RESET** | leert Pool, Protokoll und Overlay |

Das Feld **RUN (s)** legt fest, wie lange der Run im Overlay dauert (mindestens 8 Sekunden, Standard 30).

### EVE-Assets als Preise einrichten

Für den Zugriff auf deine Assets braucht das Tool eine eigene, kostenlose EVE-App (einmalig):

1. Auf [developers.eveonline.com](https://developers.eveonline.com/applications) mit deinem EVE-Account anmelden und eine neue Anwendung anlegen.
2. Verbindungstyp **Authentication & API Access** wählen und den Scope `esi-assets.read_assets.v1` hinzufügen. Optional zusätzlich `esi-universe.read_structures.v1`, wenn Items in Citadels/Strukturen mit deren Namen angezeigt werden sollen – dann im Tool den Haken „Strukturnamen (Citadels) anzeigen“ setzen. Ohne diesen Scope erscheinen Strukturen als „Struktur <ID>“.
3. Als Callback-URL `http://localhost:8766/eve/callback` eintragen (läuft das Overlay auf einem anderen Port, steht die passende Adresse unter *Einstellungen → Preise*).
4. Die **Client-ID** der App unter *Einstellungen → Preise* eintragen und „Übernehmen“ klicken. Ein Secret ist nicht nötig (Anmeldung per PKCE).
5. „Mit EVE verbinden“ klicken, im Browser den Charakter wählen und bestätigen. Danach lädt das Tool die Assets; später reicht „Assets laden“.

Die Anmeldung wird als Refresh-Token in `config.json` gespeichert (wie das Twitch-Token: Datei nicht weitergeben). „Abmelden“ entfernt sie. Gelesen wird nur; das Tool verschickt keine Items – die Übergabe (z. B. per Vertrag) machst du selbst.

### Bedien-Dock in OBS

In OBS unter **Docks → Benutzerdefinierte Browser-Docks** einen Namen (z. B. „Giveaway“) und die URL `http://localhost:8766/dock` eintragen. Das Dock zeigt Status, Countdown, Teilnehmer, Gewinner (mit EVE-Porträt) und das Protokoll. Es enthält die Knöpfe START / STOP & AUSLOSEN, BREACH und RESET (RESET verlangt einen zweiten Klick) und den Schalter für das Auto-Giveaway (wird in `config.json` gespeichert). Unter „Giveaway-Werte“ lassen sich Keyword, Dauer und Run-Dauer für den nächsten Start anpassen.

Unter **Einstellungen** stehen alle Einstellungen des Programms zur Verfügung (Twitch, Giveaway, Auto-Giveaway, Chat-Texte, EVE, Port und Tray-Verhalten), unter **Preise** die Preisbeschreibung, die Preisliste (Reihenfolge, Menge, eigene Preise) sowie EVE-Anmeldung, Asset-Suche und „+ Preis“. Die EVE-Anmeldung öffnet sich im normalen Browser. OAuth-Token und Blizzard-Secret zeigt das Dock nie an; dort eingetragen werden sie nur, wenn ein neuer Wert eingegeben wird. Die Datenbank-Zuordnungen und der Verlauf bleiben im Programmfenster.

### Aus OBS starten

Läuft OBS schon, das Giveaway-Tool aber nicht, zeigt das Dock unter `http://localhost:8766/dock` nur die Fehlerseite von OBS. Das Tool legt beim Start zwei Dateien neben die .exe (*Einstellungen → Allgemein → Start aus OBS* öffnet den Ordner und kopiert die Dock-Adresse):

1. **OBS-Skript `obs-cybergiveaway.lua`:** in OBS unter **Werkzeuge → Skripte → +** hinzufügen. Es startet das Tool zusammen mit OBS (abschaltbar, standardmäßig im Tray), hat einen Knopf „Giveaway-Tool jetzt starten“ und meldet das Tastenkürzel *Cyber Giveaway starten* an.
2. **WebSocket-Server von OBS einschalten:** **Werkzeuge → WebSocket-Server-Einstellungen → „WebSocket-Server aktivieren“**. Port und Passwort liest das Tool selbst aus OBS (neuere OBS-Versionen: `plugin_config/obs-websocket/config.json`, ältere: `global.ini`).
3. **Start-Dock `obs-dock-start.html`:** als URL des Browser-Docks statt `http://localhost:8766/dock` die Datei eintragen, z. B. `file:///C:/Tools/CyberGiveaway/obs-dock-start.html`. Läuft das Tool nicht, zeigt das Dock **„▶ Giveaway-Tool starten“**. Der Knopf löst über den WebSocket-Server das Tastenkürzel aus, und das Skript startet das Tool. Sobald es läuft, wechselt das Dock von selbst zum normalen Dock. Wird das Tool später beendet, erscheint der Knopf auch dort.

Fehlt etwas, sagt das Dock, was: WebSocket-Server aus, Skript nicht geladen oder Passwort falsch (dann gibt es ein Feld für das OBS-WebSocket-Passwort). Das Tool läuft immer nur einmal: Ein zweiter Start holt nur das vorhandene Fenster nach vorne. `--tray` startet es im Tray.

Hinweis: In `obs-dock-start.html` steht das OBS-WebSocket-Passwort, damit der Knopf ohne Eingabe funktioniert. Die Datei nicht weitergeben (wie `config.json`).

Getestet mit OBS 30: Skript und Tastenkürzel, Start über den WebSocket-Server, Autostart mit OBS, falsches Passwort, Server aus, Skript fehlt. Das Browser-Dock selbst gibt es in der Linux-Version von OBS ohne Browser-Plugin nicht; die Seiten wurden dafür in Chromium geprüft.

### Chat-Dock in OBS

Ein zweites Browser-Dock mit der URL `http://localhost:8766/chat` (z. B. „Chat“) zeigt den Twitch-Chat live – mit Abzeichen (Streamer, Mod, VIP, Sub), Namensfarben und Emotes; Nachrichten, die dich erwähnen, sind markiert, von Moderatoren gelöschte verschwinden. Ein Klick auf einen Namen setzt `@Name` ins Eingabefeld.

- **Schreiben:** Text eingeben, Enter sendet über den Bot-Account (Bot-Account und OAuth-Token in den Einstellungen nötig). `/me …` geht; andere Befehle wie `/ban` nimmt Twitch über IRC nicht an.
- **Gemerkte Nachrichten:** Alles Gesendete landet unter „Gespeicherte Nachrichten“ (gleicher Text zählt nur hoch, „n× gesendet“). Klick auf den Text übernimmt ihn ins Eingabefeld zum Ändern, „↻ Senden“ schickt ihn sofort erneut. Pfeil hoch/runter im Eingabefeld blättert durch die zuletzt gesendeten Nachrichten.
- **Anheften (★)** hält eine Nachricht oben in der Liste.
- **Automatisch wiederholen:** je Nachricht alle 2 bis 120 Minuten; das Dock zeigt, wann sie das nächste Mal kommt. Optional erst, wenn seit dem letzten Mal mindestens n neue Chatnachrichten anderer kamen (`chat_repeat_min_lines`, 0 = nur nach Zeit) – so wird ein leerer Chat nicht zugespammt.
- Gespeichert wird in `giveaway.db`; nicht angeheftete Nachrichten ohne Wiederholung werden auf die letzten 100 begrenzt.

Das Dock und seine Befehle sind nur vom selben PC aus erreichbar (`localhost`). Aufrufe aus dem Netzwerk und von fremden Webseiten werden abgelehnt; das Overlay selbst bleibt im Netzwerk erreichbar.

### Streambot-Server

Das Tool verbindet sich auf Wunsch mit dem [Streambot-Server](https://github.com/areadox/streamer-hilfen/tree/main/streambot-server) aus *streamer-hilfen*. Streamer.bot geht genauso, weil beide dasselbe WebSocket-Protokoll sprechen.

**Einrichten** (Einstellungen → Allgemein oder Dock → Einstellungen → *Streambot-Server*):

1. **verbinden** anhaken.
2. **Server-Adresse:** z. B. `ws://192.168.0.49:8080/u/areadox` (Port des WebSocket-Servers, bei mehreren Benutzern mit `/u/<name>`). `192.168.0.49:8080` reicht auch, `ws://` und `/` ergänzt das Tool.
3. **WebSocket-Passwort:** das aus der Weboberfläche des Servers (*Übersicht → Mein Konto*). Es wird nur in `config.json` gespeichert und nie im Dock angezeigt.
4. Speichern. Oben im Programmfenster steht dann **STREAMBOT: verbunden**, im Dock der Status bei den Einstellungen. Fällt der Server aus, verbindet sich das Tool von selbst neu.

**Was darüber läuft** (einzeln abschaltbar):

- **Chat lesen und senden:** Teilnahme (`!join`), Claim (`!claim`), Spielnamen, das Chat-Dock und alle Nachrichten des Tools laufen über den Server. Dann braucht das Tool **keinen Bot-Account und kein OAuth-Token**; der Server sendet mit seinem Bot-Konto (falls angemeldet, sonst mit dem Kanal). Die direkte Twitch-Verbindung des Tools ist dann aus.
- **Code-Trigger:** Bei jedem Ereignis löst das Tool im Server einen Code-Trigger aus. In einer Action als Trigger *Custom.CodeTrigger* mit Filter `{"triggerName": "giveaway_winner"}` wählen – z. B. für Sound, Szenenwechsel oder Alert. Die Argumente stehen wie gewohnt als `%name%` bereit:

  | Trigger | Wann | Argumente |
  |---|---|---|
  | `giveaway_open` | Teilnahme geöffnet | `keyword`, `duration` (s, 0 = manuell), `prize`, `winners` |
  | `giveaway_join` | jemand macht mit | `user`, `userName`, `participants` |
  | `giveaway_cancel` | beendet ohne Teilnehmer | `participants` |
  | `giveaway_draw` | Auslosung startet | `participants`, `keyword` |
  | `giveaway_winner` | je Gewinner | `user`, `userName`, `prize`, `number`, `winners`, `participants`, `claim` (true/false), `claimSeconds` |
  | `giveaway_claimed` | Gewinn angenommen | `user`, `userName`, `prize`, `byHand` |
  | `giveaway_claim_expired` | nicht rechtzeitig geclaimt | `user`, `userName` |
  | `giveaway_redraw` | neu gezogen | `user`, `userName`, `oldUser`, `oldUserName`, `prize`, `claim`, `claimSeconds` |
  | `giveaway_prize_expired` | kein Ersatz mehr im Pool | `oldUser`, `oldUserName`, `prize` |
  | `giveaway_reset` | RESET | – |

- **Steuerbefehle aus Actions:** Eine Action schickt mit *JSON an Overlays* (bzw. `CPH.WebsocketBroadcastJson`) z. B. `{"giveaway": "toggle"}` – das ist START/STOP. Weitere: `"breach"`, `"reset"`, `{"giveaway": {"cmd": "auto", "enabled": true}}`, `{"giveaway": {"cmd": "claim", "login": "name"}}` (Claim von Hand bestätigen), `{"giveaway": {"cmd": "reroll", "login": "name"}}` (neu ziehen). Keyword, Dauer und Run-Zeit kommen dabei aus den Einstellungen. Preise: `{"giveaway": {"cmd": "prizes", "prizes": [{"name": "Gila", "quantity": 1}], "text": ""}}` ersetzt die Preisliste, `{"cmd": "winners", "n": 2}` setzt die Gewinnerzahl, `"loadassets"` lädt die EVE-Assets neu. Andere Einstellungen und die EVE-Anmeldung lassen sich so bewusst **nicht** ändern.

- **EVE-Dienst (nur Streambot-Server):** Ist im Server unter *Offline-Tools* das Modul *EVE Online* installiert und eingeschaltet, nimmt das Tool die Piloten, die sich der Server gemerkt hat. Zuschauer tragen sich dann mit `!ichbin Charaktername` ein (im Server änderbar), auch während des Streams. Der eigene Befehl `!eve` ruht so lange, seine Einstellungen sind in Programm und Dock ausgeblendet. Beim Zusammentreffen gilt der Eintrag vom Server; selbst eingetragene Piloten anderer Zuschauer bleiben erhalten. Fällt der Server aus, gelten wieder die eigenen Einstellungen, die übernommenen Piloten bleiben in der Datenbank.

- **Preise auf dem Server bearbeiten (nur Streambot-Server):** Unter *Dienste → EVE Online* stehen Preisliste und EVE-Assets des Tools. Dort lassen sich Assets suchen, als Preis übernehmen, umsortieren und entfernen. Die EVE-Anmeldung bleibt im Tool, der Server bekommt nur die Liste und behält sie nicht nach dem Trennen. Ändern geht nur, wenn die Steuerbefehle eingeschaltet sind.
- **Einstellungen auf dem Server bearbeiten (nur Streambot-Server):** Unter *Dienste → Giveaway-Tool* stehen dort auch die Einstellungen des Tools. Kanal, Port, Tokens, Schlüssel und die Verbindung zum Server selbst bleiben im Programm; der Server sieht höchstens, ob ein Schlüssel eingetragen ist. Auch das geht nur mit eingeschalteten Steuerbefehlen.

Getestet gegen den Streambot-Server (Anmeldung mit Passwort, Benutzerpfad, Chat über Test-Ereignisse, Code-Trigger mit Actions, Steuerbefehle, falsches Passwort, Neustart des Servers).

## Konfiguration (`config.json`)

| Schlüssel | Bedeutung |
|---|---|
| `chat_repeat_min_lines` | Chat-Dock: automatische Wiederholung erst nach so vielen neuen Chatnachrichten (0 = nur nach Zeit) |
| `streambot_enabled`, `streambot_url`, `streambot_password` | Verbindung zum Streambot-Server bzw. Streamer.bot (Passwort nur hier, nie im Dock) |
| `streambot_chat`, `streambot_bot` | Chat über den Server lesen/senden; als Bot-Konto senden |
| `streambot_triggers`, `streambot_control` | Code-Trigger `giveaway_…` auslösen; Steuerbefehle aus Actions annehmen |
| `language` | `de` oder `en` – Sprache von Programm, Dock, Overlay und Designs |
| `channel` | Twitch-Kanal, dessen Chat gelesen wird (anonym) |
| `bot_username`, `oauth_token` | Account, der Chatnachrichten sendet |
| `keyword` | Teilnahmebefehl |
| `web_port` | Port des Overlays; ist er belegt, werden die nächsten 9 Ports versucht |
| `timer_duration` | Standard-Giveaway-Dauer |
| `hack_duration` | Dauer des Matrix-Runs in Sekunden *(neu)* |
| `decker_name` | Name des Deckers im Overlay, leer = Kanalname *(neu)* |
| `hide_eve_names` | EVE-Namen und Porträts im Overlay verbergen (Standard: `false`) |
| `auto_enabled` | Auto-Giveaway an/aus (Standard: `false`) |
| `auto_interval` | Pause bis zum nächsten Giveaway, `mm:ss` oder Minuten (Standard: `30:00`) |
| `auto_winner_hold` | Sekunden, die der Gewinner im Auto-Modus stehen bleibt (Standard: 20) |
| `winners` | Anzahl der Gewinner (Standard: 1) |
| `prize_text` | Was es zu gewinnen gibt (Freitext; leer = Kurzfassung der Preisliste) |
| `prizes` | Preisliste (wird im Programm gepflegt) |
| `eve_sso_client_id` | Client-ID der eigenen EVE-App für den Asset-Abruf |
| `eve_sso_structures` | zusätzlich den Scope für Strukturnamen anfragen (Standard: `false`) |
| `start_in_tray` | beim Start nur im Tray (Linux: minimiert) (Standard: `true`) |
| `close_to_tray` | Fenster-X schließt in den Tray, Windows (Standard: `true`) |
| `overlay_show_open` | große Teilnahme-Anzeige im Overlay zeigen (Standard: `true`) |
| `games` | weitere Spiele mit Spielnamen-Befehl (`game`, `command`, `label`; Standard: `wow`/`!wow`, `palia`/`!palia`) |
| `wow_client_id`, `wow_client_secret`, `wow_region`, `wow_realm` | Blizzard-API für WoW-Charaktere (Region `eu`, `us`, `kr`, `tw`) |
| `update_check` | beim Start nach neuer Version suchen (Standard: `true`) |
| `theme` | Design von Overlay und Timer: `shadowrun`, `eve`, `wow`, `palia`, `anime` oder der Ordnername eines eigenen Designs (Standard: `shadowrun`) |
| `eve_sso_refresh_token`, `eve_sso_character_id`, `eve_sso_character_name` | EVE-Anmeldung (wird vom Programm gesetzt) |
| `open_message`, `close_message`, `win_message` | Chattexte (`{keyword}`, `{winner}`, `{prize}`). Fehlt `{prize}`, wird der Preis automatisch angehängt; bei mehreren Gewinnern geht je Gewinner eine Nachricht raus (ab 11 Gewinnern eine Sammelliste). |
| `sound` | Soundeffekte an/aus |
| `sound_output` | `obs` (Overlay-Browserquelle, Standard) oder `system` (PC-Lautsprecher) |
| `winner_hide` | Gewinner-Anzeige im normalen Modus nach so vielen Sekunden ausblenden (Standard 60, 0 = bleibt) |
| `claim_enabled`, `claim_command`, `claim_seconds` | Claim: Gewinn im Chat bestätigen (Standard aus, `!claim`, 60 s) |
| `eve_enabled`, `eve_command` | EVE-Modus (die früheren eve2twitch-Schlüssel werden beim Laden entfernt) |

> Das OAuth-Token steht im Klartext in `config.json`. Die Datei deshalb nicht weitergeben oder ins Repository einchecken (sie steht in `.gitignore`).

## Eigene Designs

Beim ersten Start legt das Programm neben der .exe den Ordner `themes/` an. Darin liegen eine vollständige Vorlage (`_vorlage/`) und eine Anleitung (`LIESMICH.txt`, englisch `README.txt`).

1. `themes/_vorlage` kopieren und umbenennen, z. B. in `themes/meinspiel` (nur `a–z`, `0–9`, `-`, `_`).
2. `theme.json` anpassen:
   - `name`, `description`
   - `game`: der Ablauf – `dice` (Würfel-Run), `datasite` (EVE-Hacking), `treasure` (Schatzsuche), `riddle` (Rätsel und Lootwurf), `battle` (Bosskampf). Alle Texte der Abläufe liegen zum Kopieren in `themes/_ablaeufe/`.
   - `font_url` (Google Fonts)
   - `shape`: Knotenform, eine von `hex`, `ring`, `diamond`, `circle`, `star`
   - `ui`: Beschriftungen von Overlay und Timer
   - `texts`: alle Texte des Runs
   - `lists`: 7 Stationen, Ziele, Ausrüstung, Fundorte und optional Demo-Namen und Demo-Preise
3. `theme.css` anpassen: Farben, Schrift, Rahmen und Würfel über CSS-Variablen; darunter sind beliebige weitere CSS-Regeln erlaubt.
   - Für Englisch daneben `theme.en.json` mit den englischen Texten (gleicher Aufbau; was fehlt, kommt aus `theme.json`). Die englischen Ablauf-Texte liegen als `themes/_ablaeufe/<ablauf>.en.json` bei.
4. Im Programm oder Dock auf **Designs neu laden** klicken und das Design auswählen.

Alles ist optional, denn fehlende Einträge kommen aus dem Standard-Design. Es reicht also, nur ein paar Texte oder nur die Farben zu ändern. Platzhalter wie `{decker}`, `{host}`, `{n}` oder `{kw}` werden beim Run ersetzt; welche ein Text kennt, steht in der Vorlage. Fehler in eigenen Designs erscheinen im Log.

Ein neues eingebautes Design braucht nur einen Ordner unter `assets/themes/<id>/` und eine Zeile in `BUILTIN` in `src/themes.rs`. Der Test prüft dann automatisch, ob Texte, Platzhalter und Listen vollständig sind. Ein neuer Ablauf kommt als Modul nach `src/games/`, mit Standardtexten in `assets/games/<ablauf>.json` und einer Darstellung in `assets/overlay.html` (`renderGame`).

## Bauen

```sh
cargo build --release      # Ergebnis: target/release/CyberGiveaway(.exe)
cargo test
```

GitHub Actions baut und testet bei jedem Push auf `main` eine Windows- und eine Linux-Version, veröffentlicht aber nichts. Ein Release `v<Version aus Cargo.toml>` mit beiden Programmen entsteht nur auf Anforderung: per Commit mit `[release]` in der Nachricht oder über *Actions → Build → Run workflow*. Der Release-Text besteht aus allen Zeilen der Versionstabelle seit dem letzten Release.

Ohne Fenster nur den Overlay-Server starten (zum Testen): `CyberGiveaway --headless`

## Aufbau

| Datei | Inhalt |
|---|---|
| `src/matrix.rs` | Generator für den Matrix-Run (Würfelregeln, Phasen, IC) |
| `src/games/` + `assets/games/` | Abläufe der Designs (EVE-Data-Site, Schatzsuche, Rätsel, Bosskampf) und ihre Standardtexte |
| `src/themes.rs` + `assets/themes/` | Designs: Begriffe (`theme.json`) und Look (`theme.css`), eigene Designs aus `themes/` |
| `src/engine.rs` | Spielablauf, Countdown, Chat-Verarbeitung, Overlay-Status |
| `src/overlay.rs` + `assets/overlay.html` | Webserver (axum/WebSocket) und OBS-Overlay |
| `src/gui.rs` | Programmfenster (egui) |
| `src/twitch.rs` | IRC-Leser (anonym) und Bot-Sender |
| `src/streambot.rs` | Client für Streambot-Server/Streamer.bot (WebSocket, Passwort-Challenge, Chat, Code-Trigger, Steuerbefehle) |
| `src/chat.rs` + `assets/chat.html` | Chat-Dock: Chatverlauf, Tags/Emotes, Löschungen, ausgehende Nachrichten |
| `src/esi.rs` | EVE-ESI (Charaktersuche) |
| `src/i18n.rs`, `assets/i18n/en.json` | Sprache: deutscher Text als Schlüssel, englische Übersetzung (auch fürs Dock) |
| `src/sso.rs` | EVE-Anmeldung (SSO/PKCE) und Asset-Abruf |
| `src/prize.rs` | Preise und Zuordnung zu den Gewinnern |
| `src/tray.rs` | Programm-Icon und Tray-Symbol (Windows) |
| `src/wow.rs` | Blizzard-API: WoW-Charaktere mit Bild |
| `src/update.rs` | Update über GitHub-Releases |
| `src/db.rs`, `src/config.rs`, `src/sound.rs` | Datenbank, Konfiguration, Soundeffekte |

*Shadowrun* ist eine Marke der Topps Company, Inc. Dieses Tool ist ein inoffizielles Fanprojekt und nutzt nur allgemeine Spielbegriffe; Hosts, Decks und Texte sind frei erfunden. Das gilt auch für die Designs im Stil von *EVE Online* (CCP Games), *World of Warcraft* (Blizzard Entertainment) und *Palia* (Singularity 6): Es sind inoffizielle Fan-Designs ohne Logos oder Grafiken der Spiele.

## Versionen

| Version | Änderungen |
|---|---|
| 0.0.23 | Startknopf im OBS-Dock über OBS selbst: das OBS-Skript meldet ein Tastenkürzel an, der Knopf löst es über den WebSocket-Server von OBS aus (Port und Passwort liest das Tool aus OBS); der Link `cybergiveaway://` aus 0.0.22 ist wieder entfernt, weil OBS-Docks ihn nicht öffnen |
| 0.0.22 | Aus OBS starten: Start-Dock `obs-dock-start.html` mit Knopf „Giveaway-Tool starten“ (wechselt von selbst zum Dock), Startknopf im Dock, wenn das Tool beendet wurde, OBS-Skript `obs-cybergiveaway.lua` (startet das Tool mit OBS), Link `cybergiveaway://`; das Tool läuft nur noch einmal |
| 0.0.21 | Einstellungen auf dem Streambot-Server bearbeiten: *Dienste → Giveaway-Tool* |
| 0.0.20 | Preise auf dem Streambot-Server bearbeiten: Preisliste und EVE-Assets stehen dort unter *Dienste → EVE Online*; neue Steuerbefehle `prizes`, `winners` und `loadassets`; ein gescheiterter Verbindungsaufbau beim EVE-Login wird wiederholt |
| 0.0.19 | EVE-Dienst des Streambot-Servers: Ist das Tool verbunden, kommen die EVE-Piloten von dort und die eigenen EVE-Einstellungen sind ausgeblendet; das Tool meldet sich im Server unter *Dienste → Meine Tools* |
| 0.0.18 | Verbindung zum Streambot-Server (streamer-hilfen) bzw. Streamer.bot: Chat lesen und senden ohne OAuth-Token, Code-Trigger `giveaway_…` bei allen Giveaway-Ereignissen, Steuerbefehle aus Actions; Status im Programm und Dock |
| 0.0.17 | Gewinner- und Claim-Anzeige korrigiert: Dock zeigt die Claim-Restzeit statt „Erfolg“, Programmfenster „CLAIM-ZEIT“, Timer-Leiste läuft mit der Claim-Zeit ab; nach „Neu ziehen“ markiert die Auslosung den neuen Gewinner; Einstellungen werden auf die tatsächlich verwendeten Werte gebracht (Claim-Zeit mind. 10 s); Dock-Gewinnerkarten übersetzt |
| 0.0.16 | Claim-Funktion (Gewinn mit `!claim` bestätigen, sonst automatisch neu ziehen; Bestätigen/Neu ziehen von Hand); Gewinner-Anzeige auch im normalen Modus nach einstellbarer Zeit ausblenden; Sounds über die OBS-Browserquelle statt über das System |
| 0.0.15 | Chat-Dock für OBS (`/chat`): Twitch-Chat live lesen, über den Bot schreiben, gesendete Nachrichten merken, erneut senden, anheften und automatisch wiederholen |
| 0.0.14 | Sprachoption Englisch für alles (Programm, Dock, Overlay, Timer, Designs, Abläufe, Chattexte); eve2twitch-Anbindung entfernt (das Tool verknüpft EVE-Charaktere selbst per `!eve`); Überschrift neutral „Cyber Giveaway“ statt „Matrix-Run“ |
| 0.0.13 | Spielnamen für andere Spiele (`!wow`, `!palia`, eigene Befehle) – das Design bestimmt, welcher Name beim Gewinner erscheint, EVE bleibt unverändert; WoW-Charaktere mit Bild, Stufe, Klasse und Gilde über die Blizzard-API; Update-Funktion: neue Version prüfen, herunterladen, austauschen und neu starten |
| 0.0.12 | Mehr Animation in den Spiel-Abläufen: Partikel, bewegte Hintergründe (Sterne, Wolken, Fackeln, Blütenblätter), fließende Übergänge; EVE mit Virus-Orb, Treffern, Blitzen und Loot-Spew, Palia mit laufender Figur, Grab-Animation und aufspringender Kiste, WoW mit sprechendem Wächter, drehenden Runenrädern, Flammen und Tor, Anime mit Angriffen, Projektilen, Strahl und K.O.; Overlay ohne `color-mix()` (ältere OBS-Versionen) |
| 0.0.11 | Jedes Design hat jetzt einen eigenen, zum Spiel passenden Ablauf: EVE – Data-Site hacken wie im Spiel, WoW-Stil – Rätsel, Runenschloss, Feuerschalen und Lootwurf, Palia-Stil – Schatzsuche mit Karte und Graben, Anime – Bosskampf; eigene Designs wählen den Ablauf mit `game` |
| 0.0.10 | Designs für verschiedene Spiele (Shadowrun, EVE Online, WoW-Stil, Palia-Stil, Anime) mit eigenem Look und eigenen Begriffen für Overlay und Timer-Anzeige; Auswahl im Programm und im Dock, Vorschau; eigene Designs per Ordner `themes/` mit Vorlage |
| 0.0.9 | Große Teilnahme-Anzeige im Overlay abschaltbar (für die Nutzung mit der Timer-Anzeige); Releases nur noch auf Anforderung |
| 0.0.8 | Alle Einstellungen und Preise (inkl. EVE-Assets) im OBS-Dock; Start minimiert im Tray mit Tray-Menü, X schließt in den Tray (Windows); Programm-Icon |
| 0.0.7 | EVE-Anmeldung: ein Rückruf aus einem älteren Anmeldeversuch bricht die laufende Anmeldung nicht mehr ab |
| 0.0.6 | EVE-Anmeldung fragt standardmäßig nur noch den Asset-Scope an; Strukturnamen optional per Haken; verständliche Meldung bei fehlendem Scope |
| 0.0.5 | Mehrere Gewinner; Preisbeschreibung und Preisliste (Overlay, Timer, Dock, Chat, Verlauf); EVE-Anmeldung und Auswahl von Preisen aus den eigenen Assets |
| 0.0.4 | Bedien-Dock für OBS unter `/dock` (Steuerung, Status, Auto-Giveaway-Schalter, Protokoll); nur lokal erreichbar |
| 0.0.3 | Auto-Giveaway mit einstellbarer Pause (in den Einstellungen ein- und ausschaltbar) und eigene Timer-Anzeige für OBS unter `/timer` |
| 0.0.2 | EVE-Porträt mit Charaktername und Tickern im Gewinner-Banner und im Programmfenster; Charakter-IDs werden über ESI ergänzt; Namensschutz im Overlay als Schalter |
| 0.0.1 | Erste Rust-Version: Matrix-Run im Shadowrun-Stil, neues Overlay, Verlauf-Tab, einstellbare Run-Dauer und Decker-Name |

## Unterstützen

Wenn Ihnen das Programm hilft, freue ich mich über einen Kaffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – freiwillig und ohne Gegenleistung.

## Lizenz

Copyright (C) 2026 areadox

Cyber Giveaway ist freie Software: Sie dürfen es unter den Bedingungen der **GNU General Public License, Version 3** oder (nach Ihrer Wahl) jeder späteren Version weitergeben und verändern – auch gewerblich. Wer eine veränderte Version weitergibt, muss deren Quellcode ebenfalls unter der GPL offenlegen. Cyber Giveaway wird ohne jede Gewährleistung bereitgestellt. Den vollständigen Text finden Sie in [LICENSE](LICENSE).
