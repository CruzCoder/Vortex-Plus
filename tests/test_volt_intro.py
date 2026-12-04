"""Regression checks for the video startup and asynchronous avatar preview."""
import hashlib
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
# The release audit pins the same clip (tools/check_android_release.py, INTRO_SHA256); re-render
# with `python3 tools/vortex_intro.py` and update both.
INTRO_SHA256 = 'a086e2233d079db349b86f26f6fa1aef776602e372598ebcd1353baf8340b7a7'
def source(path):
    return (ROOT / path).read_text(encoding="utf-8")

class VoltIntroTests(unittest.TestCase):
    def test_the_intro_is_vortexs_own_and_ships_on_both_packaging_paths(self):
        video = ROOT / 'packaging/android/media/intro.mp4'
        self.assertTrue(video.exists())
        self.assertEqual(hashlib.sha256(video.read_bytes()).hexdigest(), INTRO_SHA256)
        # The intro is drawn in code (tools/vortex_intro.py) from the block and the design system,
        # so a re-render is expected to change the bytes; the old clip's hash pinned Vortex+'s.
        gradle = source('packaging/android/build.gradle')
        standalone = source('packaging/android/build_apk.py')
        self.assertIn("'media'", gradle)
        self.assertIn("noCompress += ['mp4']", gradle)
        self.assertIn('HERE / "media" / "intro.mp4"', standalone)
        self.assertIn('"-0", "mp4"', standalone)

    def test_the_intro_names_vortex_and_its_studio(self):
        tool = source('tools/vortex_intro.py')
        self.assertIn('"VORTEX"', tool)
        self.assertIn('"V+  VORTEX STUDIO"', tool)
        # The mark is Vortex's V, drawn in the tool and by the launcher's `vortex_v`.
        self.assertIn('def vortex_v(', tool)
        self.assertIn('HZ.vortexV', (ROOT / 'design/night-screens/block.js').read_text(encoding='utf-8'))
        # The launcher draws the same frame with the same block and name.
        theme = source('crates/horizon-client/src/ui_theme.rs')
        self.assertIn('"VORTEX"', theme)
        self.assertIn('"V+  VORTEX STUDIO"', theme)
        self.assertIn('const VORTEX_TILE: [u32; 256]', theme)

    def test_video_uses_separate_window_before_native_launcher(self):
        java = source('packaging/android/java/dev/horizon/android/IntroActivity.java')
        native = source('packaging/android/java/dev/horizon/android/HorizonActivity.java')
        manifest = source('packaging/android/AndroidManifest.xml')
        pages = source('crates/horizon-client/src/android/launcher_pages.rs')
        self.assertIn('extends android.app.Activity', java)
        self.assertIn('new android.view.SurfaceView(this)', java)
        self.assertIn('getAssets().openFd("intro.mp4")', java)
        self.assertIn('prepareAsync()', java)
        self.assertIn('setOnCompletionListener(mp -> openLauncher())', java)
        self.assertIn('setOnErrorListener', java)
        self.assertIn('postDelayed(watchdog, 12000)', java)
        self.assertIn('surfaceDestroyed', java)
        self.assertIn('if (prepared && player != null) player.start()', java)
        self.assertIn('new android.content.Intent(this, HorizonActivity.class)', java)
        self.assertIn('android:targetActivity="dev.horizon.android.IntroActivity"', manifest)
        self.assertNotIn('TextureView', native)
        self.assertNotIn('intro_finished()', pages)
        self.assertNotIn('ui.draw_horizon_intro(', pages)
        self.assertIn('windowSplashScreenAnimatedIcon', source('packaging/android/res/values-v31/styles.xml'))

    def test_exit_prompt_uses_product_name(self):
        pages = source('crates/horizon-client/src/android/launcher_pages.rs')
        self.assertIn('"Exit volt plus?"', pages)
        self.assertNotIn('"Exit Horizon Android?"', pages)

    def test_dashboard_controls_do_not_depend_on_reveal_animation(self):
        pages = source('crates/horizon-client/src/android/launcher_pages.rs')
        draw = pages.split('fn draw_pages_with(', 1)[1].split('fn draw_compiler_page(', 1)[0]
        self.assertIn('let reveal: f32 = 1.0;', draw)
        self.assertIn('self.anim.reveal_start = None;', draw)
        self.assertNotIn('self.anim.trigger_page_transition();', draw)
        self.assertIn('Action::Play', draw)
        self.assertIn('let from = [scene_mid - scene_from_w * 0.5', draw)

    def test_touch_coalesces_cpu_work_and_invalidates_old_appearance(self):
        wardrobe = source('crates/horizon-client/src/android/wardrobe.rs')
        gesture = wardrobe.split('pub fn gesture(', 1)[1].split('    pub fn draw(', 1)[0]
        self.assertIn('self.queue_camera_render();', gesture)
        self.assertNotIn('self.preview();', gesture)
        self.assertIn('std::thread::spawn(move ||', wardrobe)
        self.assertIn('self.render_pending = true;\n        self.start_camera_render();', wardrobe)
        self.assertIn('if !self.render_pending || self.render_worker.busy()', wardrobe)
        self.assertIn('generation == self.appearance_generation', wardrobe)
        self.assertIn('self.poll_camera_render();', wardrobe)

if __name__ == '__main__':
    unittest.main()
