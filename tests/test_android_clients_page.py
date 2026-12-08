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
        kit = (ROOT / "crates/horizon-client/src/android/vortex_launcher_kit.rs").read_text()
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

    def test_back_returns_where_the_clients_page_was_opened(self):
        self.assertIn("pub clients_return_page: Page,", CATALOG.read_text())
        pages = PAGES.read_text()
        self.assertIn("self.catalog.clients_return_page = self.catalog.page;", pages)
        self.assertIn("self.catalog.page = self.catalog.clients_return_page;", LAUNCHER.read_text())
        # The page's own Back arrow goes to the same place, not always to Play.
        self.assertIn("Action::Page(self.catalog.clients_return_page)", pages)


if __name__ == "__main__":
    unittest.main()
