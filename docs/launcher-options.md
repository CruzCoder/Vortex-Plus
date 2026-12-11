# Vortex+ options: everything the launcher and the in-game hub can be set to

A reference, not a tutorial: every option that exists in this build, where it lives, and what it
actually changes. It is written from the source (`android/launcher_pages.rs` for the launcher,
`touch_ui.rs` for the in-game Control Hub), so a row that is not here is not in the app.

Nothing in this document is a feature request: the background (wallpapers, themes) and skins are
listed by name only, exactly as they ship today.

---

## 1. The launcher's pages

The dock on the right edge, top to bottom:

| Page | What it holds |
| --- | --- |
| **Play** | The hero page: account pill, the scene, Play — with the name of the world it will open under it — and a **Continue** chip beside it that resumes the world written most recently, straight from Home. |
| **Worlds** | Local worlds, the world browser and the discover search. |
| **Mods** | Modrinth/CurseForge browsing, installs and the mod list. |
| **Packs** | Resource packs, with the same install flow. |
| **Studio** (Controls Studio) | Touch control layouts: import, edit, export. |
| **Shaders** | Shader packs; turning them on needs a Vulkan/GLES driver that supports them. |
| **Installs** | Everything installed: mods, packs, shaders, plus the file manager. |
| **Clients** | The other in-game clients, phone-first, with download links (see `docs/ingame-switcher.md`). |
| **Replays** | Recorded replays and rendered clips. |
| **Skins** | The wardrobe: the skin and cape gallery, selection per player. |
| **Settings** | The nine cards in section 2. |

Back from a page that was opened from another (Clients, Themes, Skin Online, Music) returns to
the page that opened it, not always to Play.

---

A cold start belongs to the page: the launcher draws first and only then starts the video
wallpaper's decode and the wallpaper shelf's previews, so the first second is not spent reading
4K frames the player has not looked at yet. Nothing waits on the network to open.

## 2. Settings, card by card

Settings is a grid of cards; each opens its own list. Every row below is a real control.

### 2.1 Video Settings

| Group | Option | What it does |
| --- | --- | --- |
| Display, resolution & renderer pipeline | Rendering backend (Vulkan / GLES) | Which GPU pipeline the game is launched with. |
| | Client resolution scale | Renders below the screen's pixels for speed. |
| | Display refresh rate | Preferred Android refresh rate (60 / 90 / 120 Hz). |
| | Display aspect ratio | Native fullscreen, 16:9 widescreen, 4:3 classic, square. |
| | Screen orientation | Sensor landscape, locked landscape, or portrait. |
| | Immersive fullscreen | Hides the Android navigation bars. |
| | Avoid camera cutout / notch | Insets the HUD away from punch-holes and curved edges. |
| | Keep screen from turning off | Stops the display sleeping while Vortex+ is open. |
| In-game graphics, distances & motion | Render Distance | Chunks drawn around the player. |
| | Simulation Distance | Entity and block-tick radius. |
| | Field of View (FOV) | Horizontal camera angle. |
| | Graphics Quality Preset | Fast / Fancy / Fabulous. |
| | Max Framerate Ceiling | Caps FPS to save power, or unlocks for high-refresh screens. |
| | Vertical Sync & Cloud Rendering | VSync switch; clouds cycle. |
| | Menu Background Blur | Cached blur behind inventory and pause menus. |
| | Disable In-Game Animations | Turns off animated textures, chunk fade, view bobbing, HUD motion. |

### 2.2 Launcher Settings

Grouped exactly as the page draws them:

- **Top rows** — *Vortex Settings* (opens the Vortex Settings page: battery saver, health
  indicator, emotes, armor HUD), *In-game Clients* (the Clients page), *Launcher UI scale (Phone
  DPI)*, *Disable Launcher Animations*, *Click Sound* (the soft "bubble" every launcher button
  makes; off silences the whole launcher), *Disable In-Game Animations*, *Gesture Control* (hide the
  touch HUD and play by touching the world), *Mobile Shader Compatibility*, *Enable Discord Rich
  Presence*.
- **Profiles, worker threads & storage** — *Active game profile* (each profile isolates worlds,
  mods and options), *Input host mode* (touchscreen HUD vs. physical mouse/keyboard), *Chunk
  worker thread ceiling* (Auto = Big.LITTLE safe), *Reusable RAM cache budget* (default 80 MiB),
  *Quick-join server address* (`IP:port`, connected on Play), *Open game & world folders*,
  *Screenshots directory*.
- **Theme & background** — listed only, unchanged: accent colour + background summary, five
  background sources (*Solid*, *Gradient*, *Horizon*, *Nightly*, *Custom GIF*), *UI Opacity*,
  preset themes, custom accent hex, custom solid background/card hex, gradient direction and its
  three stops, *Reset Default*, and **❄ Winter Event** (*On* / *Off*): on, snow falls over the
  launcher's background and fades out as it reaches the foot; off, the launcher keeps no snow at
  all and looks exactly as it did before the event. The switch is remembered, and with launcher
  animations turned off the snow stays where it is instead of falling. See section 4 for the full
  theme map — this document does not change any of it.
- **System** — app language/theme rows as the page draws them.

### 2.3 Theme Customization

Its own card, and the place the theme rows above point at: preset shelf (live swatches), accent
picker, background colour(s), gradient stops, and the wallpaper list. Tapping a preset applies the
whole palette at once.

### 2.4 Controls & HUD Layout (touch HUD)

| Group | Option |
| --- | --- |
| Layout studio, import & export | *Customize Controls*, *Import Custom Control from File Manager*, *Export Active Control Preset* |
| Camera look & aiming | *Sensitivity (Touch Look Speed)*, *Base in-game look sensitivity* (options.txt), *Invert Y-Axis*, *Split Touch (Aim & Look)* |
| Movement, HUD scale & ergonomics | *HUD Button Scale*, *Movement Control Scheme* (D-Pad vs thumbstick), *Joystick Active Touch Zone* (Follow Finger / Mid-Bottom Left / Right Side / Fixed), *Left-Handed HUD Mirroring*, *Toggle Sprint Mode*, *Inventory Walk Controls*, *Auto-Jump*, *Haptic Touch Vibration* |
| Virtual mouse & gyroscope | *Authoritative Virtual Mouse*, *Show V+ Overlay Button*, *Virtual Cursor Scale*, *Gyroscope Aiming*, *Gyroscope Sensitivity*, *Zalith Control Studio (experimental)* |

HUD presets offered: **MCPE (default)** — vanilla sprites, D-Pad and thumbstick; **Classic HUD** —
Java-like controls; **Custom** — multi-bind HUD, macros, pass-through; **Pro Overlay**.

### 2.5 Mouse Customization

- *Cursor Size* (50–200 %, physical pointer and virtual menu cursor)
- *Cursor Opacity* (15–100 %)
- *Mouse Look Sensitivity*
- *Virtual Mouse in Touch Menus*
- *Cursor icon* picker, and **Reset Default** back to size/opacity/sensitivity defaults.

### 2.6 Controls Studio (its own card in the Settings grid)

Reached from the Settings grid and the dock's *Studio*: import a custom control file, edit the
active layout, and switch or export presets. The HUD layout editor is the same one the Controls
card links to.

### 2.7 Experimental Stuff

Unstable switches, kept behind their own page on purpose:

| Option | What it does |
| --- | --- |
| Super Performance Mode | Aggressive chunk culling, fast clouds, minimal particles, Vulkan batching (tuned for Mali-G52 / Adreno and high-refresh screens). |
| Battery Performance Mode | 60 FPS cap, VSync on, fewer background worker wakeups. |
| Max FPS Mode (Uncapped 260 FPS) | VSync off, framerate ceiling unlocked, maximum display Hz requested. |
| Zero-Latency Touch Pipeline | Skips redundant pointer filtering for instant camera response. |
| Fast Chunk Mesh Upload Boost | Raises the per-frame GPU upload budget to 4 MiB to kill movement stutter. |
| Android ADPF Performance Hints | Sends live CPU thermal/frame hints to the Android scheduler. |
| Detailed GPU Pass Profiling | Per-pass GPU timings in diagnostic reports (small overhead). |

The page also shows which mode is live (*Super Perf Active*, *Battery Saver Active*, *Balanced
Default*) and a one-tap **Reset**.

### 2.8 Diagnostics & Logs

| Option | What it does |
| --- | --- |
| Launcher frame time | The launcher window's own redraw cost (average and slow-tail ms) and the fps it implies, measured while you look at it. Tapping it starts the measurement over. |
| Auto performance | On, the launcher reads those frames and steps its effects down only as far as this phone needs: *Full* keeps everything, *Steady* holds a live background as a still poster, *Still* also stops the snow and the theme's ambient motion so a page with nothing on it can rest. Off leaves every choice to you. |
| Inspect logs & device summary | Opens the runtime-health dialog (engine summary, shader/Vulkan check, crash logs). |
| Export diagnostic report (.zip) | Packs logs and device info into a local ZIP. |
| Record gameplay performance | JSONL frame-time and chunk-build telemetry while playing (up to 30 min). |
| Export raw performance data (.jsonl) | Shares or inspects the recording in Files. |
| World backup & file manager | Opens the worlds folder for backup or copying. |

### 2.9 Account

Microsoft / Xbox sign-in, sign-out and the current profile. (Offline names are added from the
in-game switcher, not here.)

### 2.10 About

The app lockup, the installed version, the update check/install flow, and the build's own pages.
The release downloads live at
`https://github.com/CruzCoder/Vortex-Plus/releases/latest`.

---

## 3. The in-game Control Hub (11 tabs)

Opened from the floating menu button in game. The tabs, left to right in the sidebar:

1. **Recommended** — the presets and the quick toggles.
2. **Controls** — movement scheme, button layout, scale.
3. **Aiming** — sensitivity, split touch, invert.
4. **Buttons** — per-button editing and multi-bind.
5. **Advanced** — the low-level input options.
6. **Record** — the screen recorder (needs `RECORD_AUDIO`/media-projection grants it asks for).
7. **Replay** — replays: play, delete, render.
8. **Overlay** — HUD overlays and their positions.
9. **Music** — the internet music stage: a now-playing card that breathes while a track plays,
   the seek bar and transport under it, and the shelf of songs whose cards rise in once each
   time the page opens. Each card carries a **heart**: tap it to put the song in *Favorites*
   (the filled heart), tap again to take it out. Playlists, search and downloads are the same as
   before.
10. **Vortex+ Extras** — the launcher's own in-game mods (HUD, keystrokes, FPS, waypoints, …),
    each with its own settings page.
11. **Accounts & Skins** — the Vortex In Game Switcher: the launcher's accounts and offline
    names, the third-party mods switch, the skin import, the skin builder, and *Get a client*.

Every tab's content pane scrolls; the height is computed by the tab itself, so the last control
is always reachable.

---

## 4. Theme and skin: names only, nothing changed

Listed so this document is complete, and deliberately not described further:

- **Backgrounds**: Solid, Gradient, Horizon, Nightly, Custom GIF — plus the shipped Vortex Valley
  poster as the default scene.
- **Themes**: the preset shelf in Theme Customization (applied as a whole palette).
- **Skins**: the Skins page's wardrobe (import, select per player, cape), the in-game builder, and
  the *From PNG* / *Save & wear* flow.

---

## 5. Where things are stored

| What | Where |
| --- | --- |
| Game home (options.txt, worlds, mods, packs) | `<profile>/` under the launcher's data folder, per game profile. |
| Launcher settings (theme, scale, flags) | the launcher's own config file in its data folder. |
| Wardrobe (skins and capes) | `<private_home>/wardrobe`, with the look handed to the game through `horizon-appearance.json`. |
| Vortex Settings (battery saver, emotes, armor HUD) | `vortex-suite.json` in the game home. |
| Diagnostics | the logs folder; the crash reports sit beside it. |
| Control presets | `<data>/controls/<name>.json`. |

Use **Open game & world folders**, **Screenshots directory** and **World backup & file manager** in
Launcher Settings rather than hunting for paths by hand.
