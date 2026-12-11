#!/usr/bin/env python3
"""Draw the Control Hub's Account tab (Vortex In Game Switcher) as the game draws it.

The geometry below mirrors `touch_ui.rs`: `hub_metrics`, `hub_sidebar_rects` and the tab's
own body layout. It is a preview, not a second implementation: anything that changes there
changes here too, and the numbers are the same ones.
"""
import math
from PIL import Image, ImageDraw, ImageFont

ROOT = "/home/user/Vortex-Plus/crates/horizon-theme/fonts"
SEMI = ROOT + "/GoogleSans-SemiBold.ttf"
REG = ROOT + "/GoogleSans-Regular.ttf"
MED = ROOT + "/GoogleSans-Medium.ttf"

# A landscape phone at density 2.0: 2340x1080 px is 1170x540 dp.
W, H = 1170.0, 540.0
S = 2
ICON = "/home/user/Vortex-Plus/packaging/android/res/mipmap-xxxhdpi/ic_launcher.png"


def rgb(r, g, b, a=255):
    return (r, g, b, a)


WHITE = rgb(255, 255, 255)
SURFACE = rgb(0, 0, 0, 246)
SIDEBAR = rgb(8, 8, 10, 248)
CARD = rgb(18, 18, 22, 238)
SEL = rgb(38, 38, 44, 246)
WELL = rgb(10, 10, 12, 244)
BORDER = rgb(255, 255, 255, 68)
ACCENT = rgb(255, 255, 255, 255)
ACCENT_FG = rgb(0, 0, 0, 255)
TEXT = rgb(255, 255, 255, 255)
MUTED = rgb(190, 190, 196, 255)


def hub_metrics(w, h):
    dw = min(max(w - 16.0, 368.0), 628.0)
    dh = min(max(h - 12.0, 276.0), 424.0)
    dx = (w - dw) * 0.5
    dy = (h - dh) * 0.5
    side_w = min(max(dw * 0.275, 128.0), 162.0)
    cx = dx + side_w + 16.0
    cw = dw - side_w - 32.0
    body_top = dy + 54.0
    body_h = max(dh - 64.0, 168.0)
    return dw, dh, dx, dy, side_w, cx, cw, body_top, body_h


def sidebar_rects(dx, dy, dw, dh, side_w, tabs_n=11):
    pad = 10.0
    inner_w = max(side_w - pad * 2.0, 88.0)
    quick = [dx + pad, dy + 44.0, inner_w, 25.0]
    done_h = 30.0
    done_y = dy + dh - pad - done_h
    tabs_top = quick[1] + quick[3] + 7.0
    tabs_avail = max(done_y - 7.0 - tabs_top, 120.0)
    gap = 4.0
    tab_h = min(max((tabs_avail - gap * (tabs_n - 1)) / tabs_n, 11.0), 30.0)
    tabs = [[dx + pad, tabs_top + i * (tab_h + gap), inner_w, tab_h] for i in range(tabs_n)]
    return quick, tabs, [dx + pad, done_y, inner_w, done_h], [dx + dw - 38.0, dy + 10.0, 26.0, 26.0]


img = Image.new("RGBA", (int(W * S), int(H * S)), (0, 0, 0, 255))
d = ImageDraw.Draw(img)


def font(path, size):
    return ImageFont.truetype(path, int(size * S))


def text(f, xy, s, fill, anchor="la"):
    d.text((xy[0] * S, xy[1] * S), s, font=f, fill=fill, anchor=anchor)


def rrect(box, r, outline=None, width=1, fill=None):
    box = [box[0] * S, box[1] * S, (box[0] + box[2]) * S, (box[1] + box[3]) * S]
    d.rounded_rectangle(box, radius=r * S, outline=outline, width=int(width * S), fill=fill)


# The game behind the hub: a soft daylight world, so the black hub reads as an overlay.
for y in range(int(H * S)):
    t = y / (H * S)
    d.line([(0, y), (W * S, y)], fill=(int(96 + 40 * t), int(150 + 30 * t), int(196 + 20 * t)))
d.ellipse([W * S * 0.62, H * S * 0.30, W * S * 0.98, H * S * 0.95], fill=(120, 168, 96))

d.rectangle([0, 0, W * S, H * S], fill=(0, 0, 0, 165))

dw, dh, dx, dy, side_w, cx, cw, body_top, body_h = hub_metrics(W, H)
quick, tabs, done, close = sidebar_rects(dx, dy, dw, dh, side_w)

rrect([dx + 2, dy + 6, dw, dh], 18, fill=(0, 0, 0, 175))
rrect([dx, dy, dw, dh], 18, fill=SURFACE)
rrect([dx + 1, dy + 1, side_w - 1, dh - 2], 17, fill=SIDEBAR)
d.rectangle([(dx + side_w) * S, (dy + 1) * S, (dx + side_w + 1) * S, (dy + dh - 1) * S], fill=BORDER)
rrect([dx, dy, dw, dh], 18, outline=BORDER, width=1.4)

# Mark + name
logo = Image.open(ICON).convert("RGBA").resize((int(22 * S), int(22 * S)), Image.LANCZOS)
img.alpha_composite(logo, (int((dx + 12) * S), int((dy + 10) * S)))
text(font(SEMI, 12.2), (dx + 40, dy + 9), "Vortex+", TEXT)
text(font(REG, 9.2), (dx + 40, dy + 24), "Control Hub", MUTED)

rrect(quick, 8, outline=BORDER, fill=WELL)
d.rectangle([(quick[0] + 7) * S, (quick[1] + 10) * S, (quick[0] + 11) * S, (quick[1] + 14) * S], fill=WHITE)
text(font(MED, 9.2), (quick[0] + 24, quick[1] + 6), "Customize HUD", MUTED)

labels = ["Recommended", "Controls", "Aiming", "Buttons", "Advanced", "Record", "Replay",
          "Overlay", "Music", "Vortex+ Extras", "Accounts"]
for i, (lbl, r) in enumerate(zip(labels, tabs)):
    active = i == 10
    if active:
        rrect(r, 8, fill=SEL)
        rrect(r, 8, outline=WHITE, width=1.3)
        d.rectangle([(r[0] + 2) * S, (r[1] + 4) * S, (r[0] + 4.5) * S, (r[1] + r[3] - 4) * S], fill=WHITE)
    else:
        rrect(r, 8, fill=(255, 255, 255, 10))
    d.ellipse([(r[0] + 9) * S, (r[1] + r[3] / 2 - 5) * S, (r[0] + 19) * S, (r[1] + r[3] / 2 + 5) * S],
              outline=WHITE if active else MUTED, width=S)
    text(font(SEMI if active else MED, 9.8), (r[0] + 27, r[1] + r[3] / 2 - 6), lbl,
         TEXT if active else MUTED)

rrect(done, 9, fill=WHITE)
text(font(SEMI, 11.2), (done[0] + done[2] / 2, done[1] + done[3] / 2), "✓ Done", ACCENT_FG, "mm")

# Header
hdr_x = dx + side_w + 14.0
rrect([hdr_x, dy + 11, 24, 24], 7, fill=SEL)
rrect([hdr_x, dy + 11, 24, 24], 7, outline=WHITE)
text(font(SEMI, 13.2), (hdr_x + 32, dy + 11), "Accounts", TEXT)
rrect(close, 13, outline=BORDER, fill=CARD)
text(font(SEMI, 12.5), (close[0] + close[2] / 2, close[1] + close[3] / 2 - 1), "×", TEXT, "mm")

# Body: the Account tab, exactly as `draw_floating_menu`'s `10 =>` writes it. It is drawn on
# its own layer and cropped to the pane, as the game's scissor clip crops it.
body_layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
d = ImageDraw.Draw(body_layer)
body_y = body_top
text(font(SEMI, 10.2), (cx, body_y), "VORTEX IN GAME SWITCHER  •  BUILT BY VORTEX TEAM", MUTED)
text(font(REG, 8.8), (cx, body_y + 14), "Playing as Steve — tap a name to switch on the next launch", MUTED)

rows = [("Steve", "Microsoft", True), ("Alex", "Ely.by", False), ("Builder_1", "Offline", False)]
row_y = body_y + 40.0
skin = Image.open("/home/user/Vortex-Plus/packaging/android/res/mipmap-xxxhdpi/ic_launcher.png").convert("RGBA")
for i, (name, prov, active) in enumerate(rows):
    ry = row_y + i * 52.0
    rrect([cx, ry, cw, 46], 11, fill=SEL if active else CARD)
    rrect([cx, ry, cw, 46], 11, outline=WHITE if active else BORDER)
    # A blocky 8x8 head, the shape `avatar_head_2d` paints from a skin.
    tones = [(232, 190, 150), (206, 160, 120), (240, 205, 170)]
    face = Image.new("RGBA", (8, 8), (0, 0, 0, 0))
    fd = ImageDraw.Draw(face)
    fd.rectangle([0, 0, 7, 7], fill=tones[i % len(tones)] + (255,))
    fd.rectangle([0, 0, 7, 1], fill=(86, 64, 48, 255))
    fd.rectangle([0, 3, 0, 4], fill=(58, 44, 36, 255))
    fd.rectangle([7, 3, 7, 4], fill=(58, 44, 36, 255))
    fd.rectangle([2, 4, 2, 4], fill=(70, 56, 48, 255))
    fd.rectangle([5, 4, 5, 4], fill=(70, 56, 48, 255))
    fd.rectangle([3, 6, 4, 6], fill=(150, 96, 86, 255))
    face = face.resize((int(30 * S), int(30 * S)), Image.NEAREST)
    body_layer.alpha_composite(face, (int((cx + 10) * S), int((ry + 8) * S)))
    text(font(SEMI, 11.0), (cx + 48, ry + 7), name, TEXT)
    text(font(REG, 9.0), (cx + 48, ry + 25), prov, MUTED)
    if active:
        bw = 62.0
        bx = cx + cw - bw - 10.0
        rrect([bx, ry + 10, bw, 26], 8, fill=WHITE)
        text(font(SEMI, 10.2), (bx + bw / 2, ry + 23), "Playing", ACCENT_FG, "mm")
    else:
        text(font(SEMI, 12), (cx + cw - 24, ry + 14), "→", WHITE)

add_y = row_y + len(rows) * 52.0 + 2.0
rrect([cx, add_y, cw, 40], 10, outline=WHITE, fill=WELL)
text(font(SEMI, 15), (cx + 16, add_y + 10), "+", WHITE)
text(font(SEMI, 10.4), (cx + 34, add_y + 12), "Add an offline name", TEXT)

typing_y = add_y + 48.0
text(font(REG, 8.8), (cx, add_y + 40),
     "Offline names play without a Microsoft account; they keep their own skin", MUTED)

switch_y = typing_y + 54.0
rrect([cx, switch_y, cw, 52], 11, fill=CARD)
rrect([cx, switch_y, cw, 52], 11, outline=BORDER)
text(font(SEMI, 10.8), (cx + 14, switch_y + 8), "Third-party mods", TEXT)
text(font(REG, 9.0), (cx + 14, switch_y + 27),
     "Allowed: .jar, .hmod and .hnmod from outside Vortex+ load too", MUTED)
sw_x = cx + cw - 54.0
sw_y = switch_y + 15.0
rrect([sw_x, sw_y, 40, 22], 11, fill=WHITE)
rrect([sw_x + 21, sw_y + 3, 16, 16], 8, fill=WHITE)

skin_y = switch_y + 58.0
rrect([cx, skin_y, cw, 44], 10, outline=BORDER, fill=WELL)
text(font(SEMI, 12), (cx + 16, skin_y + 13), "▣", WHITE)
text(font(SEMI, 10.4), (cx + 38, skin_y + 7), "Import a skin", TEXT)
text(font(REG, 8.8), (cx + 38, skin_y + 24), "A 64×64 PNG from Files: it is worn on the next launch", MUTED)
text(font(REG, 8.6), (cx, skin_y + 50),
     "Vortex In Game Switcher Mod — Built by Vortex Team  •  a switch starts a new game with the chosen player", MUTED)

pane = [int(cx * S) - 2 * S, int(body_top * S), int((cx + cw) * S) + 2 * S,
        int((body_top + body_h) * S)]
mask = Image.new("L", img.size, 0)
ImageDraw.Draw(mask).rectangle(pane, fill=255)
masked = Image.new("RGBA", img.size, (0, 0, 0, 0))
masked.paste(body_layer, (0, 0), mask)
img.alpha_composite(masked)
# The pane's edge, so the crop reads as the panel's own edge rather than a cut.
d = ImageDraw.Draw(img)
img.convert("RGB").save("/home/user/Vortex-Plus/docs/images/account-switcher.png", optimize=True)
print("ok", img.size)
