# Cyber Giveaway

[🇩🇪 Deutsch](README.md) · 🇬🇧 English

Twitch giveaway tool for **Areadox Gaming** with an OBS overlay. Viewers enter with a chat command. The draw plays out as a small game in the overlay – depending on the theme as a matrix run in the style of *Shadowrun* (default), an EVE data site, a treasure hunt, a riddle vault or an anime boss fight.

Rust reimplementation of the earlier Python version (`CyberGiveaway.exe`). `config.json` and `giveaway.db` of the old version can be used as they are.

Current version: see [releases](https://github.com/areadox/giveaway_tool/releases)

> **Switching to English:** the program starts in German. Set *Sprache* (Language) to *English* under *Einstellungen* (Settings) in the program or in the dock (config key `language`: `en`). Program window, dock, overlay, timer, all themes and the default chat messages switch at once. This guide uses the English labels.

## Features

- **Entering via chat:** keyword (e.g. `!hack`) while entries are open. Bots (StreamElements, Moobot, Nightbot) are ignored, and duplicate entries do not count.
- **Countdown:** as `mm:ss` or in minutes (`0` = ends manually), with chat warnings at 60 and 10 seconds. When it runs out, the run starts automatically.
- **Auto giveaway (can be switched off):** After an adjustable pause, the tool opens a giveaway by itself. When it is finished, the winner stays on screen for a while, then the countdown starts again. If there are no participants, the cycle simply continues. A manual START in between is possible at any time.
- **Matrix run (Shadowrun style):**
  - D6 dice pools, success on 5 or 6, glitches and critical glitches, limits
  - matrix perception, Hack on the Fly or Brute Force for 3 marks
  - IC combat rounds (Patrol IC, Killer IC, Black IC, Blaster, Tar Baby, Acid, Track IC, Crash IC, rarely a spider) with data spikes
  - overwatch score up to GOD convergence at 40, matrix and stun condition monitor, Edge (sixes explode), data bombs, link-lock when jacking out
  - hot-sim or cold-sim, random host with rating and ASDF attributes
  - the participant register is decoded until only the winner is left
- **Themes for different games:** Overlay and timer display come in several themes, each with its own look (colours, font, shapes), its own wording and its **own game** to match. Choose under *Settings → Theme* or in the dock; "Preview" shows a demo run.
  - **Shadowrun – matrix run** (default): the dice run as described above
  - **EVE Online – data site:** the hacking minigame from EVE: a virus with coherence and strength opens nodes on a hexagonal grid (numbers show the distance to the system core), fights firewall, anti-virus, restoration nodes and virus suppressors, uses utilities (Kernel Rot, Self Repair, Polymorphic Shield, Secondary Vector) and cracks the system core; then the loot flies out and is collected
  - **WoW style – treasure vault:** the stone guardian poses a riddle (wrong answers trigger traps), then a rune lock and fire bowls in the right order; when the vault is open, everyone rolls need (1–100)
  - **Palia style – treasure hunt:** bright, cosy design with a village map: collect clues, the search area shrinks, dig with a hot/cold display, raise the treasure chest, draw lots
  - **Anime – boss fight:** transformation, special attacks with cut-ins, three forms of the boss, the participants' names charge the friendship bar, ultimate technique, cards of fate
  - In all games the winners are fairly determined beforehand; the game is only the staging.
  - For your own themes see [Custom themes](#custom-themes)
- **Several winners:** The number can be set in the program window, in the dock and under *Settings → Prizes*. Nobody is drawn twice. If there are fewer participants than winners, everyone wins.
- **Prizes:** a description ("What's up for grabs?") and/or a prize list. With a list, winner 1 gets prize 1, winner 2 prize 2 and so on (order via ▲/▼); without a list the description applies to everyone. The prize appears in the overlay, the timer display, the dock, the chat and the history.
- **Prizes from your EVE assets:** After the EVE login, the tool loads your assets with icon, quantity and location (station/structure, container, ship), searchable; one click marks an item as a prize. See below for the setup.
- **Fairness:** The winners are drawn at random with equal probability before the run. The run is only staging and always ends successfully.
- **OBS overlay** (browser source, transparent):
  - `http://localhost:8766` live
  - `http://localhost:8766/test` demo loop for setting up (`/test?winners=3` shows several winners with sample prizes, `/test?theme=eve` a particular theme)
  - `http://localhost:8766/dock` control dock for OBS (see below)
  - `http://localhost:8766/timer` small timer display (e.g. 520 × 110): countdown to the next giveaway, open entries with keyword, running game, winners; preview with `/timer?demo=1` (also `&theme=…`). With auto giveaway switched off it is only visible during a giveaway.
  - If you only use the timer display, you can switch off the large entry display in the overlay (`overlay_show_open`, in the program and in the dock). The run and the winners still appear.
  - `?view=graph` only host and dice, `?view=log` only character sheet and log, `?hide=1` hides the connection note
- **Language:** German or English (`language`, in the program under Settings and in the dock). Applies to program window, dock, overlay, timer, all themes and games and the default chat texts; your own chat texts stay unchanged.
- **Chat bot:** start, end and winner messages via a bot account (OAuth token).
- **Claim (can be switched off):** Winners must confirm their prize with `!claim` in chat within an adjustable time. Overlay, timer display (the bar runs down), program (CLAIM TIME) and dock (large clock with bar) show the countdown. Anyone who does not confirm in time is replaced automatically – redrawn from the remaining participants, with the same prize. By hand you can use "✓ Confirm" (e.g. if someone accepts in voice chat) or "↻ Redraw". Only accepted prizes end up in the history. After a redraw, the draw in the overlay also marks the new winner (participant list and run log: "REDRAWN"). The claim time is between 10 and 3600 seconds; smaller values are set to 10 when saving.
- **Hide winners:** In normal mode too, the winner display disappears from the overlay after an adjustable time (default 60 s, 0 = stays until START/RESET). With claim, the time only starts when everyone has confirmed. In auto mode the auto setting still applies.
- **Sound via OBS:** By default, sound effects play via the overlay browser source instead of the PC speakers. In OBS, tick **"Control audio via OBS"** for the browser source – you can then adjust the volume in the mixer, mute it or put it on its own tracks. Click and error sounds of the controls do not go into the stream. Alternatively still "via the system" (setting `sound_output`). `?sound=0` on the overlay URL switches off the sounds in that one source.
- **Streambot server:** Connection to your own [streambot server](https://github.com/areadox/streamer-hilfen/tree/main/streambot-server) (or to Streamer.bot) via WebSocket – read and send chat without an OAuth token in the tool, code triggers on giveaway events for your own actions, control from actions (e.g. Stream Deck). See [Streambot server](#streambot-server).
- **Chat dock for OBS** (`/chat`): read Twitch chat live and write via the bot. Every message sent is saved and can be sent again with one click, pinned or repeated automatically every X minutes.
- **EVE Online mode (optional):**
  - `!eve character name` links a Twitch account to an EVE character (checked via ESI)
  - If a registered player wins, the overlay shows their EVE portrait with character name and corp and alliance tickers; the program window shows the portrait for the winner and in the database
  - Missing character IDs are added automatically via ESI, for older entries with the button "Fill in missing IDs"
  - Optionally, EVE names and portraits can be hidden in the overlay (`hide_eve_names`); a placeholder is then shown (also applies to the game names of other games)
- **Game names for other games:** In addition to EVE, viewers can store their names for further games, e.g. `!wow Thrall-Blackrock` or `!palia Name`. The theme determines which name appears for the winner (overlay, program, dock): EVE and Shadowrun show the EVE character, the WoW style the WoW character, the Palia style the Palia name. If a viewer has no matching name, only their Twitch name appears. Further games can be added under *Settings → Chat & games* (or in the dock) with a line `id !command label`; custom themes choose the game with `"ign_game"` in `theme.json`. All game names are listed under *Settings → Game names* and can be deleted there.
- **WoW with character picture:** With free Blizzard API access, `!wow Name-Realm` checks the character and shows picture, level, class and guild. Setup: sign in at [develop.battle.net](https://develop.battle.net) → *API Access* → create a client (any redirect URL, e.g. `http://localhost`) → enter client ID and secret under *Settings → Chat & games*, choose the region and optionally a default realm. Without access the name is stored unchecked. The secret never appears in the dock.
- **Updates:** At start-up the program looks for a newer version on GitHub (can be switched off). If there is one, an update button ("UPDATE NOW") appears at the top of the program window and in the dock: the program downloads the new version, replaces itself and restarts. Settings, database and custom themes are kept. No update takes place while a giveaway is running. To check by hand: *Settings → Updates → Check now*.
- **Database:** create, edit and delete links and export them as CSV; history of all winners with prize.

## Installation

All downloads are under [Releases](https://github.com/areadox/giveaway_tool/releases/latest).

**Windows**
1. Download `CyberGiveaway-windows-x64.zip` and unpack it into a folder of its own (or just put `CyberGiveaway-windows-x64.exe` into a folder of its own).
2. Optionally copy `config.json` and `giveaway.db` of the old version into the same folder.
3. Start the `.exe`. On first start the settings open.

**Linux** (x86-64, glibc 2.35 or newer, e.g. Ubuntu 22.04+, Debian 12+, Fedora 36+)
1. Download and unpack `CyberGiveaway-linux-x64.tar.gz`: `tar xzf CyberGiveaway-linux-x64.tar.gz`
2. Start it in the folder `CyberGiveaway`: `./CyberGiveaway` (for the single program `CyberGiveaway-linux-x64`, run `chmod +x CyberGiveaway-linux-x64` first).
3. Needs a graphical session (X11 or Wayland). Only the overlay server without a window: `./CyberGiveaway --headless`. Sound effects play via the OBS browser source (the setting "via the system" exists only on Windows).

**OBS:** create a **browser source** with `http://localhost:8766` (1920 × 1080) and tick **"Control audio via OBS"** – the sound effects play through it.

Options on the overlay URL (can be combined with `&`, e.g. `http://localhost:8766/?hide=1&sound=0`):

| Option | Effect |
|---|---|
| `?hide=1` | hides the note at the bottom left that the overlay is connected and waiting |
| `?sound=0` | no sound effects from this browser source |

Configuration and database are always stored next to the program.

## Tray (notification area)

On Windows, the program by default starts only as an icon in the tray (notification area of the taskbar) – the giveaway runs in the background and is operated via the OBS dock.

- **Double-clicking** (or left-clicking) the icon opens the program window.
- **Right-clicking** opens the menu: show window, open control dock in browser, open overlay demo, quit.
- The window's **X** only hides it; quit via the tray menu.

Both can be switched off under *Settings* or in the dock (`start_in_tray`, `close_to_tray`). On the very first start (no channel/token entered yet) the window always opens with the settings. There is no tray icon on Linux; there the program starts minimised with `start_in_tray`.

## Operation

| Button | Effect |
|---|---|
| **START** | opens entries and starts the countdown |
| **STOP & DRAW** | closes entries and starts the draw |
| **BREACH** | starts the run immediately with the current pool |
| **RESET** | clears pool, log and overlay |

The field **RUN (s)** determines how long the run takes in the overlay (at least 8 seconds, default 30).

### Setting up EVE assets as prizes

To access your assets, the tool needs its own free EVE app (once):

1. Sign in at [developers.eveonline.com](https://developers.eveonline.com/applications) with your EVE account and create a new application.
2. Choose the connection type **Authentication & API Access** and add the scope `esi-assets.read_assets.v1`. Optionally also `esi-universe.read_structures.v1` if items in citadels/structures are to be shown with their names – then tick "Show structure names (citadels)" in the tool. Without this scope, structures only appear with their ID.
3. Enter `http://localhost:8766/eve/callback` as the callback URL (if the overlay runs on a different port, the right address is shown under *Settings → Prizes*).
4. Enter the app's **client ID** under *Settings → Prizes* and apply it. No secret is needed (sign-in via PKCE).
5. Click "Connect to EVE", choose the character in the browser and confirm. The tool then loads the assets; later "Load assets" is enough.

The login is stored as a refresh token in `config.json` (like the Twitch token: do not pass the file on). "Log out" removes it. The tool only reads; it does not send any items – you hand them over yourself (e.g. by contract).

### Control dock in OBS

In OBS, under **Docks → Custom Browser Docks**, enter a name (e.g. "Giveaway") and the URL `http://localhost:8766/dock`. The dock shows status, countdown, participants, winners (with EVE portrait) and the log. It contains the buttons START / STOP & DRAW, BREACH and RESET (RESET requires a second click) and the switch for the auto giveaway (saved in `config.json`). Under "Giveaway values" you can adjust keyword, duration and run duration for the next start.

**Settings** offers all the program's settings (Twitch, giveaway, auto giveaway, chat texts, EVE, port and tray behaviour), **Prizes** the prize description, the prize list (order, quantity, custom prizes) as well as EVE login, asset search and "+ Prize". The EVE login opens in the normal browser. The dock never shows the OAuth token and Blizzard secret; they are only changed there if you enter a new value. The database links and the history stay in the program window.

### Starting from OBS

If OBS is already running but the giveaway tool isn't, the dock at `http://localhost:8766/dock` only shows OBS's error page. The tool puts two files next to the .exe on start (*Settings → General → Start from OBS* opens the folder and copies the dock address):

1. **OBS script `obs-cybergiveaway.lua`:** add it in OBS under **Tools → Scripts → +**. It starts the tool together with OBS (can be turned off, in the tray by default), has a “Start giveaway tool now” button and registers the hotkey *Start Cyber Giveaway*.
2. **Enable the OBS WebSocket server:** **Tools → WebSocket Server Settings → “Enable WebSocket server”**. The tool reads port and password from OBS itself (newer OBS versions: `plugin_config/obs-websocket/config.json`, older ones: `global.ini`).
3. **Start dock `obs-dock-start.html`:** use the file as the browser dock URL instead of `http://localhost:8766/dock`, e.g. `file:///C:/Tools/CyberGiveaway/obs-dock-start.html`. While the tool isn't running, the dock shows **“▶ Start giveaway tool”**. The button triggers the hotkey through the WebSocket server and the script starts the tool. As soon as it runs, the dock switches to the normal dock by itself. If the tool is closed later, the button also appears there.

If something is missing, the dock says what: WebSocket server off, script not loaded or wrong password (then there is a field for the OBS WebSocket password). The tool only runs once: a second start just brings the existing window to the front. `--tray` starts it in the tray.

Note: `obs-dock-start.html` contains the OBS WebSocket password so the button works without typing it. Don't share the file (like `config.json`).

Tested with OBS 30: script and hotkey, start through the WebSocket server, autostart with OBS, wrong password, server off, script missing. The Linux build of OBS has no browser plugin, so the dock pages themselves were checked in Chromium.

### Chat dock in OBS

A second browser dock with the URL `http://localhost:8766/chat` (e.g. "Chat") shows Twitch chat live – with badges (streamer, mod, VIP, sub), name colours and emotes; messages that mention you are marked, and those deleted by moderators disappear. Clicking a name puts `@Name` into the input field.

- **Writing:** enter text, Enter sends it via the bot account (bot account and OAuth token needed in the settings). `/me …` works; Twitch does not accept other commands such as `/ban` via IRC.
- **Remembered messages:** Everything sent ends up under "Saved messages" (the same text only increases the counter). Clicking the text puts it into the input field for editing; the ↻ button sends it again immediately. Arrow up/down in the input field scrolls through the messages sent last.
- **Pinning (★)** keeps a message at the top of the list.
- **Repeating automatically:** per message every 2 to 120 minutes; the dock shows when it is due next. Optionally only when at least n new chat messages from others have arrived since the last time (`chat_repeat_min_lines`, 0 = by time only) – this way an empty chat is not spammed.
- Messages are stored in `giveaway.db`; those that are neither pinned nor repeated are limited to the last 100.

The dock and its commands can only be reached from the same PC (`localhost`). Requests from the network and from other websites are rejected; the overlay itself remains reachable on the network.

### Streambot server

If you wish, the tool connects to the [streambot server](https://github.com/areadox/streamer-hilfen/tree/main/streambot-server) from *streamer-hilfen*. Streamer.bot works just as well because both use the same WebSocket protocol.

**Setting it up** (in the program settings or in the dock under Settings → *Streambot server*):

1. Tick the option to **connect**.
2. **Server address:** e.g. `ws://192.168.0.49:8080/u/areadox` (port of the WebSocket server, with several users with `/u/<name>`). `192.168.0.49:8080` is enough too; the tool adds `ws://` and `/`.
3. **WebSocket password:** the one from the server's web interface (*Übersicht → Mein Konto* (Overview → My account)). It is only stored in `config.json` and never shown in the dock.
4. Save. The top of the program window then says **STREAMBOT: connected**, and the dock shows the status next to the settings. If the server fails, the tool reconnects by itself.

**What runs over it** (can be switched off individually):

- **Reading and sending chat:** entries (`!join`), claim (`!claim`), game names, the chat dock and all messages of the tool run via the server. The tool then needs **no bot account and no OAuth token**; the server sends with its bot account (if signed in, otherwise with the channel). The tool's direct Twitch connection is then off.
- **Code triggers:** For every event, the tool fires a code trigger in the server. In an action, choose *Custom.CodeTrigger* with the filter `{"triggerName": "giveaway_winner"}` as the trigger – e.g. for sound, scene change or alert. The arguments are available as `%name%` as usual:

  | Trigger | When | Arguments |
  |---|---|---|
  | `giveaway_open` | entries opened | `keyword`, `duration` (s, 0 = manual), `prize`, `winners` |
  | `giveaway_join` | someone enters | `user`, `userName`, `participants` |
  | `giveaway_cancel` | ended without participants | `participants` |
  | `giveaway_draw` | draw starts | `participants`, `keyword` |
  | `giveaway_winner` | per winner | `user`, `userName`, `prize`, `number`, `winners`, `participants`, `claim` (true/false), `claimSeconds` |
  | `giveaway_claimed` | prize accepted | `user`, `userName`, `prize`, `byHand` |
  | `giveaway_claim_expired` | not claimed in time | `user`, `userName` |
  | `giveaway_redraw` | redrawn | `user`, `userName`, `oldUser`, `oldUserName`, `prize`, `claim`, `claimSeconds` |
  | `giveaway_prize_expired` | no replacement left in the pool | `oldUser`, `oldUserName`, `prize` |
  | `giveaway_reset` | RESET | – |

- **Control commands from actions:** An action uses *JSON an Overlays* (JSON to overlays; or `CPH.WebsocketBroadcastJson`) to send e.g. `{"giveaway": "toggle"}` – that is START/STOP. Others: `"breach"`, `"reset"`, `{"giveaway": {"cmd": "auto", "enabled": true}}`, `{"giveaway": {"cmd": "claim", "login": "name"}}` (confirm a claim by hand), `{"giveaway": {"cmd": "reroll", "login": "name"}}` (redraw). Keyword, duration and run time come from the settings. Prizes: `{"giveaway": {"cmd": "prizes", "prizes": [{"name": "Gila", "quantity": 1}], "text": ""}}` replaces the prize list, `{"cmd": "winners", "n": 2}` sets the number of winners, `"loadassets"` reloads the EVE assets. Other settings and the EVE sign-in can deliberately **not** be changed this way.

- **EVE service (streambot server only):** If the *EVE Online* module is installed and switched on in the server under *Offline-Tools* (Offline tools), the tool uses the pilots the server has remembered. Viewers then register with `!ichbin character name` (can be changed in the server), also during the stream. The tool's own `!eve` command is paused meanwhile and its settings are hidden in the program and the dock. If both have an entry, the one from the server applies; pilots of other viewers registered in the tool are kept. If the server fails, the tool's own settings apply again and the pilots taken over stay in the database.

- **Edit prizes on the server (streambot server only):** *Dienste → EVE Online* (Services → EVE Online) shows the prize list and EVE assets of the tool. You can search assets there, add them as prizes, reorder and remove them. The EVE sign-in stays in the tool; the server only receives the list and does not keep it after disconnecting. Changes only work while the control commands are switched on.
- **Edit settings on the server (streambot server only):** *Dienste → Giveaway-Tool* (Services → Giveaway tool) also shows the settings of the tool. Channel, port, tokens, keys and the server connection itself stay in the program; at most the server sees whether a key is set. This also needs control commands to be switched on.

Tested against the streambot server (sign-in with password, user path, chat via test events, code triggers with actions, control commands, wrong password, server restart).

## Configuration (`config.json`)

| Key | Meaning |
|---|---|
| `chat_repeat_min_lines` | chat dock: automatic repetition only after this many new chat messages (0 = by time only) |
| `streambot_enabled`, `streambot_url`, `streambot_password` | connection to the streambot server or Streamer.bot (password only here, never in the dock) |
| `streambot_chat`, `streambot_bot` | read/send chat via the server; send as bot account |
| `streambot_triggers`, `streambot_control` | fire code triggers `giveaway_…`; accept control commands from actions |
| `language` | `de` or `en` – language of program, dock, overlay and themes |
| `channel` | Twitch channel whose chat is read (anonymously) |
| `bot_username`, `oauth_token` | account that sends chat messages |
| `keyword` | entry command |
| `web_port` | port of the overlay; if it is in use, the next 9 ports are tried |
| `timer_duration` | default giveaway duration |
| `hack_duration` | duration of the matrix run in seconds *(new)* |
| `decker_name` | name of the decker in the overlay, empty = channel name *(new)* |
| `hide_eve_names` | hide EVE names and portraits in the overlay (default: `false`) |
| `auto_enabled` | auto giveaway on/off (default: `false`) |
| `auto_interval` | pause until the next giveaway, `mm:ss` or minutes (default: `30:00`) |
| `auto_winner_hold` | seconds for which the winner stays on screen in auto mode (default: 20) |
| `winners` | number of winners (default: 1) |
| `prize_text` | what's up for grabs (free text; empty = short version of the prize list) |
| `prizes` | prize list (maintained in the program) |
| `eve_sso_client_id` | client ID of your own EVE app for fetching assets |
| `eve_sso_structures` | also request the scope for structure names (default: `false`) |
| `start_in_tray` | only in the tray at start-up (Linux: minimised) (default: `true`) |
| `close_to_tray` | window X closes to the tray, Windows (default: `true`) |
| `overlay_show_open` | show the large entry display in the overlay (default: `true`) |
| `games` | further games with a game name command (`game`, `command`, `label`; default: `wow`/`!wow`, `palia`/`!palia`) |
| `wow_client_id`, `wow_client_secret`, `wow_region`, `wow_realm` | Blizzard API for WoW characters (region `eu`, `us`, `kr`, `tw`) |
| `update_check` | look for a new version at start-up (default: `true`) |
| `theme` | theme of overlay and timer: `shadowrun`, `eve`, `wow`, `palia`, `anime` or the folder name of a custom theme (default: `shadowrun`) |
| `eve_sso_refresh_token`, `eve_sso_character_id`, `eve_sso_character_name` | EVE login (set by the program) |
| `open_message`, `close_message`, `win_message` | chat texts (`{keyword}`, `{winner}`, `{prize}`). If `{prize}` is missing, the prize is appended automatically; with several winners, one message is sent per winner (a combined list from 11 winners). |
| `sound` | sound effects on/off |
| `sound_output` | `obs` (overlay browser source, default) or `system` (PC speakers) |
| `winner_hide` | hide the winner display in normal mode after this many seconds (default 60, 0 = stays) |
| `claim_enabled`, `claim_command`, `claim_seconds` | claim: confirm the prize in chat (default off, `!claim`, 60 s) |
| `eve_enabled`, `eve_command` | EVE mode (the former eve2twitch keys are removed on loading) |

> The OAuth token is stored in plain text in `config.json`. Therefore do not pass the file on or check it into the repository (it is in `.gitignore`).

## Custom themes

On first start, the program creates the folder `themes/` next to the .exe. It contains a complete template (`_vorlage/`) and a guide (`README.txt`, in German `LIESMICH.txt`).

1. Copy `themes/_vorlage` and rename it, e.g. to `themes/mygame` (only `a–z`, `0–9`, `-`, `_`).
2. Adjust `theme.json`:
   - `name`, `description`
   - `game`: the game – `dice` (dice run), `datasite` (EVE hacking), `treasure` (treasure hunt), `riddle` (riddle and loot roll), `battle` (boss fight). All texts of the games are in `themes/_ablaeufe/` for copying.
   - `font_url` (Google Fonts)
   - `shape`: node shape, one of `hex`, `ring`, `diamond`, `circle`, `star`
   - `ui`: labels of overlay and timer
   - `texts`: all texts of the run
   - `lists`: 7 stations, targets, equipment, places of discovery and optionally demo names and demo prizes
3. Adjust `theme.css`: colours, font, borders and dice via CSS variables; below that, any further CSS rules are allowed.
   - For English, put `theme.en.json` with the English texts next to it (same structure; whatever is missing comes from `theme.json`). The English game texts are included as `themes/_ablaeufe/<game>.en.json`.
4. Click **Reload themes** in the program or dock and select the theme.

Everything is optional because missing entries come from the default theme. So it is enough to change just a few texts or just the colours. Placeholders such as `{decker}`, `{host}`, `{n}` or `{kw}` are replaced during the run; the template shows which ones a text knows. Errors in custom themes appear in the log.

A new built-in theme only needs a folder under `assets/themes/<id>/` and a line in `BUILTIN` in `src/themes.rs`. The test then automatically checks whether texts, placeholders and lists are complete. A new game is added as a module in `src/games/`, with default texts in `assets/games/<game>.json` and a renderer in `assets/overlay.html` (`renderGame`).

## Building

```sh
cargo build --release      # result: target/release/CyberGiveaway(.exe)
cargo test
```

On every push to `main`, GitHub Actions builds and tests a Windows and a Linux version but does not publish anything. A release `v<version from Cargo.toml>` with both programs is only created on request: by a commit with `[release]` in the message or via *Actions → Build → Run workflow*. The release text consists of all lines of the version table in the German README since the last release.

Starting only the overlay server without a window (for testing): `CyberGiveaway --headless`

## Structure

| File | Content |
|---|---|
| `src/matrix.rs` | generator for the matrix run (dice rules, phases, IC) |
| `src/games/` + `assets/games/` | games of the themes (EVE data site, treasure hunt, riddle, boss fight) and their default texts |
| `src/themes.rs` + `assets/themes/` | themes: wording (`theme.json`) and look (`theme.css`), custom themes from `themes/` |
| `src/engine.rs` | game flow, countdown, chat processing, overlay status |
| `src/overlay.rs` + `assets/overlay.html` | web server (axum/WebSocket) and OBS overlay |
| `src/gui.rs` | program window (egui) |
| `src/twitch.rs` | IRC reader (anonymous) and bot sender |
| `src/streambot.rs` | client for streambot server/Streamer.bot (WebSocket, password challenge, chat, code triggers, control commands) |
| `src/chat.rs` + `assets/chat.html` | chat dock: chat history, tags/emotes, deletions, outgoing messages |
| `src/esi.rs` | EVE ESI (character search) |
| `src/i18n.rs`, `assets/i18n/en.json` | language: German text as the key, English translation (also for the dock) |
| `src/sso.rs` | EVE login (SSO/PKCE) and fetching assets |
| `src/prize.rs` | prizes and assignment to the winners |
| `src/tray.rs` | program icon and tray icon (Windows) |
| `src/wow.rs` | Blizzard API: WoW characters with picture |
| `src/update.rs` | update via GitHub releases |
| `src/db.rs`, `src/config.rs`, `src/sound.rs` | database, configuration, sound effects |

*Shadowrun* is a trademark of The Topps Company, Inc. This tool is an unofficial fan project and only uses general game terms; hosts, decks and texts are fictitious. The same applies to the themes in the style of *EVE Online* (CCP Games), *World of Warcraft* (Blizzard Entertainment) and *Palia* (Singularity 6): they are unofficial fan designs without the games' logos or graphics.

## Versions

| Version | Changes |
|---|---|
| 0.0.23 | Start button in the OBS dock through OBS itself: the OBS script registers a hotkey, the button triggers it through the OBS WebSocket server (the tool reads port and password from OBS); the `cybergiveaway://` link from 0.0.22 is removed again because OBS docks cannot open it |
| 0.0.22 | Starting from OBS: start dock `obs-dock-start.html` with a “Start giveaway tool” button (switches to the dock by itself), start button in the dock when the tool was closed, OBS script `obs-cybergiveaway.lua` (starts the tool with OBS), link `cybergiveaway://`; the tool only runs once |
| 0.0.21 | Edit settings on the Streambot server: *Services → Giveaway tool* |
| 0.0.20 | Edit prizes on the streambot server: the prize list and EVE assets are shown there under *Dienste → EVE Online* (Services → EVE Online); new control commands `prizes`, `winners` and `loadassets`; a failed connection during the EVE sign-in is retried |
| 0.0.19 | EVE service of the streambot server: while the tool is connected, the EVE pilots come from there and the tool's own EVE settings are hidden; the tool shows up in the server under *Dienste → Meine Tools* (Services → My tools) |
| 0.0.18 | Connection to the streambot server (streamer-hilfen) or Streamer.bot: read and send chat without an OAuth token, code triggers `giveaway_…` for all giveaway events, control commands from actions; status in the program and dock |
| 0.0.17 | Winner and claim display corrected: the dock shows the remaining claim time instead of "Success", the program window "CLAIM TIME", the timer bar runs down with the claim time; after "Redraw" the draw marks the new winner; settings are brought to the values actually used (claim time at least 10 s); dock winner cards translated |
| 0.0.16 | Claim function (confirm the prize with `!claim`, otherwise redraw automatically; confirm/redraw by hand); hide the winner display after an adjustable time in normal mode too; sounds via the OBS browser source instead of the system |
| 0.0.15 | Chat dock for OBS (`/chat`): read Twitch chat live, write via the bot, remember sent messages, send them again, pin them and repeat them automatically |
| 0.0.14 | English language option for everything (program, dock, overlay, timer, themes, games, chat texts); eve2twitch integration removed (the tool links EVE characters itself via `!eve`); neutral heading "Cyber Giveaway" instead of "Matrix-Run" |
| 0.0.13 | Game names for other games (`!wow`, `!palia`, custom commands) – the theme determines which name appears for the winner, EVE remains unchanged; WoW characters with picture, level, class and guild via the Blizzard API; update function: check for a new version, download, replace and restart |
| 0.0.12 | More animation in the games: particles, moving backgrounds (stars, clouds, torches, petals), smooth transitions; EVE with virus orb, hits, lightning and loot spew, Palia with a running figure, digging animation and a chest springing open, WoW with a talking guardian, turning rune wheels, flames and gate, anime with attacks, projectiles, beam and K.O.; overlay without `color-mix()` (older OBS versions) |
| 0.0.11 | Every theme now has its own game to match: EVE – hack a data site as in the game, WoW style – riddle, rune lock, fire bowls and loot roll, Palia style – treasure hunt with map and digging, anime – boss fight; custom themes choose the game with `game` |
| 0.0.10 | Themes for different games (Shadowrun, EVE Online, WoW style, Palia style, anime) with their own look and wording for overlay and timer display; selection in the program and dock, preview; custom themes via the folder `themes/` with a template |
| 0.0.9 | Large entry display in the overlay can be switched off (for use with the timer display); releases only on request |
| 0.0.8 | All settings and prizes (incl. EVE assets) in the OBS dock; starts minimised in the tray with tray menu, X closes to the tray (Windows); program icon |
| 0.0.7 | EVE login: a callback from an older login attempt no longer aborts the current login |
| 0.0.6 | By default the EVE login only requests the asset scope; structure names optional via a checkbox; clear message if a scope is missing |
| 0.0.5 | Several winners; prize description and prize list (overlay, timer, dock, chat, history); EVE login and selection of prizes from your own assets |
| 0.0.4 | Control dock for OBS at `/dock` (control, status, auto giveaway switch, log); only reachable locally |
| 0.0.3 | Auto giveaway with adjustable pause (can be switched on and off in the settings) and a separate timer display for OBS at `/timer` |
| 0.0.2 | EVE portrait with character name and tickers in the winner banner and the program window; character IDs are added via ESI; name protection in the overlay as a switch |
| 0.0.1 | First Rust version: matrix run in Shadowrun style, new overlay, history tab, adjustable run duration and decker name |

## Support

If the tool helps you, I'd appreciate a coffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – voluntary, no strings attached.

## Licence

Copyright (C) 2026 areadox

Cyber Giveaway is free software: you may redistribute and modify it under the terms of the **GNU General Public License, version 3** or (at your option) any later version – also commercially. Anyone who distributes a modified version must also publish its source code under the GPL. Cyber Giveaway is provided without any warranty. You can find the full text in [LICENSE](LICENSE).
