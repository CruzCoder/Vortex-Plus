//! What the launcher knows about its own frame, and the choices it makes from that: whether a
//! page is standing still enough to draw less often, what "Auto" settles on for this phone, and
//! the small readout the Performance page shows.
//!
//! Deliberately pure: a frame is a number of milliseconds here, not a GPU. The launcher feeds
//! measurements in and reads decisions out, so the same code runs in a test on a laptop.

/// How many frame times the rolling window keeps.
pub const SAMPLE: usize = 120;

/// A rolling window of frame times, in milliseconds.
///
/// One `push` per drawn frame. It keeps the mean and a p95 so the readout can say what a page
/// really costs rather than what one lucky frame cost. Nothing here allocates.
#[derive(Clone, Debug)]
pub struct FrameWindow {
    samples: [f32; SAMPLE],
    next: usize,
    len: usize,
}

impl Default for FrameWindow {
    fn default() -> Self {
        Self { samples: [0.0; SAMPLE], next: 0, len: 0 }
    }
}

impl FrameWindow {
    pub fn push(&mut self, ms: f32) {
        if !ms.is_finite() || ms < 0.0 {
            return;
        }
        self.samples[self.next] = ms.min(1000.0);
        self.next = (self.next + 1) % SAMPLE;
        self.len = (self.len + 1).min(SAMPLE);
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// The average of the filled window, 0.0 while it holds nothing.
    pub fn mean_ms(&self) -> f32 {
        if self.len == 0 {
            return 0.0;
        }
        let sum: f32 = self.samples[..self.len].iter().sum();
        sum / self.len as f32
    }

    /// Frames per second the mean implies. Zero while the window holds nothing.
    pub fn fps(&self) -> f32 {
        let mean = self.mean_ms();
        if mean <= 0.001 {
            return 0.0;
        }
        1000.0 / mean
    }

    /// The slow tail: the 95th percentile of the window, so one long frame in twenty shows up
    /// even when the average looks healthy.
    pub fn p95_ms(&self) -> f32 {
        if self.len == 0 {
            return 0.0;
        }
        let mut sorted = self.samples;
        let filled = &mut sorted[..self.len];
        sort_ascending(filled);
        let idx = ((self.len as f32 - 1.0) * 0.95).round() as usize;
        filled[idx.min(self.len - 1)]
    }

    pub fn clear(&mut self) {
        self.samples = [0.0; SAMPLE];
        self.next = 0;
        self.len = 0;
    }
}

/// A tiny insertion sort: the window is at most a couple of hundred long and this runs at most
/// once a frame, so it is cheaper than reaching for a full sort routine.
fn sort_ascending(values: &mut [f32]) {
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 && values[j - 1] > values[j] {
            values.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// What Auto settles on for a phone, from what the launcher has measured so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoTier {
    /// Everything on: snow in motion, live background, the music page breathing.
    Full,
    /// Live backgrounds hold as a still poster; snow and page motion keep going.
    Steady,
    /// A still launcher: nothing moves on its own, pages rest longest.
    Still,
}

impl AutoTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Steady => "Steady",
            Self::Still => "Still",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Full => "Every effect on: falling snow, live wallpapers, animated cards.",
            Self::Steady => "Live wallpapers hold still; snow and page motion keep going.",
            Self::Still => "A still launcher: nothing moves on its own, frames rest longest.",
        }
    }
}

/// The tier the measurements point at.
///
/// `mean_ms` is the launcher's own frame time while it was redrawing. Two numbers decide it:
/// the average (is the phone keeping up at all?) and the slow tail (does it hitch?). A phone
/// that holds 60 fps stays on Full; one that averages below 50 fps, or hitches past 60 ms, is
/// asked to give something up.
pub fn tier_for(mean_ms: f32, p95_ms: f32) -> AutoTier {
    // No measurement yet is not a reason to take anything away.
    if mean_ms <= 0.0 {
        return AutoTier::Full;
    }
    if p95_ms >= 60.0 || mean_ms >= 33.0 {
        AutoTier::Still
    } else if p95_ms >= 26.0 || mean_ms >= 20.0 {
        AutoTier::Steady
    } else {
        AutoTier::Full
    }
}

/// The number over the readout: "58 fps", or a dash before the first frame is measured.
pub fn fps_text(fps: f32) -> String {
    if fps <= 0.5 {
        "—".to_owned()
    } else {
        format!("{fps:.0} fps")
    }
}

/// "16.7 ms avg · 21.4 ms p95", the frame numbers beside the readout, or a dash.
pub fn frame_text(mean_ms: f32, p95_ms: f32) -> String {
    if mean_ms <= 0.0 {
        return "—".to_owned();
    }
    format!("{mean_ms:.1} ms avg · {p95_ms:.1} ms p95")
}

/// How long a page may rest between frames, in milliseconds.
///
/// The launcher's pacer already asks for a wait; this only makes that wait *longer* when the
/// page is standing still. A page that is animating always gets its own fast pace back, so this
/// can never slow a transition down.
pub fn rest_ms(base_ms: u64, animating: bool, tier: AutoTier) -> u64 {
    if animating {
        return base_ms.min(16);
    }
    let floor = match tier {
        AutoTier::Full => 33,
        AutoTier::Steady => 50,
        AutoTier::Still => 100,
    };
    base_ms.max(floor).min(250)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_window_reads_as_nothing_rather_than_zero_fps() {
        let window = FrameWindow::default();
        assert_eq!(window.mean_ms(), 0.0);
        assert_eq!(window.fps(), 0.0);
        assert_eq!(window.p95_ms(), 0.0);
        assert_eq!(fps_text(window.fps()), "—");
        assert_eq!(frame_text(0.0, 0.0), "—");
    }

    #[test]
    fn a_steady_sixty_reads_as_sixty() {
        let mut window = FrameWindow::default();
        for _ in 0..30 {
            window.push(16.7);
        }
        assert!((window.fps() - 59.9).abs() < 0.5, "{}", window.fps());
        assert!((window.p95_ms() - 16.7).abs() < 0.01);
        assert!(fps_text(window.fps()).starts_with("60"));
    }

    #[test]
    fn one_long_frame_shows_up_in_the_tail_not_the_average() {
        let mut window = FrameWindow::default();
        for _ in 0..20 {
            window.push(10.0);
        }
        window.push(200.0);
        assert!((window.mean_ms() - 19.0).abs() < 0.5, "{}", window.mean_ms());
        assert!(window.p95_ms() >= 10.0);
        assert_eq!(window.len(), 21);
    }

    #[test]
    fn a_bad_measurement_is_refused_rather_than_poisoning_the_window() {
        let mut window = FrameWindow::default();
        window.push(f32::NAN);
        window.push(-4.0);
        assert!(window.is_empty());
        window.push(1e9);
        assert!(window.mean_ms() <= 1000.0);
    }

    #[test]
    fn auto_gives_something_up_only_when_the_phone_is_struggling() {
        assert_eq!(tier_for(0.0, 0.0), AutoTier::Full);
        assert_eq!(tier_for(17.0, 22.0), AutoTier::Full);
        assert_eq!(tier_for(22.0, 40.0), AutoTier::Steady);
        assert_eq!(tier_for(17.0, 70.0), AutoTier::Still);
        assert_eq!(tier_for(40.0, 20.0), AutoTier::Still);
    }

    #[test]
    fn a_resting_page_may_rest_but_a_moving_one_never_slows() {
        for tier in [AutoTier::Full, AutoTier::Steady, AutoTier::Still] {
            assert!(rest_ms(12, true, tier) <= 16);
        }
        assert_eq!(rest_ms(100, false, AutoTier::Full), 100);
        assert_eq!(rest_ms(20, false, AutoTier::Steady), 50);
        assert_eq!(rest_ms(20, false, AutoTier::Still), 100);
        // The clamp keeps a sleepy page from reading as a frozen one.
        assert_eq!(rest_ms(900, false, AutoTier::Still), 250);
    }

    #[test]
    fn the_window_is_a_ring_and_never_keeps_more_than_a_sample() {
        let mut window = FrameWindow::default();
        for _ in 0..SAMPLE * 3 {
            window.push(8.0);
        }
        assert_eq!(window.len(), SAMPLE);
        assert!((window.mean_ms() - 8.0).abs() < 0.01);
        window.clear();
        assert!(window.is_empty());
    }
}
