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
SKY = [(0x06, 0x05, 0x19), (0x0B, 0x12, 0x30), (0x10, 0x22, 0x4E),
       (0x17, 0x3A, 0x78), (0x1F, 0x57, 0xA8), (0x2F, 0x6F, 0xE0)]
INK = (0xF4, 0xF2, 0xFF)
MUTED = (0xA5, 0x9F, 0xC6)
ACCENT = (0x8F, 0xC0, 0xFF)
PAGE = (0x08, 0x0B, 0x1C)


def write_sound(path: Path, seconds: float = SECONDS, rate: int = 44100) -> None:
    """The intro's sound: a low pad under the slide, a whoosh as it lands, a bell on the mark.

    Synthesised here, in whole samples, so the clip carries its own audio and the phone needs no
    second asset. Timed to the frames above: the whoosh peaks at the block's landing (~0.9 s),
    the bell rings when the name starts to wipe (~1.0 s), and it all fades with the dissolve.
    """
    import struct
    import wave

    count = int(rate * seconds)
    frames = bytearray()
    for i in range(count):
        t = i / rate
        pad = 0.0
        for freq, gain in ((110.0, 0.30), (164.8, 0.18), (220.0, 0.14), (329.6, 0.07)):
            swell = 0.6 + 0.4 * math.sin(2 * math.pi * 0.13 * t)
            pad += gain * math.sin(2 * math.pi * freq * t) * swell
        pad *= min(1.0, t / 1.1) * max(0.0, 1.0 - max(0.0, t - 3.4) / 1.6)

        bell = 0.0
        if t >= 1.15:
            bt = t - 1.15
            decay = math.exp(-bt * 3.1)
            bell = (0.26 * math.sin(2 * math.pi * 880.0 * bt)
                    + 0.12 * math.sin(2 * math.pi * 1318.5 * bt)
                    + 0.06 * math.sin(2 * math.pi * 1760.0 * bt)) * decay

        whoosh = 0.0
        if 0.35 <= t <= 1.9:
            wt = (t - 0.35) / 1.55
            noise = (math.sin(i * 12.9898) * 43758.5453) % 1.0 * 2.0 - 1.0
            whoosh = 0.05 * noise * math.sin(math.pi * wt) ** 2

        fade = max(0.0, 1.0 - max(0.0, t - 4.4) / 0.6)
        value = max(-0.95, min(0.95, (pad + bell + whoosh) * fade * 1.15))
        frames += struct.pack("<hh", int(value * 0.98 * 32767), int(value * 0.92 * 32767))

    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(2)
        handle.setsampwidth(2)
        handle.setframerate(rate)
        handle.writeframes(bytes(frames))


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
        ffmpeg = shutil.which("ffmpeg")
        if not ffmpeg:
            try:
                import imageio_ffmpeg
                ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
            except Exception:
                raise SystemExit("ffmpeg is not here: install it, or pip install imageio-ffmpeg")

        total = int(FPS * SECONDS)
        for f in range(total):
            t = f / FPS
            frame = ground.copy()

            # The dark lifts in from the left, like a curtain pulled aside: the light swings
            # across the block instead of blooming up out of the middle.
            light_t = ease_out_cubic(window(t, 0.0, 0.75))
            beam = light((W, H), W * (0.28 + 0.30 * light_t), H * 0.34, 260 * (1.8 - light_t * 0.7),
                         (0xC9, 0xDE, 0xFF), light_t)
            frame = add(frame, beam)

            # The block slides in from the left and turns to face us: it is already on its way when
            # the first frame paints, so nothing about the old rise-from-below is left.
            appear = ease_out_quint(window(t, 0.10, 0.80))
            leave = ease_out_cubic(window(t, 4.20, 0.55))
            slide = (1.0 - appear) * -260.0
            scale = 0.86 + 0.14 * appear - 0.05 * leave
            # Settle on the mark: a short overshoot to the right, then back.
            settle = math.sin(window(t, 0.10, 1.05) * math.pi) * 16.0 * (1.0 - leave)
            tilt = math.sin((t - 0.10) * 2.1) * 2.6 * appear * (1.0 - leave)
            mark = mark_layer(scale, appear, tilt)
            mx = int(W * 0.5 - mark.width / 2 + slide + settle)
            my = int(H * 0.40 - mark.height / 2)

            shadow = glow_under(mark, (0x0A, 0x1E, 0x4A), 18, 0.55 * appear)
            frame.paste(shadow, (mx - 54, my + 40), shadow)
            frame.paste(mark, (mx, my), mark)

            overlay = Image.new("RGBA", (W, H), (0, 0, 0, 0))
            draw = ImageDraw.Draw(overlay)

            # The name is uncovered left to right, the drawing line slicing it in half.
            title_t = ease_out_cubic(window(t, 0.95, 0.60))
            studio_t = ease_out_cubic(window(t, 1.30, 0.55))
            if title_t > 0:
                letters = Image.new("RGBA", (W, H), (0, 0, 0, 0))
                text(ImageDraw.Draw(letters), (W * 0.5, H * 0.735), "VORTEX", title, INK,
                     title_t)
                if title_t < 1.0:
                    # the wipe: only the part left of the travelling line is revealed
                    right = int(W * 0.5 - 460 + 920 * title_t)
                    letters = letters.crop((0, 0, max(0, right), H))
                overlay.alpha_composite(letters)
            if studio_t > 0:
                text(draw, (W * 0.5, H * 0.735 + 98), "V+  VORTEX STUDIO", studio, INK,
                     studio_t * 0.7)

            # The rule under the name grows from the centre out, then the accent dot lands.
            line_t = ease_out_cubic(window(t, 1.45, 0.65))
            if line_t > 0:
                half = 210 * line_t
                y = H * 0.735 + 62
                draw.line([(W * 0.5 - half, y), (W * 0.5 + half, y)], fill=ACCENT + (int(200 * line_t),),
                          width=3)
            dot_t = ease_out_cubic(window(t, 2.05, 0.35))
            if dot_t > 0:
                r = 5 + 22 * (1.0 - dot_t)
                draw.ellipse([W * 0.5 - r, H * 0.735 + 62 - r, W * 0.5 + r, H * 0.735 + 62 + r],
                             outline=ACCENT + (int(150 * (1.0 - dot_t)),), width=2)

            # The dissolve to black at the end, as the window hands over to the launcher.
            end = ease_out_cubic(window(t, 4.40, 0.60))
            if end > 0:
                draw.rectangle([0, 0, W, H], fill=(0, 0, 0, int(255 * end)))
            frame = Image.alpha_composite(frame.convert("RGBA"), overlay).convert("RGB")

            frame.save(tmp / f"f{f:05d}.png")
            if args.preview and f in (18, 50, 96, 180):
                stills[f] = frame.copy()

        # The sound travels with the clip: the phone plays the video's own audio track, so the
        # whoosh under the slide and the bell on the mark are part of intro.mp4, not a second file.
        wav = tmp / "intro.wav"
        write_sound(wav)
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run([
            ffmpeg, "-hide_banner", "-loglevel", "error", "-y",
            "-framerate", str(FPS), "-i", str(tmp / "f%05d.png"),
            "-i", str(wav),
            "-c:v", "libx264", "-preset", "slow", "-crf", "18",
            "-pix_fmt", "yuv420p", "-movflags", "+faststart",
            "-c:a", "aac", "-b:a", "128k", "-shortest", str(out),
        ], check=True)
        print(f"wrote {out} ({out.stat().st_size / 1e6:.1f} MB)")

        for f, image in stills.items():
            image.save(tmp / f"still-{f}.png")
            target = ROOT / "design/night-screens" / f"intro-still-{f:03d}.png"
            image.resize((960, 540)).save(target)
            print(f"wrote {target}")


if __name__ == "__main__":
    main()
