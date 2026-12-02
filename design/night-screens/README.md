# Ten screens, the Night look

A browser drawing of ten launcher screens in Horizon's Night design language
(`docs/design-system.md`, "Night"), so they can be compared, screenshotted and argued about without
a build. It is a reference, not the launcher: HTML and CSS where the launcher is GPUI.

Open `design/night-screens/index.html` over HTTP from the repository's root — `python3 -m
http.server 8080` then <http://localhost:8080/design/night-screens/> — because the page reads the
theme's tokens and fonts from where they already live:

| What | Where it comes from |
|------|---------------------|
| Colours, type steps, sizes | `crates/horizon-theme/tokens.css` (generated from `crates/horizon-theme`), linked before `gallery.css` |
| Bricolage Grotesque, its display cut, Geist Mono | `crates/horizon-theme/fonts/*.ttf` |
| Icons | `crates/horizon-theme/icons/pixel/*.svg`, inlined into `icons.js` |
| The mark | `docs/media/brand/mark.svg`, in `mark.js` |
| Vortex's block | `launcher/src/instance_art.rs` (`GRASS_V_PLUS`), in `block.js` |
| The Vortex lockup (block with VORTEX under it) | `wordmark.js`, drawn in a 5 × 5 pixel face |
| The dashboard's character | `character.js`, a skin head and body on an 8 × 12 texel grid |
| The partner banner, the loader logos | `launcher/assets/` |

Light and dark switch the tokens themselves (`Night` and `Dawn`): nothing in `gallery.css` names a
colour of its own.

## The ten

| # | Screen | In the launcher |
|---|--------|-----------------|
| 01 | Home: the instance over the sky, Play, the tabs, what Play needs | `launcher/src/home.rs`, `home_tabs.rs` |
| 02 | Getting ready: Play names the step, the bar, the five steps | `launcher/src/home.rs` |
| 03 | Worlds: Home's Worlds tab, with a backup notice and a delete in progress | `launcher/src/worlds_page.rs` |
| 04 | Multiplayer: the instance's server list, ping and Join | `launcher/src/multiplayer_page.rs` |
| 05 | Packs: resource and shader packs, switches and the drop zone | `launcher/src/packs_page.rs` |
| 06 | Mods: the browser, Modrinth and Horizon's registry behind one search | `launcher/src/mods_page.rs` |
| 07 | Instance mods: the loader's mods on one card, updates as amber pills | `launcher/src/instance_mods.rs` |
| 08 | Console: a plate of mono lines, the command field inside it | `launcher/src/console_page.rs` |
| 09 | Servers: a hosted server's state, address, players and console | `launcher/src/servers_page.rs` |
| 10 | New instance: the kind, the version list, the loader over the dimmed window | `launcher/src/instances_page.rs` (`instance_dialog`), `launcher/src/new_instance.rs` |

## Home is a dashboard, in blue

Home keeps the instance's character in the middle of the sky — an 8 × 12 texel skin head over a
body (`character.js`), the instance's name under it — and puts **Launch** at its side: a wide Play
in the page's right-hand column, with the version picker, Mods and Folder beneath it, plus the same
Play in the sidebar so it is never out of reach. The tabs (Overview, Mods, Worlds…) and what Play
needs stay underneath, beside two cards: what's new and Join a friend.

The scheme is blue now: `--night-accent` is `#2f6fe0` with `#8fc0ff` for accent text at night
(`#1d4fb0` at dawn), set in `gallery.css` on top of the theme's tokens — the night sky, the plates
and the ink are the design system's own. `preview-character.png` is the character at 2×.

## The intro

The startup clip (`packaging/android/media/intro.mp4`, 5 s, 1080p60, silent) is Vortex's: a light
from above, the block in it, then **VORTEX** and **V+ VORTEX STUDIO**, then black as the launcher
takes over. It is drawn in code by `tools/vortex_intro.py` (Pillow + imageio-ffmpeg), so the timing
and the colours are a script, not a video editor; `docs/media/volt-plus/intro.gif` is the README's
copy of it, and `intro-still-*.png` here are three frames. The same frame is drawn natively by
`Ui::draw_horizon_intro` and `Ui::wordmark` (`crates/horizon-client/src/ui_theme.rs`), with the
block and the 5 × 5 letters in `VORTEX_TILE` and `vortex_text`.

## The mark: block + VORTEX

The sidebar and the masthead show the lockup in `wordmark.js`: the grass block with **VORTEX**
under it, drawn as `rect`s on a 35 × 23 grid (the letters in a 5 × 5 pixel face, one unit apart),
so it is sharp at 16 px and holds at 1024. `HZ.vortexWordmark(size)` is the letters alone,
`HZ.vortexLockup(size)` the whole mark. `preview-vortex-mark.png` is it at 10×.

## Vortex's block

Horizon instances show a grass block with a **V+** on it in the night's ink, drawn texel by texel
rather than shipped: `launcher/src/instance_art.rs` holds the 16 × 16 tile as
`GRASS_V_PLUS`, `art::bake` turns it into an image at the window's scale, and the gallery's
`block.js` holds the same 16 rows so the sidebar, Home's hero, the instance tabs and the icon tiles
all show one icon. `preview-grass-v-plus.png` is the tile at 512 px.

## Screen 10 is live

The New instance dialog is the one screen that behaves: pick Horizon, Vanilla or Modded; Snapshots
and Old add Mojang's snapshot and old rows; the search filters them; the loader cards switch; the
name follows the kind, the loader and the version until you type one; Cancel and the close button
close it (reload to bring it back). That is `new_instance.rs`'s `default_name` and `change`, and
`instance_dialog`'s layout: an opaque plate at most 600 px wide over `page` at 80 %, 28 px padding,
the foot under a rule with Import a modpack…, Cancel and Create.

## Files

- `index.html` — the gallery's ten sections.
- `gallery.css` — the launcher window, its plates, controls and lists, on the theme's tokens.
- `frame.js` — the sky, sidebar, top bar and account chip every screen shares.
- `screens.js` — the ten screens' own content.
- `sky.js` — the night sky, painted from `launcher/src/sky.rs`'s shapes: the banded sky, the three
  cloud layers, the sliced sun, the far and near skylines, the stars.
- `icons.js` — the 34 Pixelarticons (MIT) as `<symbol>`s.
- `mark.js` — Horizon's mark, and a skin head drawn in whole pixels.
- `gallery.js` — the Night/Dawn switch.

## What it is not

Numbers, names and worlds are made up. The screens show the layout, the type and the colours the
design system asks for, and the copy the launcher's own pages use ("Getting ready…", "Move it to the
trash?", "from Modrinth"), so the words and the shape can be judged together.
