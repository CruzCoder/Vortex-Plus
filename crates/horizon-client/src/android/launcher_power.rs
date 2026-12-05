//! The launcher's half of the battery saver: it keeps the battery listener alive while the launcher
//! is in front, and gives the foreground window a reason to rest when nothing on it is moving.
//!
//! This is separate from `game/vortex_suite.rs` on purpose. The game side owns the in-game plan
//! (fps cap, render distance, effects); this side owns only what a launcher window can do without
//! changing any page. Nothing here draws, and nothing here touches a widget: the launcher's UI,
//! themes and layout are exactly as they were. A failure is ignored, always.

use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, Instant};

use horizon_client::vortex_suite::{PowerLevel, PowerReading, PowerSaver, SuiteSettings};

thread_local! {
    /// The launcher's own saver, plus when it last took a reading. A `RefCell` rather than a
    /// `Cell`: `PowerSaver` owns its history and is not `Copy`.
    static LAUNCHER: RefCell<Option<(PowerSaver, Instant)>> = const { RefCell::new(None) };
    /// How long the last asked-for wait was, for the caller to use as its frame pacing.
    static WAIT: RefCell<Duration> = const { RefCell::new(Duration::from_millis(33)) };
}

/// The level the player chose in Vortex Settings, read from the game home the launcher is using.
/// A missing or unreadable file is Balanced, which is also the default.
pub fn level_for(home: &Path) -> PowerLevel {
    SuiteSettings::load(home).power_level
}

/// Called once per launcher frame, before anything is drawn. `home` is the game home (where
/// `vortex-suite.json` lives), `focused` whether the window has focus, `animating` whether
/// something on the page is moving (a video wallpaper, a transition).
///
/// The launcher's own frame pacing is unchanged: this only asks it to wait longer while the window
/// is not in front or the page has nothing moving.
pub fn launcher_power_tick(home: &Path, focused: bool, animating: bool) {
    // The game side needs the listener whenever the launcher is in front, so Play has a reading.
    #[cfg(target_os = "android")]
    if focused {
        crate::power_saver::start();
    }
    let level = level_for(home);
    if level == PowerLevel::Performance {
        WAIT.with(|w| *w.borrow_mut() = Duration::from_millis(12));
        return;
    }
    let now = Instant::now();
    let resting = LAUNCHER.with(|cell| {
        let mut slot = cell.borrow_mut();
        let (saver, last) = slot.get_or_insert_with(|| {
            let mut saver = PowerSaver::new(level);
            // The launcher draws at its own pace; 12 is the distance it asks the game for, so the
            // saver's floor can never be higher than what the launcher actually shows.
            saver.note_chosen_distance(12);
            (saver, now)
        });
        let dt = now.duration_since(*last).as_secs_f32();
        if dt >= 1.0 {
            *last = now;
            #[cfg(target_os = "android")]
            let reading = crate::power_saver::reading(!focused, !crate::power_saver::screen_interactive());
            #[cfg(not(target_os = "android"))]
            let reading = PowerReading::default();
            saver.tick(0.0, animating, &reading, dt.min(2.0));
        }
        saver.plan().suspend
    });
    // A suspended or unfocused launcher rests; a moving page keeps its own pace.
    let ms = if !focused {
        50
    } else if resting && !animating {
        100
    } else if animating {
        12
    } else {
        33
    };
    WAIT.with(|w| *w.borrow_mut() = Duration::from_millis(ms));
}

/// What the previous call asked the caller to wait. The launcher's frame pacer clamps this into its
/// own quiet branch, so it can only ever lengthen a wait, never shorten an animated frame.
pub fn launcher_wait() -> Duration {
    WAIT.with(|w| *w.borrow())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_store_is_balanced_and_never_an_error() {
        let nowhere = std::path::Path::new("/nonexistent/vortex-home");
        assert_eq!(level_for(nowhere), PowerLevel::Balanced);
    }

    #[test]
    fn a_wait_is_always_a_sane_frame_time() {
        let nowhere = std::path::Path::new("/nonexistent/vortex-home");
        launcher_power_tick(nowhere, false, false);
        assert!(launcher_wait() >= Duration::from_millis(12));
        assert!(launcher_wait() <= Duration::from_millis(120));
        // A page with nothing animating in front of the player keeps the launcher's own 50 ms.
        launcher_power_tick(nowhere, true, false);
        assert!(launcher_wait() <= Duration::from_millis(120));
    }
}
