"""Source regressions for the launcher's performance pass.

The frame window, the Auto tiers and the rest pacing are plain Rust with their own unit tests
(`launcher_profile.rs`); these checks keep the wiring honest — that the launcher feeds the
window it measures from, that Auto can never shorten a wait, that the Winter Event's snow
really stops on the stillest tier, and that a cold start defers its decodes rather than
dropping them.
"""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text()


class PerformanceTests(unittest.TestCase):
    def test_the_launcher_measures_the_frames_it_draws(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        # One sample per drawn frame, from the pacer's own delta.
        self.assertIn("frame_window.push(self.anim.last_tick_dt * 1000.0);", pages)
        # And the tier is re-read from that window, not guessed per frame.
        self.assertIn("launcher_profile::tier_for(", pages)
        # The startup clock runs only once the launcher draws, so a slow launch cannot spend
        # the deferral before there is a page to see.
        self.assertIn("self.up_for += raw_dt;", pages)

    def test_auto_can_only_lengthen_a_rest_never_slow_a_moving_page(self):
        launcher = read("crates/horizon-client/src/android/launcher.rs")
        self.assertIn("launcher_profile::rest_ms(base, false, self.anim.tier)", launcher)
        # The moving branch still owns its 16 ms and is decided before the rest is asked for.
        self.assertIn("let frame_ms = if animating {", launcher)
        profile = read("crates/horizon-client/src/launcher_profile.rs")
        self.assertIn("if animating {\n        return base_ms.min(16);\n    }", profile)

    def test_a_held_background_no_longer_asks_for_frames_of_its_own(self):
        launcher = read("crates/horizon-client/src/android/launcher.rs")
        self.assertIn("let live_wallpaper = self.wallpaper_has_frame", launcher)
        self.assertIn("AutoTier::Full", launcher)
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        # The poster still draws; only the per-frame fetch is skipped.
        self.assertIn("&& !hold_live", pages)

    def test_the_winter_event_stops_moving_on_the_stillest_tier(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        self.assertIn("AutoTier::Still", pages)
        self.assertIn("self.anim.snow_on = moving;", pages)
        # Off still draws nothing at all, whatever the tier.
        self.assertIn("if !self.catalog.config.winter_event {\n            self.anim.snow_on = false;", pages)

    def test_a_settled_music_page_is_not_a_moving_page(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        self.assertIn("self.anim.music_settled = settled;", pages)
        self.assertIn("self.last_page == Page::Music && !self.music_settled", pages)
        # A settled page holds the glow at the top of its curve instead of animating it.
        self.assertIn("clock: if settled { 0.0 } else { self.anim.music_clock },", pages)

    def test_a_cold_start_defers_its_decodes_and_never_drops_them(self):
        launcher = read("crates/horizon-client/src/android/launcher.rs")
        self.assertIn("wallpaper_start_deferred", launcher)
        self.assertIn("self.start_wallpaper();", launcher)
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        # The GIF poll is held for the first frames by its own start clock.
        self.assertIn("fn custom_background_poll(home: &std::path::Path, first_frame: bool)", pages)
        self.assertIn("custom_background_poll(&self.home, first_frame);", pages)

    def test_the_diagnostics_page_shows_the_meter_and_the_auto_switch(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        for needle in (
            "launcher_profile::fps_text(",
            "launcher_profile::frame_text(",
            "SettingControl::Toggle(c.launcher_auto_perf, Action::ToggleAutoPerf)",
            "Some(Action::ToggleAutoPerf)",
            "Some(Action::PerfResetFrames)",
            "self.anim.frame_window.clear();",
            "let count = 10;",
        ):
            self.assertIn(needle, pages)

    def test_the_switch_is_saved_on_and_off(self):
        catalog = read("crates/horizon-client/src/android/catalog.rs")
        self.assertIn("pub launcher_auto_perf: bool", catalog)
        # On unless the player turns it off; a config written before this reads as on.
        self.assertRegex(catalog, r"pub launcher_auto_perf: bool")
        self.assertIn("launcher_auto_perf: true,", catalog)
        # The field sits in the same struct as the other launcher switches.
        block = catalog[catalog.index("pub struct Config {"):]
        block = block[: block.index("\n}")]
        self.assertIn("launcher_auto_perf", block)
        self.assertIn("winter_event", block)

    def test_the_profile_module_is_registered_and_pure(self):
        lib = read("crates/horizon-client/src/lib.rs")
        self.assertIn("pub mod launcher_profile;", lib)
        profile = read("crates/horizon-client/src/launcher_profile.rs")
        for banned in ("image::", "std::fs", "reqwest", "wgpu", "std::net"):
            self.assertNotIn(banned, profile)
        # The numbers the doc quotes have to exist.
        for needle in ("pub const SAMPLE: usize", "pub fn tier_for(", "pub fn rest_ms(",
                       "pub enum AutoTier", "pub struct FrameWindow"):
            self.assertIn(needle, profile)

    def test_the_doc_describes_both_new_rows(self):
        doc = read("docs/launcher-options.md")
        self.assertIn("Launcher frame time", doc)
        self.assertIn("Auto performance", doc)
        self.assertIn("4K frames the player has not looked at yet", doc)


if __name__ == "__main__":
    unittest.main()
