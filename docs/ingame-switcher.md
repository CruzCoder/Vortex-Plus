# Vortex In Game Switcher Mod — Built by Vortex Team

The Control Hub's **Accounts** tab: who plays, changed from inside the game, without going
back to the launcher's Account page first.

![The Accounts tab](images/account-switcher.png)

## What it shows

- **One row per player**: the launcher's signed-in accounts (Microsoft and Ely.by) and the
  offline names it keeps, each with its head, its name and its provider. The one playing now
  is marked **Playing**; a tap on another row switches to it.
- **Add an offline name**: 3 to 16 letters, digits or `_`, typed on Android's own keyboard.
  The name is kept in the launcher's list and plays the next game.
- **Third-party mods**: allowed (`.jar`, `.hmod`, `.hnmod` dropped into `mods/` load as
  before) or blocked (only Vortex+ Extras and the game's own mods load). Nothing is deleted;
  the loader reads the switch before every scan, so turning it back on reloads them.
- **Import a skin**: a 64×64 PNG from Android Files. It lands in the launcher's wardrobe
  gallery and is worn by the player who plays, on the next launch.
- The credit line, **Vortex In Game Switcher Mod — Built by Vortex Team**, sits under them.

## How a switch works

1. The tab writes the choice to `accounts.json` in the launcher's data folder, in the same
   shape the launcher reads (`ingame_switcher::select` / `select_offline`).
2. It writes `horizon-switch-request.json` into the game folder (`write_request`) and, for an
   offline name, `horizon-player.txt`, which the next game reads when it is started without
   `--name`.
3. The game's closing save runs (`begin_closing_save(true)`), so the world is saved, and the
   window goes back to the launcher.
4. The launcher picks the request up in `apply_switcher_request` before it shows itself:
   `accounts.selected` or `offline_selected` is set, the profile's name follows an offline
   name, and the wardrobe hands the next game its look (`wardrobe.prepare_game`). The account
   pill, the Wardrobe and Play then already show the chosen player.

Nothing secret is written: `accounts.json` and the request hold profile names and UUIDs only;
the access token stays in the launcher's keychain and its session files.

## Where it lives

| Piece | File |
| --- | --- |
| The headless half: rows, selection, request, third-party switch | `crates/horizon-client/src/ingame_switcher.rs` |
| The tab: layout, taps, drawing | `crates/horizon-client/src/touch_ui.rs` (`hub_tab == 10`) |
| Applying it: the game | `crates/horizon-client/src/game/android_input.rs` |
| Applying it: the launcher | `crates/horizon-client/src/android/launcher.rs` |
| The mods gate | `crates/horizon-client/src/game/android_bundled.rs` |

The tab is the eleventh entry of the Control Hub's own sidebar, drawn in the hub's black and
white idiom: the launcher's UI is unchanged.

## Download

The APK that carries this tab is on the release page:
[`v1.2.0`](https://github.com/CruzCoder/Vortex-Plus/releases/tag/v1.2.0) —

| APK | For |
| --- | --- |
| [`Vortex+For64Bit.apk`](https://github.com/CruzCoder/Vortex-Plus/releases/download/v1.2.0/Vortex%2BFor64Bit.apk) | 64-bit ARM phones (most devices) |
| [`Vortex+For32Bit.apk`](https://github.com/CruzCoder/Vortex-Plus/releases/download/v1.2.0/Vortex%2BFor32Bit.apk) | 32-bit ARM phones |
| [`Vortex+Universal.apk`](https://github.com/CruzCoder/Vortex-Plus/releases/download/v1.2.0/Vortex%2BUniversal.apk) | every ABI in one file |

The newest build of `1.2.0` is the one the tag serves now (build of the branch head, `b31498d`,
which also carries the Vortex Valley background); the same version re-uploads in place, so these
links always serve the freshest APK. `SHA256SUMS.txt` on the release page matches the files
currently attached.

## Where the Clients page is

The launcher lists the other in-game clients on a full page of its own, and it is deliberately
not one of the dock's entries — the dock keeps room for the pages you open every session:

1. **Settings** — the last entry of the dock on the right.
2. **Launcher Settings** — the second card of the Settings grid.
3. **In-game Clients** — the second row of that list; its **Browse** button opens the page.

![The three taps between Settings and the Clients list](images/where-clients-live.png)

The page lists six clients for Minecraft 26.3 — Feather Client, RK Client, Lunar Client, Badlion
Client, Vortex+ Extras and Sodium / Iris — and says which of them also run on Android. Vortex+
bundles none of them: **Get** on a card opens that project's own page. The back arrow at the top
left of the page returns to Play rather than to Settings.

## Building a skin inside the game

The Control Hub's **Accounts & Skins** tab paints skins, next to the account list. Nothing is
downloaded and no website is involved: the canvas is the 64×64 PNG the wardrobe already stores,
so a skin built here and a skin imported from Files reach the game the same way, through
`<private_home>/wardrobe` and the `horizon-appearance.json` handoff the launcher writes before
every launch.

| Step | What it does |
| --- | --- |
| **Build a skin here** | Opens the painter under the switcher. |
| A base (*Blank*, *Skin*, *Cloth*, *Shirt*) | Fills whole parts at once, so a first skin is one tap rather than 4096. |
| The part grid | Twelve vanilla part faces — head (four sides), body (front, back), arms and legs. One sheet pixel is `SKIN_CELL` dp; a tap paints under the finger. |
| Twelve paints, *Brush / Eraser / Fill*, `1 / 2 / 4 px` | Paint, clear (transparent, never black), or flood one part's face. |
| *Name* | Android's own keyboard; kept to 24 characters. |
| *Stamp name* | Draws the name across the chest in a 3×5 glyph, in ink or white whichever reads. |
| *From PNG* | The same Files picker, but the PNG opens on the canvas to paint over instead of becoming the look at once. |
| *Save & wear* | Writes the skin into the gallery under the player the switcher shows, and selects it: the next launch wears it. |

The painter's head preview is the same 8×8 face the switcher's rows draw. A 64×32 skin imported
here is laid out first the way the game lays it out (`process_legacy_skin`), so painting happens
on the pixels that are actually drawn.

Files: `crates/horizon-client/src/android/skin_paint.rs` (canvas, parts, glyphs),
`crates/horizon-client/src/touch_ui.rs` (`skin_builder_rects`, the tab's painter),
`crates/horizon-client/src/game/android_input.rs` (the actions, the name field, the import),
`ingame_switcher::save_built_skin` (gallery + selection).
