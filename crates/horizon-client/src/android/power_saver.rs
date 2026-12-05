//! The battery and thermal state of an Android device, read straight from `BatteryManager` and
//! `PowerManager` through JNI — the same way `android/platform.rs` reads the vibrator.
//!
//! There is no Java file for this feature, on purpose: this repository keeps its own `.java`
//! bridges in the private tree (`tools/check_public_tree.py` lists each one by exact path), so a
//! new Java class would be a new exception there. Reading the two services directly needs none.
//!
//! * the battery comes from the sticky `ACTION_BATTERY_CHANGED` broadcast, read as the
//!   `BatteryManager` intent extras of `registerReceiver(null, filter)`: no receiver object, no
//!   callback, and `null` as the receiver means "give me the last state now";
//! * the thermal status comes from `PowerManager.getCurrentThermalStatus()`, a plain getter
//!   (Android 11+; `-1` where it does not exist).
//!
//! The register call is the only one with a side effect a caller can see: Android logs a warning
//! when a `null` receiver meets a filter that is not "protected". That warning is harmless and the
//! call is what the platform documents for reading the current battery state. Nothing here polls:
//! the reading is taken once a second from the game's own tick, and once a second from the
//! launcher's frame.
//!
//! Everything is failure-tolerant. A missing class, an older Android, a vendor build without one of
//! the services, a pending Java exception: every case is reported as "unknown", and the saver
//! treats unknown as plugged in and cool, so a device that cannot answer is never throttled on a
//! guess. No call here can panic or throw into the game loop.

use horizon_client::vortex_suite::PowerReading;
use jni::JavaVM;
use jni::objects::{JObject, JValue};
use std::cell::RefCell;

/// `Context.BATTERY_SERVICE`.
const BATTERY_SERVICE: &str = "batterymanager";
/// `Context.POWER_SERVICE`.
const POWER_SERVICE: &str = "power";
/// `Intent.ACTION_BATTERY_CHANGED`.
const ACTION_BATTERY_CHANGED: &str = "android.intent.action.BATTERY_CHANGED";

thread_local! {
    /// The two services, once found: a local-ref-free pair of global refs for this thread.
    static SERVICES: RefCell<Option<Services>> = const { RefCell::new(None) };
}

struct Services {
    battery: Option<jni::objects::GlobalRef>,
    power: Option<jni::objects::GlobalRef>,
}

/// Runs `f` with an attached thread and a local frame. `None` when there is no Android Activity (a
/// desktop build, or before the launcher has started) or the VM cannot be attached.
fn with_env<R>(f: impl FnOnce(&mut jni::JNIEnv<'_>, &JObject<'_>) -> Option<R>) -> Option<R> {
    crate::APP.with(|slot| {
        let app = slot.borrow();
        let app = app.as_ref()?;
        // AndroidApp keeps the VM and activity alive for this callback.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        env.with_local_frame(24, |env| -> jni::errors::Result<Option<R>> {
            let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
            Ok(f(env, &activity))
        })
        .ok()
        .flatten()
    })
}

/// The "battery" or "power" system service of the Activity, or `None` when this build has no such
/// service. The result is cached for the thread; a service that was missing is remembered as
/// missing, so a device without one costs one failed lookup and nothing after that.
fn service<'a>(
    env: &mut jni::JNIEnv<'a>,
    activity: &JObject<'_>,
    which: &str,
) -> Option<JObject<'a>> {
    let cached = SERVICES.with(|slot| {
        let mut slot = slot.borrow_mut();
        let services = slot.get_or_insert_with(|| Services {
            battery: global_of(env, activity, BATTERY_SERVICE),
            power: global_of(env, activity, POWER_SERVICE),
        });
        match which {
            BATTERY_SERVICE => services.battery.clone(),
            _ => services.power.clone(),
        }
    });
    let local = env.new_local_ref(cached?.as_obj()).ok()?;
    (!local.is_null()).then_some(local)
}

/// One lookup of `getSystemService(name)`, as a global ref. Any failure is cleared and is `None`.
fn global_of(
    env: &mut jni::JNIEnv<'_>,
    activity: &JObject<'_>,
    name: &str,
) -> Option<jni::objects::GlobalRef> {
    let result = (|| -> jni::errors::Result<JObject<'_>> {
        let key = JObject::from(env.new_string(name)?);
        let service = env
            .call_method(
                activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&key)],
            )?
            .l()?;
        Ok(service)
    })();
    match result {
        Ok(service) if !service.is_null() => env.new_global_ref(service).ok(),
        _ => {
            let _ = env.exception_clear();
            None
        }
    }
}

/// The sticky `ACTION_BATTERY_CHANGED` intent, read without a receiver object: `null` as the
/// receiver asks the platform for the current state as the call's result.
fn battery_intent<'a>(env: &mut jni::JNIEnv<'a>, activity: &JObject<'_>) -> Option<JObject<'a>> {
    let battery = service(env, activity, BATTERY_SERVICE)?;
    let read = (|| -> jni::errors::Result<JObject<'a>> {
        let action = JObject::from(env.new_string(ACTION_BATTERY_CHANGED)?);
        let filter = env.new_object(
            "android/content/IntentFilter",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action)],
        )?;
        env.call_method(
            &battery,
            "registerReceiver",
            "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
            &[JValue::Object(&JObject::null()), JValue::Object(&filter)],
        )?
        .l()
    })();
    match read {
        Ok(intent) if !intent.is_null() => Some(intent),
        Ok(_) => None,
        Err(_) => {
            // A stale cache (an Activity that went away) must not poison every later reading.
            SERVICES.with(|slot| *slot.borrow_mut() = None);
            let _ = env.exception_clear();
            None
        }
    }
}

/// The current battery percentage `0..=100`, or `-1` when the device will not say.
fn battery_percent(env: &mut jni::JNIEnv<'_>, activity: &JObject<'_>) -> i32 {
    let Some(intent) = battery_intent(&mut *env, activity) else {
        return -1;
    };
    let level = get_int_extra(env, &intent, "level", -1);
    let scale = get_int_extra(env, &intent, "scale", 100).max(1);
    if level < 0 {
        return -1;
    }
    ((level as f32 / scale as f32) * 100.0)
        .round()
        .clamp(0.0, 100.0) as i32
}

/// Whether the device is on a charger. Unknown counts as plugged in: the saver must not throttle a
/// device that cannot tell it is charging.
fn charging(env: &mut jni::JNIEnv<'_>, activity: &JObject<'_>) -> bool {
    let Some(intent) = battery_intent(&mut *env, activity) else {
        return true;
    };
    let status = get_int_extra(env, &intent, "status", -1);
    let plugged = get_int_extra(env, &intent, "plugged", 0);
    // BatteryManager.BATTERY_STATUS_CHARGING (2) / _FULL (5), or any `plugged` type.
    plugged != 0 || status == 2 || status == 5
}

/// `Intent.getIntExtra(key, fallback)`, with a cleared exception instead of one left pending.
fn get_int_extra(env: &mut jni::JNIEnv<'_>, intent: &JObject<'_>, key: &str, fallback: i32) -> i32 {
    let read = (|| -> jni::errors::Result<i32> {
        let key = JObject::from(env.new_string(key)?);
        env.call_method(
            intent,
            "getIntExtra",
            "(Ljava/lang/String;I)I",
            &[JValue::Object(&key), JValue::Int(fallback)],
        )?
        .i()
    })();
    read.unwrap_or(fallback)
}

/// `PowerManager.getCurrentThermalStatus()`: `0` none … `6` shutdown. `-1` when the getter does not
/// exist (Android 10 and older) or the device will not answer.
fn thermal_status(env: &mut jni::JNIEnv<'_>, activity: &JObject<'_>) -> i32 {
    let Some(power) = service(env, activity, POWER_SERVICE) else {
        return -1;
    };
    match env.call_method(&power, "getCurrentThermalStatus", "()I", &[]) {
        Ok(value) => value.i().unwrap_or(-1),
        Err(_) => {
            let _ = env.exception_clear();
            -1
        }
    }
}

/// Whether the display is on and unlocked, for the launcher's own saver. Unknown counts as
/// interactive, so a device that cannot say is never throttled on a guess.
pub fn screen_interactive() -> bool {
    with_env(|env, activity| {
        let Some(power) = service(env, activity, POWER_SERVICE) else {
            return Some(true);
        };
        let interactive = env
            .call_method(&power, "isInteractive", "()Z", &[])
            .and_then(|value| value.z())
            .unwrap_or(true);
        let _ = env.exception_clear();
        Some(interactive)
    })
    .unwrap_or(true)
}

/// The battery and thermal state, with the screen state the caller knows best.
///
/// `backgrounded` and `dimmed` are passed in rather than guessed: the game knows whether it is in
/// front (it stops receiving frames), and asking Android a second time would only disagree.
pub fn reading(backgrounded: bool, dimmed: bool) -> PowerReading {
    let measured = with_env(|env, activity| {
        Some((
            battery_percent(env, activity),
            charging(env, activity),
            thermal_status(env, activity),
        ))
    });
    let (percent, charging, thermal) = measured.unwrap_or((-1, true, -1));
    PowerReading {
        percent: if percent < 0 { -1.0 } else { percent as f32 },
        charging,
        thermal,
        backgrounded,
        dimmed,
    }
}

/// Whether a reading was taken at all (an Activity exists). Cheap: no JNI call.
pub fn available() -> bool {
    crate::APP.with(|slot| slot.borrow().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_build_reads_unknown_and_says_so() {
        // No Activity: every call is the "unknown" branch, and none of them panics.
        assert!(!available());
        assert!(screen_interactive());
        let reading = reading(true, true);
        assert_eq!(reading.percent, -1.0);
        assert!(reading.charging);
        assert_eq!(reading.thermal, -1);
        assert!(reading.backgrounded);
        assert!(reading.dimmed);
    }
}
