#!/usr/bin/env python3
"""Draws the Vortex intro: the startup animation the launcher plays before the launcher.

5 seconds at 1920 × 1080 and 60 frames a second, the shape the old clip had (a black screen, a
light from above, a mark, then the name and the studio under it), in Vortex's mark: the grass
block with the V+ on it and VORTEX under that, the pixel face, and the design system's night
palette.

    python3 tools/vortex_intro.py                 # writes packaging/android/media/intro.mp4
    python3 tools/vortex_intro.py --out /tmp/x.mp4

Needs Pillow and imageio-ffmpeg (`pip install pillow imageio-ffmpeg`). Silent: the intro plays as
the launcher opens, before any audio is running.
"""
import argparse
import math
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
FONTS = ROOT / "crates/horizon-theme/fonts"
TILE = ROOT / "design/night-screens/block.js"

W, H, FPS, SECONDS = 1920, 1080, 60, 5.0

# The night's palette (crates/horizon-theme/src/night.rs, NIGHT).
SKY = [(0x05, 0x05, 0x0F), (0x07, 0x0D, 0x24), (0x0C, 0x1B, 0x3E),
       (0x13, 0x2C, 0x60), (0x1D, 0x45, 0x8A), (0x2F, 0x6F, 0xE0)]
INK = (0xF4, 0xF2, 0xFF)
MUTED = (0xA5, 0x9F, 0xC6)
ACCENT = (0x8F, 0xC0, 0xFF)
PAGE = (0x0E, 0x0B, 0x26)


def ease_out_cubic(t: float) -> float:
    t = min(max(t, 0.0), 1.0)
    return 1.0 - (1.0 - t) ** 3


def ease_out_quint(t: float) -> float:
    t = min(max(t, 0.0), 1.0)
    return 1.0 - (1.0 - t) ** 5


def window(t: float, start: float, length: float) -> float:
    return min(max((t - start) / length, 0.0), 1.0)


def mix(a, b, t: float):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


# The user's varsity V (the brand sheet), as geometry: two bars, each with a small step where
# its shoulder meets the outer edge, and a light keyline around the whole letter. The same
# numbers draw it in crates/horizon-client/src/ui_theme.rs (`varsity_left`/`varsity_right`) and
# in design/night-screens/block.js.
V_LEFT = [(15, 37), (429, 37), (429, 258), (371, 258), (568, 960), (372, 960), (15, 258)]
V_RIGHT = [(985, 37), (587, 37), (587, 258), (645, 258), (448, 960), (644, 960), (985, 258)]
V_BOX = 1000


def grow(mask: Image.Image, weight: float, grain: int = 1) -> Image.Image:
    """Dilate a mask by `weight` px; the square kernel is applied in whole steps of `grain`."""
    for _ in range(max(1, round(weight / grain))):
        mask = mask.filter(ImageFilter.MaxFilter(grain * 2 + 1))
    return mask


def vortex_v(side: int, scale: float = 1.0) -> Image.Image:
    """Vortex's V: the varsity letter, black inside a white inset inside a light stroke.

    The same three layers `crates/horizon-client/src/ui_theme.rs` draws, in the night's light.
    """
    pad = int(side * 0.06)
    canvas = side + pad * 2
    # The sheet's three layers: the stroke around the whole silhouette, the white inset inside
    # it, then the black letter. Each is the same silhouette grown or not, so the two bars share
    # one edge instead of showing a seam where they meet.
    weight = 0.022 / 0.925 * side
    band = 0.026 / 0.925 * side
    mask = Image.new("L", (canvas, canvas), 0)
    md = ImageDraw.Draw(mask)

    def place(points):
        return [(pad + x / V_BOX * side, pad + y / V_BOX * side) for x, y in points]

    for points in (V_LEFT, V_RIGHT):
        md.polygon(place(points), fill=255)
    image = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    stroke = (0x8F, 0xC0, 0xFF, 255)
    inset = (0xF6, 0xF6, 0xFA, 255)
    ink = (0x07, 0x06, 0x0B, 255)
    grain = max(1, side // 240)
    outer = grow(mask, weight, grain)
    inner = grow(mask, band, grain)
    image.paste(Image.new("RGBA", (canvas, canvas), stroke), (0, 0), outer)
    image.paste(Image.new("RGBA", (canvas, canvas), inset), (0, 0), inner)
    image.paste(Image.new("RGBA", (canvas, canvas), ink), (0, 0), mask)
    if scale != 1.0:
        size = max(1, int(canvas * scale))
        image = image.resize((size, size), Image.LANCZOS)
    return image


def sky(size):
    """The intro's ground: near-black at the top, the night's violet low down, no seam."""
    w, h = size
    image = Image.new("RGB", (w, h))
    draw = ImageDraw.Draw(image)
    top = mix(PAGE, SKY[1], 0.35)
    bottom = mix(SKY[2], SKY[3], 0.45)
    for y in range(h):
        k = (y / (h - 1)) ** 1.5
        draw.line([(0, y), (w, y)], fill=mix(top, bottom, k))
    return image


def add(a: Image.Image, b: Image.Image) -> Image.Image:
    from PIL import ImageChops
    return ImageChops.add(a, b)


def light(size, cx: float, cy: float, radius: float, colour, strength: float, rays: int = 15):
    """The old clip's light from above: soft rays narrowing into a halo behind the mark."""
    from PIL import ImageFilter
    w, h = size
    rays_layer = Image.new("RGB", (w, h), (0, 0, 0))
    draw = ImageDraw.Draw(rays_layer)
    foot = (cx, cy + radius * 0.1)
    reach = w * 0.62
    for i in range(rays):
        a = math.pi * (0.12 + 0.76 * (i / max(1, rays - 1)))
        top = (cx + math.cos(a) * reach, -h * 0.35)
        spread = 0.05 + 0.02 * (i % 3)
        left = (top[0] - math.cos(a + spread) * reach * 0.5, top[1])
        right = (top[0] - math.cos(a - spread) * reach * 0.5, top[1])
        draw.polygon([foot, left, right], fill=tuple(int(c * 0.35) for c in colour))
    rays_layer = rays_layer.filter(ImageFilter.GaussianBlur(7))

    halo = Image.new("RGB", (w, h), (0, 0, 0))
    hd = ImageDraw.Draw(halo)
    steps = 34
    for k in range(steps, 0, -1):
        r = radius * 1.9 * k / steps
        alpha = (1 - k / steps) ** 2.2 * 0.8
        hd.ellipse([cx - r, cy - r * 0.9, cx + r, cy + r * 0.9],
                   fill=tuple(int(c * alpha) for c in colour))
    out = Image.new("RGB", (w, h), (0, 0, 0))
    out = Image.blend(out, halo, 0.62)
    out = Image.blend(out, rays_layer, 0.55)
    floor = Image.new("RGB", (w, h), (0, 0, 0))
    fd = ImageDraw.Draw(floor)
    for k in range(30, 0, -1):
        ry = radius * 0.34 * k / 30
        rx = radius * 1.5 * k / 30
        fd.ellipse([cx - rx, cy + radius * 0.52 - ry, cx + rx, cy + radius * 0.52 + ry],
                   fill=tuple(int(c * (1 - k / 30) ** 2 * 0.5) for c in colour))
    out = add(out, floor)
    if strength < 1.0:
        out = Image.blend(Image.new("RGB", (w, h), (0, 0, 0)), out, strength)
    return out


def glow_under(mark: Image.Image, colour, spread: int = 26, strength: float = 0.5) -> Image.Image:
    """A soft shadow of the block, so it sits on the ground rather than floats."""
    w, h = mark.size
    pad = spread * 3
    big = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    big.paste(mark, (pad, pad), mark)
    from PIL import ImageFilter
    blurred = big.filter(ImageFilter.GaussianBlur(spread))
    silhouette = Image.new("RGBA", blurred.size, colour + (255,))
    silhouette.putalpha(blurred.split()[3].point(lambda a: int(a * strength)))
    return silhouette


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default=str(ROOT / "packaging/android/media/intro.mp4"))
    parser.add_argument("--preview", action="store_true", help="also write three stills")
    args = parser.parse_args()

    mark_art = vortex_v(420)

    title = ImageFont.truetype(str(FONTS / "PixelifySans-Bold.ttf"), 118)
    studio = ImageFont.truetype(str(FONTS / "PixelifySans-Medium.ttf"), 44)
    small = ImageFont.truetype(str(FONTS / "GeistMono-Regular.ttf"), 26)

    ground = sky((W, H))

    def mark_layer(scale: float, alpha: float, tilt: float = 0.0) -> Image.Image:
        size = max(1, int(mark_art.width * scale))
        art = mark_art.resize((size, size), Image.LANCZOS)
        if abs(tilt) > 0.01:
            art = art.rotate(tilt, resample=Image.NEAREST, expand=True)
        if alpha < 1.0:
            a = art.split()[3].point(lambda v: int(v * alpha))
            art.putalpha(a)
        return art

    def text(draw, xy, s, font, colour, alpha):
        if alpha <= 0.01:
            return
        draw.text(xy, s, font=font, fill=colour + (int(255 * alpha),), anchor="mm")

    stills = {}
    with tempfile.TemporaryDirectory() as temporary:
        tmp = Path(temporary)
        total = int(FPS * SECONDS)
        for f in range(total):
            t = f / FPS
            frame = ground.copy()

            # The light arrives first and stays.
            light_t = ease_out_cubic(window(t, 0.0, 0.9))
            beam = light((W, H), W * 0.5, H * 0.20, 300 * (1.7 - light_t * 0.6), (0xC9, 0xDE, 0xFF), light_t)
            frame = add(frame, beam)

            # The block: it rises into the light and settles, then the title and studio arrive.
            appear = ease_out_quint(window(t, 0.25, 0.85))
            leave = ease_out_cubic(window(t, 4.15, 0.55))
            sway = math.sin((t - 0.25) * 1.6) * 2.0 * appear * (1.0 - leave)
            scale = 1.0 + 0.10 * (1.0 - appear) - 0.06 * leave
            lift = (1.0 - appear) * 60.0
            mark = mark_layer(scale, appear)
            mx = int(W * 0.5 - mark.width / 2)
            my = int(H * 0.40 - mark.height / 2 + lift + sway)

            shadow = glow_under(mark, (0x0A, 0x1E, 0x4A), 18, 0.55 * appear)
            frame.paste(shadow, (mx - 54, my + 40), shadow)
            frame.paste(mark, (mx, my), mark)

            overlay = Image.new("RGBA", (W, H), (0, 0, 0, 0))
            draw = ImageDraw.Draw(overlay)

            # The block's own light, cooling as it lands.
            ring = ease_out_cubic(window(t, 0.35, 1.1)) * (1.0 - leave)
            text(draw, (W * 0.5, H - 236), "", small, MUTED, 0)

            title_t = ease_out_cubic(window(t, 1.15, 0.55))
            studio_t = ease_out_cubic(window(t, 1.5, 0.5))
            if title_t > 0:
                text(draw, (W * 0.5, H * 0.735 + 14 * (1 - title_t)), "VORTEX",
                     title, INK, title_t)
            if studio_t > 0:
                text(draw, (W * 0.5, H * 0.735 + 98 + 10 * (1 - studio_t)), "V+  VORTEX STUDIO",
                     studio, INK, studio_t * 0.7)

            # A thin line under the name, drawing itself out.
            line_t = ease_out_cubic(window(t, 1.7, 0.7))
            if line_t > 0:
                half = 210 * line_t
                y = H * 0.735 + 62
                draw.line([(W * 0.5 - half, y), (W * 0.5 + half, y)], fill=ACCENT + (int(200 * line_t),), width=3)

            # The dissolve to black at the end, as the window hands over to the launcher.
            end = ease_out_cubic(window(t, 4.45, 0.55))
            if end > 0:
                draw.rectangle([0, 0, W, H], fill=(0, 0, 0, int(255 * end)))
            frame = Image.alpha_composite(frame.convert("RGBA"), overlay).convert("RGB")

            frame.save(tmp / f"f{f:05d}.png")
            if args.preview and f in (24, 60, 108, 168):
                stills[f] = frame.copy()

        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        ffmpeg = shutil.which("ffmpeg")
        if not ffmpeg:
            try:
                import imageio_ffmpeg
                ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
            except Exception:
                raise SystemExit("ffmpeg is not here: install it, or pip install imageio-ffmpeg")
        subprocess.run([
            ffmpeg, "-hide_banner", "-loglevel", "error", "-y",
            "-framerate", str(FPS), "-i", str(tmp / "f%05d.png"),
            "-c:v", "libx264", "-preset", "slow", "-crf", "18",
            "-pix_fmt", "yuv420p", "-movflags", "+faststart",
            "-an", str(out),
        ], check=True)
        print(f"wrote {out} ({out.stat().st_size / 1e6:.1f} MB)")

        for f, image in stills.items():
            image.save(tmp / f"still-{f}.png")
            target = ROOT / "design/night-screens" / f"intro-still-{f:03d}.png"
            image.resize((960, 540)).save(target)
            print(f"wrote {target}")


if __name__ == "__main__":
    main()
