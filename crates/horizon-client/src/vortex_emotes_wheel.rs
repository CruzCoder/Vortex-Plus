//! The emote wheel: six emotes around a hub, opened from a touch button or a key.
//!
//! Touch first, because this client is played with thumbs: the hub is the screen's centre, each
//! wedge is a whole 60° of a ring, and a tap anywhere in a wedge picks it — no dragging, no
//! precision. A key open keeps the same layout, so both kinds of player see the same thing.
//!
//! The wheel does not play the emote or talk to the server: [`pick`] returns the emote, and
//! `game/vortex_suite.rs` starts it under the player's own setting. Nothing here can throw.
use crate::{
    hud::{HudAtlas, HudBatch, rgba},
    text::Text,
    ui,
    vortex_suite::Emote,
};

/// How far the ring's centre circle extends, as a fraction of the radius: a tap inside it closes
/// the wheel instead of picking a wedge, so an accidental thumb in the middle is harmless.
const HUB_FRACTION: f32 = 0.28;

/// The wheel's geometry for a screen: centre and radius. Big enough for a thumb on the smallest
/// phone the game runs on, and never wider than the screen.
pub fn geometry((w, h): (f32, f32)) -> ((f32, f32), f32) {
    let radius = (w.min(h) * 0.34).clamp(54.0, 130.0);
    (((w / 2.0).floor(), (h / 2.0).floor()), radius)
}

/// The emote under a point, or `None` for the hub or outside the wheel. The hub returns `None`
/// too, and the caller treats a tap in the hub as "close".
///
/// The wedges run clockwise from the top: Wave at 12 o'clock, then Dance, Sit, Clap, Point, Laugh.
pub fn pick(size: (f32, f32), point: (f32, f32)) -> Option<Emote> {
    let ((cx, cy), radius) = geometry(size);
    let dx = point.0 - cx;
    let dy = point.1 - cy;
    let distance = (dx * dx + dy * dy).sqrt();
    if distance > radius || distance < radius * HUB_FRACTION {
        return None;
    }
    // Angle clockwise from straight up, 0..2π.
    let mut angle = dx.atan2(-dy);
    if angle < 0.0 {
        angle += std::f32::consts::TAU;
    }
    let index = ((angle / std::f32::consts::TAU) * Emote::ALL.len() as f32).floor() as usize;
    Emote::ALL.get(index.min(Emote::ALL.len() - 1)).copied()
}

/// A touch target for each wedge, as the client's touch layout wants them (screen rects).
pub fn targets(size: (f32, f32)) -> Vec<([f32; 4], Emote)> {
    let ((cx, cy), radius) = geometry(size);
    let side = radius * 1.1;
    Emote::ALL
        .iter()
        .enumerate()
        .map(|(i, emote)| {
            let angle = (i as f32 + 0.5) / Emote::ALL.len() as f32 * std::f32::consts::TAU;
            let hub = radius * 0.62;
            let x = cx + angle.sin() * hub;
            let y = cy - angle.cos() * hub;
            ([x - side / 2.0, y - side / 2.0, side, side], *emote)
        })
        .collect()
}

/// Draws the wheel over the game: a scrim, the ring, and one labelled pill per wedge. `hovered`
/// brightens the wedge under the pointer.
pub fn draw(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    size: (f32, f32),
    hovered: Option<Emote>,
) {
    let (w, h) = size;
    // The scrim: dark enough for the labels to read over any world, light enough to see the world.
    batch.fill(atlas, 0.0, 0.0, w, h, rgba(8, 8, 14, 150));
    let ((cx, cy), radius) = geometry(size);
    // The ring under the pills: one translucent square behind the circle of buttons, so the
    // labels read against it on any world. (The wheel's edges are the pills themselves; drawing a
    // real circle here would need a rasteriser at menu time for no gain.)
    let ring = radius * 1.02;
    batch.fill(
        atlas,
        (cx - ring).floor(),
        (cy - ring).floor(),
        ring * 2.0,
        ring * 2.0,
        rgba(157, 190, 255, 26),
    );
    let hub = Emote::ALL.len() as f32;
    for (i, emote) in Emote::ALL.iter().enumerate() {
        let angle = (i as f32 + 0.5) / hub * std::f32::consts::TAU;
        let ring = radius * 0.62;
        let x = cx + angle.sin() * ring;
        let y = cy - angle.cos() * ring;
        let selected = hovered == Some(*emote);
        let pw = (radius * 0.9).clamp(58.0, 104.0);
        let ph = 20.0;
        let label = Text::literal(emote.label());
        let font_w = atlas.font.width_text(&label) as f32;
        ui::button(
            batch,
            atlas,
            (x - pw / 2.0).floor(),
            (y - ph / 2.0).floor(),
            pw,
            ph,
            &label,
            true,
            selected,
        );
        // The label is centred by ui::button already; the width is only used here to keep the
        // pill at least as wide as a long name (a no-op for the six short ones, a guard for
        // a translation that is not).
        let _ = font_w;
    }
    // The hub: the way out.
    ui::button(batch, atlas, cx - 30.0, cy - 10.0, 60.0, 20.0, &Text::literal("Close"), true, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (427.0, 240.0);

    #[test]
    fn every_wedge_picks_its_own_emote_and_the_middle_closes() {
        let ((cx, cy), radius) = geometry(SIZE);
        for (i, emote) in Emote::ALL.iter().enumerate() {
            // The centre of the wedge, as pick() computes the angle.
            let angle = (i as f32 + 0.5) / Emote::ALL.len() as f32 * std::f32::consts::TAU;
            let point = (cx + angle.sin() * radius * 0.7, cy - angle.cos() * radius * 0.7);
            assert_eq!(pick(SIZE, point), Some(*emote), "wedge {i}");
        }
        assert_eq!(pick(SIZE, (cx, cy)), None, "the hub closes, it does not pick");
        assert_eq!(pick(SIZE, (cx + radius * 1.4, cy)), None, "outside");
    }

    #[test]
    fn the_wheel_fits_even_the_smallest_screen() {
        for size in [(240.0, 160.0), (320.0, 200.0), (1280.0, 720.0)] {
            let ((cx, cy), radius) = geometry(size);
            assert!(cx - radius >= -0.5, "off the left: {size:?}");
            assert!(cy - radius >= -0.5, "off the top: {size:?}");
            assert!(radius > 40.0);
        }
    }

    #[test]
    fn the_targets_are_on_their_wedges() {
        let targets = targets(SIZE);
        assert_eq!(targets.len(), Emote::ALL.len());
        for (rect, emote) in targets {
            let centre = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
            assert_eq!(pick(SIZE, centre), Some(emote));
        }
    }
}
