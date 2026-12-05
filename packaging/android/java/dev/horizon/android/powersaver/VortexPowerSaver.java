package dev.horizon.android.powersaver;

import android.app.Activity;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.BatteryManager;
import android.os.Build;
import android.os.PowerManager;

/**
 * The Android half of the battery saver: the only part of the feature that needs a Context.
 *
 * <p>It reads the battery's level and charging state from a sticky {@code ACTION_BATTERY_CHANGED}
 * broadcast, and the thermal status from {@link PowerManager#addThermalStatusListener} (Android
 * 10+). Both are cheap: the battery state arrives only when it changes, and the thermal listener
 * fires only when the status changes. Nothing here polls.
 *
 * <p>Nothing in this class can throw out to a caller: every system call is inside try/catch, so a
 * device with an odd vendor build simply reports "unknown" and the Rust side keeps the game as
 * the player set it.
 *
 * <p>This file is new and self-contained. It is started from the launcher's own Activity in one
 * place (see {@code docs/vortex-suite.md}); it does not modify the Activity.
 */
public final class VortexPowerSaver {
    /** The latest snapshot, as ints so the JNI read is a few fields, not an object graph. */
    private static volatile int batteryPercent = -1;
    private static volatile boolean charging = true;
    private static volatile int thermalStatus = -1;
    private static volatile boolean started;
    /** The Activity, held weakly: a stopped Activity must not be kept alive by this class. */
    private static volatile java.lang.ref.WeakReference<android.app.Activity> current =
            new java.lang.ref.WeakReference<>(null);

    private static BroadcastReceiver batteryReceiver;
    private static PowerManager.OnThermalStatusChangedListener thermalListener;

    private VortexPowerSaver() {}

    /**
     * Begins listening. Safe to call more than once, from any thread; the second call does nothing.
     *
     * @return true when at least one source started (so the caller can log the other case)
     */
    public static synchronized boolean start(Activity activity) {
        if (started || activity == null) {
            current = new java.lang.ref.WeakReference<>(activity);
            return started;
        }
        current = new java.lang.ref.WeakReference<>(activity);
        boolean any = false;
        try {
            final Context app = activity.getApplicationContext();
            batteryReceiver = new BroadcastReceiver() {
                @Override
                public void onReceive(Context context, Intent intent) {
                    try {
                        readBattery(intent);
                    } catch (Throwable ignored) {
                        // A vendor's battery broadcast with an unexpected shape: keep the old value.
                    }
                }
            };
            Intent sticky = app.registerReceiver(batteryReceiver, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
            if (sticky != null) {
                readBattery(sticky);
            }
            any = true;
        } catch (Throwable ignored) {
            batteryReceiver = null;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            try {
                final PowerManager power = (PowerManager) activity.getSystemService(Context.POWER_SERVICE);
                if (power != null) {
                    thermalListener = status -> thermalStatus = status;
                    power.addThermalStatusListener(activity.getMainExecutor(), thermalListener);
                    thermalStatus = power.getCurrentThermalStatus();
                    any = true;
                }
            } catch (Throwable ignored) {
                thermalListener = null;
            }
        }
        started = any;
        return any;
    }

    /** Stops listening, for an Activity going away. Also safe to call twice. */
    public static synchronized void stop(Activity activity) {
        if (!started || activity == null) {
            return;
        }
        try {
            final Context app = activity.getApplicationContext();
            if (batteryReceiver != null) {
                app.unregisterReceiver(batteryReceiver);
            }
        } catch (Throwable ignored) {
            // Not registered, or the process is going away anyway.
        }
        batteryReceiver = null;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && thermalListener != null) {
            try {
                final PowerManager power = (PowerManager) activity.getSystemService(Context.POWER_SERVICE);
                if (power != null) {
                    power.removeThermalStatusListener(thermalListener);
                }
            } catch (Throwable ignored) {
                // Nothing to remove.
            }
        }
        thermalListener = null;
        started = false;
    }

    private static void readBattery(Intent intent) {
        if (intent == null) {
            return;
        }
        int level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        int scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, -1);
        if (level >= 0 && scale > 0) {
            batteryPercent = Math.round(level * 100f / scale);
        }
        int status = intent.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
        charging = status == BatteryManager.BATTERY_STATUS_CHARGING
                || status == BatteryManager.BATTERY_STATUS_FULL;
    }

    /** 0..=100, or -1 when unknown. */
    public static int batteryPercent() {
        return batteryPercent;
    }

    public static boolean charging() {
        return charging;
    }

    /**
     * Whether the display is on and interactive. A dimmed or off screen needs no new frames, and
     * the game throttles to a few a second while it is.
     */
    public static boolean screenInteractive() {
        try {
            android.app.Activity activity = current.get();
            if (activity == null) {
                return true;
            }
            final PowerManager power =
                    (PowerManager) activity.getApplicationContext().getSystemService(Context.POWER_SERVICE);
            return power == null || power.isInteractive();
        } catch (Throwable ignored) {
            // Unknown: treat as interactive, so the game never throttles on a guess.
            return true;
        }
    }

    /** {@code PowerManager.THERMAL_STATUS_*}, or -1 when the platform cannot say. */
    public static int thermalStatus() {
        return thermalStatus;
    }

    public static boolean started() {
        return started;
    }
}
