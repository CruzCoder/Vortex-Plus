"""Source regressions for the 1.2.2 features: Continue on Home, the music heart, the version.

The behaviour itself is plain Rust with its own unit tests (the music page's own `hit`/`row_targets`
tests check the heart's target); these checks keep the wiring and the release identity honest.
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text()


class ContinueOnHomeTests(unittest.TestCase):
    def test_home_offers_the_newest_world_and_names_it(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        self.assertIn("ContinueLastWorld", pages)
        self.assertIn("fn newest_world_name(&self)", pages)
        # The chip names the world Play opens, so continuing is never a guess.
        self.assertIn('format!("Play opens {name}")', pages)
        self.assertIn('"Continue"', pages)

    def test_continue_plays_through_the_same_path_as_worlds(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        start = pages.index("Some(Action::ContinueLastWorld) => {")
        arm = pages[start:start + 900]
        # Same launch route, and no silent nothing when there is no world yet.
        self.assertIn("self.pending_world = Some(folder);", arm)
        self.assertIn("self.action(events)?;", arm)
        self.assertIn("self.catalog.page = Page::Worlds;", arm)

    def test_the_newest_world_is_read_from_level_dat(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        body = pages[pages.index("fn newest_world_name(&self)"):]
        body = body[: body.index("\n    fn draw_pages_with")]
        self.assertIn('join("level.dat")', body)
        self.assertIn('join("saves")', body)


class MusicHeartTests(unittest.TestCase):
    def test_each_card_has_a_heart_target_of_its_own(self):
        page = read("crates/horizon-client/src/android/vortex_pages.rs")
        self.assertIn("pub favorite: bool", page)
        self.assertIn("Favorite(usize)", page)
        # Four targets per card, in order, and none of them overlap.
        self.assertIn("Press::Favorite(index)", page)
        self.assertIn("Press::Save(index)", page)

    def test_the_heart_writes_to_favorites_only(self):
        pages = read("crates/horizon-client/src/android/launcher_pages.rs")
        start = pages.index("Some(Action::MusicToggleFavorite(idx)) => {")
        arm = pages[start:start + 1800]
        self.assertIn('let favorites = "Favorites";', arm)
        self.assertIn("add_track_to_playlist(favorites", arm)
        self.assertIn("remove_track_from_playlist(", arm)
        # The state the heart draws comes from the same playlist.
        self.assertIn("favorite: favorites.iter().any(|id| id == &track.id),", pages)

    def test_the_heart_is_a_badge_not_a_new_icon(self):
        page = read("crates/horizon-client/src/android/vortex_pages.rs")
        self.assertIn('if row.favorite { "♥" } else { "♡" }', page)


class VersionTests(unittest.TestCase):
    def test_the_release_identity_is_1_2_2_everywhere_it_is_written(self):
        self.assertIn("versionName '1.2.2'", read("packaging/android/build.gradle"))
        self.assertIn('pub const VERSION: &str = "1.2.2";',
                      read("crates/horizon-client/src/android_main.rs"))
        self.assertIn('pub const CURRENT_VERSION: &str = "1.2.2";',
                      read("crates/horizon-client/src/android/updater.rs"))
        workflow = read(".github/workflows/vortex-plus.yml")
        self.assertIn("gh release create v1.2.2", workflow)
        self.assertIn('versionName=\'1.2.2\'', workflow)
        self.assertIn("## Vortex+ 1.2.2", workflow)
        self.assertNotIn("v1.2.0", workflow)

    def test_the_download_docs_point_at_the_new_tag(self):
        doc = read("docs/ingame-switcher.md")
        self.assertIn("releases/tag/v1.2.2", doc)
        self.assertIn("releases/download/v1.2.2/", doc)
        self.assertNotIn("v1.2.0", doc)


if __name__ == "__main__":
    unittest.main()
