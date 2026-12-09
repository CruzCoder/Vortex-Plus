"""Source regressions for the Clients page: it opens from the rail, and a row is a tap target.

The page is a list of cards; a player should not have to find the small "Browse" button on the
In-game Clients row in Settings, nor aim at a card's 38 dp pill to open a project.
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
PAGES = ROOT / "crates/horizon-client/src/android/launcher_pages.rs"
CATALOG = ROOT / "crates/horizon-client/src/android/catalog.rs"
LAUNCHER = ROOT / "crates/horizon-client/src/android/launcher.rs"


class ClientsPageTests(unittest.TestCase):
    def test_the_rail_has_clients_between_installs_and_replays(self):
        pages = PAGES.read_text()
        nav = pages.split("let nav_pages = [", 1)[1].split("];", 1)[0]
        self.assertIn("Page::Installed,", nav)
        self.assertIn("Page::Clients,", nav)
        self.assertLess(nav.index("Page::Installed,"), nav.index("Page::Clients,"))
        self.assertLess(nav.index("Page::Clients,"), nav.index("Page::Replays,"))
        self.assertIn('Page::Clients => "Clients",', pages)

    def test_a_settings_row_is_a_tap_target_and_not_only_its_button(self):
        pages = PAGES.read_text()
        card = pages.split("fn draw_setting_card(", 1)[1].split("enum SettingControl", 1)[0]
        self.assertIn("fn action(&self) -> Option<Action>", pages)
        self.assertIn("if let Some(action) = right_control.action() {", card)
        self.assertIn("targets.push((row, action));", card)
        # The list target for a button row is the row, so the D-pad focus is on the whole card.
        self.assertIn("list_targets.push((row, action));", card)
        # A toggle keeps its actions on the switch: a row tap must not flip a setting.
        self.assertIn("SettingControl::Toggle(..)", pages)

    def test_every_mobile_client_is_listed_and_the_phone_comes_first(self):
        kit = (ROOT / "crates/horizon-client/src/client_catalog.rs").read_text()
        catalogue = kit.split("pub const ALL: [Client;", 1)[1]
        count = int(catalogue.split("]", 1)[0].strip())
        entries = catalogue.split("];", 1)[0].count("Client {")
        self.assertEqual(entries, count, "the array's length must match its entries")
        for name in ("Amethyst Android", "Zalith Launcher 2", "Fold Craft Launcher",
                     "Phoenix Mobile", "RK Client", "Vortex+ Extras", "Flarial Client",
                     "Atlas Client"):
            self.assertIn(f'name: "{name}"', catalogue)
            self.assertTrue(
                any(name in block and "android: true" in block
                    for block in catalogue.split("Client {")[1:]),
                f"{name} must be marked as an Android entry",
            )
        # The mobile block comes first, and every entry has an official page.
        self.assertLess(catalogue.index("Amethyst Android"), catalogue.index("Lunar Client"))
        # PojavLauncher is discontinued: its successor is the entry, not a dead link.
        self.assertNotIn('name: "PojavLauncher"', catalogue)
        # Feather was renamed Dawn; the card must not send players to the old name.
        self.assertNotIn('name: "Feather Client"', catalogue)
        self.assertIn('url: "https://dawn.gg"', catalogue)

    def test_the_page_opens_on_android_and_has_filters(self):
        pages = PAGES.read_text()
        self.assertIn("clients_filter: Some(true)", CATALOG.read_text())
        for label in ("All {}", "Android {}", "Desktop {}"):
            self.assertIn(f'format!("{label}", clients::count(', pages)
        self.assertIn("Action::ClientsFilter(only)", pages)
        self.assertIn("clients::rows_where(self.catalog.clients_filter)", pages)
        # A filtered row still opens the client at its place in the whole catalogue.
        self.assertIn("for (row, (index, client)) in shown.into_iter().enumerate()", pages)
        self.assertIn("Action::OpenClient(index as u8)", pages)

    def test_every_android_client_has_a_download_sheet_and_the_game_has_the_same_list(self):
        updater = (ROOT / "crates/horizon-client/src/android/updater.rs").read_text()
        builds = updater.split("pub fn client_builds(", 1)[1].split("/// Opens a client's build page", 1)[0]
        for name in ("Amethyst Android", "Zalith Launcher 2", "Fold Craft Launcher",
                     "Phoenix Mobile", "RK Client", "Flarial Client", "Atlas Client"):
            self.assertIn(f'"{name}" =>', builds)
        # The launcher's own extras ship with the app: no download for them.
        self.assertNotIn('"Vortex+ Extras" =>', builds)
        # The sheet opens only links this file holds: no caller-supplied URL gets through.
        opener = updater.split("pub fn open_client_build(", 1)[1].split("\n}", 1)[0]
        self.assertIn("build.links.iter().any(", opener)
        self.assertIn("crate::platform::open_url(url)", opener)

        # One catalogue in the library crate: the page and the hub's GUI both read it.
        lib = (ROOT / "crates/horizon-client/src/lib.rs").read_text()
        self.assertIn("pub mod client_catalog;", lib)
        kit = (ROOT / "crates/horizon-client/src/android/vortex_launcher_kit.rs").read_text()
        self.assertIn("pub use horizon_client::client_catalog::clients;", kit)

        pages = PAGES.read_text()
        self.assertIn("fn draw_client_build_sheet", pages)
        self.assertIn("Action::OpenClientBuild(", pages)
        self.assertIn("Action::OpenClientLink(", pages)
        self.assertIn("self.catalog.client_build = Some(i as usize);", pages)

        # In game: the same clients, under the skin card on the Accounts & Skins tab.
        ui = (ROOT / "crates/horizon-client/src/touch_ui.rs").read_text()
        self.assertIn("pub fn client_build_rects", ui)
        self.assertIn("crate::client_catalog::clients::count(Some(true))", ui)
        self.assertIn("OpenClientBuild(u8)", ui)
        self.assertIn('"Get a client"', ui)
        self.assertIn("client_build_height()", ui)
        game = (ROOT / "crates/horizon-client/src/game/android_input.rs").read_text()
        self.assertIn("InGameMenuAction::OpenClientBuild(index) =>", game)
        self.assertIn("crate::updater::open_client_build(", game)
        # The player is pointed at the launcher to finish the install, not left guessing.
        self.assertIn("Install it from the launcher's Clients page", game)

    def test_get_downloads_inside_the_launcher_and_hands_the_apk_to_android(self):
        updater = (ROOT / "crates/horizon-client/src/android/updater.rs").read_text()
        # A release lookup with no "is it newer" filter: a player adding a client wants the build.
        release = updater.split("pub fn client_release_apk(", 1)[1].split("/// Downloads an APK", 1)[0]
        self.assertIn('format!("https://api.github.com/repos/{repo}/releases")', release)
        self.assertIn('releases/download/{tag}/{asset_name}', release)
        self.assertNotIn("is_newer_version", release)
        # The transfer writes into the app's own storage, accepts only this repo's pages, and
        # refuses anything that is not a zip (an APK is one).
        download = updater.split("pub fn download_client_apk(", 1)[1].split("/// The last client APK", 1)[0]
        for check in ('join("client-downloads")', 'url.starts_with("https://github.com/")',
                      '&head[..2] != b"PK"', "std::fs::rename"):
            self.assertIn(check.rstrip('&'), download)
        self.assertIn("pub fn install_client_apk", updater)
        # One card's download is only ever installed from that card.
        self.assertIn("pub fn download_client_apk(client: &str", updater)
        self.assertIn("pub fn client_apk_ready() -> Option<(String, PathBuf)>", updater)
        self.assertIn('"installApk"', updater)
        # Only projects that publish APKs on GitHub can be downloaded; the rest fall back.
        # The library crate holds the table (the game reads it too); the bin crate downloads.
        catalogue = (ROOT / "crates/horizon-client/src/client_catalog.rs").read_text()
        sources = catalogue.split("pub fn apk_source(", 1)[1].split("#[cfg(test)]", 1)[0]
        for repo in ("AngelAuraMC/Amethyst-Android", "ZalithLauncher/ZalithLauncher2",
                     "FCL-Team/FoldCraftLauncher"):
            self.assertIn(repo, sources)
        self.assertNotIn("pub fn client_apk_source", updater)

        pages = PAGES.read_text()
        self.assertIn(".filter(|(owner, _)| owner == client_name)", pages)
        self.assertIn('"Download".to_owned()', pages)
        self.assertIn("Action::DownloadClient(index as u8)", pages)
        self.assertIn("Action::InstallClientApk(index as u8)", pages)
        self.assertIn('format!("Install {client_name}")', pages)

        # In game the same tap starts the transfer, and the row shows its progress.
        ui = (ROOT / "crates/horizon-client/src/touch_ui.rs").read_text()
        # lib crate: `crate::`, never `horizon_client::` (that only resolves in the bin crate).
        self.assertIn('crate::client_catalog::clients::client_transfer_state()', ui)
        game = (ROOT / "crates/horizon-client/src/game/android_input.rs").read_text()
        self.assertIn("crate::updater::download_client_apk(", game)

        manifest = (ROOT / "packaging/android/AndroidManifest.xml").read_text()
        provider = (ROOT / "packaging/android/java/dev/horizon/android/ClientDownloadProvider.java").read_text()
        activity = (ROOT / "packaging/android/java/dev/horizon/android/HorizonActivity.java").read_text()
        # One install permission, for this one hand-off; Android's dialog is still the gate,
        # and "Install unknown apps" is the player's own switch.
        self.assertEqual(manifest.count("REQUEST_INSTALL_PACKAGES"), 1)
        self.assertIn("canRequestPackageInstalls", activity)
        self.assertIn("ACTION_MANAGE_UNKNOWN_APP_SOURCES", activity)
        self.assertIn("ClientDownloadProvider", manifest)
        self.assertIn("static boolean installApk(", activity)
        self.assertIn("FLAG_GRANT_READ_URI_PERMISSION", activity)
        # The public-tree gate knows this file is our own Java, not recovered game code.
        tree = (ROOT / "tools/check_public_tree.py").read_text()
        self.assertIn("ANDROID_CLIENT_DOWNLOAD_PROVIDER = \"packaging/android/java/dev/horizon/android/ClientDownloadProvider.java\"", tree)

    def test_back_returns_where_the_clients_page_was_opened(self):
        self.assertIn("pub clients_return_page: Page,", CATALOG.read_text())
        pages = PAGES.read_text()
        self.assertIn("self.catalog.clients_return_page = self.catalog.page;", pages)
        self.assertIn("self.catalog.page = self.catalog.clients_return_page;", LAUNCHER.read_text())
        # The page's own Back arrow goes to the same place, not always to Play.
        self.assertIn("Action::Page(self.catalog.clients_return_page)", pages)


if __name__ == "__main__":
    unittest.main()
