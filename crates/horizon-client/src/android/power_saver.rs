//! The bridge to `dev.horizon.android.powersaver.VortexPowerSaver`: the Android battery and
//! thermal state, read once a second for the power saver.
//!
//! Same shape as the rest of `android::` — the Activity is reached through `crate::APP` and its JNI
//! handle, so nothing has to be exported into the Java side — but it is a file of its own, and
//! every failure (no Activity yet, an older Android, a vendor build without the class) is reported
//! as "unknown" rather than as an error. The saver treats "unknown" as plugged in and cool.
//!
//! `README` of the feature lives in `docs/vortex-suite.md`.

use crate::vortex_suite::PowerReading;
use jni::JNIEnv;
use jni::objects::JObject;
use jni::JavaVM;
use std::cell::Cell;

const CLASS: &str = "dev/horizon/android/powersaver/VortexPowerSaver";

thread_local! {
    /// Cached class lookup result for this thread: one lookup, then plain calls.
    static CLASS_READY: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Runs `f` with an attached thread and a local frame. Returns `None` when there is no Android
/// Activity (a desktop build, or before the launcher has started) or the VM cannot be attached.
fn with_env<R>(f: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> Option<R>) -> Option<R> {
    crate::APP.with(|slot| {
        let app = slot.borrow();
        let app = app.as_ref()?;
        // AndroidApp keeps the VM and activity alive for this callback.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let result = env
            .with_local_frame(8, |env| {
                let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
                Ok(f(env, &activity))
            })
            .ok()?;
        result
    })
}

/// A static int of `CLASS`, or `fallback` when the class or the call is missing.
fn static_int(name: &str, fallback: i32) -> i32 {
    with_env(|env, _| {
        let Ok(class) = env.find_class(CLASS) else {
            // The class is not in this build: remember it, so later calls cost nothing.
            let _ = env.exception_clear();
            return Some(fallback);
        };
        match env.call_static_method(class, name, "()I", &[]) {
            Ok(value) => value.i().ok(),
            Err(_) => {
                let _ = env.exception_clear();
                None
            }
        }
        .or(Some(fallback))
    })
    .unwrap_or(fallback)
}

/// A static boolean of `CLASS`, or `fallback`.
fn static_bool(name: &str, fallback: bool) -> bool {
    with_env(|env, _| {
        let Ok(class) = env.find_class(CLASS) else {
            let _ = env.exception_clear();
            return Some(fallback);
        };
        match env.call_static_method(class, name, "()Z", &[]) {
            Ok(value) => value.z().ok(),
            Err(_) => {
                let _ = env.exception_clear();
                None
            }
        }
        .or(Some(fallback))
    })
    .unwrap_or(fallback)
}

/// Asks the Activity to begin listening. Called once by the launcher after its Activity exists.
/// A build without the class, or an Activity that is already gone, is not an error.
pub fn start() {
    let _ = with_env(|env, activity| {
        let Ok(class) = env.find_class(CLASS) else {
            let _ = env.exception_clear();
            return Some(());
        };
        let result = env.call_static_method(
            class,
            "start",
            "(Landroid/app/Activity;)Z",
            &[jni::objects::JValue::Object(activity)],
        );
        if result.is_err() {
            let _ = env.exception_clear();
        }
        Some(())
    });
}

/// The battery and thermal state, with the screen state the caller knows best.
///
/// `backgrounded` and `dimmed` are passed in rather than guessed: the game knows whether it is in
/// front (it stops receiving frames) and whether the display is interactive, and asking Android a
/// second time would only disagree.
pub fn reading(backgrounded: bool, dimmed: bool) -> PowerReading {
    let percent = static_int("batteryPercent", -1);
    let thermal = static_int("thermalStatus", -1);
    PowerReading {
        percent: if percent < 0 { -1.0 } else { percent as f32 },
        // An unknown charging state is treated as plugged in: better to run the game at the
        // player's pace than to throttle a device that cannot tell us it is on a charger.
        charging: static_bool("charging", true),
        thermal,
        backgrounded,
        dimmed,
    }
}

/// Whether the display is on and interactive, for the launcher's own saver. Unknown counts as
/// interactive, so a device that cannot say is never throttled on a guess.
pub fn screen_interactive() -> bool {
    static_bool("screenInteractive", true)
}

/// Cheap check, for a caller that would rather not ask for a reading every frame.
pub fn available() -> bool {
    static_bool("started", false)
}
