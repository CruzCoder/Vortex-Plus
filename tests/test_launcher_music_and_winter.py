"""Source regressions for the launcher's music page, its click sound and the Winter Event.

The snowfall, the music page's entrance and the two switches are plain Rust the game builds on
every push; these checks keep the wiring honest — that the page reads the switch it claims to,
that "off" really draws nothing, and that the click sound can be turned off.
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text()


class MusicAndEventTests(unittest.TestCase):
    def test_the_music_page_has_its_own_stage_and_one_control_bar(self):
        page = read("crates/horizon-client/src/android/vortex_pages.rs")
        # The now-playing stage is drawn there, with the accent as its only colour.
        self.assertIn('"NOW PLAYING"', page)
        self.assertIn("now_playing_pulse", page)
        # The cards rise in once, on the page's own clock, and are fully drawn by a third of
        # the way in — so a scroll is never fought by a card still fading.
        self.assertIn("card_enter(", page)
        self.assertIn("opened_for", page)
        self.assertIn("pub clock: f32", page)

    def test_the_launcher_repaints_while_the_stage_breathes(self):
        launcher = read("crates/horizon-client/src/android/launcher_pages.rs")
        # The music page's clocks live on the launcher's animation state, so a paused track's
        # glow still animates; they are stepped in one place.
        self.assertIn("music_clock += dt;", launcher)
        self.assertIn("self.anim.music_age = 0.0;", launcher)
        self.assertIn("opened_for: self.anim.music_age,", launcher)

    def test_the_click_sound_is_the_launcher_s_own_and_can_be_turned_off(self):
        audio = read("crates/horizon-client-render/src/audio.rs")
        self.assertIn("pub fn play_launcher_click", audio)
        self.assertIn("minecraft:block.amethyst_block.chime", audio)
        config = read("crates/horizon-client/src/android/catalog.rs")
        self.assertIn("pub click_sound: bool", config)
        self.assertIn('#[serde(default = "default_true")]\n    pub click_sound: bool', config)
        launcher = read("crates/horizon-client/src/android/launcher_pages.rs")
        # The press path asks the player's switch, never the game's own audio setting.
        self.assertIn("if self.catalog.config.click_sound {", launcher)
        self.assertIn("SettingControl::Toggle(c.click_sound, Action::ToggleClickSound)", launcher)
        # Turning it on plays it once, so the choice is audible right away.
        self.assertIn("Some(Action::ToggleClickSound)", launcher)

    def test_the_winter_event_on_draws_snow_and_off_draws_nothing(self):
        fx = read("crates/horizon-client/src/launcher_fx.rs")
        for item in ("pub struct Snow", "pub struct Flake", "pub fn step(&mut self, dt: f32)",
                     "pub fn new(width: f32, height: f32, seed: u64)", "pub fn frost("):
            self.assertIn(item, fx)
        launcher = read("crates/horizon-client/src/android/launcher_pages.rs")
        body = launcher.split("fn draw_winter_snow(", 1)[1].split("fn draw_pages_with", 1)[0]
        # The first thing "off" does is return: no frost, no flakes, no colour.
        self.assertIn("if !self.catalog.config.winter_event {", body)
        self.assertLess(body.find("if !self.catalog.config.winter_event {"),
                        body.find("Snow::frost"))
        self.assertIn("horizon_client::launcher_fx::Snow::frost", body)
        self.assertIn("snow.step(dt)", body)
        # It sits above the background and under the page.
        pages = launcher.split("fn draw_pages_with", 1)[1]
        self.assertIn("self.draw_winter_snow(&mut ui, w, full_h);", pages)

    def test_the_winter_switch_lives_in_the_theme_page_as_an_on_off_row(self):
        launcher = read("crates/horizon-client/src/android/launcher_pages.rs")
        self.assertIn('"❄ On"', launcher)
        self.assertIn('"❄ Off"', launcher)
        self.assertIn("Action::ToggleWinterEvent", launcher)
        config = read("crates/horizon-client/src/android/catalog.rs")
        # Off is the default: an install that never touches the switch is a normal launcher.
        self.assertIn("pub winter_event: bool", config)
        self.assertIn('"❄ Winter Event off: the launcher is back to normal."', launcher)

    def test_the_event_keeps_its_weather_when_animations_are_off(self):
        launcher = read("crates/horizon-client/src/android/launcher_pages.rs")
        body = launcher.split("fn draw_winter_snow(", 1)[1].split("fn draw_pages_with", 1)[0]
        # Reduced motion freezes the fall; it never hides it.
        # Motion off still freezes the fall rather than hiding it; Auto may also still it.
        self.assertIn("let moving = !horizon_client::ui_theme::motion::reduced_motion()", body)
        self.assertIn("snow.step(dt)", body)
        self.assertIn("if moving {", body)
        self.assertIn("snow_on", launcher)


if __name__ == "__main__":
    unittest.main()
