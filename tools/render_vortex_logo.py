"""Vortex+'s rainbow logo, cut from the brand sheet into every size the app needs.

The sheet (`docs/media/brand/vortex-launcher-plus.png`) is the master: the rainbow V with its plus
over the "VORTEX LAUNCHER PLUS" wordmark, painted on black. The plate is keyed out wherever the
mark sits on glass, and kept where a square icon needs an opaque tile:

* `packaging/android/res/mipmap-*/ic_launcher.png` and `drawable-nodpi/launcher_icon.png`
  — the app icon (48/128/256/512, the sheet's black plate, rounded corners);
* `packaging/android/res/drawable-nodpi/rich_presence_icon.png` — the Discord card's picture,
  the mark alone, transparent;
* `packaging/icons/hicolor/<size>/apps/horizon.png` — the desktop launcher's icon;
* `crates/horizon-client/assets/logo_mark-320.png` — what the launcher's UI draws, keyed;
* `crates/horizon-client/assets/logo_mark-160.png` — the same for a compact atlas, whose image
  band is only 192 px tall (`Cache::place_image` in `ui_theme.rs`);
* `crates/horizon-client/assets/logo_wordmark.png` — the wordmark, cropped to its letters.

The sheet is the only master: re-run this after replacing it.

    python3 tools/render_vortex_logo.py
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SHEET = ROOT / "docs/media/brand/vortex-launcher-plus.png"
ANDROID_RES = ROOT / "packaging/android/res"
HICOLOR = ROOT / "packaging/icons/hicolor"
ASSETS = ROOT / "crates/horizon-client/assets"

# The sheet's own layout: the mark ends where the wordmark's band begins (rows of ink, found from
# the sheet itself below: the two bands are separated by one empty row).
INK = 60


def ink_box(px: np.ndarray, top: int, bottom: int) -> tuple[int, int, int, int]:
    """The ink's bounding box between two rows of the sheet."""
    mask = px[top:bottom].sum(axis=2) > INK
    ys, xs = np.where(mask)
    return int(xs.min()), int(ys.min()) + top, int(xs.max()), int(ys.max()) + top


def bands(px: np.ndarray) -> tuple[int, int]:
    """The row where the mark ends and the wordmark begins: the first empty row below the mark."""
    rows = px.sum(axis=2) > INK
    first = int(np.argmax(rows.any(axis=1)))
    last = len(rows) - 1 - int(np.argmax(rows.any(axis=1)[::-1]))
    empty = [y for y in range(first, last) if not rows[y].any()]
    if not empty:
        raise SystemExit(f"{SHEET}: the sheet has no empty row between the mark and the wordmark")
    return empty[0], empty[-1] + 1


def keyed(rgb: Image.Image) -> Image.Image:
    """A crop on the sheet's black plate -> RGBA, the plate keyed to transparent.

    The sheet is antialiased against black, so `max(r, g, b)` is how much of the mark is in a
    pixel — its alpha — and the colour stays as painted.
    """
    a = np.asarray(rgb).astype(np.uint8)
    out = np.zeros((a.shape[0], a.shape[1], 4), dtype=np.uint8)
    out[..., :3] = a
    out[..., 3] = a.max(axis=2)
    return Image.fromarray(out, "RGBA")


def squared(img: Image.Image, size: int, margin: float = 0.0) -> Image.Image:
    """`img` centred on a black square of `size`: a logo slot never stretches the mark.

    `margin` keeps a share of the square empty around the ink, so the mark's glow does not touch
    the icon's edge.
    """
    side = max(img.size)
    span = round(side * (1.0 + margin * 2.0))
    canvas = Image.new("RGB", (span, span), (0, 0, 0))
    canvas.paste(img, ((span - img.width) // 2, (span - img.height) // 2))
    return canvas.resize((size, size), Image.LANCZOS)


def tile(mark: Image.Image, size: int) -> Image.Image:
    """The app icon: the mark on the sheet's black plate, its corners rounded to 22 %."""
    img = squared(mark, size, margin=0.06).convert("RGBA")
    mask = Image.new("L", (size * 4, size * 4), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, size * 4 - 1, size * 4 - 1), radius=size * 4 * 0.22, fill=255
    )
    img.putalpha(mask.resize((size, size), Image.LANCZOS))
    return img


def main() -> None:
    sheet = Image.open(SHEET).convert("RGB")
    px = np.asarray(sheet).astype(int)
    gap_start, gap_end = bands(px)

    x0, y0, x1, y1 = ink_box(px, 0, gap_start)
    mark = sheet.crop((x0, y0, x1 + 1, y1 + 1))
    x0, y0, x1, y1 = ink_box(px, gap_end, sheet.height)
    word = sheet.crop((x0, y0, x1 + 1, y1 + 1))
    print(f"sheet {sheet.size}: mark {mark.size}, wordmark {word.size} (gap rows {gap_start}-{gap_end - 1})")

    # --- the app icon: the mark on the sheet's own black plate -------------------------------
    for folder, size in (("mipmap-mdpi", 48), ("mipmap-xxhdpi", 128), ("mipmap-xxxhdpi", 256)):
        target = ANDROID_RES / folder
        target.mkdir(parents=True, exist_ok=True)
        tile(mark, size).save(target / "ic_launcher.png", optimize=True)
    tile(mark, 512).save(ANDROID_RES / "drawable-nodpi/launcher_icon.png", optimize=True)

    # --- the Discord card's picture: the mark alone, on nothing ------------------------------
    keyed(mark.resize((512, round(512 * mark.height / mark.width)), Image.LANCZOS)).save(
        ANDROID_RES / "drawable-nodpi/rich_presence_icon.png", optimize=True
    )

    # --- the desktop launcher's icons --------------------------------------------------------
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        target = HICOLOR / f"{size}x{size}" / "apps"
        target.mkdir(parents=True, exist_ok=True)
        tile(mark, size).save(target / "horizon.png", optimize=True)

    # --- what the launcher's UI draws --------------------------------------------------------
    ASSETS.mkdir(parents=True, exist_ok=True)
    # Two sizes: the atlas samples these linearly, and a compact atlas can only hold the small
    # one (its image band is 192 px tall), so the other sizes are here for those GPUs.
    for side in (320, 160):
        keyed(squared(mark, side, margin=0.04)).save(
            ASSETS / f"logo_mark-{side}.png", optimize=True
        )
    keyed(word.resize((512, round(512 * word.height / word.width)), Image.LANCZOS)).save(
        ASSETS / "logo_wordmark.png", optimize=True
    )

    for path in (
        ANDROID_RES / "drawable-nodpi/launcher_icon.png",
        ANDROID_RES / "drawable-nodpi/rich_presence_icon.png",
        ASSETS / "logo_mark-320.png",
        ASSETS / "logo_mark-160.png",
        ASSETS / "logo_wordmark.png",
    ):
        print(f"{path.relative_to(ROOT)}  {Image.open(path).size}  {path.stat().st_size // 1024} KiB")


if __name__ == "__main__":
    main()
