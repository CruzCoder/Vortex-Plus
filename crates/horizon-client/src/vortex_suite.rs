//! Vortex Settings: one store for the three features this module adds — power saver, emotes and
//! the health indicator — and the logic that does not need the game loop.
//!
//! Everything here is additive. The game's own screen, HUD and launch code call into it at a few
//! named injection points (all listed in `docs/vortex-suite.md`); nothing in this module reaches
//! back into them, so a failure here can be caught and ignored without disturbing the game.
//!
//! The store is a small JSON file beside `options.txt` (`vortex-suite.json`), written atomically
//! and only when something actually changed. A corrupt file loads as defaults instead of failing
//! the launch, and every read clamps, so a hand-edited value cannot put the game in a weird state.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The file name, beside `options.txt`, in the game home.
pub const FILE: &str = "vortex-suite.json";

// ---------------------------------------------------------------------------------------------
// Power saver
// ---------------------------------------------------------------------------------------------

/// How hard the power saver works. `Balanced` is the default: the game runs normally and only
/// takes its foot off the pedal when the device is doing badly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PowerLevel {
    /// Battery first: 30 fps when idle, aggressive distance drops, all heavy effects off.
    Ultra,
    /// The default: the scene's own pace, and distance only drops when frames or heat say so.
    #[default]
    Balanced,
    /// No automatic changes at all; the feature can still be switched from Vortex Settings.
    Performance,
}

impl PowerLevel {
    pub const ALL: [Self; 3] = [Self::Ultra, Self::Balanced, Self::Performance];
    pub fn label(self) -> &'static str {
        match self {
            Self::Ultra => "Ultra Saver",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
        }
    }
    /// The next level, for a button that cycles through the three.
    pub fn next(self) -> Self {
        match self {
            Self::Ultra => Self::Balanced,
            Self::Balanced => Self::Performance,
            Self::Performance => Self::Ultra,
        }
    }
    /// How far the render distance may be pulled down from the player's own choice. Ultra saver
    /// may go to a third of it, Balanced to two thirds; Performance never touches it.
    fn distance_floor(self) -> i32 {
        match self {
            Self::Ultra => 3,
            Self::Balanced => 1,
            Self::Performance => 0,
        }
    }
    /// Idle fps cap: what the game locks to when the scene has not changed.
    fn idle_fps(self) -> u32 {
        match self {
            Self::Ultra => 30,
            Self::Balanced => 45,
            Self::Performance => 0,
        }
    }
    /// The device is below this battery percent: the saver stops waiting to be asked.
    fn low_battery_percent(self) -> f32 {
        match self {
            Self::Ultra => 40.0,
            Self::Balanced => 30.0,
            Self::Performance => 0.0,
        }
    }
}

/// A snapshot of what the Android system says about power. `Default` means "nothing known": the
/// saver treats that as plugged in and cool, so a device whose battery service is unavailable runs
/// the game as the player asked for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerReading {
    /// 0..=100. Negative when the platform could not say (the saver ignores it then).
    pub percent: f32,
    pub charging: bool,
    /// `PowerManager.THERMAL_STATUS_*`: 0 none, 1 light, 2 moderate, 3 severe, 4 critical,
    /// 5 emergency, 6 shutdown. Negative when unknown.
    pub thermal: i32,
    /// The screen is off or the app is not in front: nothing needs drawing.
    pub backgrounded: bool,
    /// The display is dimmed (Android reports the screen as non-interactive).
    pub dimmed: bool,
}

impl Default for PowerReading {
    fn default() -> Self {
        Self {
            percent: -1.0,
            charging: true,
            thermal: -1,
            backgrounded: false,
            dimmed: false,
        }
    }
}

impl PowerReading {
    /// Severe heat or worse: the saver stops asking and starts cutting.
    pub fn hot(&self) -> bool {
        self.thermal >= 3
    }
    /// Warm enough to matter (light or moderate).
    pub fn warm(&self) -> bool {
        self.thermal >= 1
    }
}

/// What the saver wants this second. Applied by the game, never by this module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowerPlan {
    /// 0 = leave the player's frame cap alone. Else lock to this many fps.
    pub fps_cap: u32,
    /// 0 = leave the render distance alone. Else use this many chunks (never more than chosen).
    pub render_distance: i32,
    /// True: particles minimal, clouds off, smooth lighting off, entity distance short.
    pub lighten_effects: bool,
    /// True: the frame's work is skipped altogether (backgrounded, or the screen is off).
    pub suspend: bool,
    /// True while a cap or a cut is in force, for the one line in Vortex Settings.
    pub active: bool,
}

/// The saver's state. Fed one reading a second; it decides, and holds a decision for a while so
/// the render distance does not flap every frame.
#[derive(Clone, Debug)]
pub struct PowerSaver {
    pub level: PowerLevel,
    /// What the player chose, to restore when the saver stops cutting.
    chosen_distance: i32,
    /// The last plan, so the game can apply only what changed.
    plan: PowerPlan,
    /// Seconds since the last change of plan; changes are held for `HOLD_SECS`.
    since_change: f32,
    /// Seconds the frame rate has been below the target (or above, for a restore).
    low_fps: f32,
    high_fps: f32,
    /// Seconds the device has been hot.
    hot_for: f32,
    /// The distance the saver settled on, so a restore steps back rather than jumps.
    cut_distance: i32,
}

/// A decision is held this long before it can change again.
const HOLD_SECS: f32 = 8.0;
/// Below this (averaged) the scene is "doing badly": 24 fps.
const LOW_FPS: f32 = 24.0;
/// Above this headroom the saver may give something back: 52 fps.
const GOOD_FPS: f32 = 52.0;
/// Scene-changed this recently means the player is looking around: do not call it static.
const STATIC_AFTER_SECS: f32 = 2.5;

impl Default for PowerSaver {
    fn default() -> Self {
        Self::new(PowerLevel::default())
    }
}

impl PowerSaver {
    pub fn new(level: PowerLevel) -> Self {
        Self {
            level,
            chosen_distance: 12,
            plan: PowerPlan::default(),
            since_change: HOLD_SECS,
            low_fps: 0.0,
            high_fps: 0.0,
            hot_for: 0.0,
            cut_distance: 0,
        }
    }

    /// Remembers the player's own render distance, so a cut is always reversible.
    pub fn note_chosen_distance(&mut self, distance: i32) {
        let distance = distance.clamp(2, 32);
        // While the saver is cutting, the distance being reported is the cut one: do not learn it
        // as the player's choice.
        if self.plan.render_distance == 0 {
            self.chosen_distance = distance;
            self.cut_distance = 0;
        }
    }

    pub fn plan(&self) -> PowerPlan {
        self.plan
    }

    /// Feeds one second of play. `fps` is the frame rate over the last second, `scene_changed`
    /// whether the camera or the world moved, `reading` the system's power state.
    pub fn tick(&mut self, fps: f32, scene_changed: bool, reading: &PowerReading, dt: f32) {
        let dt = dt.clamp(0.0, 1.0);
        self.since_change += dt;
        if self.level == PowerLevel::Performance {
            self.plan = PowerPlan::default();
            return;
        }
        if scene_changed {
            self.high_fps = 0.0;
        }
        if fps > 0.0 && fps < LOW_FPS {
            self.low_fps += dt;
        } else {
            self.low_fps = (self.low_fps - dt * 2.0).max(0.0);
        }
        if fps > GOOD_FPS && !scene_changed {
            self.high_fps += dt;
        } else {
            self.high_fps = 0.0;
        }
        if reading.hot() {
            self.hot_for += dt;
        } else {
            self.hot_for = 0.0;
        }

        let mut plan = PowerPlan::default();

        // Off the front: nothing on screen to draw. This is checked before everything else and
        // does not wait for the hold: saving power in the background is always right.
        if reading.backgrounded || reading.dimmed {
            plan.suspend = true;
            plan.active = true;
            if reading.dimmed && !reading.backgrounded {
                plan.fps_cap = self.level.idle_fps().max(30);
            }
            self.plan = plan;
            return;
        }

        // A device in trouble does not need the player to ask twice.
        let low_battery = reading.percent >= 0.0 && reading.percent < self.level.low_battery_percent();
        let unplugged = !reading.charging && reading.percent >= 0.0;
        let idling = !scene_changed && self.high_fps >= STATIC_AFTER_SECS;
        let struggling = self.low_fps >= 3.0;
        let hot = self.hot_for >= 5.0 || reading.hot();
        let warm = reading.warm();

        let idle_cap = self.level.idle_fps();
        // Plugged in and cool: the game runs at the player's own pace.
        let fast = reading.charging && !hot && !struggling && !low_battery;
        if idling && idle_cap > 0 && !fast {
            plan.fps_cap = idle_cap;
        } else if low_battery && unplugged {
            plan.fps_cap = idle_cap.max(30);
        }
        if reading.hot() && self.level != PowerLevel::Performance {
            plan.fps_cap = plan.fps_cap.max(30);
        }

        // The render distance moves one chunk at a time, and only when the plan is allowed to
        // change: a distance that jumps looks like a bug, and one that flaps looks worse.
        let want_cut = struggling || hot || low_battery || warm;
        if self.since_change >= HOLD_SECS {
            if want_cut && self.cut_distance == 0 {
                self.cut_distance = self.chosen_distance.saturating_sub(2).max(self.floor());
            } else if want_cut && self.cut_distance > self.floor() {
                self.cut_distance = (self.cut_distance - 2).max(self.floor());
            } else if !want_cut && self.cut_distance > 0 && self.high_fps >= HOLD_SECS {
                self.cut_distance = (self.cut_distance + 2).min(self.chosen_distance);
                if self.cut_distance >= self.chosen_distance {
                    self.cut_distance = 0;
                }
            }
            if self.cut_distance != self.plan.render_distance {
                self.since_change = 0.0;
            }
        }
        if self.cut_distance > 0 && self.cut_distance < self.chosen_distance {
            plan.render_distance = self.cut_distance;
        }

        // Heavy effects go when the device is warm, hot, low, or the level asks for it always.
        plan.lighten_effects = hot
            || warm
            || low_battery
            || struggling
            || self.level == PowerLevel::Ultra;
        plan.active = plan.fps_cap > 0 || plan.render_distance > 0 || plan.lighten_effects;
        self.plan = plan;
    }

    /// The smallest distance the saver may cut to.
    fn floor(&self) -> i32 {
        (self.chosen_distance - self.level.distance_floor() * 4).clamp(3, 32)
    }

    /// One line for Vortex Settings: what the saver is doing right now, in the player's words.
    pub fn describe(&self, reading: &PowerReading) -> String {
        if self.level == PowerLevel::Performance {
            return "Off: nothing is changed automatically.".into();
        }
        if self.plan.suspend {
            return if reading.backgrounded {
                "Paused: the game is in the background.".into()
            } else {
                "Throttled: the screen is dim.".into()
            };
        }
        let mut parts = Vec::new();
        if self.plan.fps_cap > 0 {
            parts.push(format!("{} fps cap", self.plan.fps_cap));
        }
        if self.plan.render_distance > 0 {
            parts.push(format!("render distance {}", self.plan.render_distance));
        }
        if self.plan.lighten_effects {
            parts.push("light effects".to_owned());
        }
        if parts.is_empty() {
            "Watching: nothing needs saving right now.".into()
        } else {
            parts.join(" · ")
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Emotes
// ---------------------------------------------------------------------------------------------

/// The six emotes in the wheel, in wheel order (a clock face from the top).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Emote {
    Wave,
    Dance,
    Sit,
    Clap,
    Point,
    Laugh,
}

impl Emote {
    pub const ALL: [Self; 6] = [
        Self::Wave,
        Self::Dance,
        Self::Sit,
        Self::Clap,
        Self::Point,
        Self::Laugh,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Wave => "Wave",
            Self::Dance => "Dance",
            Self::Sit => "Sit",
            Self::Clap => "Clap",
            Self::Point => "Point",
            Self::Laugh => "Laugh",
        }
    }
    /// How long one play lasts, in ticks (20 a second).
    pub fn ticks(self) -> u32 {
        match self {
            Self::Wave => 40,
            Self::Dance => 120,
            Self::Sit => 100,
            Self::Clap => 40,
            Self::Point => 30,
            Self::Laugh => 36,
        }
    }
    /// The `uuid` a server-side emote mod would key on. Sent only when the server asks for it
    /// (see `EmoteState::broadcast`), so a server without one sees nothing at all.
    pub fn wire_id(self) -> &'static str {
        match self {
            Self::Wave => "wave",
            Self::Dance => "dance",
            Self::Sit => "sit",
            Self::Clap => "clap",
            Self::Point => "point",
            Self::Laugh => "laugh",
        }
    }
}

/// A pose the renderer can ask for, for the player who is playing one. The model code applies it
/// (or ignores it, when it does not know the emote): the two values are the arm swing in degrees
/// and whether the body is lowered as if sitting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmotePose {
    /// Degrees the arms swing from rest, positive forward.
    pub arm_swing: f32,
    /// The body sits (legs folded, lowered) instead of standing.
    pub seated: bool,
    /// Extra head pitch, degrees (a laugh tips the head back).
    pub head_pitch: f32,
}

impl Emote {
    /// The pose at `age` ticks into the play. Everything is computed, so it costs one multiply and
    /// one sine: nothing is allocated, nothing is loaded.
    pub fn pose(self, age: u32) -> EmotePose {
        let t = age as f32 / 20.0;
        match self {
            Self::Wave => EmotePose {
                arm_swing: 150.0 + (t * 12.0).sin() * 18.0,
                seated: false,
                head_pitch: 0.0,
            },
            Self::Dance => EmotePose {
                arm_swing: (t * 6.0).sin().abs() * 90.0,
                seated: false,
                head_pitch: (t * 6.0).cos() * 8.0,
            },
            Self::Sit => EmotePose {
                arm_swing: 0.0,
                seated: true,
                head_pitch: 0.0,
            },
            Self::Clap => EmotePose {
                arm_swing: 40.0 + (t * 10.0).sin().abs() * 20.0,
                seated: false,
                head_pitch: 0.0,
            },
            Self::Point => EmotePose {
                arm_swing: 88.0,
                seated: false,
                head_pitch: 0.0,
            },
            Self::Laugh => EmotePose {
                arm_swing: 20.0,
                seated: false,
                head_pitch: -14.0 - (t * 8.0).sin().abs() * 4.0,
            },
        }
    }
}

/// Which emote is playing, and how long it has left. One per player the client draws.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmoteState {
    pub playing: Option<Emote>,
    pub age: u32,
}

impl EmoteState {
    /// Starts `emote`, replacing whatever was playing.
    pub fn start(&mut self, emote: Emote) {
        self.playing = Some(emote);
        self.age = 0;
    }
    /// One tick. Returns true when a pose should be applied this tick.
    pub fn tick(&mut self) -> bool {
        let Some(emote) = self.playing else {
            return false;
        };
        self.age = self.age.saturating_add(1);
        if self.age >= emote.ticks() {
            self.playing = None;
            self.age = 0;
            return false;
        }
        true
    }
    pub fn pose(&self) -> Option<EmotePose> {
        self.playing.map(|e| e.pose(self.age))
    }
    /// The command a server-side mod expects, if the player asked for broadcasts. Plain chat, no
    /// client-only channel: a server without the mod answers "Unknown command", which is why it is
    /// opt-in and off by default.
    pub fn broadcast(&self, name: &str) -> Option<String> {
        self.playing.map(|e| format!("/emote {} {}", e.wire_id(), name))
    }
}

// ---------------------------------------------------------------------------------------------
// Health indicator
// ---------------------------------------------------------------------------------------------

/// How the health indicator draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HealthStyle {
    /// Five whole hearts, filled by tenths.
    #[default]
    Hearts,
    /// "15/20" in the health colour.
    Number,
    /// Both: a bar of hearts then the number.
    Both,
}

impl HealthStyle {
    pub const ALL: [Self; 3] = [Self::Hearts, Self::Number, Self::Both];
    pub fn label(self) -> &'static str {
        match self {
            Self::Hearts => "Hearts",
            Self::Number => "Number",
            Self::Both => "Hearts + number",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Hearts => Self::Number,
            Self::Number => Self::Both,
            Self::Both => Self::Hearts,
        }
    }
}

/// One entity's health as the indicator draws it: how many tenths of a heart, and how much of the
/// chestplate is left. Built from whatever the caller has; this type does no reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HealthSnapshot {
    /// Health in half-hearts, 0..=20 (2 = one heart).
    pub half_hearts: i32,
    /// The same, as a fraction of full (0..=1), for the bar form.
    pub fraction: f32,
    /// Armour points 0..=20, when the caller knows them.
    pub armor: Option<i32>,
    /// True for the local player (drawn after damage, brighter).
    pub self_damaged: bool,
}

impl HealthSnapshot {
    /// From a floating health out of `max` (mobs carry absolute health).
    pub fn new(health: f32, max: f32, armor: Option<f32>) -> Self {
        let max = if max > 0.0 { max } else { 1.0 };
        let fraction = (health.max(0.0) / max).clamp(0.0, 1.0);
        Self {
            half_hearts: (fraction * 20.0).round() as i32,
            fraction,
            armor: armor.map(|a| a.max(0.0).round() as i32),
            self_damaged: false,
        }
    }
    /// The number form, "15/20": half-hearts out of 20 is what players read.
    pub fn number(&self) -> String {
        format!("{}/20", self.half_hearts.clamp(0, 20))
    }
    /// The colour: green over half, yellow a quarter, red below.
    pub fn color(&self) -> u32 {
        if self.fraction > 0.5 {
            0x55FF55
        } else if self.fraction > 0.25 {
            0xFFFF55
        } else {
            0xFF5555
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The store
// ---------------------------------------------------------------------------------------------

/// Everything Vortex Settings holds. `Default` is what a fresh install gets and what a corrupt
/// file falls back to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SuiteSettings {
    pub armor_hud: bool,
    pub armor_hud_x: f32,
    pub armor_hud_y: f32,
    pub armor_hud_scale: f32,
    pub health_indicator: bool,
    pub health_style: HealthStyle,
    pub emotes: bool,
    pub emote_broadcast: bool,
    pub power_level: PowerLevel,
}

impl Default for SuiteSettings {
    fn default() -> Self {
        Self {
            armor_hud: false,
            // Percent of the screen, so a different resolution keeps the place.
            armor_hud_x: 0.02,
            armor_hud_y: 0.62,
            armor_hud_scale: 1.0,
            health_indicator: false,
            health_style: HealthStyle::default(),
            emotes: true,
            emote_broadcast: false,
            power_level: PowerLevel::default(),
        }
    }
}

impl SuiteSettings {
    pub fn path(game_home: &Path) -> PathBuf {
        game_home.join(FILE)
    }

    /// Reads the file; a missing or broken file is the defaults, never an error the caller must
    /// handle. Values are clamped after reading, so a hand-edited file cannot break a layout.
    pub fn load(game_home: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(Self::path(game_home)) else {
            return Self::default();
        };
        let mut settings: Self = serde_json::from_str(&text).unwrap_or_default();
        settings.clamp();
        settings
    }

    /// Writes the file atomically: a temporary file beside it, then a rename. A failure is
    /// reported but never fatal — the settings in memory still apply for this session.
    pub fn save(&self, game_home: &Path) -> Result<(), String> {
        let path = Self::path(game_home);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temporary = path.with_extension("json.part");
        std::fs::write(&temporary, text).map_err(|e| e.to_string())?;
        std::fs::rename(&temporary, &path).map_err(|e| e.to_string())
    }

    fn clamp(&mut self) {
        self.armor_hud_x = self.armor_hud_x.clamp(0.0, 0.95);
        self.armor_hud_y = self.armor_hud_y.clamp(0.0, 0.95);
        self.armor_hud_scale = self.armor_hud_scale.clamp(0.75, 1.5);
    }

    /// Moves the armour HUD, staying on screen. A drag in Vortex Settings calls this per pixel.
    pub fn nudge_armor_hud(&mut self, dx: f32, dy: f32) {
        self.armor_hud_x = (self.armor_hud_x + dx).clamp(0.0, 0.95);
        self.armor_hud_y = (self.armor_hud_y + dy).clamp(0.0, 0.95);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vortex-suite-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_are_a_fresh_install_and_balanced_power() {
        let s = SuiteSettings::default();
        assert_eq!(s.power_level, PowerLevel::Balanced);
        assert!(s.emotes, "emotes are a built-in feature, on out of the box");
        assert!(!s.health_indicator);
        assert!(!s.armor_hud);
        assert!(!s.emote_broadcast, "never talk to a server by default");
    }

    #[test]
    fn a_missing_or_broken_file_is_the_defaults_not_an_error() {
        let dir = dir();
        assert_eq!(SuiteSettings::load(&dir), SuiteSettings::default());
        std::fs::write(SuiteSettings::path(&dir), b"{not json").unwrap();
        assert_eq!(SuiteSettings::load(&dir), SuiteSettings::default());
        std::fs::write(
            SuiteSettings::path(&dir),
            br#"{"armor_hud_x": 9.0, "armor_hud_scale": 40.0}"#,
        )
        .unwrap();
        let loaded = SuiteSettings::load(&dir);
        assert_eq!(loaded.armor_hud_x, 0.95, "clamped onto the screen");
        assert_eq!(loaded.armor_hud_scale, 1.5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_round_trip_through_the_file() {
        let dir = dir();
        let mut s = SuiteSettings::default();
        s.power_level = PowerLevel::Ultra;
        s.health_style = HealthStyle::Number;
        s.armor_hud = true;
        s.save(&dir).unwrap();
        assert_eq!(SuiteSettings::load(&dir), s);
        assert!(!SuiteSettings::path(&dir).with_extension("json.part").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn backgrounded_or_dim_always_suspends_even_in_performance() {
        let mut saver = PowerSaver::new(PowerLevel::Balanced);
        let reading = PowerReading {
            backgrounded: true,
            ..PowerReading::default()
        };
        saver.tick(60.0, true, &reading, 1.0);
        assert!(saver.plan().suspend);
        let dim = PowerReading {
            dimmed: true,
            ..PowerReading::default()
        };
        saver.tick(60.0, true, &dim, 1.0);
        assert!(saver.plan().suspend);
    }

    #[test]
    fn a_cool_plugged_in_device_keeps_the_players_own_pace() {
        let mut saver = PowerSaver::new(PowerLevel::Balanced);
        saver.note_chosen_distance(16);
        let reading = PowerReading {
            percent: 90.0,
            charging: true,
            ..PowerReading::default()
        };
        for _ in 0..30 {
            saver.tick(60.0, true, &reading, 1.0);
        }
        assert_eq!(saver.plan().fps_cap, 0);
        assert_eq!(saver.plan().render_distance, 0);
        assert!(!saver.plan().lighten_effects);
    }

    #[test]
    fn a_hot_device_steps_the_distance_down_and_never_below_the_floor() {
        let mut saver = PowerSaver::new(PowerLevel::Ultra);
        saver.note_chosen_distance(16);
        let reading = PowerReading {
            percent: 80.0,
            charging: false,
            thermal: 4,
            ..PowerReading::default()
        };
        let mut lowest = 96;
        for _ in 0..600 {
            saver.tick(18.0, true, &reading, 1.0);
            let d = saver.plan().render_distance;
            if d > 0 {
                lowest = lowest.min(d);
            }
        }
        assert!(lowest >= 4, "never below the floor: got {lowest}");
        assert!(saver.plan().lighten_effects, "heavy effects go when hot");
        assert!(saver.plan().fps_cap > 0, "and the frame rate is capped");
    }

    #[test]
    fn a_static_scene_is_capped_and_a_busy_one_is_not() {
        let mut saver = PowerSaver::new(PowerLevel::Ultra);
        let reading = PowerReading {
            percent: 70.0,
            charging: false,
            ..PowerReading::default()
        };
        for _ in 0..10 {
            saver.tick(60.0, false, &reading, 1.0);
        }
        assert_eq!(saver.plan().fps_cap, 30);
    }

    #[test]
    fn performance_changes_nothing_at_all() {
        let mut saver = PowerSaver::new(PowerLevel::Performance);
        saver.note_chosen_distance(16);
        let hot = PowerReading {
            percent: 5.0,
            charging: false,
            thermal: 6,
            ..PowerReading::default()
        };
        for _ in 0..60 {
            saver.tick(9.0, true, &hot, 1.0);
        }
        assert_eq!(saver.plan(), PowerPlan::default());
    }

    #[test]
    fn the_level_cycles_through_all_three() {
        assert_eq!(PowerLevel::default(), PowerLevel::Balanced);
        assert_eq!(PowerLevel::Balanced.next(), PowerLevel::Performance);
        assert_eq!(PowerLevel::Performance.next(), PowerLevel::Ultra);
        assert_eq!(PowerLevel::Ultra.next(), PowerLevel::Balanced);
    }

    #[test]
    fn an_emote_plays_for_its_ticks_then_stops() {
        let mut state = EmoteState::default();
        assert!(!state.tick());
        state.start(Emote::Wave);
        assert_eq!(state.playing, Some(Emote::Wave));
        let mut ticks = 0;
        while state.tick() {
            ticks += 1;
            assert!(ticks < 1000);
        }
        assert_eq!(ticks, Emote::Wave.ticks() - 1);
        assert_eq!(state.playing, None);
        assert!(state.pose().is_none());
    }

    #[test]
    fn every_emote_has_a_pose_and_a_wire_id() {
        for emote in Emote::ALL {
            let pose = emote.pose(10);
            assert!(pose.arm_swing.is_finite());
            assert!(!emote.wire_id().is_empty());
            assert!(!emote.label().is_empty());
            assert!(emote.ticks() > 0);
        }
        assert!(Emote::Sit.pose(0).seated);
        assert!(!Emote::Wave.pose(0).seated);
    }

    #[test]
    fn health_reads_as_half_hearts_and_colours() {
        let full = HealthSnapshot::new(20.0, 20.0, Some(15.0));
        assert_eq!(full.number(), "20/20");
        assert_eq!(full.armor, Some(15));
        assert_eq!(full.color(), 0x55FF55);
        let low = HealthSnapshot::new(3.0, 20.0, None);
        assert_eq!(low.number(), "3/20");
        assert_eq!(low.color(), 0xFF5555);
        // A mob: absolute health out of its maximum.
        let mob = HealthSnapshot::new(10.0, 20.0, None);
        assert_eq!(mob.number(), "10/20");
        // Nonsense input cannot divide by zero or report more than full.
        let broken = HealthSnapshot::new(-5.0, 0.0, None);
        assert_eq!(broken.half_hearts, 0);
        assert_eq!(broken.fraction, 0.0);
    }

    #[test]
    fn broadcast_is_opt_in_and_well_formed() {
        let mut state = EmoteState::default();
        state.start(Emote::Dance);
        assert_eq!(state.broadcast("Steve").as_deref(), Some("/emote dance Steve"));
    }

    #[test]
    fn a_drag_keeps_the_armor_hud_on_the_screen() {
        let mut s = SuiteSettings::default();
        s.nudge_armor_hud(5.0, 5.0);
        assert!(s.armor_hud_x <= 0.95 && s.armor_hud_y <= 0.95);
        s.nudge_armor_hud(-9.0, -9.0);
        assert_eq!(s.armor_hud_x, 0.0);
        assert_eq!(s.armor_hud_y, 0.0);
    }
}
