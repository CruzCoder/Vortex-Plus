"""Source regressions for launcher download UX and safe defaults."""
import hashlib
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
def read(path): return (ROOT / path).read_text()

class DownloadUpdatesTests(unittest.TestCase):
    def test_shipped_scene_is_bundled_and_default_without_network(self):
        # Vortex Valley replaces the greenhouse as the scene the app ships with. It stays at the
        # catalog's last index so an install that never picked a background keeps the current one.
        data = (ROOT / 'wallpapers/vortex-valley.mp4').read_bytes()
        self.assertEqual(len(data), 2_527_651)
        self.assertEqual(hashlib.sha256(data).hexdigest(),
                         '81435f0a5e427d894e62875c42a422fc4de2e083d847ebcd377b0ae4053bb49e')
        src = read('crates/horizon-client/src/android/wallpapers.rs')
        self.assertIn('pub const WALLPAPERS: [Wallpaper; 40] = [', src)
        self.assertIn('pub const DEFAULT_INDEX: usize = 39;', src)
        self.assertIn('wallpapers/vortex-valley.mp4', src)
        self.assertIn('include_bytes!', src)
        self.assertIn('ensure_bundled_default', src)
        self.assertIn('digest_file(&tmp, item.size)', src)
        pages = read('crates/horizon-client/src/android/launcher_pages.rs')
        self.assertIn('vortex-valley-poster.png', pages)
        # An install that never chose a background moves to the shipped one exactly once.
        catalog = read('crates/horizon-client/src/android/catalog.rs')
        self.assertIn('wallpaper_default_v2', catalog)
        self.assertIn('if untouched_background {', catalog)
        self.assertIn('effective_index(self.catalog.config.wallpaper_index)', pages)
        self.assertIn('self.start_wallpaper();', pages.split('Some(Action::ClearWallpaper)', 1)[1].split('Some(Action::OpenWallpapers)', 1)[0])

    def test_minigame_handoff_only_after_success(self):
        launcher = read('crates/horizon-client/src/android/launcher.rs')
        pages = read('crates/horizon-client/src/android/launcher_pages.rs')
        self.assertIn('Play Cross the Road', pages)
        self.assertIn('Some(Action::OpenRoadGame)', pages)
        self.assertIn('Some(Action::CloseRoadGame)', pages)
        self.assertIn('self.auto_launch_after_install = false;', pages)
        self.assertIn('if self.auto_launch_after_install', launcher)
        self.assertIn('&& self.session_worker.is_none()', launcher)
        self.assertIn('self.action(events)', launcher)
        self.assertIn('if let Err(error) = result', launcher)

    def test_install_view_shows_real_bytes_and_no_invented_metrics(self):
        pages = read('crates/horizon-client/src/android/launcher_pages.rs')
        block = pages.split('fn draw_install_view(',1)[1].split('fn draw_cross_road(',1)[0]
        # The bar, the two actions the view exposes, and the live line are all in the view.
        for v in ('pause_action', 'cancel_action', '"Resume"', '"Pause"', 'view.bytes',
                  'view.speed', 'view.eta_secs', 'view.steps', 'view.stage'):
            self.assertIn(v, block)
        # Nothing is fabricated: the old placeholder strings and the guessed total are gone, and
        # the sizes come from the source's file record.
        self.assertNotIn('55.3 * f64::from(overall)', pages)
        self.assertNotIn('Speed unavailable', pages)
        self.assertNotIn('ETA unavailable', pages)
        catalog = read('crates/horizon-client/src/android/catalog.rs')
        self.assertIn('pub downloading_total_bytes:', catalog)
        self.assertIn('pub downloading_done_bytes:', catalog)
        self.assertIn('total_bytes.store(file.size, Ordering::Relaxed);', catalog)
        self.assertIn('fn eta_secs(', catalog)

    def test_installer_has_a_card_for_each_addon_kind_and_a_done_state(self):
        pages = read('crates/horizon-client/src/android/launcher_pages.rs')
        self.assertIn('fn draw_install_done(', pages)
        self.assertIn('Action::OpenInstalledFolder(', pages)
        self.assertIn('DismissInstallReceipt', pages)
        for word in ('"Shader pack"', '"Resource pack"', '"Mod"'):
            self.assertIn(word, pages)
        # The dialog installs in place: the project modal becomes the same progress card.
        modal = pages.split('fn draw_project_modal(', 1)[1]
        self.assertIn('if busy_here {', modal)
        self.assertIn('Action::PauseCatalogDownload', modal)
        # The gallery draws the same card, so the design and the code cannot drift apart.
        screens = read('design/night-screens/screens.js')
        self.assertIn('const installCard =', screens)
        self.assertIn('Installs into ${folder}', screens)
        self.assertIn('the game reads this file', screens)
        self.assertIn('["s13", () => frame(install())],', screens)

    def test_a_download_is_usable_after_it_is_installed(self):
        catalog = read('crates/horizon-client/src/android/catalog.rs')
        # A resource pack is selected in the game's pack list, a shader pack is picked, so the
        # file the player downloaded is the file the game loads.
        self.assertIn('settings.resource_packs.push(id);', catalog)
        self.assertIn('settings.horizon.shader_pack = name;', catalog)
        # Compatibility no longer neuters every pack by default; the guard still rescues a device.
        self.assertIn('pub shader_compatibility: bool,', catalog)
        config = catalog.split('impl Default for Config {', 1)[1].split('impl Config', 1)[0]
        self.assertIn('shader_compatibility: false,', config)
        launcher = read('crates/horizon-client/src/android/launcher.rs')
        self.assertIn('catalog.config.shader_compatibility = true;', launcher)
        # A pack zipped one folder deep, or unpacked into its own folder, is still read.
        packs = read('crates/horizon-client-render/src/packs.rs')
        self.assertIn('pub fn inspect(path: &Path) -> Result<Pack, Unreadable>', packs)
        self.assertIn('single_nested_meta', packs)
        self.assertIn('fn nested_meta(zip: &Zip)', packs)

    def test_cancel_keeps_worker_until_cooperative_stop(self):
        launcher = read('crates/horizon-client/src/android/launcher.rs')
        pages = read('crates/horizon-client/src/android/launcher_pages.rs')
        installer = read('crates/horizon-client/src/official_install.rs')
        block = pages.split('Some(Action::CancelInstall) =>', 1)[1].split('Some(Action::PauseCatalogDownload)', 1)[0]
        self.assertIn('self.install_cancelled.store(true', block)
        self.assertNotIn('self.worker = None', block)
        self.assertIn('install_controlled(&home', launcher)
        self.assertIn('cancelled.load(Ordering::Relaxed)', installer)
        self.assertIn('report(InstallStage::Finalize, 0, 0)?;', installer)

    def test_foreign_layouts_are_rejected_without_writing_defaults(self):
        src = read('crates/horizon-client-render/src/touch/layout.rs')
        block = src.split('pub fn detect_and_import_preset(', 1)[1]
        self.assertLess(block.index('value.get("mControlDataList")'), block.index('Self::ensure_system_storage'))
        self.assertIn('value.get("layers")', block)
        self.assertIn('existing controls were not changed', block)

    def test_touch_key_picker_covers_the_registered_keys_and_saves_binding(self):
        options = read('crates/horizon-client-render/src/options_ui.rs')
        self.assertIn('keybinds::available_keys()', options)
        self.assertIn('touch_key_picker', options)
        self.assertIn('return self.bind_key(s, (*token).to_owned());', options)
        self.assertIn('"Next >"', options)
        self.assertIn('"< Previous"', options)
        for path in ('crates/horizon-client/src/game.rs', 'crates/horizon-client/src/game/startup_menu.rs'):
            self.assertIn('touch_key_picker', read(path))

if __name__ == '__main__': unittest.main()
