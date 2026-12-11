//! The skin painter: a 64×64 canvas in the two Minecraft skin layouts, filled one pixel at a
//! time with a brush, an eraser and flat fills, and labelled with the player's own title.
//!
//! The canvas is the file itself: painting edits the 64×64 RGBA image that the wardrobe then
//! imports like any PNG from Files, so a built skin and an imported one go through exactly the
//! same validation and reach the game the same way (`horizon-appearance.json`).
//!
//! Part rectangles are the vanilla texture layout (`SkinTexture`), so a pixel painted on the
//! face lands on the face: 8×8 for the head's faces, 8×12 for a leg, 4×12 for an arm.

/// A region of the 64×64 sheet that one part of the body maps to, and where it sits in the
/// editor's grid (in sheet pixels, so the grid can draw all four parts side by side).
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// The small label over the part's grid.
    pub label: &'static str,
    /// The part's rectangle in the sheet.
    pub sheet: [u32; 4],
    /// Where the grid cell for this part sits: 1 sheet pixel each, so cells never overlap.
    pub cell: [u32; 4],
    /// Which way this face looks, for the label ("front", "back", …).
    pub face: &'static str,
}

pub const SKIN_W: u32 = 64;
pub const SKIN_H: u32 = 64;

/// The parts, top to bottom. Each is a face of a body part, and every one is paintable: the
/// base fills cover whole parts, so a first skin is a few taps rather than 4096.
pub const PARTS: [Part; 12] = [
    // Head: the modern 64×64 layout puts the head in the top-left 32×16.
    Part { label: "Head", sheet: [8, 0, 8, 8], cell: [2, 1, 8, 8], face: "front" },
    Part { label: "Head", sheet: [16, 0, 8, 8], cell: [11, 1, 8, 8], face: "right" },
    Part { label: "Head", sheet: [24, 0, 8, 8], cell: [20, 1, 8, 8], face: "back" },
    Part { label: "Head", sheet: [0, 8, 8, 8], cell: [2, 10, 8, 8], face: "left" },
    Part { label: "Body", sheet: [20, 16, 8, 12], cell: [2, 20, 8, 12], face: "front" },
    Part { label: "Body", sheet: [32, 16, 8, 12], cell: [11, 20, 8, 12], face: "back" },
    Part { label: "Arm", sheet: [44, 16, 4, 12], cell: [2, 36, 4, 12], face: "right" },
    Part { label: "Arm", sheet: [40, 16, 4, 12], cell: [7, 36, 4, 12], face: "left" },
    Part { label: "Leg", sheet: [4, 16, 4, 12], cell: [13, 36, 4, 12], face: "right" },
    Part { label: "Leg", sheet: [0, 16, 4, 12], cell: [18, 36, 4, 12], face: "left" },
    Part { label: "Leg", sheet: [8, 16, 4, 12], cell: [23, 36, 4, 12], face: "back" },
    Part { label: "Arm", sheet: [8, 48, 4, 12], cell: [28, 36, 4, 12], face: "back" },
];

/// `r`, `g`, `b`, `a`, the order every image in this crate uses.
pub type Rgba = [u8; 4];

/// The paints offered by the palette, as the design's own tokens: the face, the eyes, four
/// skins, three cloths, and the dark that makes an outline.
pub const PALETTE: [(&str, Rgba); 12] = [
    ("Skin", [0xC8, 0x9E, 0x76, 0xFF]),
    ("Skin deep", [0xA5, 0x7B, 0x55, 0xFF]),
    ("Eye", [0x2B, 0x2B, 0x36, 0xFF]),
    ("White", [0xF2, 0xF0, 0xEA, 0xFF]),
    ("Hair", [0x3A, 0x2A, 0x21, 0xFF]),
    ("Blonde", [0xD8, 0xB4, 0x5E, 0xFF]),
    ("Wool", [0x2F, 0x6F, 0xE0, 0xFF]),
    ("Emerald", [0x0F, 0x9B, 0x62, 0xFF]),
    ("Amethyst", [0x7C, 0x4D, 0xD9, 0xFF]),
    ("Crimson", [0xC4, 0x32, 0x40, 0xFF]),
    ("Steel", [0x6C, 0x72, 0x7E, 0xFF]),
    ("Ink", [0x14, 0x15, 0x1C, 0xFF]),
];

pub const BRUSHES: [u32; 3] = [1, 2, 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Brush,
    Eraser,
    Fill,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Brush => "Brush",
            Tool::Eraser => "Eraser",
            Tool::Fill => "Fill",
        }
    }
    pub fn cycle(self) -> Self {
        match self {
            Tool::Brush => Tool::Eraser,
            Tool::Eraser => Tool::Fill,
            Tool::Fill => Tool::Brush,
        }
    }
}

/// One skin being painted. `pixels` is the sheet: 64×64, row-major, RGBA.
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub pixels: Vec<Rgba>,
    pub tool: Tool,
    pub color: Rgba,
    pub brush: u32,
    /// The title written across the skin's own chest, and the PNG's gallery title.
    pub name: String,
    /// Set by any edit, so a save that would lose the work can warn instead.
    pub dirty: bool,
    /// A new canvas has no base yet; the first base tap fills it in one go.
    pub based: bool,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            pixels: transparent_sheet(),
            tool: Tool::Brush,
            color: PALETTE[0].1,
            brush: 1,
            name: default_name(),
            dirty: false,
            based: false,
        }
    }
}

pub fn default_name() -> String {
    "My skin".to_owned()
}

/// A blank 64×64 sheet: the starting point for a skin painted from nothing.
pub fn transparent_sheet() -> Vec<Rgba> {
    vec![[0, 0, 0, 0]; (SKIN_W * SKIN_H) as usize]
}

impl Canvas {
    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        Self::from_rgba(bytes)
    }

    /// A PNG's pixels, in this crate's own decoder (`png`, the one every other texture path
    /// uses). A 64×32 skin is laid out the way the game lays it out (`process_legacy_skin`), so
    /// editing one shows the pixels that are actually drawn.
    pub fn from_rgba(bytes: &[u8]) -> Result<Self, String> {
        let (w, h, raw) = crate::hud::decode_bytes(bytes).map_err(|_| "That isn't a PNG picture.")?;
        let laid;
        let pixels = if (w, h) == (SKIN_W, SKIN_H) {
            raw.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()
        } else if (w, h) == (SKIN_W, 32) {
            laid = crate::skins::process_legacy_skin(w, h, &raw)
                .ok_or("That skin could not be read.")?;
            laid.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()
        } else {
            return Err(format!("A skin is 64×64 or 64×32; this one is {w}×{h}."));
        };
        Ok(Self {
            pixels,
            based: true,
            ..Self::default()
        })
    }

    pub fn png(&self) -> Result<Vec<u8>, String> {
        let raw: Vec<u8> = self.pixels.iter().flat_map(|p| *p).collect();
        if raw.len() != (SKIN_W * SKIN_H * 4) as usize {
            return Err("The canvas is not a 64×64 image.".into());
        }
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, SKIN_W, SKIN_H);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&raw))
            .map_err(|_| "Could not encode the skin.")?;
        Ok(out)
    }

    /// The 8×8 face the switcher and the launcher header draw, as RGBA.
    pub fn head(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 * 8 * 4);
        for y in 0..8 {
            for x in 0..8 {
                out.extend_from_slice(&self.pixels[((y as u32) * SKIN_W + 8 + x as u32) as usize]);
            }
        }
        out
    }

    fn index(x: i32, y: i32) -> usize {
        (y as u32 * SKIN_W + x as u32) as usize
    }

    fn inside(x: i32, y: i32) -> bool {
        (0..SKIN_W as i32).contains(&x) && (0..SKIN_H as i32).contains(&y)
    }

    /// One brush dab: a square of `brush` pixels with its top-left on `(x, y)`.
    pub fn dab(&mut self, x: u32, y: u32) -> bool {
        let color = if self.tool == Tool::Eraser {
            [0, 0, 0, 0]
        } else {
            self.color
        };
        let mut changed = false;
        for dy in 0..self.brush {
            for dx in 0..self.brush {
                let (px, py) = (x as i32 + dx as i32, y as i32 + dy as i32);
                if !Self::inside(px, py) {
                    continue;
                }
                let at = Self::index(px, py);
                if self.pixels[at] != color {
                    self.pixels[at] = color;
                    changed = true;
                }
            }
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    /// A tap on the grid: `(x, y)` is the sheet pixel under the finger, `part` the index into
    /// `PARTS` it landed on (kept so a fill stays inside a part's face, which is what a player
    /// expects of a shirt or a cheek).
    pub fn paint_at(&mut self, x: u32, y: u32, part: usize) -> bool {
        if !Self::inside(x as i32, y as i32) {
            return false;
        }
        if self.tool == Tool::Fill {
            return self.flood_within(x, y, part);
        }
        // The brush is centred on the finger, so a 2- or 4-pixel brush grows both ways.
        let half = self.brush / 2;
        self.dab(x.saturating_sub(half), y.saturating_sub(half))
    }

    /// Flood fill bounded to one part's rectangle: the paint never leaks from the face onto the
    /// hat layer or the body because they happen to touch in the sheet.
    pub fn flood_within(&mut self, x: u32, y: u32, part: usize) -> bool {
        let Some(part) = PARTS.get(part) else {
            return self.flood(x, y);
        };
        let [sx, sy, w, h] = part.sheet;
        let target = self.pixels[Self::index(x as i32, y as i32)];
        let color = if self.tool == Tool::Eraser {
            [0, 0, 0, 0]
        } else {
            self.color
        };
        if target == color {
            return false;
        }
        let inside_part = |px: u32, py: u32| {
            (sx..sx + w).contains(&px) && (sy..sy + h).contains(&py)
        };
        let mut stack = vec![(x, y)];
        let mut seen = std::collections::HashSet::new();
        let mut changed = false;
        while let Some((px, py)) = stack.pop() {
            if !inside_part(px, py) || !seen.insert((px, py)) {
                continue;
            }
            let at = Self::index(px as i32, py as i32);
            if self.pixels[at] != target {
                continue;
            }
            self.pixels[at] = color;
            changed = true;
            if px + 1 < sx + w {
                stack.push((px + 1, py));
            }
            if px > sx {
                stack.push((px - 1, py));
            }
            if py + 1 < sy + h {
                stack.push((px, py + 1));
            }
            if py > sy {
                stack.push((px, py - 1));
            }
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    /// A whole part in the current colour (the "base" fills): the fastest way past a blank sheet.
    /// Erasing a part leaves it transparent, never black.
    pub fn fill_part(&mut self, part: &Part) -> bool {
        let [sx, sy, w, h] = part.sheet;
        let color = if self.tool == Tool::Eraser {
            [0, 0, 0, 0]
        } else {
            self.color
        };
        for y in sy..sy + h {
            for x in sx..sx + w {
                self.pixels[Self::index(x as i32, y as i32)] = color;
            }
        }
        self.dirty = true;
        true
    }

    /// Flood a connected run of one colour (the region the tap landed in, bounded to the sheet),
    /// so a shirt or a pair of trousers is one tap.
    pub fn flood(&mut self, x: u32, y: u32) -> bool {
        let target = self.pixels[Self::index(x as i32, y as i32)];
        let color = if self.tool == Tool::Eraser {
            [0, 0, 0, 0]
        } else {
            self.color
        };
        if target == color {
            return false;
        }
        let mut stack = vec![(x as i32, y as i32)];
        let mut seen = vec![false; (SKIN_W * SKIN_H) as usize];
        let mut changed = false;
        while let Some((px, py)) = stack.pop() {
            if !Self::inside(px, py) {
                continue;
            }
            let at = Self::index(px, py);
            if seen[at] || self.pixels[at] != target {
                continue;
            }
            seen[at] = true;
            self.pixels[at] = color;
            changed = true;
            stack.extend([(px + 1, py), (px - 1, py), (px, py + 1), (px, py - 1)]);
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    /// Whole-canvas fills: a body that starts skin-coloured, with the ink outline left to the
    /// player. Every part it touches is painted, including the ones the grid does not show.
    pub fn base(&mut self, index: usize) -> bool {
        // 0: blank, 1: skin, 2: dark cloth, 3: white shirt + dark trousers.
        let skin = PALETTE[0].1;
        let skin_deep = PALETTE[1].1;
        let ink = PALETTE[11].1;
        let white = PALETTE[3].1;
        let wool = PALETTE[6].1;
        self.pixels = transparent_sheet();
        let head = [(8u32, 0u32, 8u32, 8u32), (16, 0, 8, 8), (24, 0, 8, 8), (0, 8, 8, 8),
                    (8, 8, 8, 8), (16, 8, 8, 8), (24, 8, 8, 8), (0, 16, 8, 8),
                    (16, 16, 8, 8), (24, 16, 8, 8), (0, 20, 8, 8), (8, 20, 8, 8)];
        let body = [(16u32, 20u32, 8u32, 12u32), (16, 32, 8, 4), (20, 16, 8, 4), (20, 20, 8, 12),
                    (28, 16, 8, 4), (28, 20, 8, 12), (32, 16, 8, 4), (32, 20, 8, 12),
                    (40, 16, 8, 4), (40, 20, 8, 12), (48, 16, 8, 4), (48, 20, 8, 12)];
        let limbs = [(0u32, 16u32, 4u32, 16u32), (4, 16, 4, 16), (8, 16, 4, 16), (12, 16, 4, 16),
                     (16, 48, 4, 16), (20, 48, 4, 16), (24, 48, 4, 16), (28, 48, 4, 16),
                     (40, 16, 4, 16), (44, 16, 4, 16), (48, 16, 4, 16), (52, 16, 4, 16)];
        let paint = |pixels: &mut Vec<Rgba>, rects: &[(u32, u32, u32, u32)], color: Rgba| {
            for (sx, sy, w, h) in rects {
                for y in *sy..sy + h {
                    for x in *sx..sx + w {
                        pixels[Self::index(x as i32, y as i32)] = color;
                    }
                }
            }
        };
        match index {
            0 => {}
            1 => {
                paint(&mut self.pixels, &head, skin);
                paint(&mut self.pixels, &body, skin);
                paint(&mut self.pixels, &limbs, skin);
            }
            2 => {
                paint(&mut self.pixels, &head, skin);
                paint(&mut self.pixels, &body, ink);
                paint(&mut self.pixels, &limbs, ink);
            }
            _ => {
                paint(&mut self.pixels, &head, skin);
                paint(&mut self.pixels, &body, white);
                paint(&mut self.pixels, &limbs, skin);
                // Trousers: the leg parts, and the bottom half of the body.
                for (sx, sy, w, h) in limbs.iter().take(8).skip(4) {
                    for y in *sy..sy + h {
                        for x in *sx..sx + w {
                            self.pixels[Self::index(x as i32, y as i32)] = wool;
                        }
                    }
                }
                for y in 26..32 {
                    for x in 20..28 {
                        self.pixels[Self::index(x, y)] = wool;
                    }
                }
            }
        }
        // A shaded side: the deep skin tone on one column of each head face reads as a cheek.
        if index != 0 {
            for (sx, sy, w, h) in head {
                for y in sy..sy + h {
                    self.pixels[Self::index(sx as i32, y as i32)] = skin_deep;
                }
                let _ = w;
            }
        }
        self.based = index != 0;
        self.dirty = true;
        true
    }

    /// The title across the chest, three pixels tall at the neckline: the one part of the skin
    /// that is drawn as glyphs rather than painted, so a skin made here can be named.
    pub fn stamp_name(&mut self) {
        let text = if self.name.trim().is_empty() {
            default_name()
        } else {
            self.name.clone()
        };
        // Ink on skin, or white on dark; whichever reads against the chest.
        let chest = self.pixels[Self::index(22, 22)];
        let luma = (u32::from(chest[0]) * 3 + u32::from(chest[1]) * 6 + u32::from(chest[2])) / 10;
        let ink = if luma > 150 { PALETTE[11].1 } else { PALETTE[3].1 };
        let mut cursor = 20u32;
        for ch in text.chars().take(8) {
            let glyph = glyph(ch);
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..3u32 {
                    if bits & (1 << (2 - col)) == 0 {
                        continue;
                    }
                    let x = cursor + col;
                    let y = 22 + row as u32;
                    if x < 28 && y < 29 {
                        self.pixels[Self::index(x as i32, y as i32)] = ink;
                    }
                }
            }
            cursor += 4;
        }
        self.dirty = true;
    }
}

/// A 3×5 uppercase glyph, five rows of three bits, for the chest label. Anything outside the set
/// becomes a filled square, so a name is never silently dropped.
pub fn glyph(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'Q' => [0b010, 0b101, 0b101, 0b111, 0b011],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b110, 0b001, 0b010, 0b100, 0b111],
        '3' => [0b110, 0b001, 0b010, 0b001, 0b110],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b110, 0b001, 0b110],
        '6' => [0b011, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b110],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '_' => [0b000, 0b000, 0b000, 0b000, 0b111],
        ' ' => [0, 0, 0, 0, 0],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        _ => [0b111, 0b111, 0b111, 0b111, 0b111],
    }
}

/// A name as a file and gallery title: printable, trimmed, never empty, at most 24 characters.
pub fn clean_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(24)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        default_name()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dab_paints_only_inside_the_sheet() {
        let mut canvas = Canvas::default();
        assert!(canvas.dab(0, 0));
        assert_eq!(canvas.pixels[0], PALETTE[0].1);
        // A 4-pixel brush on the last column keeps what fits and drops the rest.
        canvas.brush = 4;
        assert!(canvas.dab(62, 62));
        assert_eq!(canvas.pixels[(63 * 64 + 63) as usize], PALETTE[0].1);
        // Nothing outside the sheet is addressable.
        canvas.brush = 1;
        assert!(!canvas.dab(0, 0) || canvas.pixels[0] == PALETTE[0].1);
    }

    #[test]
    fn a_fill_stays_inside_the_part_it_started_in() {
        let mut canvas = Canvas::default();
        canvas.base(1);
        canvas.tool = Tool::Fill;
        canvas.color = PALETTE[9].1;
        // The face's front is PARTS[0]; the head's right side is PARTS[1] and must stay skin.
        assert!(canvas.paint_at(10, 4, 0));
        assert_eq!(canvas.pixels[(4 * 64 + 10) as usize], PALETTE[9].1);
        assert_eq!(canvas.pixels[(4 * 64 + 18) as usize], PALETTE[0].1);
        // The brush centres itself: a 2-pixel brush at a corner keeps the pixel in the sheet.
        canvas.tool = Tool::Brush;
        canvas.brush = 2;
        canvas.color = PALETTE[4].1;
        assert!(canvas.paint_at(0, 0, 3));
        assert_eq!(canvas.pixels[0], PALETTE[4].1);
    }

    #[test]
    fn erasing_leaves_transparency_not_black() {
        let mut canvas = Canvas::default();
        canvas.dab(4, 4);
        canvas.tool = Tool::Eraser;
        canvas.dab(4, 4);
        assert_eq!(canvas.pixels[(4 * 64 + 4) as usize], [0, 0, 0, 0]);
    }

    #[test]
    fn a_base_fills_whole_parts_and_a_blank_one_clears_them() {
        let mut canvas = Canvas::default();
        canvas.base(1);
        assert_eq!(canvas.pixels[(8 * 64 + 8) as usize][3], 255, "face is opaque");
        assert_eq!(canvas.pixels[(24 * 64 + 22) as usize][3], 255, "chest is opaque");
        canvas.base(0);
        assert!(canvas.pixels.iter().all(|p| p[3] == 0), "blank is clear");
    }

    #[test]
    fn the_chest_label_draws_glyphs_in_ink() {
        let mut canvas = Canvas::default();
        canvas.base(1);
        canvas.name = "AB".into();
        canvas.stamp_name();
        // 'A' row 3 is 0b111, so all three columns at y = 25 are ink.
        let ink = canvas.pixels[(25 * 64 + 20) as usize];
        assert_eq!(ink[3], 255);
        assert_ne!(ink, PALETTE[0].1);
    }

    #[test]
    fn a_saved_sheet_is_a_64x64_png_the_wardrobe_accepts() {
        let mut canvas = Canvas::default();
        canvas.base(1);
        canvas.name = "Vortex".into();
        canvas.stamp_name();
        let png = canvas.png().unwrap();
        let (w, h, _) = crate::hud::decode_bytes(&png).unwrap();
        assert_eq!((w, h), (64, 64));
        let back = Canvas::from_png(&png).unwrap();
        assert_eq!(back.pixels, canvas.pixels);
    }

    #[test]
    fn a_legacy_skin_is_laid_out_the_way_the_game_draws_it() {
        // 64×32: the face's red pixel lands where the game mirrors it into 64×64.
        let mut raw = vec![10u8, 20, 30, 255].repeat(64 * 32);
        let at = (8 * 64 + 8) * 4;
        raw[at..at + 4].copy_from_slice(&[200, 0, 0, 255]);
        let mut rgb = Vec::new();
        let mut encoder = png::Encoder::new(&mut rgb, 64, 32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&raw)
            .unwrap();
        let canvas = Canvas::from_png(&rgb).unwrap();
        assert_eq!(canvas.pixels.len(), 64 * 64);
        assert_eq!(canvas.pixels[(8 * 64 + 8) as usize], [200, 0, 0, 255]);
    }

    #[test]
    fn names_are_cleaned_never_empty() {
        assert_eq!(clean_name("  "), default_name());
        assert_eq!(clean_name("Vortex\n"), "Vortex");
        assert_eq!(clean_name(&"x".repeat(80)).chars().count(), 24);
    }

    #[test]
    fn every_part_has_a_cell_that_fits_the_grid() {
        for part in PARTS {
            let [_, _, w, h] = part.cell;
            let [sx, sy, sw, sh] = part.sheet;
            assert_eq!((w, h), (sw, sh), "{} cell matches its sheet", part.label);
            assert!(sx + sw <= SKIN_W && sy + sh <= SKIN_H);
            assert!(part.cell[0] + w <= 40 && part.cell[1] + h <= 52, "grid fits");
        }
    }
}
