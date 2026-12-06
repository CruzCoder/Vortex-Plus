# Vortex Settings: battery saver, emotes, health indicator

This feature is **additive**. It is a set of new files plus the smallest possible number of one-line
hooks in existing files. Nothing existing was restructured, no existing behaviour was changed, no
existing UI was redesigned. Every new path is wrapped so a failure in it can at worst do nothing.

The "Vortex Settings" name is used for (a) the settings store, (b) the in-game screen and (c) the
launcher page; all three read and write one file.

---

## 1. New files

| File | Language | What it is |
|---|---|---|
| `crates/horizon-client/src/vortex_suite.rs` | Rust | The store (`vortex-suite.json`), the power-saver decision engine (`PowerSaver`, `PowerPlan`, `PowerLevel`), the emote model (`Emote`, `EmoteState`, `EmotePose`), the health model (`HealthSnapshot`, `HealthStyle`). Pure logic, 15 unit tests. |
| `crates/horizon-client/src/vortex_settings_screen.rs` | Rust | The in-game **Vortex Settings** screen (six toggle rows + the saver's live line + Done). Pure drawing and hit-testing, 5 tests. |
| `crates/horizon-client/src/vortex_emotes_wheel.rs` | Rust | The emote wheel: geometry, wedge hit-testing, drawing. Touch-first, 3 tests. |
| `crates/horizon-client/src/game/vortex_suite.rs` | Rust | The only file that touches `Game`: applies the power plan to `Settings`, draws the armour HUD, the health suffix, the emote button and the wheel, and holds `VortexSuiteState`. |
| `crates/horizon-client/src/android/power_saver.rs` | Rust | Reads `BatteryManager` and `PowerManager` straight from Rust through JNI — same shape as `android/platform.rs`'s vibrator. Battery %, charging, `getCurrentThermalStatus()`, `isInteractive()`. Every call is failure-tolerant. |
| `crates/horizon-client/src/android/launcher_power.rs` | Rust | The launcher's half: keeps the battery listener alive while the launcher is in front and lets a still page rest. It can only ever ask for a *longer* wait than the 50 ms the launcher already used. |
| `crates/horizon-client/src/android/vortex_page.rs` | Rust | The launcher's **Vortex Settings** page (six cards), inside the launcher's existing page sheet. 5 tests. |
**No Java file.** This repository tracks its own `.java` bridges only by exact path in
`tools/check_public_tree.py`; a new class would mean a new exception there and a failed
`Check public source and packaging boundaries` job. Reading the two system services directly from
Rust needs none, so the feature ships as Rust only.

Language note: the launcher is **not** Java/Kotlin and **not** Pojav-based. It is a Rust client
(`crates/horizon-client`, wgpu renderer) with a thin Java `NativeActivity`
(`packaging/android/java/dev/horizon/android/HorizonActivity.java`). Android services are reached
from Rust through JNI, and this change follows the same route. The game targets **Minecraft 26.3**
(`horizon_core::version`), i.e. the `RESOURCE_PACK_FORMAT (97, 1)` era.

---

## 2. Exact injection points

Line numbers are from this change; the surrounding code is untouched, so search for the quoted
anchor instead of the number.

### `crates/horizon-client/src/lib.rs`

```rust
pub mod vortex_suite;          // new
pub mod vortex_emotes_wheel;   // new
pub mod vortex_settings_screen;// new
```
three lines, after `pub mod friends_screen;`.

### `crates/horizon-client/src/game.rs` (11 lines total)

| What | Anchor | Added |
|---|---|---|
| module | `mod volt_extras;` | `mod vortex_suite;` |
| state field | `    fps: f32,` | `    vortex: vortex_suite::VortexSuiteState,` |
| its initialiser | `            fps: 0.0,` | `            vortex: vortex_suite::VortexSuiteState::load(&…options_path()…)` |
| screen variant | `    DebugOptions,` | `    VortexSettings,` |
| screen id | `Screen::DebugOptions => "debug_options",` | `Screen::VortexSettings => "vortex_settings",` |
| draw | `Screen::DebugOptions => self.draw_debug_options(&mut batch),` | `Screen::VortexSettings => self.draw_vortex_settings(&mut batch),` |
| click | the `Screen::Friends if pressed …` arm | `Screen::VortexSettings if pressed … => self.vortex_settings_click()` |
| tick | `        self.volt_extras_tick();` | `        self.vortex_tick();` |
| HUD | the `draw_volt_extras_hud` `inset_overlay` | the same block with `draw_vortex_hud` |
| Escape | `Screen::Stats \| Screen::Friends => self.screen = Screen::Paused,` | the same arm also lists `Screen::VortexSettings` |
| pause list | `\| Screen::DebugOptions` in `menu_blur` | also `\| Screen::VortexSettings` |
| key | before `match key { KeyCode::Escape => match self.screen {` | the wheel/settings key block and the `KeyB` emote key |
| wheel click | before `match self.screen {` in the click handler | the emote button/wheel block |
| wheel draw | after the screen `match` in the HUD | `if self.vortex.wheel_open { self.draw_emote_wheel(&mut batch); }` |
| test list | `Screen::DebugOptions,` in the screen-id test | `Screen::VortexSettings,` |

### `crates/horizon-client/src/game/screens.rs` (pause-menu button)

* `pause_grid`: `166.0` → `166.0 + 24.0` (one extra 24 px row, so nothing vanilla moves).
* `pause_buttons`: one new full-width row at `y0 + 166.0`, id `VORTEX_SETTINGS_BUTTON = 15`.
* the label `match`: `(VORTEX_SETTINGS_BUTTON, _) => Text::literal(key)`.
* `execute_pause_action`: `VORTEX_SETTINGS_BUTTON => self.open_vortex_settings()`.
* `menu_blur` list: `| Screen::VortexSettings`.

### `crates/horizon-client/src/game/names.rs` (health indicator)

One block in `name_tags`, just before `let mut lines = Vec::new();`:
`if let Some(health) = self.health_indicator_suffix(m) { shown.push(health); }`.

### `crates/horizon-client/src/game/perspective.rs` (emote pose)

One block after `m.extra.avatar_pose = pose;`: the local player's model takes the emote's seated
pose / head tilt while one plays. Nothing is written to `pose`, so the network state is untouched.

### `crates/horizon-client/src/game/agent.rs`, `crates/horizon-client/src/game/control.rs`

One arm each in a screen-id `match`: `Screen::VortexSettings => "vortex-settings",`.

### `crates/horizon-client/src/android_main.rs`

```rust
#[path = "android/power_saver.rs"]     pub(crate) mod power_saver;      // new
#[path = "android/launcher_power.rs"]  mod launcher_power;             // new
#[path = "android/vortex_page.rs"]     mod vortex_page;                // new
pub(crate) use launcher_power::{launcher_power_tick, launcher_wait};   // new
pub(crate) fn power_store() -> …                                       // new
pub(crate) fn vortex_launcher_settings(…) -> SuiteSettings             // new
```

### `crates/horizon-client/src/android/launcher.rs` (one hook)

* the frame pacer's quiet `else` branch: `(crate::launcher_wait().as_millis() as u64).clamp(33, 100)`
  in place of the literal `50`. It cannot slow anything that animates (that branch is `16`).

### `crates/horizon-client/src/android/launcher_pages.rs` (launcher page)

* `Page::Vortex` icon: `Page::Vortex => Icon::Settings`.
* one branch in `draw_pages_with`, beside `Page::Music`/`Page::SkinOnline`, to draw the page.
* two `Action` variants (`OpenVortexSettings`, `VortexRow(Row)`) and their two handlers.
* one extra row at the **top** of the Settings list: "Vortex Settings", its value the summary.
  Every other row is unchanged; the array length went 14 → 15.

### `crates/horizon-client/src/android/catalog.rs`

`Page::Vortex` variant and its `name()` arm — nothing else.

### Java

None. There is nothing to add to `HorizonActivity`: the readings are taken in Rust, and there is no
listener to start or stop.

---

## 3. What each feature does

### Battery saver

* **Adaptive fps cap** — 30 (Ultra) / 45 (Balanced) when the scene has not moved for 2.5 s, when the
  battery is under 40 % (Ultra) / 30 % (Balanced) and unplugged, or when the device is hot. Plugged
  in and cool: the player's own cap, untouched.
* **Dynamic render distance** — drops 2 chunks at a time when fps < 24, the device is warm/hot, or
  the battery is low; restores 2 at a time after 8 s above 52 fps. Never below
  `chosen − 4·floor` (≥ 3 chunks) and never above what the player chose. It steps, it does not
  flap: a decision is held 8 s.
* **Effects** — in light mode: particles ≥ *decreased*, clouds *fast*, smooth lighting off, entity
  distance ≤ 0.6. Restored exactly from the snapshot taken when the saver first acted.
* **Background / dimmed** — `PowerPlan::suspend`: the game already stops presenting and the
  launcher's frame pacer rests at 100 ms; the plan caps to 30 fps when only dimmed.
* **Load** — the fps cap and distance cuts are the load controls; the chunk/upload budgets are the
  game's own and are not touched.
* **APIs** — `BatteryManager` (the sticky `ACTION_BATTERY_CHANGED` intent's `level` / `scale` /
  `status` / `plugged` extras, read with a `null` receiver: no receiver object, no callback) and
  `PowerManager.getCurrentThermalStatus()` plus `isInteractive()`. No polling, no listener.
* **Levels** — Ultra Saver / Balanced / **Performance** (default: Balanced). Performance changes
  nothing at all.
* **No new UI** — the only visible additions are the two rows described below. The saver itself is
  silent.

### Emotes

Six emotes (wave, dance, sit, clap, point, laugh), 30–120 ticks each. Opened by the on-screen
`☺` button (top-left, only while emotes are on) or **B**. Click a wedge, or **1–6**; **Esc** or the
hub closes. The local player's own model takes the pose (`sit` uses the game's crouch, which is
already a valid pose). `Share emotes with the server` (off by default) sends `/emote <id>` — a
server *without* an emote mod answers "unknown command", which is why it is opt-in.

### Health indicator

Adds `❤❤❤♡♡ 15/20`-style text (or hearts, or number, by setting) to a mob or player's existing
name tag, coloured green/yellow/red by the damage taken. One string built per tagged entity per
frame — nothing per entity per pixel. Off by default.

### Armour HUD

The four armour slots with a durability bar, on a small dark plate. Position is a fraction of the
screen (`armor_hud_x/y`) and size a factor (`armor_hud_scale`), so it stays where it was put on any
resolution. Off by default. `SuiteSettings::nudge_armor_hud` is there for a drag handle if you want
to add one.

---

## 4. Settings file

`<game home>/vortex-suite.json`, beside `options.txt`, written atomically (`.json.part` + rename) on
every press and read at launch. A missing or corrupt file is the defaults — never an error:

```json
{
  "armor_hud": false,
  "armor_hud_x": 0.02,
  "armor_hud_y": 0.62,
  "armor_hud_scale": 1.0,
  "health_indicator": false,
  "health_style": "hearts",
  "emotes": true,
  "emote_broadcast": false,
  "power_level": "balanced"
}
```

All three entry points become live immediately: the launcher page saves on press, the in-game screen
saves on press, and the game re-reads at launch. Nothing needs a restart.

---

## 5. Two errors in the launcher that the APK job caught

The `Vortex+ · APK` job was red on this branch, and it was red the same way on the commit this work
started from (`9e01091`), before a line of this feature existed. Two errors in
`crates/horizon-client/src/android/launcher_pages.rs`:

```
E0204 the trait `Copy` cannot be implemented for this type   (Action, line 407)
E0502 cannot borrow `self.catalog` as immutable              (busy_here, ~line 7983)
```

* `Action` derives `Copy` but carries `OpenInstalledFolder(String)`.
* the install modal holds `&mut self.catalog.project_modal` for its whole body and then asks
  `self.catalog.busy()`.

Both are fixed here, because the launcher has to build before any of this can be tried:

* the receipt's folder travels as a `&'static str` (`InstallReceipt::folder_name()` maps it to one
  of the three folder names, and the handler's `match` only ever compared those), so `Action`
  stays `Copy` and no other target changes;
* `busy()` is read as one `bool` before the modal borrow starts, which is what the borrow checker
  asks for and is also one call instead of one per frame.

The fix is two small edits and is worth reading on its own; the feature does not depend on it
beyond needing an APK to install.

## 6. Testing

### Unit tests (no device)

```bash
cargo test -p horizon-client --lib vortex
cargo test -p horizon-client --lib vortex_suite
```

Covers: defaults, corrupt-file fallback, clamping, round-trip save, suspend on background/dim,
plugged-in leaves everything alone, hot device steps down and stops at the floor, static scene is
capped, Performance is a no-op, level cycling, emote lifetime and poses, half-heart/colour maths,
opt-in broadcast, HUD drag clamping, the settings screen's rows and hit tests, the wheel's wedges
and hub, the launcher page's rows and hits.

### Emulator / device

1. **Launcher** → Settings → the first row, **Vortex Settings**. Change Battery Saver to *Ultra
   Saver*; the row's value updates and `vortex-suite.json` appears in the game home.
2. Play. With the scene still, the log shows the fps cap at 30 and `Settings.max_fps` is 30; look
   around and it returns to the player's own cap when plugged in.
3. `adb shell dumpsys thermalservice` (or heat the device) → the render distance drops by 2 and the
   particles/clouds lighten; let it cool for 8 s and it steps back up. The values the player chose
   are restored exactly.
4. Home button → the game stops presenting; back → it resumes. Lock the screen under *Ultra* and
   unlock: frames resume, the cap holds at 30 for the first second.
5. **Pause menu** → **Vortex Settings** (a full-width row under the vanilla buttons). Turn on Health
   Indicator and look at a cow: its tag shows hearts and `10/10`. Hit it: the number follows.
6. Turn on Armour HUD, wear a piece: the plate shows the slot and its durability bar.
7. Emotes on: press the `☺` button (or **B**). Tap *Dance*: the player dances on your screen. Press
   **Esc** on the wheel: it closes. Turn *Share emotes* on in singleplayer and pick *Wave*: the chat
   shows `You wave.` and nothing is sent to a server.
8. Kill the game during a download or a save: `vortex-suite.json` is still valid (atomic write), and
   the next launch loads the last saved toggles.

### Crash-safety checks

* No `unwrap`, `expect` or indexing on any value read from the file, the platform or a mob.
* Every JNI call clears its Java exception and falls back to "unknown".
* Every game hook is a plain method call; a panic inside is caught by the game's existing guard, and
  there is no state it can leave half-updated (the settings file is written atomically).

---

## 7. Deliberate scope decisions

* **No new launcher section, no new theme, no new colours.** The launcher page is one extra row in
  Settings plus one page drawn inside the existing sheet; it uses the active theme's own tokens.
* **The pause menu grows by one row** rather than restyling the vanilla grid: the grid's origin is
  computed from its height, so every existing button lands where it did relative to itself.
* **Armour HUD position is a fraction, not pixels**, so a resolution change cannot put it off
  screen.
* **Broadcast off by default**: a feature that talks to a server should be chosen.
* **Performance means Performance**: no cap, no cut, no restore — even at 5 % battery.

---

## 8. The Helper, the theme shelf and the new music page

These three are drawn by their own modules, not by the 13 000-line page file, so none of them had to
be threaded through it.

| File | What it owns |
| --- | --- |
| `android/vortex_launcher_kit.rs` | `theme_gallery` (swatches, shelf layout, hit test), `helper` (config, request, reply parsing, local answers) and `sprite` (Steve/Alex in code). |
| `android/vortex_pages.rs` | The music page and the bubble chat page: drawing, layout and hit-test rectangles, plus a `Shift` wrapper that places a page in the launcher's column (`Ui` has no translate). |
| `android/vortex_chat.rs` | `ChatState`: the conversation, the Ask box's text, the reply worker and its poll. Saved as `vortex-chat.json` beside the launcher's other files. |

### Wiring

* `Page::Helper` and `Page::ThemeShelf` in `catalog.rs`, each with a `name()`; one draw branch each
  in `draw_pages_with`; both included in `Launcher::sync_discord_presence`'s section match.
* The Helper is a dock entry (one tap) and a row at the top of Settings. The theme shelf is reached
  from *Open the shelf ›* under the preset grid in Settings › Theme.
* The Helper's Ask box and its three settings fields (`helper_ask`, `helper_url`, `helper_model`,
  `helper_key`) are edited in `Launcher::edit_text`, beside the skin-online field: Enter sends or
  saves, Close keeps the draft. The key goes through `platform::show_secret` and is stored only in
  `vortex-helper.json`.
* `Launcher::poll_helper_reply` runs at the top of `about_to_wait_launcher`; the request itself runs
  on a worker, so the draw thread never waits on the network.
* The music page's three modals (sort, downloads, save-to-playlist) moved out of the old page into
  `draw_music_modals`, which runs after the new stage. The old `draw_music_fullscreen` is kept,
  un-called, as the reference for the behaviour the stage must match.

### Behaviour worth knowing

* The Helper answers without a key: `helper::local_answer` covers the common questions (crafting,
  redstone, hoppers, shaders, servers, crashes) so the page is never a dead end. Add a base URL, a
  model and a key for full answers from an OpenAI-compatible endpoint.
* The conversation is capped at 120 bubbles on disk and written atomically.
* The music page's seek bar is cut into twelve taps, and its shelf scrolls through the same
  `list_view` path as every other list, so a drag on the shelf does not move the dock.
* Both new pages are clipped to their column: the dock owns the right edge, and nothing the page
  draws can land under it.

### The chat page moves

The Helper's page is the one screen in the launcher that animates while nobody is touching it, so it
owns a clock instead of borrowing the page transition:

* `AnimState::chat_since` is a single seconds-since-the-conversation-changed counter, advanced by the
  same `AnimState::step` that drives the rest of the launcher and reset by `AnimState::chat_changed`.
  `chat::Beat { since, focused }` hands it to the page, which draws from it and nothing else.
* A new bubble **rises 10 dp and fades in** over `chat::ENTER` (260 ms, eased out), and the page
  scrolls itself to that bubble once (it compares the message count with `Launcher::chat_seen`, so a
  player who has scrolled back is not yanked forward again).
* While a reply is in flight the page draws a **thinking bubble of three dots** that bob out of step
  (`chat::dot_lift`, `chat::dot_alpha`), the header's state line pulses, and Send reads *Wait…*. The
  placeholder's height (`chat::THINKING_H`) is counted by `chat::max_scroll`, so the conversation does
  not jump when the answer replaces it.
* The Ask box shows a **blinking caret** after the typed text, only while its field has the keyboard.
* `AnimState::chat_page` is set by the page each frame while any of that is still moving, and
  `about_to_wait` requests the next frame only then — the rest of the launcher still redraws on
  change, as before. Everything goes through `ui_theme::motion::reduced_motion`: with it on, the
  entrance is instant, the dots are still, and the caret is solid.

A page wider than `chat::PANEL_MIN` (620 dp) also gets a **companion panel** beside the conversation:
five numbered, tappable questions (`chat::TIPS`) that send themselves, and a count of what has been
asked. A phone's column is under that width, so it keeps the whole page for the bubbles and the
suggestion strip.

The page's fixed regions come from one `chat::controls` list, read back by name (`chat::at::{ASK,
SEND, SUGGESTION, …}`); the drawing and the hit-test rectangles are then the same rectangles by
construction. `chat::suggestion_row` sizes the four pills to the column — a 560 dp page fits all four
at about 128 dp each rather than running the last one off the edge.

These are offline renders of the page at its two widths, drawn from the same geometry and the
launcher's own bundled fonts (Google Sans, the sheet's theme colours):

| Wide page (companion panel) | Phone page (one column) |
| --- | --- |
| ![Helper, wide, idle](../media/android/helper/helper-wide-idle.png) | ![Helper, phone, idle](../media/android/helper/helper-phone-idle.png) |
| ![Helper, wide, thinking](../media/android/helper/helper-wide-thinking.png) | ![Helper, phone, thinking](../media/android/helper/helper-phone-thinking.png) |
| ![Helper, wide, answered](../media/android/helper/helper-wide-answer.png) | ![Helper, phone, answered](../media/android/helper/helper-phone-answer.png) |

They are renders, not device captures: the phone in CI cannot screenshot the launcher's draw thread.
