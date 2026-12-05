import hashlib
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
import build_pages_site

class WebsiteTests(unittest.TestCase):
    def test_release_apk_validation(self):
        with tempfile.TemporaryDirectory() as tmp:
            apk = Path(tmp) / 'file.apk'
            with zipfile.ZipFile(apk, 'w') as archive:
                archive.writestr('AndroidManifest.xml', 'manifest')
            data = apk.read_bytes()
            metadata = {'size': len(data), 'digest': 'sha256:' + hashlib.sha256(data).hexdigest()}
            self.assertEqual(build_pages_site.verify_apk(apk, metadata), hashlib.sha256(data).hexdigest())
            with self.assertRaises(ValueError):
                build_pages_site.verify_apk(apk, {**metadata, 'digest': 'sha256:' + '0' * 64})
            with self.assertRaises(ValueError):
                build_pages_site.verify_apk(apk, {**metadata, 'size': 1})
            apk.write_text('Not an APK')
            with self.assertRaises(ValueError):
                build_pages_site.verify_apk(apk, {'size': apk.stat().st_size})

    def test_website_downloads_stay_on_site(self):
        html = (ROOT / 'website/index.html').read_text()
        js = (ROOT / 'website/assets/app.js').read_text()
        site = (ROOT / 'website/assets/site.js').read_text()
        # The buttons point at the download this site publishes; the release page is only the
        # fallback for a page opened before the first publish.
        self.assertIn('latest-release.json', js)
        self.assertIn('releases/latest', js)
        for name in build_pages_site.TARGET_NAMES.values():
            self.assertIn(name, js + site + (ROOT / 'tools/build_pages_site.py').read_text())
        self.assertNotIn('pSVVJ7PbrJ', html)

    def test_website_draws_with_the_gallery(self):
        html = (ROOT / 'website/index.html').read_text()
        # The page's screens are the gallery's own windows, not pictures of them. `screens.js` is
        # loaded by `app.js` once the bench exists, so it is named there, not in the markup.
        app = (ROOT / 'website/assets/app.js').read_text()
        for script in ('gallery/sky.js', 'gallery/frame.js', 'gallery/character.js'):
            self.assertIn(script, html)
        self.assertIn('gallery/screens.js', app)
        # And the builder carries those files, the fonts and the theme's tokens into _site.
        builder = (ROOT / 'tools/build_pages_site.py').read_text()
        for name in ('screens.js', 'sky.js', 'frame.js', 'character.js', 'gallery.css'):
            self.assertIn(f'"{name}"', builder)
        self.assertIn('horizon-theme/fonts', builder)
        self.assertIn('tokens.css', builder)

    def test_website_keeps_the_blue_scheme(self):
        css = (ROOT / 'website/assets/vortex.css').read_text()
        self.assertIn('--accent: #2f6fe0', css)
        self.assertIn('--accent-hi: #8fc0ff', css)
        # The page must not fetch a font or a picture from someone else's host.
        self.assertNotIn('fonts.googleapis.com', css)
        html = (ROOT / 'website/index.html').read_text()
        self.assertNotIn('fonts.googleapis.com', html)

    def test_website_grounds_match_the_gallery(self):
        import re
        site = (ROOT / 'website/assets/site.js').read_text()
        sky = (ROOT / 'design/night-screens/sky.js').read_text()
        painted = re.search(r'const GROUNDS = \{(.*?)\n  \};', sky, re.S).group(1)
        keys = re.findall(r'^    (\w+): \{', painted, re.M)
        for key in keys:
            self.assertIn(f'key: "{key}"', site)

if __name__ == '__main__':
    unittest.main()
