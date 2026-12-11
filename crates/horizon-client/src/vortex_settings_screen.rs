//! Vortex Settings: one screen for the three built-in features (armour HUD, health indicator,
//! emotes) and the battery saver's level.
//!
//! It is drawn the way this client draws every other menu: the menu background, a centred title,
//! and vanilla-sized buttons, so it sits in the pause menu without looking foreign. It is a file of
//! its own; the game only calls [`draw`], [`click`] and [`key`].
//!
//! Nothing here writes the settings file: it reports what the player pressed, and the game applies
//! and saves it (`game/vortex_suite.rs`). That keeps this module pure enough to unit-test against
//! an atlas, and keeps a save failure from being able to break the screen.

use crate::{
    hud::{HudAtlas, HudBatch, rgba},
    text::Text,
    ui,
    vortex_suite::{HealthStyle, PowerLevel, SuiteSettings},
};

pub const TITLE: &str = "Vortex Settings";
/// The button the pause menu gets for it, and the screen's own id in the widget tree.
pub const BUTTON_LABEL: &str = "Vortex Settings";

/// A row's action, returned by [`click`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ToggleArmorHud,
    ToggleHealth,
    CycleHealthStyle,
    ToggleEmotes,
    ToggleEmoteBroadcast,
    CyclePowerLevel,
    Done,
}

/// One toggle row: its label, its current value, and what pressing it does.
struct Row {
    label: &'static str,
    value: String,
    action: Action,
    /// A heading row has no button.
    heading: bool,
    /// Said under the label in grey; empty for none.
    hint: &'static str,
}

const WHITE: u32 = u32::MAX;
fn grey() -> u32 {
    rgba(160, 160, 160, 255)
}
fn on_off(value: bool) -> String {
    if value { "ON".to_owned() } else { "OFF".to_owned() }
}

/// The rows for the settings as they stand, plus the live line the saver reports.
fn rows(settings: &SuiteSettings, power_line: &str) -> Vec<Row> {
    vec![
        Row {
            label: "ARMOUR HUD",
            value: on_off(settings.armor_hud),
            action: Action::ToggleArmorHud,
            heading: false,
            hint: "Equipped armour and its durability, on the screen while you play.",
        },
        Row {
            label: "HEALTH INDICATOR",
            value: on_off(settings.health_indicator),
            action: Action::ToggleHealth,
            heading: false,
            hint: "Health over mobs and players, as hearts, a number or both.",
        },
        Row {
            label: "HEALTH STYLE",
            value: settings.health_style.label().to_owned(),
            action: Action::CycleHealthStyle,
            heading: false,
            hint: "",
        },
        Row {
            label: "EMOTES",
            value: on_off(settings.emotes),
            action: Action::ToggleEmotes,
            heading: false,
            hint: "The emote wheel: wave, dance, sit, clap, point, laugh.",
        },
        Row {
            label: "SHARE EMOTES WITH THE SERVER",
            value: on_off(settings.emote_broadcast),
            action: Action::ToggleEmoteBroadcast,
            heading: false,
            hint: "Sends them as /emote for servers that run the mod. Off is local only.",
        },
        Row {
            label: "BATTERY SAVER",
            value: settings.power_level.label().to_owned(),
            action: Action::CyclePowerLevel,
            heading: false,
            hint: "Ultra Saver, Balanced or Performance. Changes apply at once.",
        },
        Row {
            label: "",
            value: power_line.to_owned(),
            action: Action::Done,
            heading: true,
            hint: "",
        },
    ]
}

/// Where each row and the Done button are, for both drawing and hit-testing.
fn layout(size: (f32, f32), settings: &SuiteSettings, power_line: &str) -> (Vec<Row>, Vec<f32>) {
    let rows = rows(settings, power_line);
    let (_, h) = size;
    // One ladder of 20-pixel buttons down the middle, the same size vanilla uses, then Done in the
    // footer. The list starts under the title and is squeezed to fit when the screen is short.
    let count = rows.len() as f32;
    let top = 34.0;
    let footer = h - 30.0;
    let gap = 24.0;
    let fit = ((footer - top) / count).clamp(20.0, gap);
    let ys = (0..rows.len())
        .map(|i| top + i as f32 * fit)
        .collect::<Vec<_>>();
    (rows, ys)
}

/// Draws the screen. `settings` is what the player has now; `power_line` is the saver's one line
/// ("30 fps cap · render distance 8"), so the screen says what is happening, not just what is set.
pub fn draw(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    cursor: (f32, f32),
    settings: &SuiteSettings,
    power_line: &str,
) {
    let (w, h) = (batch.width, batch.height);
    ui::menu_background(batch, atlas, 0.0, 0.0, w, h, true);
    let title = Text::literal(TITLE);
    let tw = atlas.font.width_text(&title);
    batch.text_styled(atlas, &title, ((w - tw) / 2.0).floor(), 15.0, WHITE, true);

    let (rows, ys) = layout((w, h), settings, power_line);
    let bw = (w - 80.0).min(310.0);
    let bx = ((w - bw) / 2.0).floor();
    for (row, y) in rows.iter().zip(ys) {
        if row.heading {
            // The saver's live line, centred and grey: it is status, not a control.
            let line = &row.value;
            let lw = HudBatch::text_width(atlas, line);
            batch.text(atlas, line, ((w - lw) / 2.0).floor(), y, grey(), true);
            continue;
        }
        // Label and value in one button, the way a mod's config screen reads.
        let shown = format!("{}: {}", row.label, row.value);
        let hover = ui::hovered(cursor, bx, y, bw, 20.0);
        ui::button(
            batch,
            atlas,
            bx,
            y,
            bw,
            20.0,
            &Text::literal(&shown),
            true,
            hover,
        );
        if !row.hint.is_empty() {
            let hint = crate::multiplayer::wrap(row.hint, bw, atlas);
            let mut hy = y + 21.0;
            for line in hint.into_iter().take(2) {
                let lw = HudBatch::text_width(atlas, &line);
                batch.text(atlas, &line, ((w - lw) / 2.0).floor(), hy, grey(), true);
                hy += 9.0;
            }
        }
    }
    // HeaderAndFooterLayout's footer: Done, centred.
    let done_y = h - 27.0;
    let hover = ui::hovered(cursor, bx, done_y, bw, 20.0);
    ui::button(
        batch,
        atlas,
        bx,
        done_y,
        bw,
        20.0,
        &Text::translate("gui.done", &[]),
        true,
        hover,
    );
}

/// The action under a click, if any: a row, or Done.
pub fn click(
    atlas: &HudAtlas,
    size: (f32, f32),
    cursor: (f32, f32),
    settings: &SuiteSettings,
    power_line: &str,
) -> Option<Action> {
    let (rows, ys) = layout(size, settings, power_line);
    let (w, h) = size;
    let bw = (w - 80.0).min(310.0);
    let bx = ((w - bw) / 2.0).floor();
    if ui::hovered(cursor, bx, h - 27.0, bw, 20.0) {
        return Some(Action::Done);
    }
    rows.iter()
        .zip(ys)
        .find(|(row, y)| !row.heading && ui::hovered(cursor, bx, *y, bw, 20.0))
        .map(|(row, _)| row.action)
}

/// The keys this screen uses, so the game maps its own key type to these and nothing here depends
/// on winit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Enter,
    Escape,
}

/// The action for a key press: the arrows walk the rows, Enter presses the focused one, Escape
/// closes. `focus` is the row the player is on; `Some` carries the new focus (unchanged unless an
/// arrow moved it).
pub fn key(
    size: (f32, f32),
    settings: &SuiteSettings,
    power_line: &str,
    focus: usize,
    key: Nav,
) -> Option<(Action, usize)> {
    let (rows, _) = layout(size, settings, power_line);
    let pressable: Vec<usize> = (0..rows.len()).filter(|i| !rows[*i].heading).collect();
    if pressable.is_empty() {
        return None;
    }
    let at = pressable.iter().position(|i| *i == focus).unwrap_or(0);
    match key {
        Nav::Escape => Some((Action::Done, focus)),
        Nav::Down => Some((Action::Done, pressable[(at + 1).min(pressable.len() - 1)])),
        Nav::Up => Some((Action::Done, pressable[at.saturating_sub(1)])),
        Nav::Enter => Some((rows[pressable[at]].action, focus)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atlas() -> HudAtlas {
        HudAtlas::build(std::path::Path::new("/nonexistent/horizon-test-assets")).unwrap()
    }

    #[test]
    fn the_rows_name_every_toggle_the_feature_has() {
        let settings = SuiteSettings::default();
        let rows = rows(&settings, "Watching");
        let actions: Vec<Action> = rows.iter().map(|r| r.action).collect();
        for want in [
            Action::ToggleArmorHud,
            Action::ToggleHealth,
            Action::CycleHealthStyle,
            Action::ToggleEmotes,
            Action::ToggleEmoteBroadcast,
            Action::CyclePowerLevel,
        ] {
            assert!(actions.contains(&want), "missing {want:?}");
        }
        // The first value shown is the default, not a hard-coded ON.
        let armor = rows.iter().find(|r| r.action == Action::ToggleArmorHud).unwrap();
        assert_eq!(armor.value, "OFF");
        let emotes = rows.iter().find(|r| r.action == Action::ToggleEmotes).unwrap();
        assert_eq!(emotes.value, "ON");
        let power = rows.iter().find(|r| r.action == Action::CyclePowerLevel).unwrap();
        assert_eq!(power.value, "Balanced");
    }

    #[test]
    fn every_row_fits_above_the_done_button_on_a_phone() {
        let atlas = atlas();
        let _ = &atlas;
        for size in [(320.0, 200.0), (427.0, 240.0), (800.0, 480.0)] {
            let settings = SuiteSettings::default();
            let (rows, ys) = layout(size, &settings, "Watching");
            assert_eq!(rows.len(), ys.len());
            let last = ys.last().copied().unwrap_or(0.0);
            assert!(last + 20.0 <= size.1 - 27.0, "a row runs under Done at {size:?}");
        }
    }

    #[test]
    fn clicking_a_row_reports_its_action_and_done_closes() {
        let atlas = atlas();
        let size = (427.0, 240.0);
        let settings = SuiteSettings::default();
        let (_, ys) = layout(size, &settings, "Watching");
        let rows = rows(&settings, "Watching");
        let bw = (427.0f32 - 80.0).min(310.0);
        let bx = ((427.0f32 - bw) / 2.0).floor();
        let armor_index = rows.iter().position(|r| r.action == Action::ToggleArmorHud).unwrap();
        let hit = click(&atlas, size, (bx + 10.0, ys[armor_index] + 10.0), &settings, "Watching");
        assert_eq!(hit, Some(Action::ToggleArmorHud));
        let done = click(&atlas, size, (bx + 10.0, 240.0 - 20.0), &settings, "Watching");
        assert_eq!(done, Some(Action::Done));
        // Off the list: nothing.
        assert_eq!(click(&atlas, size, (4.0, 4.0), &settings, "Watching"), None);
    }

    #[test]
    fn the_health_style_and_power_levels_cycle() {
        assert_eq!(HealthStyle::Hearts.next(), HealthStyle::Number);
        assert_eq!(HealthStyle::Both.next(), HealthStyle::Hearts);
        assert_eq!(PowerLevel::Balanced.next().label(), "Performance");
    }

    #[test]
    fn keys_walk_the_pressable_rows_only() {
        let size = (427.0, 240.0);
        let settings = SuiteSettings::default();
        let (rows, _) = layout(size, &settings, "Watching");
        let heading = rows.iter().position(|r| r.heading);
        let first = key(size, &settings, "Watching", 0, Nav::Down);
        assert_eq!(first.map(|(_, i)| i), Some(1));
        // Walking down never lands on the status heading.
        let mut focus = 0;
        for _ in 0..20 {
            if let Some((_, next)) = key(size, &settings, "Watching", focus, Nav::Down) {
                focus = next;
            }
            if let Some(h) = heading {
                assert_ne!(focus, h, "the status line is not a control");
            }
        }
        assert_eq!(key(size, &settings, "Watching", 0, Nav::Escape).map(|(a, _)| a), Some(Action::Done));
    }
}
