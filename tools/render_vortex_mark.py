#!/usr/bin/env python3
"""Vortex's V as a PNG: the brand sheet's varsity letter, for the launcher icon and the Rich
Presence art.

The same three layers the launcher draws (`varsity_left`/`varsity_right` in
crates/horizon-client/src/ui_theme.rs): the stroke around the silhouette, the white inset, then
the black letter. Used to write `packaging/android/res/drawable-nodpi/*.png`.

    python3 tools/render_vortex_mark.py            # both icons, 512 px
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "packaging/android/res/drawable-nodpi"

INK = (0x07, 0x06, 0x0B, 255)
INSET = (0xF6, 0xF6, 0xFA, 255)
STROKE = (0x8F, 0xC0, 0xFF, 255)
NIGHT = (0x12, 0x10, 0x22, 255)
DEEP = (0x0C, 0x1B, 0x3E, 255)

# The letter in its own 1000-unit box, from the brand sheet: two bars, each with the step where
# its shoulder meets the outer edge.
LEFT = [(15, 37), (429, 37), (429, 258), (371, 258), (568, 960), (372, 960), (15, 258)]
RIGHT = [(985, 37), (587, 37), (587, 258), (645, 258), (448, 960), (644, 960), (985, 258)]


def grow(mask: Image.Image, weight: float, grain: int = 2) -> Image.Image:
    for _ in range(max(1, round(weight / grain))):
        mask = mask.filter(ImageFilter.MaxFilter(grain * 2 + 1))
    return mask


def mark(size: int, ink_size: float, background, stroke=STROKE) -> Image.Image:
    img = Image.new("RGBA", (size, size), background)
    span = size * ink_size
    offset = (size - span) / 2
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    for poly in (LEFT, RIGHT):
        draw.polygon([(offset + u / 1000 * span, offset + v / 1000 * span) for u, v in poly], fill=255)
    grain = max(1, size // 256)
    outer = grow(mask, 0.022 / 0.925 * span, grain)
    inner = grow(mask, 0.026 / 0.925 * span, grain)
    img.paste(Image.new("RGBA", (size, size), stroke), (0, 0), outer)
    img.paste(Image.new("RGBA", (size, size), INSET), (0, 0), inner)
    img.paste(Image.new("RGBA", (size, size), INK), (0, 0), mask)
    return img


def main() -> None:
    mark(512, 0.80, NIGHT).save(OUT / "rich_presence_icon.png")
    mark(512, 0.88, DEEP).convert("RGB").save(OUT / "launcher_icon.png")
    print(f"wrote {OUT}/rich_presence_icon.png and launcher_icon.png")


if __name__ == "__main__":
    main()
