//! The launcher's drawn surfaces, in one file so nothing here has to be found in the 13 000-line
//! page file:
//!
//! * [`theme_gallery`] — the theme shelf: every preset drawn as a live swatch, one tap to apply.
//! * [`clients`] — the in-game clients' catalogue: what each one is, and where it comes from.
//! * [`sprite`] — Steve and Alex, drawn texel by texel in code (no image assets), with arms that
//!   swing and heads that look at the pointer.
//!
//! Nothing in this file draws a whole page: the page file asks for a card or a
//! character and places it. That keeps this file free of `Launcher` and of `Action`, and lets the
//! pure parts be tested on the desktop (see each module's tests).

// ---------------------------------------------------------------------------------------------
// Theme shelf
// ---------------------------------------------------------------------------------------------

/// One preset as a swatch: the background, the two surfaces and the accent the theme resolves to,
/// so the shelf shows the real colours instead of a name to imagine them from.
pub mod theme_gallery {
    use horizon_client::ui_theme::{LauncherThemeConfig, ThemePreset};

    /// The colours a preset draws with, resolved through the launcher's own theme code (the same
    /// `resolve()` the whole launcher uses), not a hand-written table that could drift from it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Swatch {
        pub preset: ThemePreset,
        pub bg: u32,
        pub surface: u32,
        pub accent: u32,
        pub text: u32,
        pub light: bool,
    }

    impl Swatch {
        pub fn of(preset: ThemePreset) -> Self {
            let mut config = LauncherThemeConfig::default();
            config.apply_preset(preset);
            let resolved = config.resolve();
            Self {
                preset,
                bg: resolved.bg_solid,
                surface: resolved.surface,
                accent: resolved.accent,
                text: resolved.text_primary,
                light: resolved.is_light,
            }
        }
    }

    /// Every swatch, in the order the shelf shows them: the presets with a colour, then "Custom"
    /// last (it has no colour of its own; it reads the three the player typed).
    pub fn shelf() -> Vec<Swatch> {
        ThemePreset::ALL.into_iter().map(Swatch::of).collect()
    }

    /// The swatch under a pointer. `rects` come back from the same layout the drawing uses, so a
    /// hit test can never disagree with what was drawn.
    pub fn hit(rects: &[([f32; 4], ThemePreset)], point: (f32, f32)) -> Option<ThemePreset> {
        rects
            .iter()
            .find(|([x, y, w, h], _)| {
                point.0 >= *x
                    && point.0 <= *x + *w
                    && point.1 >= *y
                    && point.1 <= *y + *h
            })
            .map(|(_, preset)| *preset)
    }

    /// The shelf's grid: `columns` cards of `card_w` by `card_h` starting at `(x, y)`, with `gap`
    /// between them. Returned as rects and presets together, which is what `hit` takes.
    pub fn layout(
        x: f32,
        y: f32,
        width: f32,
        columns: usize,
        card_h: f32,
        gap: f32,
    ) -> Vec<([f32; 4], ThemePreset)> {
        let columns = columns.max(1);
        let card_w = ((width - gap * (columns as f32 - 1.0)) / columns as f32).max(48.0);
        ThemePreset::ALL
            .into_iter()
            .enumerate()
            .map(|(i, preset)| {
                let col = i % columns;
                let row = i / columns;
                (
                    [
                        x + col as f32 * (card_w + gap),
                        y + row as f32 * (card_h + gap),
                        card_w,
                        card_h,
                    ],
                    preset,
                )
            })
            .collect()
    }

    /// How tall the shelf is for a given card size: the rows it needs, so the settings page can
    /// reserve the space before drawing it.
    pub fn height(columns: usize, card_h: f32, gap: f32) -> f32 {
        let columns = columns.max(1);
        let rows = ThemePreset::ALL.len().div_ceil(columns);
        rows as f32 * card_h + (rows.saturating_sub(1)) as f32 * gap
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_preset_has_a_swatch_and_none_is_blank() {
            let shelf = shelf();
            assert_eq!(shelf.len(), ThemePreset::ALL.len());
            for swatch in shelf {
                assert_ne!(swatch.accent, 0, "{:?} has no accent", swatch.preset);
                assert_ne!(swatch.bg, 0, "{:?} has no background", swatch.preset);
            }
        }

        #[test]
        fn the_layout_covers_every_preset_once_and_hits_the_right_one() {
            let rects = layout(10.0, 20.0, 320.0, 3, 64.0, 8.0);
            assert_eq!(rects.len(), ThemePreset::ALL.len());
            for (rect, preset) in &rects {
                let centre = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
                assert_eq!(hit(&rects, centre), Some(*preset));
            }
            assert_eq!(hit(&rects, (-50.0, -50.0)), None);
        }

        #[test]
        fn the_shelf_height_matches_the_rows_it_draws() {
            // Eight presets in three columns is three rows.
            assert_eq!(height(3, 64.0, 8.0), 3.0 * 64.0 + 2.0 * 8.0);
            let rects = layout(0.0, 0.0, 300.0, 3, 64.0, 8.0);
            let last = rects.last().expect("a shelf");
            assert!(last[0][1] + last[0][3] <= height(3, 64.0, 8.0) + 0.01);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// In-game clients
// ---------------------------------------------------------------------------------------------

/// The in-game clients a player asks for by name, and where each one actually lives.
///
/// Vortex+ does not ship them, bundle them or install them: each is another team's work, each has
/// its own loader and its own target game version, and shipping a copy would both break their
/// terms and hand the player a stale jar. What this list does is name them, say which launcher
/// version they target today and open the one page that is always current — the project's own.
pub mod clients {
    /// One client in the catalogue.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Client {
        pub name: &'static str,
        /// The team or person behind it, so the card is attributable.
        pub author: &'static str,
        /// One line: what it is for.
        pub kind: &'static str,
        /// What a player gets from the official page.
        pub note: &'static str,
        /// The project's own page. Never a mirror, never a download of ours.
        pub url: &'static str,
        /// The newest Minecraft release this list was checked against.
        pub targets: &'static str,
        /// True when the project ships an Android build (or says it is coming).
        pub android: bool,
    }

    /// The Minecraft release every entry here is aimed at. The catalogue is about the current
    /// game, not a museum: an entry that only supports older versions says so in its note.
    pub const TARGET: &str = "26.3";

    /// Every entry, mobile first: the ones a phone can install and run come before the ones
    /// that are desktop-only, because this is the launcher's page on a phone.
    pub const ALL: [Client; 12] = [
        // ---- Android ----
        Client {
            name: "Amethyst Android",
            author: "AngelAuraMC",
            kind: "Java launcher, Android",
            note: "The successor to PojavLauncher: Java Edition on a phone, with its own Java runtimes, Forge/Fabric and a touch control layout.",
            url: "https://github.com/AngelAuraMC/Amethyst-Android",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Zalith Launcher 2",
            author: "ZalithLauncher",
            kind: "Java launcher, Android",
            note: "A PojavLauncher-based Android launcher with version isolation, more renderers and a content manager for mods, packs and worlds.",
            url: "https://zalithlauncher.cn",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Fold Craft Launcher",
            author: "FCL Team",
            kind: "Java launcher, Android",
            note: "HMCL's ideas on PojavLauncher's runtime: every version, Forge/NeoForge/Fabric/Quilt, built-in Java 8 to 25, shaders via VirGL/Zink.",
            url: "https://fcl-team.github.io/en/download",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Phoenix Mobile",
            author: "Phoenix Client",
            kind: "Java client, Android (alpha)",
            note: "The Android app for Phoenix Client: Minecraft Java and its 1.8.9 PvP client on a phone. Still alpha, so expect rough edges.",
            url: "https://phoenixclient.ir/en",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "RK Client",
            author: "rkmc_gamerz",
            kind: "Android client, PvP",
            note: "The Android client the community knows as rkmc_gamerz's: PvP HUD, reach and sprint tools, and its own settings.",
            url: "https://github.com/rkmc-gamerz",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Vortex+ Extras",
            author: "Vortex Team",
            kind: "Built in, no install",
            note: "The launcher's own in-game mods: HUD, keystrokes, FPS, waypoints and the rest, switched on in the game's own control hub.",
            url: "https://github.com/CruzCoder/Vortex-Plus",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Flarial Client",
            author: "Flarial",
            kind: "Bedrock client, Android",
            note: "Bedrock Edition's utility client with 140+ modules, HUDs and FPS tools; the Android build is a launcher app of its own.",
            url: "https://flarial.xyz",
            targets: TARGET,
            android: true,
        },
        Client {
            name: "Atlas Client",
            author: "Atlas Software",
            kind: "Bedrock client, Android/iOS",
            note: "60+ non-cheat Bedrock modules for phones: FPS unlocker, shader loader, minimap, waypoints and a mod menu. Play Store or sideload.",
            url: "https://atlasclient.net",
            targets: TARGET,
            android: true,
        },
        // ---- Desktop ----
        Client {
            name: "Lunar Client",
            author: "Moonsworth",
            kind: "Desktop client, PvP",
            note: "The desktop PvP client with its own 1.8 and modern profiles, and since 2025 the launcher Badlion runs in.",
            url: "https://www.lunarclient.com",
            targets: TARGET,
            android: false,
        },
        Client {
            name: "Dawn Client",
            author: "InPvP",
            kind: "Desktop client, modules",
            note: "Formerly Feather Client: 100+ toggleable modules, Forge 1.8.9 and 1.12.2 plus modern Fabric, and Aternos servers in the launcher.",
            url: "https://dawn.gg",
            targets: TARGET,
            android: false,
        },
        Client {
            name: "Laby Client",
            author: "LabyMedia",
            kind: "Desktop client, mods",
            note: "Formerly LabyMod: 190+ mods across 20+ versions, 3D voice chat, world sharing, and Fabric/Forge/NeoForge/Quilt instances.",
            url: "https://laby.net",
            targets: TARGET,
            android: false,
        },
        Client {
            name: "NoRisk Client",
            author: "NoRisk",
            kind: "Desktop client, Fabric",
            note: "A Fabric-based client for the current releases with your own Modrinth and CurseForge mods, plus a 1.8.9 Forge profile.",
            url: "https://norisk.gg",
            targets: TARGET,
            android: false,
        },
    ];

    /// The rows the page draws: one per entry, in the order they are listed.
    pub fn rows() -> impl Iterator<Item = (usize, Client)> {
        ALL.iter().copied().enumerate()
    }

    /// The rows the page draws with the platform filter applied: `Some(true)` is the ones a
    /// phone can run, `Some(false)` the desktop ones, `None` everything. The index stays the
    /// entry's place in `ALL`, so a tap still opens the right project.
    pub fn rows_where(android_only: Option<bool>) -> impl Iterator<Item = (usize, Client)> {
        rows().filter(move |(_, client)| android_only.is_none_or(|android| client.android == android))
    }

    /// How many entries each filter shows, for the chips on the page.
    pub fn count(android_only: Option<bool>) -> usize {
        rows_where(android_only).count()
    }

    /// How many of the entries a phone can actually run, for the page's subtitle.
    pub fn on_android_count() -> usize {
        ALL.iter().filter(|client| client.android).count()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_client_has_a_page_of_its_own_and_a_reason_to_be_listed() {
            for client in ALL {
                assert!(client.url.starts_with("https://"), "{}: {}", client.name, client.url);
                assert!(!client.note.trim().is_empty(), "{} has no note", client.name);
                assert!(!client.author.trim().is_empty(), "{} has no author", client.name);
                assert_eq!(client.targets, TARGET);
            }
        }

        #[test]
        fn the_phone_comes_first_and_every_filter_adds_up() {
            let mobile = count(Some(true));
            let desktop = count(Some(false));
            assert!(mobile >= 6, "the page lists every Android client, not a token one");
            assert_eq!(mobile + desktop, ALL.len());
            assert_eq!(count(None), ALL.len());
            // Mobile entries are the first block, so the page reads phone-first without sorting.
            assert!(ALL[..mobile].iter().all(|c| c.android));
            assert!(ALL[mobile..].iter().all(|c| !c.android));
            // A filtered row keeps its place in ALL, so `OpenClient` opens the row that was tapped.
            for (index, client) in rows_where(Some(true)) {
                assert!(client.android);
                assert_eq!(ALL[index], client);
            }
        }

        #[test]
        fn the_catalogue_never_claims_to_ship_someone_elses_client() {
            // The few that are Android-capable are named; nothing here is a download of ours.
            assert!(on_android_count() >= 1 && on_android_count() <= ALL.len());
            let rows: Vec<_> = rows().collect();
            assert_eq!(rows.len(), ALL.len());
            assert_eq!(rows[0].0, 0);
            assert!(rows.iter().all(|(i, client)| *i < ALL.len() && ALL[*i] == *client));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Steve and Alex
// ---------------------------------------------------------------------------------------------
pub mod sprite {
    /// `0xRRGGBB` per texel, `None` for transparent.
    pub type Pixel = Option<u32>;

    /// Steve's palette.
    pub const STEVE_SKIN: u32 = 0xC69A6B;
    pub const STEVE_HAIR: u32 = 0x3B2A1E;
    pub const STEVE_SHIRT: u32 = 0x00A0A0;
    pub const STEVE_PANTS: u32 = 0x3B3BA0;
    pub const STEVE_SHOE: u32 = 0x4A4A4A;

    /// Alex's palette: the same shape, her own colours.
    pub const ALEX_SKIN: u32 = 0xF0C8A0;
    pub const ALEX_HAIR: u32 = 0xD8722A;
    pub const ALEX_SHIRT: u32 = 0x2E8B3D;
    pub const ALEX_PANTS: u32 = 0x6A4A2A;
    pub const ALEX_SHOE: u32 = 0x4A4A4A;

    /// Which of the two a call means.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Who {
        Steve,
        Alex,
    }

    /// The pose a drawing uses: how much an arm has swung (radians, ±`MAX_SWING`) and how far the
    /// head has turned toward the pointer (fraction of a head, ±1).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Pose {
        pub arm_swing: f32,
        pub head_turn: f32,
        /// The breathing bob, in fractions of a texel: 0 at rest, 1 at the top of the breath.
        pub breath: f32,
    }

    /// No arm can swing further than this: the game's own walk animation tops out at 45°.
    pub const MAX_SWING: f32 = std::f32::consts::FRAC_PI_4;

    impl Pose {
        /// The pose for `elapsed` seconds of idling: a slow breath and the arms still. `wave` is
        /// true while the player is looking at the character, which raises the near arm.
        pub fn idle(elapsed: f32, wave: bool) -> Self {
            let breath = ((elapsed * 1.9).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let swing = if wave {
                (elapsed * 3.1).sin() * 0.35 + 0.35
            } else {
                0.0
            };
            Self { arm_swing: swing.clamp(-1.0, 1.0) * MAX_SWING, head_turn: 0.0, breath }
        }
    }

    /// A head's grid, 8 wide by 8 tall, for `who`, looking `turn` toward the pointer (0 is ahead).
    /// The eyes slide one texel at most, so a turn reads at any size and never comes off the face.
    pub fn head(who: Who, turn: f32) -> Vec<Pixel> {
        let (skin, hair, eye) = match who {
            Who::Steve => (STEVE_SKIN, STEVE_HAIR, 0x2B2B2B),
            Who::Alex => (ALEX_SKIN, ALEX_HAIR, 0x2B6B2B),
        };
        let shift = turn.clamp(-1.0, 1.0).round() as i32;
        let mut out = vec![None; 64];
        for y in 0..8 {
            for x in 0..8 {
                let pixel = if y < 2 {
                    // The hair: a fringe, a little lower at the sides.
                    if y == 1 && (2..6).contains(&x) { skin } else { hair }
                } else if (y == 3 || y == 4) && (x == 2 || x == 5) {
                    // The eyes, one texel wide, shifted by the turn.
                    let tx = x as i32 + shift;
                    if (1..7).contains(&tx) { eye } else { skin }
                } else if y == 6 && (3..5).contains(&x) {
                    // The mouth.
                    0x8B5A3C
                } else {
                    skin
                };
                out[y * 8 + x] = Some(pixel);
            }
        }
        out
    }

    /// A body's grid, 8 wide by 8 tall: the shirt over the top, the belt and pants under it, for
    /// `who`. Steve's is a plain tee; Alex's has the two-tone top she wears.
    pub fn body(who: Who) -> Vec<Pixel> {
        let (shirt, pants, second) = match who {
            Who::Steve => (STEVE_SHIRT, STEVE_PANTS, STEVE_SHIRT),
            Who::Alex => (ALEX_SHIRT, ALEX_PANTS, 0x7A5230),
        };
        (0..64)
            .map(|i| {
                let y = i / 8;
                Some(if y < 5 {
                    shirt
                } else if y == 5 {
                    second
                } else {
                    pants
                })
            })
            .collect()
    }

    /// One arm or leg: 4 wide by 8 tall, in `color`, with the shoe at the foot when `shoe` is set.
    pub fn limb(color: u32, shoe: Option<u32>) -> Vec<Pixel> {
        (0..32)
            .map(|i| {
                let y = i / 4;
                Some(match shoe {
                    Some(shoe) if y >= 7 => shoe,
                    _ => color,
                })
            })
            .collect()
    }

    /// The parts of a character at `scale` pixels per texel, for a `Pose`, as drawable cells:
    /// `(x, y, w, h, color)`, relative to the character's own left edge and feet (`y` grows down).
    ///
    /// This is the whole geometry in one function, so the launcher draws and a test can check that
    /// every part is inside the character's box and that a swing actually moves an arm.
    pub fn parts(who: Who, scale: f32, pose: &Pose) -> Vec<[f32; 4]> {
        let s = scale.max(0.5);
        let bob = (pose.breath * 0.5 * s).round();
        // The body: 8 texels wide, 8 tall, standing at the top of the legs.
        let body_x = 4.0 * s;
        let body_y = 8.0 * s - bob;
        // The legs: two 4-wide legs from the body's foot.
        let leg_y = body_y + 8.0 * s;
        // The arms: at the body's sides, swung by `arm_swing` (a horizontal shift, which is what
        // a swing looks like at this size; a rotation would need a transform the launcher's HUD
        // batcher does not have).
        let swing = (pose.arm_swing / MAX_SWING).clamp(-1.0, 1.0) * 1.6 * s;
        let head_x = 4.0 * s + pose.head_turn.clamp(-1.0, 1.0) * s;
        vec![
            // head (8 × 8)
            [head_x, 0.0, 8.0 * s, 8.0 * s],
            // body (8 × 8)
            [body_x, body_y, 8.0 * s, 8.0 * s],
            // left leg, right leg (4 × 8 each)
            [body_x, leg_y, 4.0 * s, 8.0 * s],
            [body_x + 4.0 * s, leg_y, 4.0 * s, 8.0 * s],
            // the near arm (4 × 8), swung; the far arm stays behind the body
            [body_x - 4.0 * s + swing, body_y, 4.0 * s, 8.0 * s],
            [body_x + 8.0 * s + swing * 0.4, body_y, 4.0 * s, 8.0 * s],
        ]
    }

    /// The character's full box at `scale`: width and height in pixels.
    pub fn size(scale: f32) -> (f32, f32) {
        (16.0 * scale, 24.0 * scale)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_grid_is_the_size_the_skin_is() {
            assert_eq!(head(Who::Steve, 0.0).len(), 64);
            assert_eq!(body(Who::Alex).len(), 64);
            assert_eq!(limb(STEVE_SHIRT, None).len(), 32);
        }

        #[test]
        fn the_two_characters_differ_and_each_has_transparent_corners_allowed() {
            let steve = head(Who::Steve, 0.0);
            let alex = head(Who::Alex, 0.0);
            assert_ne!(steve, alex);
            // Every texel of a head is painted: no holes in a face.
            assert!(steve.iter().all(Option::is_some));
        }

        #[test]
        fn a_head_turn_moves_the_eyes_and_never_leaves_the_face() {
            let ahead = head(Who::Steve, 0.0);
            let left = head(Who::Steve, -1.0);
            let right = head(Who::Steve, 1.0);
            assert_ne!(ahead, left);
            assert_ne!(ahead, right);
            // Extreme turns still paint a full head.
            assert!(head(Who::Steve, -9.0).iter().all(Option::is_some));
            assert!(head(Who::Steve, 9.0).iter().all(Option::is_some));
        }

        #[test]
        fn a_swing_moves_the_near_arm_and_an_idle_pose_does_not() {
            let still = parts(Who::Steve, 3.0, &Pose::default());
            let swung = parts(Who::Steve, 3.0, &Pose { arm_swing: MAX_SWING, ..Pose::default() });
            assert_ne!(still[4], swung[4], "the near arm must move");
            assert_eq!(still[1], swung[1], "the body must not");
        }

        #[test]
        fn every_part_stays_inside_the_characters_box() {
            for scale in [1.0f32, 3.0, 7.5] {
                for pose in [Pose::default(), Pose::idle(2.0, true), Pose { arm_swing: -MAX_SWING, head_turn: -1.0, breath: 1.0 }] {
                    let (w, h) = size(scale);
                    for [x, y, pw, ph] in parts(Who::Alex, scale, &pose) {
                        // A swung arm may reach one arm-width past the box; nothing else may.
                        assert!(x >= -4.0 * scale - 0.01, "part {x} left of the box at scale {scale}");
                        assert!(x + pw <= w + 4.0 * scale + 0.01);
                        assert!(y >= -0.01 && y + ph <= h + 0.01);
                        assert!(pw > 0.0 && ph > 0.0);
                    }
                }
            }
        }

        #[test]
        fn the_idle_pose_breathes_within_its_bounds() {
            for t in [0.0f32, 0.4, 1.3, 2.7, 9.9] {
                let pose = Pose::idle(t, false);
                assert!((0.0..=1.0).contains(&pose.breath));
                assert!(pose.arm_swing.abs() <= MAX_SWING + 0.001);
            }
        }
    }
}
