"""Source regressions for the Control Hub's skin builder.

The canvas, the part grid and the save path are shared code; this checks the wiring that makes
them reachable from the game, so a refactor cannot quietly drop the painter or save a skin the
launcher will never read.
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text()


class SkinBuilderTests(unittest.TestCase):
    def test_the_painter_keeps_the_vanilla_part_layout(self):
        src = read("crates/horizon-client/src/skin_paint.rs")
        # The face, the chest and a leg are the rectangles the game samples.
        for rect in ("sheet: [8, 0, 8, 8]", "sheet: [20, 16, 8, 12]", "sheet: [4, 16, 4, 12]"):
            self.assertIn(rect, src)
        self.assertIn("pub fn process_legacy_skin", read("crates/horizon-core/src/player_texture.rs"))
        self.assertIn("process_legacy_skin(w, h, &raw)", src)
        self.assertIn("pub const SKIN_CELL: f32", read("crates/horizon-client/src/touch_ui.rs"))
        # A save is a 64x64 PNG the wardrobe already validates.
        self.assertIn("crate::hud::decode_bytes(bytes)", src)
        self.assertIn("png::Encoder::new(&mut out, SKIN_W, SKIN_H)", src)

    def test_a_built_skin_saves_into_the_gallery_the_game_reads(self):
        # The hub paints in the library crate, which never names the launcher's wardrobe: the
        # game binary owns it and installs the save at startup.
        src = read("crates/horizon-client/src/android_main.rs")
        body = src.split("fn save_built_skin(", 1)[1].split("#[unsafe(no_mangle)]", 1)[0]
        for call in ("player_key(dir)", "wardrobe_dir(dir)", "Library::load(&root)",
                     "library.import(", "library.select("):
            self.assertIn(call, body)
        # No token, no account file of its own: the gallery and its selection are the contract.
        self.assertNotIn("access_token", body)
        self.assertIn("set_built_skin_saver(save_built_skin)", src)
        seam = read("crates/horizon-client/src/ingame_switcher.rs")
        self.assertIn("pub fn set_built_skin_saver", seam)
        self.assertIn("static SAVE_BUILT_SKIN", seam)

    def test_the_accounts_tab_offers_the_builder_and_the_game_answers_it(self):
        tabs = read("crates/horizon-client/src/touch_ui.rs")
        self.assertIn('(Icon::Skins, "Accounts & Skins")', tabs)
        for action in ("ToggleSkinBuilder", "SkinBuildBase", "SkinBuildColor", "SkinBuildTool",
                       "SkinBuildBrush", "SkinBuildPart", "SkinBuildStamp", "SkinBuildName",
                       "SkinBuildImport", "SkinBuildSave", "SkinBuildClose"):
            self.assertIn(action, tabs)
        self.assertIn("pub fn skin_builder_rects", tabs)
        self.assertIn("pub fn skin_builder_hit", tabs)
        self.assertIn("skin_builder_height(cw, build_y + 6.0)", tabs)

        game = read("crates/horizon-client/src/game/android_input.rs")
        self.assertIn("horizon_client::ingame_switcher::save_built_skin(", game)
        self.assertIn("fn skin_builder_open_newest", game)
        # The name is typed on Android's keyboard and cleaned like every other name.
        self.assertIn("self.pad.skin_builder_typing = true;", game)
        self.assertIn("horizon_client::skin_paint::clean_name(&canvas.name)", game)
        self.assertIn("skin_builder_typing: bool", read("crates/horizon-client/src/game/pad.rs"))

    def test_the_builder_module_is_shared_by_the_game_and_the_hub(self):
        # One module in the library crate: the Control Hub's canvas and the game binary's save
        # path must not grow two copies (the Android binary's own `android` module is separate).
        self.assertIn("pub mod skin_paint;", read("crates/horizon-client/src/lib.rs"))
        self.assertNotIn("path = \"skin_paint.rs\"", read("crates/horizon-client/src/android_main.rs"))
        self.assertNotIn("crate::android::skin_paint", read("crates/horizon-client/src/touch_ui.rs"))


if __name__ == "__main__":
    unittest.main()
