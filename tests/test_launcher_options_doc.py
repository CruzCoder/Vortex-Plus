"""The options reference stays true to the app.

``docs/launcher-options.md`` is the one place a player (or a reviewer) can read what every
option does without opening the launcher. It must name the pages, cards and switches that
actually exist, and it must not quietly start documenting features that were removed.
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
DOC = ROOT / "docs/launcher-options.md"
PAGES = ROOT / "crates/horizon-client/src/android/launcher_pages.rs"
CATALOG = ROOT / "crates/horizon-client/src/android/catalog.rs"
HUB = ROOT / "crates/horizon-client/src/touch_ui.rs"


class LauncherOptionsDocTests(unittest.TestCase):
    def setUp(self):
        self.doc = DOC.read_text()

    def test_every_settings_card_is_documented(self):
        catalog = CATALOG.read_text()
        titles = catalog.split("pub fn title(self)", 1)[1].split("}", 1)[0]
        titles = [t.split('"')[1] for t in titles.splitlines() if '=> "' in t]
        self.assertGreaterEqual(len(titles), 9)
        for title in titles:
            if title == "Settings":
                continue
            self.assertIn(title, self.doc, f"the {title} card is missing from the reference")

    def test_the_dock_and_the_hub_tabs_match_the_source(self):
        pages = PAGES.read_text()
        dock = pages.split("let nav_pages = [", 1)[1].split("];", 1)[0]
        for page in ("Play", "Worlds", "Mods", "Packs", "Installed", "Clients", "Replays",
                     "Skins", "Settings"):
            self.assertIn(page, dock, f"{page} left the dock")
        hub = HUB.read_text()
        tabs = hub.split("let tabs: [(Icon, &str); 11] = [", 1)[1].split("];", 1)[0]
        for label in ("Recommended", "Controls", "Aiming", "Buttons", "Advanced", "Record",
                      "Replay", "Overlay", "Music", "Vortex+ Extras", "Accounts & Skins"):
            self.assertIn(label, tabs)
            self.assertIn(label, self.doc, f"the {label} tab is missing from the reference")

    def test_the_documented_options_are_real_switches(self):
        pages = PAGES.read_text()
        for label in ("Super Performance Mode", "Battery Performance Mode",
                      "Max FPS Mode (Uncapped 260 FPS)", "Zero-Latency Touch Pipeline",
                      "Fast Chunk Mesh Upload Boost", "Android ADPF Performance Hints",
                      "Detailed GPU Pass Profiling", "Haptic Touch Vibration",
                      "Gyroscope Aiming", "Virtual Mouse in Touch Menus",
                      "Keep screen from turning off", "Menu Background Blur"):
            self.assertIn(label, pages, f"{label} is gone from the app")
            self.assertIn(label, self.doc, f"{label} is missing from the reference")

    def test_background_and_skin_are_named_but_not_redefined(self):
        # The reference must not become a second source of truth for the theme or the wardrobe.
        self.assertIn("## 4. Theme and skin: names only, nothing changed", self.doc)
        for banned in ("fn draw_scene", "custom_background", "horizon-appearance.json schema"):
            self.assertNotIn(banned, self.doc)


if __name__ == "__main__":
    unittest.main()
