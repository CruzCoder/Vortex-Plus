//! The pieces the launcher's page file asks for that are easiest to get right on their own:
//! the bubble-shaped Snow layer for the Winter Event, and the motion curves the music page's
//! cards use. Both are pure: no drawing state, no clock of their own, so a test can step them
//! without a GPU and the launcher can freeze them when the player has motion turned off.
//!
//! This file is shared by the desktop page and the Android launcher: it never touches a
//! renderer, a file or the network.

/// One snowflake in the page's own dp coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flake {
    pub x: f32,
    /// How far down it has come, in dp.
    pub y: f32,
    /// dp per second.
    pub speed: f32,
    /// Side of the dot in dp, 1.4–3.6: the near flakes read bigger.
    pub size: f32,
    /// Sideways sway in dp and how far through its sway it is, in radians.
    pub sway: f32,
    pub phase: f32,
    /// 0..1; the far ones are fainter, which is what makes the fall read as depth.
    pub depth: f32,
}

/// A snowfall field: a fixed number of flakes, seeded once, so the same launcher layout looks
/// the same every frame and stepping it is all a tick does.
#[derive(Clone, Debug)]
pub struct Snow {
    pub flakes: Vec<Flake>,
    pub width: f32,
    pub height: f32,
    /// Set once the player turns the event off: the field keeps its flakes but draws nothing,
    /// so turning it back on does not need a new random layout.
    pub on: bool,
}

/// A tiny deterministic generator. A hash, not a dependency: the flakes only need to look
/// scattered, and the same seed has to give the same flurry on every phone.
struct Seeds(u64);

impl Seeds {
    fn next(&mut self) -> f32 {
        // xorshift64*: small, fast, and identical on every platform.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 11) as f32) / ((1u64 << 53) as f32)
    }

    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// How many flakes a screen of this size gets: dense enough to read as snow, sparse enough that
/// a phone's frame is still cheap. A big tablet gets more, a small phone fewer.
pub fn flake_count(width: f32, height: f32) -> usize {
    let area = (width * height).max(1.0);
    ((area / 5200.0) as usize).clamp(28, 140)
}

impl Snow {
    /// A fresh field for a screen: every flake starts somewhere in the fall, so turning the
    /// event on mid-session does not show a single row of dots sliding in.
    pub fn new(width: f32, height: f32, seed: u64) -> Self {
        let mut seeds = Seeds(seed | 1);
        let count = flake_count(width, height);
        let mut flakes = Vec::with_capacity(count);
        for _ in 0..count {
            let depth = seeds.next();
            let size = 1.4 + depth * 2.2;
            flakes.push(Flake {
                x: seeds.between(0.0, width.max(1.0)),
                y: seeds.between(0.0, height.max(1.0)),
                // The near flakes fall faster; 14–52 dp/s is a calm fall, not a blizzard.
                speed: 14.0 + depth * 38.0,
                size,
                sway: seeds.between(4.0, 16.0),
                phase: seeds.between(0.0, std::f32::consts::TAU),
                depth,
            });
        }
        Self { flakes, width, height, on: false }
    }

    /// Rebinds the field to a new screen size (a rotation), keeping the seed's look.
    pub fn resize(&mut self, width: f32, height: f32) {
        if (width - self.width).abs() < 0.5 && (height - self.height).abs() < 0.5 {
            return;
        }
        let count = flake_count(width, height);
        let mut seeds = Seeds(
            (self.width * 7919.0 + self.height * 104_729.0) as u64 | 1,
        );
        self.width = width;
        self.height = height;
        self.flakes.clear();
        for _ in 0..count {
            let depth = seeds.next();
            self.flakes.push(Flake {
                x: seeds.between(0.0, width.max(1.0)),
                y: seeds.between(0.0, height.max(1.0)),
                speed: 14.0 + depth * 38.0,
                size: 1.4 + depth * 2.2,
                sway: seeds.between(4.0, 16.0),
                phase: seeds.between(0.0, std::f32::consts::TAU),
                depth,
            });
        }
    }

    /// Advances the fall by `dt` seconds. A flake that leaves the foot comes back at the top,
    /// so the field never empties however long the launcher stays open.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        for flake in &mut self.flakes {
            flake.y += flake.speed * dt;
            flake.phase += dt * (0.6 + flake.depth * 0.9);
            if flake.phase > std::f32::consts::TAU {
                flake.phase -= std::f32::consts::TAU;
            }
            if flake.y > self.height + flake.size {
                flake.y = -flake.size;
                // A little sideways drift on the way back down keeps columns from forming.
                flake.x = (flake.x + flake.sway * 3.0) % self.width.max(1.0);
            }
        }
    }

    /// Where a flake is drawn this frame: its own x plus its sway.
    pub fn draw_x(&self, flake: &Flake) -> f32 {
        flake.x + flake.phase.sin() * flake.sway
    }

    /// `0xRRGGBB` at the flake's own opacity, for `Ui::rounded` (which takes one colour).
    pub fn flake_color(flake: &Flake) -> u32 {
        let alpha = (90.0 + flake.depth * 150.0).clamp(0.0, 255.0) as u32;
        (alpha << 24) | 0x00F2_FAFF
    }

    /// The frosty wash the event puts over the background: a cold blue, faint enough that the
    /// page's own paper still reads.
    pub fn frost(w: f32, h: f32) -> ([f32; 4], u32) {
        ([0.0, 0.0, w, h], 0x1400_1E33)
    }
}

/// The easing the music page's cards use. A card that just arrived rises and fades in.
pub fn card_enter(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    // Cubic ease-out: quick to appear, soft to settle.
    let eased = 1.0 - (1.0 - t).powi(3);
    // 12 dp of rise, and an alpha that is at full by the time it has moved a third of the way.
    ((1.0 - eased) * 12.0, (t * 3.0).clamp(0.0, 1.0))
}

/// How far a card's artwork is lifted for the playing track: a slow breath, not a bounce.
pub fn now_playing_pulse(seconds: f32) -> f32 {
    // 0.5 + 0.5 * sin gives 0..1; scaled to 0..0.35 dp of extra glow.
    (seconds * std::f32::consts::TAU / 3.2).sin() * 0.5 + 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_is_seeded_and_stays_inside_the_screen() {
        let snow = Snow::new(400.0, 800.0, 7);
        assert_eq!(snow.flakes.len(), flake_count(400.0, 800.0));
        assert!(snow.flakes.len() >= 28 && snow.flakes.len() <= 140);
        for flake in &snow.flakes {
            assert!(flake.x >= 0.0 && flake.x <= 400.0);
            assert!(flake.y >= 0.0 && flake.y <= 800.0);
            assert!(flake.size >= 1.4 && flake.size <= 3.6);
            assert!(flake.speed > 0.0);
        }
        // The same seed is the same flurry, twice.
        let again = Snow::new(400.0, 800.0, 7);
        assert_eq!(again.flakes, snow.flakes);
    }

    #[test]
    fn a_flake_that_leaves_the_foot_returns_at_the_top() {
        let mut snow = Snow::new(300.0, 400.0, 11);
        for flake in &mut snow.flakes {
            flake.y = 399.0;
            flake.speed = 40.0;
        }
        snow.step(1.0);
        for flake in &snow.flakes {
            assert!(flake.y < 0.0, "a fallen flake came back at the top: {}", flake.y);
        }
        // And a long fall never empties the field.
        for _ in 0..600 {
            snow.step(0.016);
        }
        assert_eq!(snow.flakes.len(), flake_count(300.0, 400.0));
    }

    #[test]
    fn stepping_never_moves_a_flake_further_than_its_speed_allows() {
        let mut snow = Snow::new(500.0, 900.0, 3);
        let before: Vec<f32> = snow.flakes.iter().map(|f| f.y).collect();
        // A stalled frame must not teleport the flurry: dt is clamped.
        snow.step(5.0);
        for (flake, was) in snow.flakes.iter().zip(before) {
            if flake.y >= was {
                assert!(flake.y - was <= flake.speed * 0.1 + 0.01);
            }
        }
    }

    #[test]
    fn the_frost_stays_faint_over_the_background() {
        let ([x, y, w, h], wash) = Snow::frost(400.0, 800.0);
        assert_eq!((x, y, w, h), (0.0, 0.0, 400.0, 800.0));
        // Only the alpha is faint; the colour itself is a cold blue-white.
        assert_eq!(wash >> 24, 0x14);
        assert_eq!(wash & 0x00FF_FFFF, 0x0001_E33);
    }

    #[test]
    fn a_card_arrives_from_below_and_is_readable_almost_at_once() {
        let (offset, alpha) = card_enter(0.0);
        assert_eq!(alpha, 0.0);
        assert!((offset - 12.0).abs() < 0.001);
        // A third of the way in it is fully drawn, but still settling upward.
        let (offset, alpha) = card_enter(0.34);
        assert_eq!(alpha, 1.0);
        assert!(offset > 0.0 && offset < 12.0);
        let (offset, alpha) = card_enter(1.0);
        assert_eq!((offset, alpha), (0.0, 1.0));
    }

    #[test]
    fn the_playing_pulse_breathes_between_zero_and_one() {
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        for i in 0..200 {
            let v = now_playing_pulse(i as f32 * 0.05);
            assert!((0.0..=1.0).contains(&v));
            lo = lo.min(v);
            hi = hi.max(v);
        }
        assert!(hi - lo > 0.9, "the breath has to move: {lo}..{hi}");
    }
}
