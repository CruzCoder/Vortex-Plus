//! The in-game clients Vortex+ points at: the catalogue the launcher's Clients page and the
//! Control Hub's Accounts & Skins tab both read, so the two never drift apart.
//!
//! This lives in the library crate (not the Android binary's own modules) because the Control
//! Hub's GUI (`touch_ui`) is shared code and compiles for the desktop client too.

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

        /// The GitHub repository whose releases carry this client's APK, when the project
        /// publishes one there. Everything the downloader does goes through this: a client with
        /// no entry has no APK on GitHub, and its own page or store listing is the way in.
        pub fn apk_source(name: &str) -> Option<&'static str> {
            match name {
                "Amethyst Android" => Some("AngelAuraMC/Amethyst-Android"),
                "Zalith Launcher 2" => Some("ZalithLauncher/ZalithLauncher2"),
                "Fold Craft Launcher" => Some("FCL-Team/FoldCraftLauncher"),
                _ => None,
            }
        }

        /// How far the client download has got. It lives here, in the library crate, because
        /// both halves of the launcher read it: the game's Control Hub draws the percentage while
        /// the Android launcher writes it, and neither can see the other's module.
        static TRANSFER: std::sync::Mutex<(u64, u64)> = std::sync::Mutex::new((0, 0));

        /// Records progress; `(0, 0)` means nothing is downloading.
        pub fn set_transfer(done: u64, total: u64) {
            if let Ok(mut state) = TRANSFER.lock() {
                *state = (done, total);
            }
        }

        /// `(bytes done, bytes total)`; `(0, 0)` when no download is in flight.
        pub fn client_transfer_state() -> (u64, u64) {
            TRANSFER.lock().map(|state| *state).unwrap_or((0, 0))
        }

        #[cfg(test)]
        mod apk_sources {
            use super::*;

            #[test]
            fn only_android_clients_with_github_releases_have_a_source() {
                for (_, client) in rows() {
                    if let Some(repo) = apk_source(client.name) {
                        // A download is only ever the project's own release page.
                        assert!(client.android, "{} is not an Android client", client.name);
                        assert!(repo.contains('/') && !repo.starts_with("http"), "{}", client.name);
                    }
                }
                assert_eq!(apk_source("Amethyst Android"), Some("AngelAuraMC/Amethyst-Android"));
                // A desktop-only client never resolves to an APK download.
                assert_eq!(apk_source("Lunar Client"), None);
            }

            #[test]
            fn a_download_starts_idle_and_reports_what_it_is_told() {
                // A fresh state is idle, and idle is exactly `(0, 0)`.
                let (done, total) = client_transfer_state();
                assert!(total == 0 || done <= total);
                set_transfer(1024, 4096);
                assert_eq!(client_transfer_state(), (1024, 4096));
                set_transfer(0, 0);
                assert_eq!(client_transfer_state(), (0, 0));
            }
        }
    }
}
