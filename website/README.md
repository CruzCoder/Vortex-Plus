# The website

`index.html` is the page GitHub Pages serves: Vortex's front door, at
<https://cruzzcoder.github.io/Vortex-Plus/> once `pages.yml` has published it.

It is not a mockup. The screens it shows are drawn by the gallery's own code
(`design/night-screens/`), placed in the page's frames by `assets/app.js`, and the sky behind the
page is `sky.js`. The palette is the same blue as the launcher (`#2f6fe0`, `#8fc0ff` on dark), and
the type is the theme's own cuts — no font host, no image of a screen that does not exist.

## What is where

| File | What it is |
|------|------------|
| `index.html` | The page: hero, the dashboard, the screens, the grounds, the features, Play's five steps, downloads, the opening, questions, community, footer |
| `assets/site.js` | Everything the page shows, as data: the release fallback, the eleven grounds, the eleven screens, the features, the steps, the questions |
| `assets/app.js` | Places the gallery's windows in the frames (cloning each, scaling 1180 × 720 down), the screen viewer, the ground picker, the release lookup, the copy button |
| `assets/vortex.css` | The page's own look, on the theme's tokens |
| `assets/media/` | The intro, as a GIF and as the MP4 the app ships — put here by `build_pages_site.py` |
| `gallery/` | `screens.js`, `sky.js`, `frame.js`, the mark, the block, the fonts and the gallery's CSS, copied by `build_pages_site.py` so the page draws with the same code the gallery does |

The page has no build step of its own. `tools/build_pages_site.py` assembles `_site`:

```sh
GH_TOKEN=… python3 tools/build_pages_site.py --repo CruzCoder/Vortex-Plus
```

which copies this folder, brings the gallery and the fonts across, downloads the three signed APKs
into `downloads/`, and writes `latest-release.json` with their sizes and SHA-256s. The page reads
that file; if it is missing (opened from disk, or before the first publish) it falls back to
`assets/site.js`'s numbers and sends the download buttons to the release page instead.

## The screenshots

There is no browser in this repository's toolchain, so the page does not ship photographs of a
phone. It draws the real windows at 1180 × 720 and scales them into a phone-shaped frame (9:16) and
into wide frames — the same pixels the gallery shows, so a design change is one commit, not a new
set of PNGs.
