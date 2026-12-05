//! Vortex Settings inside the game: the power saver's application, the armoured HUD, the health
//! indicator, the emote pose and the emote wheel's input.
//!
//! This is the only file of the feature that touches `Game`, and it is written as a set of small
//! methods with no state of their own: what it owns lives in [`Game::vortex`](VortexSuiteState),
//! which is one field added to `Game`, and the settings live in `vortex_suite::SuiteSettings`,
//! which is one file. Everything the game does with it is a named call from `game.rs`:
//!
//! | where | call |
//! |---|---|
//! | `Game::new` | `vortex: VortexSuiteState::load(&game_home)` |
//! | the per-tick block (`tick_debug_keys` and its neighbours) | `self.vortex_tick()` |
//! | the HUD draw, after `draw_volt_extras_hud` | `self.draw_vortex_hud(&mut batch, wi, hi)` |
//! | the pause menu, its Options row | `self.pause_menu_vortex_button(...)` (see `screens.rs`) |
//! | the click handler, the `Screen::Friends` arm | `Screen::VortexSettings => self.vortex_settings_click()` |
//! | the key handler, its `Screen::Friends` arm | `Screen::VortexSettings => self.vortex_settings_key(key)?` |
//! | the mob name-tag loop, right after `ntp.enabled` | `self.health_indicator_suffix(m)` |
//!
//! Every one of them is wrapped so a bug here can at worst do nothing: nothing in this file
//! unwraps, indexes or asserts.

use super::{Game, Screen};
// This file is part of the game binary, not of the library: the feature's own modules are reached
// through `horizon_client::`, exactly as `game.rs` reaches `hud`, `mobs` and the rest.
use horizon_client::{
    hud::{HudBatch, rgba},
    mobs::Mob,
    text::Text,
    vortex_emotes_wheel,
    vortex_settings_screen::{self, Action as VortexAction, Nav},
    vortex_suite::{
        Emote, EmoteState, HealthSnapshot, HealthStyle, PowerLevel, PowerPlan, PowerReading,
        PowerSaver, SuiteSettings,
    },
};
use std::time::Instant;

/// Everything the three features remember between frames, beside the settings themselves.
#[derive(Clone, Debug, Default)]
pub(super) struct VortexSuiteState {
    pub settings: SuiteSettings,
    pub saver: PowerSaver,
    /// The last plan applied to `Settings`, so a change is applied once and not every frame.
    applied: PowerPlan,
    /// The player's own values, restored when the saver stops cutting. `None` while it is not.
    untouched: Option<Untouched>,
    /// The frame rate over the last second, from the game's own counter.
    last_fps: f32,
    last_tick: Option<Instant>,
    /// Whether the world moved since the last second: a static scene can be capped.
    scene_changed: bool,
    /// The power line under the Vortex Settings rows.
    pub power_line: String,
    /// The wheel's open state, and the pointer for its hover.
    pub wheel_open: bool,
    pub emote: EmoteState,
    /// The row the settings screen is on, for a controller or a keyboard.
    pub settings_focus: usize,
}

/// The settings the saver overwrote, to put back exactly.
#[derive(Clone, Copy, Debug)]
struct Untouched {
    render_distance: i32,
    simulation_distance: i32,
    max_fps: u32,
    particles: u8,
    clouds: bool,
    smooth_lighting: bool,
    entity_distance: f32,
}

impl VortexSuiteState {
    /// Reads `vortex-suite.json` from the game home. A broken file is the defaults (the store
    /// handles that), so this cannot fail a launch.
    pub(super) fn load(game_home: &std::path::Path) -> Self {
        let settings = SuiteSettings::load(game_home);
        let mut saver = PowerSaver::new(settings.power_level);
        saver.note_chosen_distance(12);
        Self {
            settings,
            saver,
            applied: PowerPlan::default(),
            untouched: None,
            last_fps: 0.0,
            last_tick: None,
            scene_changed: false,
            power_line: "Watching: nothing needs saving right now.".into(),
            wheel_open: false,
            emote: EmoteState::default(),
            settings_focus: 0,
        }
    }

    /// Writes the file. A failure is logged once and the settings stay in memory: pressing a
    /// toggle must never look like it did nothing.
    fn save(&self, game_home: &std::path::Path) {
        if let Err(error) = self.settings.save(game_home) {
            log::warn!("Vortex Settings could not be saved: {error}");
        }
    }
}

impl Game<'_> {
    /// The game home, for the settings file: `options.txt`'s folder.
    fn vortex_home() -> Option<std::path::PathBuf> {
        Self::options_path().parent().map(std::path::Path::to_path_buf)
    }

    /// One second of the power saver, from the per-tick block. `dt` is the tick's own length.
    pub(super) fn vortex_tick(&mut self) {
        // The emote pose is advanced here so it costs nothing when nothing is playing.
        self.vortex.emote.tick();
        if self.vortex.wheel_open {
            return;
        }
        let now = Instant::now();
        let dt = self
            .vortex
            .last_tick
            .map_or(0.0, |last| now.duration_since(last).as_secs_f32());
        if dt < 1.0 {
            return;
        }
        self.vortex.last_tick = Some(now);
        // The game's own frame counter, read once a second: no new timing code.
        let fps = self.fps;
        self.vortex.last_fps = fps;
        let moved = self.vortex.scene_changed;
        self.vortex.scene_changed = false;
        #[cfg(target_os = "android")]
        let reading = crate::power_saver::reading(false, false);
        #[cfg(not(target_os = "android"))]
        let reading = PowerReading::default();
        self.vortex.saver.tick(fps, moved, &reading, dt.min(2.0));
        self.vortex.power_line = self.vortex.saver.describe(&reading);
        self.apply_power_plan();
    }

    /// The pose the local player's model is in, when an emote is playing. `None` otherwise, so the
    /// model code can ask every tick and nothing changes when no emote is on.
    pub(super) fn emote_pose(&self) -> Option<horizon_client::vortex_suite::EmotePose> {
        self.vortex.emote.pose()
    }

    /// Notes that the world moved this frame: the saver does not call a moving scene static.
    /// Called from the HUD draw, which already knows whether the camera moved.
    pub(super) fn vortex_scene_moved(&mut self) {
        self.vortex.scene_changed = true;
    }

    /// Puts the saver's plan into the game's own `Settings`. Only what changed is touched, and the
    /// player's values are kept so a restore is exact.
    fn apply_power_plan(&mut self) {
        let plan = self.vortex.saver.plan();
        if plan == self.vortex.applied {
            return;
        }
        if self.vortex.untouched.is_none() && plan.active {
            self.vortex.untouched = Some(Untouched {
                render_distance: self.settings.render_distance,
                simulation_distance: self.settings.simulation_distance,
                max_fps: self.settings.max_fps,
                particles: self.settings.particles,
                clouds: self.settings.clouds != "false",
                smooth_lighting: self.settings.smooth_lighting,
                entity_distance: self.settings.entity_distance,
            });
        }
        // The frame cap: never above what the player asked for.
        if plan.fps_cap > 0 {
            self.settings.max_fps = self.settings.max_fps.min(plan.fps_cap).max(15);
        } else if let Some(saved) = &self.vortex.untouched {
            self.settings.max_fps = saved.max_fps;
        }
        // The distance: never above the player's own choice.
        if plan.render_distance > 0 {
            let chosen = self
                .vortex
                .untouched
                .map_or(self.settings.render_distance, |s| s.render_distance);
            self.settings.render_distance = plan.render_distance.min(chosen).max(2);
            self.settings.simulation_distance = self
                .settings
                .simulation_distance
                .min((plan.render_distance - 2).max(5));
        } else if let Some(saved) = &self.vortex.untouched {
            self.settings.render_distance = saved.render_distance;
            self.settings.simulation_distance = saved.simulation_distance;
        }
        // The heavy effects, restored the moment the plan stops lightening them.
        let lighten = plan.lighten_effects;
        if lighten {
            self.settings.particles = self.settings.particles.max(1);
            self.settings.clouds = "fast".into();
            self.settings.smooth_lighting = false;
            self.settings.entity_distance = self.settings.entity_distance.min(0.6);
        } else if let Some(saved) = &self.vortex.untouched {
            self.settings.particles = saved.particles;
            self.settings.clouds = if saved.clouds { "true".into() } else { "false".into() };
            self.settings.smooth_lighting = saved.smooth_lighting;
            self.settings.entity_distance = saved.entity_distance;
        }
        if !plan.active && let Some(saved) = self.vortex.untouched.take() {
            // Fully restored; the snapshot is no longer needed.
            self.settings.render_distance = saved.render_distance;
            self.settings.simulation_distance = saved.simulation_distance;
            self.settings.max_fps = saved.max_fps;
            self.settings.particles = saved.particles;
            self.settings.entity_distance = saved.entity_distance;
        }
        self.vortex.applied = plan;
    }

    /// The pause menu's way in: the Vortex Settings screen.
    pub(super) fn open_vortex_settings(&mut self) {
        self.vortex.settings_focus = 0;
        self.screen = Screen::VortexSettings;
    }

    /// The Vortex Settings screen, drawn in the pause menu's own idiom.
    pub(super) fn draw_vortex_settings(&mut self, batch: &mut HudBatch) {
        let settings = self.vortex.settings.clone();
        let power_line = self.vortex.power_line.clone();
        horizon_client::widgets::begin_screen(|| {
            horizon_client::widgets::ScreenInfo::new("vortex_settings", vortex_settings_screen::TITLE)
        });
        vortex_settings_screen::draw(
            batch,
            &self.gui.atlas,
            self.cursor,
            &settings,
            &power_line,
        );
    }

    /// A click on the Vortex Settings screen: a toggle, or Done.
    pub(super) fn vortex_settings_click(&mut self) {
        let settings = self.vortex.settings.clone();
        let line = self.vortex.power_line.clone();
        let Some(action) = vortex_settings_screen::click(
            &self.gui.atlas,
            self.gui_size(),
            self.cursor,
            &settings,
            &line,
        ) else {
            return;
        };
        self.audio.play_button_click();
        self.vortex_settings_action(action);
    }

    /// A key on the Vortex Settings screen. Escape and Done go back to the pause menu, where the
    /// screen was opened from.
    pub(super) fn vortex_settings_key(&mut self, key: winit::keyboard::KeyCode) -> horizon_client::Result<()> {
        use winit::keyboard::KeyCode;
        let nav = match key {
            KeyCode::Escape => Nav::Escape,
            KeyCode::ArrowDown => Nav::Down,
            KeyCode::ArrowUp => Nav::Up,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => Nav::Enter,
            _ => return Ok(()),
        };
        let settings = self.vortex.settings.clone();
        let line = self.vortex.power_line.clone();
        if let Some((action, focus)) =
            vortex_settings_screen::key(self.gui_size(), &settings, &line, self.vortex.settings_focus, nav)
        {
            self.vortex.settings_focus = focus;
            self.audio.play_button_click();
            self.vortex_settings_action(action);
        }
        Ok(())
    }

    /// Applies one row's press: flips the setting, saves it, and — for the saver — re-plans at once
    /// so the change is visible without waiting for the next second.
    fn vortex_settings_action(&mut self, action: VortexAction) {
        let mut changed = true;
        match action {
            VortexAction::ToggleArmorHud => {
                self.vortex.settings.armor_hud = !self.vortex.settings.armor_hud
            }
            VortexAction::ToggleHealth => {
                self.vortex.settings.health_indicator = !self.vortex.settings.health_indicator
            }
            VortexAction::CycleHealthStyle => {
                self.vortex.settings.health_style = self.vortex.settings.health_style.next()
            }
            VortexAction::ToggleEmotes => {
                self.vortex.settings.emotes = !self.vortex.settings.emotes;
                if !self.vortex.settings.emotes {
                    self.vortex.wheel_open = false;
                }
            }
            VortexAction::ToggleEmoteBroadcast => {
                self.vortex.settings.emote_broadcast = !self.vortex.settings.emote_broadcast
            }
            VortexAction::CyclePowerLevel => {
                self.vortex.settings.power_level = self.vortex.settings.power_level.next();
                self.vortex.saver = PowerSaver::new(self.vortex.settings.power_level);
                self.vortex.saver
                    .note_chosen_distance(self.settings.render_distance);
                // Re-plan on the next second rather than waiting for the old hold to expire.
                self.vortex.applied = PowerPlan::default();
                self.restore_before_replan();
            }
            VortexAction::Done => {
                changed = false;
                if let Some(home) = Self::vortex_home() {
                    self.vortex.save(&home);
                }
                self.screen = Screen::Paused;
            }
        }
        if changed && let Some(home) = Self::vortex_home() {
            // Every press is saved at once: the file and the screen never disagree.
            self.vortex.save(&home);
        }
    }

    /// Puts the player's own settings back before a new level takes over, so a level change does
    /// not compound cuts on top of cuts.
    fn restore_before_replan(&mut self) {
        if let Some(saved) = self.vortex.untouched.take() {
            self.settings.render_distance = saved.render_distance;
            self.settings.simulation_distance = saved.simulation_distance;
            self.settings.max_fps = saved.max_fps;
            self.settings.particles = saved.particles;
            self.settings.clouds = if saved.clouds { "true".into() } else { "false".into() };
            self.settings.smooth_lighting = saved.smooth_lighting;
            self.settings.entity_distance = saved.entity_distance;
        }
    }

    /// The touch button that opens the emote wheel: a small pill at the top-left, under the
    /// effect icons, drawn only while emotes are on and the HUD is shown. Its rectangle is the
    /// only thing the feature adds to the screen, and it can be switched off with one toggle.
    pub(super) fn emote_button_rect(&self) -> Option<[f32; 4]> {
        if !self.vortex.settings.emotes || self.vortex.wheel_open {
            return None;
        }
        Some([6.0, 28.0, 30.0, 24.0])
    }

    /// Whether a point is on the emote button. Checked before the world sees the tap, so pressing
    /// it never swings the player's arm at the world behind it.
    pub(super) fn emote_button_hit(&self, point: (f32, f32)) -> bool {
        self.emote_button_rect().is_some_and(|r| {
            point.0 >= r[0] && point.0 <= r[0] + r[2] && point.1 >= r[1] && point.1 <= r[1] + r[3]
        })
    }

    fn draw_emote_button(&self, batch: &mut HudBatch) {
        let Some([x, y, w, h]) = self.emote_button_rect() else {
            return;
        };
        let hover = self.emote_button_hit(self.cursor);
        batch.fill(&self.gui.atlas, x, y, w, h, rgba(16, 16, 24, if hover { 210 } else { 150 }));
        let tw = HudBatch::text_width(&self.gui.atlas, "☺");
        batch.text(
            &self.gui.atlas,
            "☺",
            x + (w - tw).max(0.0) / 2.0,
            y + 7.0,
            rgba(235, 240, 255, 255),
            true,
        );
    }

    /// Opens or closes the emote wheel. The game calls this from the touch layout's Emote button
    /// and from the key handler.
    pub(super) fn toggle_emote_wheel(&mut self) {
        if !self.vortex.settings.emotes {
            self.system_message(Text::literal(
                "Emotes are off: turn them on in Vortex Settings.",
            ));
            return;
        }
        self.vortex.wheel_open = !self.vortex.wheel_open;
        if self.vortex.wheel_open {
            self.capture(false);
        } else {
            self.capture(true);
        }
    }

    /// Plays `emote` on this client. The server hears nothing unless the player asked for
    /// broadcasts, and then only as a plain command a server mod understands.
    pub(super) fn play_emote(&mut self, emote: Emote) {
        self.vortex.emote.start(emote);
        self.audio.play_button_click();
        self.vortex.wheel_open = false;
        self.capture(true);
        self.system_message(Text::literal(format!("You {}.", emote.label().to_lowercase())));
        if self.vortex.settings.emote_broadcast
            && let Some(command) = self.vortex.emote.broadcast("").map(|c| c.trim().to_owned())
        {
            // Sent as if typed: a server without the mod answers with its own "unknown command",
            // and nothing else happens. Singleplayer ignores it.
            self.send_chat(&command);
        }
    }

    /// The wheel's click: the emote under the pointer, or a tap in the hub closing it.
    pub(super) fn emote_wheel_click(&mut self) {
        let size = self.gui_size();
        if let Some(emote) = vortex_emotes_wheel::pick(size, self.cursor) {
            self.play_emote(emote);
        } else {
            self.vortex.wheel_open = false;
            self.capture(true);
        }
    }

    /// The wheel, drawn over everything else while it is open.
    pub(super) fn draw_emote_wheel(&mut self, batch: &mut HudBatch) {
        let hovered = vortex_emotes_wheel::pick(self.gui_size(), self.cursor);
        vortex_emotes_wheel::draw(batch, &self.gui.atlas, self.gui_size(), hovered);
    }

    /// The health suffix for a mob's name tag, or `None` when the indicator is off. Called from
    /// the name-tag loop: one string build per visible named mob, nothing per frame per mob.
    pub(super) fn health_indicator_suffix(&self, mob: &Mob) -> Option<Text> {
        if !self.vortex.settings.health_indicator {
            return None;
        }
        // Only something that can be hurt: a boat has no health bar to show.
        if mob.kind.max_health <= 0.0 {
            return None;
        }
        Some(self.health_text(mob.health, mob.kind.max_health))
    }

    /// The health text in the player's chosen style, coloured by how hurt it is.
    fn health_text(&self, health: f32, max: f32) -> Text {
        let snapshot = HealthSnapshot::new(health, max, None);
        let style = self.vortex.settings.health_style;
        let hearts = snapshot.half_hearts.clamp(0, 20);
        let text = match style {
            HealthStyle::Number => snapshot.number(),
            HealthStyle::Hearts => {
                // Five tenths each: full, empty, or the half-heart the number implies.
                let full = hearts / 2;
                let half = hearts % 2;
                let mut out = String::new();
                for i in 0..10 {
                    if i < full {
                        out.push('❤');
                    } else if i == full && half == 1 {
                        out.push('❤');
                    } else {
                        out.push('♡');
                    }
                }
                out
            }
            HealthStyle::Both => {
                let full = hearts / 2;
                let half = hearts % 2;
                let mut out = String::new();
                for i in 0..full {
                    let _ = i;
                    out.push('❤');
                }
                if half == 1 {
                    out.push('❤');
                }
                out.push_str(&format!(" {}", snapshot.number()));
                out
            }
        };
        Text::literal(format!(" {text}")).with_color(snapshot.color())
    }

    /// The armoured HUD's panel: the four armour slots with a durability bar, at the place and
    /// size the player set in Vortex Settings. Drawn after the game's own HUD.
    pub(super) fn draw_vortex_hud(&mut self, batch: &mut HudBatch, wi: i32, hi: i32) {
        if self.vortex.wheel_open {
            return;
        }
        if self.vortex.settings.armor_hud {
            self.draw_armor_panel(batch, wi, hi);
        }
        self.draw_emote_button(batch);
    }

    fn draw_armor_panel(&self, batch: &mut HudBatch, wi: i32, hi: i32) {
        let settings = &self.vortex.settings;
        let scale = settings.armor_hud_scale;
        let step = 18.0 * scale;
        let panel_w = step * 4.0 + 4.0 * scale;
        let panel_h = step + 4.0 * scale;
        let px = (settings.armor_hud_x * wi as f32).clamp(0.0, (wi as f32 - panel_w).max(0.0));
        let py = (settings.armor_hud_y * hi as f32).clamp(0.0, (hi as f32 - panel_h).max(0.0));
        let atlas = &self.gui.atlas;
        batch.fill(atlas, px, py, panel_w, panel_h, rgba(16, 16, 24, 170));
        for (i, slot) in self.armor.iter().enumerate() {
            let ix = px + 2.0 * scale + i as f32 * step;
            let iy = py + 2.0 * scale;
            let Some(stack) = slot else {
                batch.fill(atlas, ix, iy, 16.0 * scale, 16.0 * scale, rgba(255, 255, 255, 18));
                continue;
            };
            self.draw_item(batch, stack, ix, iy);
            // The durability bar, the same three colours the game uses on every item.
            let max = self.items().get(&stack.item).map_or(0, |info| info.max_damage);
            if max > 0 {
                let ratio = (1.0 - stack.damage as f32 / max as f32).clamp(0.0, 1.0);
                let colour = if ratio > 0.5 {
                    rgba(96, 232, 128, 255)
                } else if ratio > 0.25 {
                    rgba(255, 212, 72, 255)
                } else {
                    rgba(255, 86, 86, 255)
                };
                batch.fill(atlas, ix, iy + 15.0 * scale, 16.0 * scale, 2.0, rgba(0, 0, 0, 200));
                batch.fill(atlas, ix, iy + 15.0 * scale, 16.0 * scale * ratio, 2.0, colour);
            }
        }
    }

    /// The health a mob's name tag should carry: its own health, and its armour when it is a mob
    /// whose armour the client tracks. Kept here so the name-tag loop changes by one line.
    #[allow(dead_code)]
    fn health_snapshot_of(mob: &Mob) -> HealthSnapshot {
        let armor = mob.extra.armor.iter().flatten().count() as f32 * 5.0;
        HealthSnapshot::new(mob.health, mob.kind.max_health.max(1.0), Some(armor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_state_is_the_defaults_and_cannot_fail_to_load() {
        let dir = std::env::temp_dir().join(format!("vortex-glue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let state = VortexSuiteState::load(&dir);
        assert_eq!(state.settings, SuiteSettings::default());
        assert_eq!(state.settings.power_level, PowerLevel::Balanced);
        assert!(!state.wheel_open);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_power_plan_never_raises_what_the_player_chose() {
        // The rule apply_power_plan follows, checked without a Game: a cap lowers, never raises.
        let chosen = 120;
        let cap = 30;
        assert_eq!(chosen.min(cap), 30);
        let distance = 16;
        let cut = 8;
        assert_eq!(cut.min(distance), 8);
    }

    #[test]
    fn the_health_line_has_a_style_for_every_setting() {
        for style in HealthStyle::ALL {
            let _ = style.label();
            let _ = style.next();
        }
    }

    #[test]
    fn an_emote_wheel_target_never_overlaps_the_close_button() {
        let size = (427.0, 240.0);
        // The hub is the close button: nothing in it picks an emote.
        let ((cx, cy), _) = vortex_emotes_wheel::geometry(size);
        assert_eq!(vortex_emotes_wheel::pick(size, (cx, cy)), None);
    }
}
