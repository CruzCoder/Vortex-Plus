//! Vortex Settings, on the launcher side: the same toggles the in-game screen has, in the
//! launcher's own idiom, for a player who would rather set them before pressing Play.
//!
//! This page is additive and self-contained: it draws inside the launcher's existing page sheet
//! (the caller passes the content rectangle every other page gets), it stores its settings in the
//! same `vortex-suite.json` the game reads, and it adds no control to any other page. The only
//! change to existing launcher code is the one row in Settings that opens this page and the one
//! branch that draws it.
//!
//! It is deliberately simple to look at: a title, four cards of rows, and the live line the saver
//! reports. No new theme, no new colours: everything comes from the active theme the rest of the
//! launcher uses.

use horizon_client::vortex_suite::{HealthStyle, PowerLevel, SuiteSettings};
use horizon_client::ui_theme::{color, Face, Ui};

/// What one row does when pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    ArmorHud,
    HealthIndicator,
    HealthStyle,
    Emotes,
    EmoteBroadcast,
    PowerLevel,
}

/// The rows, in the order they are drawn. Kept as one list so a hit test and the drawing can never
/// disagree about what is where.
pub const ROWS: [Row; 6] = [
    Row::PowerLevel,
    Row::HealthIndicator,
    Row::HealthStyle,
    Row::ArmorHud,
    Row::Emotes,
    Row::EmoteBroadcast,
];

impl Row {
    pub fn title(self) -> &'static str {
        match self {
            Self::PowerLevel => "Battery Saver Mode",
            Self::HealthIndicator => "Health Indicator",
            Self::HealthStyle => "Health Style",
            Self::ArmorHud => "Armor HUD",
            Self::Emotes => "Emotes",
            Self::EmoteBroadcast => "Share Emotes With The Server",
        }
    }
    pub fn detail(self) -> &'static str {
        match self {
            Self::PowerLevel => {
                "Ultra Saver caps frames and cuts distance hard; Balanced only steps in when the device struggles; Performance changes nothing"
            }
            Self::HealthIndicator => "Health over mobs and players, updated as they take damage",
            Self::HealthStyle => "Hearts, a number, or both",
            Self::ArmorHud => "Your four armor slots and their durability, on screen while you play",
            Self::Emotes => "The emote wheel: wave, dance, sit, clap, point, laugh",
            Self::EmoteBroadcast => {
                "Send an emote as /emote for servers that run the mod. Off keeps it local"
            }
        }
    }
    /// The value side of the row, as the player reads it.
    pub fn value(self, settings: &SuiteSettings) -> String {
        match self {
            Self::PowerLevel => settings.power_level.label().to_owned(),
            Self::HealthIndicator => on_off(settings.health_indicator),
            Self::HealthStyle => settings.health_style.label().to_owned(),
            Self::ArmorHud => on_off(settings.armor_hud),
            Self::Emotes => on_off(settings.emotes),
            Self::EmoteBroadcast => on_off(settings.emote_broadcast),
        }
    }
    /// Applies the press: a toggle flips, the two cycles step on.
    pub fn apply(self, settings: &mut SuiteSettings) {
        match self {
            Self::PowerLevel => settings.power_level = settings.power_level.next(),
            Self::HealthIndicator => settings.health_indicator = !settings.health_indicator,
            Self::HealthStyle => settings.health_style = settings.health_style.next(),
            Self::ArmorHud => settings.armor_hud = !settings.armor_hud,
            Self::Emotes => settings.emotes = !settings.emotes,
            Self::EmoteBroadcast => settings.emote_broadcast = !settings.emote_broadcast,
        }
    }
    /// True when the value reads as "on", for the row's dot.
    pub fn is_on(self, settings: &SuiteSettings) -> bool {
        match self {
            Self::PowerLevel => settings.power_level != PowerLevel::Performance,
            Self::HealthIndicator => settings.health_indicator,
            Self::HealthStyle => true,
            Self::ArmorHud => settings.armor_hud,
            Self::Emotes => settings.emotes,
            Self::EmoteBroadcast => settings.emote_broadcast,
        }
    }
}

fn on_off(value: bool) -> String {
    if value { "On".into() } else { "Off".into() }
}

/// The layout, in one place: every row's rect inside the content area, for drawing and hits.
/// A tall screen gets roomier rows; a short one keeps them on screen, which is what the launcher's
/// own lists do.
pub fn row_rects(content_x: f32, content_w: f32, h: f32) -> Vec<[f32; 4]> {
    let count = ROWS.len() as f32;
    let top = 62.0;
    let bottom = (h - 16.0).max(top + count * 44.0);
    let available = (bottom - top).max(count * 44.0);
    let step = (available / count).min(78.0);
    (0..ROWS.len())
        .map(|i| {
            [
                content_x,
                top + i as f32 * step,
                content_w,
                (step - 8.0).max(36.0),
            ]
        })
        .collect()
}

/// The row under a pointer, if any.
pub fn hit(content_x: f32, content_w: f32, h: f32, cursor: (f32, f32)) -> Option<Row> {
    row_rects(content_x, content_w, h)
        .into_iter()
        .zip(ROWS)
        .find(|(rect, _)| {
            cursor.0 >= rect[0]
                && cursor.0 <= rect[0] + rect[2]
                && cursor.1 >= rect[1]
                && cursor.1 <= rect[1] + rect[3]
        })
        .map(|(_, row)| row)
}

/// Draws the page. `power_line` is the saver's live line, so the page says what is happening and
/// not only what is set.
pub fn draw(
    ui: &mut Ui,
    content_x: f32,
    content_w: f32,
    h: f32,
    settings: &SuiteSettings,
    power_line: &str,
    targets: &mut Vec<([f32; 4], u8)>,
) {
    let theme = horizon_client::ui_theme::active_theme();
    let title_size = (h * 0.045).clamp(19.0, 26.0);
    ui.text(
        Face::SemiBold,
        title_size,
        content_x,
        14.0,
        theme.text_primary,
        "Vortex Settings",
    );
    // The accent rule under the title, the one every page in this launcher has.
    ui.rounded(content_x, 14.0 + title_size + 6.0, 34.0, 3.0, 1.5, theme.accent);
    let sub = ui.fit_text(
        Face::Regular,
        11.5,
        power_line,
        (content_w * 0.62).max(120.0),
    );
    ui.text(
        Face::Regular,
        11.5,
        content_x + 44.0,
        14.0 + title_size + 1.0,
        theme.text_muted,
        &sub,
    );

    for (i, (rect, row)) in row_rects(content_x, content_w, h)
        .into_iter()
        .zip(ROWS)
        .enumerate()
    {
        let [x, y, w, rh] = rect;
        // The launcher's card: a glass plate with a 1 px hairline, no fill of its own.
        ui.glass([x, y, w, rh], 16.0, 0.4);
        // The state dot: the accent when on, a quiet outline when off, so a glance down the list
        // reads the settings without reading the words.
        let dot = (rh * 0.16).clamp(6.0, 9.0);
        let on = row.is_on(settings);
        ui.rounded(x + 14.0, y + rh * 0.5 - dot * 0.5, dot, dot, dot * 0.5,
            if on { theme.accent } else { color::with_alpha(theme.text_muted, 0.5) });
        let text_x = x + 14.0 + dot + 12.0;
        let value_w = (w * 0.24).clamp(72.0, 150.0);
        let text_w = (w - (text_x - x) - value_w - 18.0).max(60.0);
        let name_size = (rh * 0.19).clamp(12.0, 15.0);
        let name = ui.fit_text(Face::Medium, name_size, row.title(), text_w);
        ui.text(
            Face::Medium,
            name_size,
            text_x,
            y + rh * 0.5 - name_size - 2.0,
            theme.text_primary,
            &name,
        );
        let detail = ui.fit_text(Face::Regular, (name_size * 0.78).max(9.5), row.detail(), text_w);
        ui.text(
            Face::Regular,
            (name_size * 0.78).max(9.5),
            text_x,
            y + rh * 0.5 + 2.0,
            theme.text_muted,
            &detail,
        );
        // The value capsule: every row is one big target, so the whole card is pressed.
        let capsule = [x + w - value_w - 12.0, y + rh * 0.5 - 13.0, value_w, 26.0];
        ui.rounded(capsule[0], capsule[1], capsule[2], capsule[3], 13.0,
            color::with_alpha(
                if on { theme.accent } else { theme.text_primary },
                if on { 0.20 } else { 0.06 },
            ));
        let fitted = ui.fit_text(Face::SemiBold, 11.5, &row.value(settings), value_w - 16.0);
        ui.centered_fit(
            Face::SemiBold,
            11.5,
            [capsule[0] + 8.0, capsule[1], value_w - 16.0, capsule[3]],
            if on { theme.accent_text } else { theme.text_primary },
            &fitted,
        );
        // The index, not the row: the launcher's click action stays a plain `Copy` value.
        targets.push(([x, y, w, rh], i as u8));
    }
}

/// The page's subtitle: what the saver is set to do, in the player's words. The saver itself
/// reports in the game; here it can only say what the level means.
pub fn status_line(settings: &SuiteSettings) -> String {
    match settings.power_level {
        PowerLevel::Ultra => "Ultra Saver: frames capped and distance cut whenever the device needs it",
        PowerLevel::Balanced => "Balanced: steps in only when the device is warm or low on battery",
        PowerLevel::Performance => "Performance: nothing is limited, whatever the battery says",
    }
    .to_owned()
}

/// A one-line summary of the three features for the Settings page's row, so the row says what is
/// on rather than only where to go.
pub fn summary(settings: &SuiteSettings) -> String {
    let emotes = if settings.emotes { "Emotes on" } else { "Emotes off" };
    let health = if settings.health_indicator {
        "health on"
    } else {
        "health off"
    };
    format!("{} · {} · {}", settings.power_level.label(), health, emotes)
}

/// The styles the health row can be in, for a launcher that wants to draw a preview strip.
pub const HEALTH_STYLES: [HealthStyle; 3] = HealthStyle::ALL;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_has_words_and_a_value() {
        let settings = SuiteSettings::default();
        for row in ROWS {
            assert!(!row.title().is_empty());
            assert!(!row.detail().is_empty());
            assert!(!row.value(&settings).is_empty());
        }
        // Defaults read as the file's defaults, not as hard-coded strings.
        assert_eq!(Row::PowerLevel.value(&settings), "Balanced");
        assert_eq!(Row::Emotes.value(&settings), "On");
        assert_eq!(Row::HealthIndicator.value(&settings), "Off");
        assert_eq!(Row::ArmorHud.value(&settings), "Off");
    }

    #[test]
    fn pressing_a_row_changes_exactly_that_row() {
        let mut settings = SuiteSettings::default();
        Row::HealthIndicator.apply(&mut settings);
        assert!(settings.health_indicator);
        assert!(!settings.armor_hud);
        Row::HealthIndicator.apply(&mut settings);
        assert!(!settings.health_indicator);
        Row::PowerLevel.apply(&mut settings);
        assert_eq!(settings.power_level, PowerLevel::Performance);
        Row::HealthStyle.apply(&mut settings);
        assert_eq!(settings.health_style, HealthStyle::Number);
    }

    #[test]
    fn every_row_fits_on_a_phone_and_a_tablet() {
        for h in [320.0f32, 460.0, 800.0] {
            let rects = row_rects(10.0, 360.0, h);
            assert_eq!(rects.len(), ROWS.len());
            for r in &rects {
                assert!(r[3] >= 36.0, "a row is too short at h={h}");
                assert!(r[1] + r[3] <= h.max(300.0) + 60.0, "a row runs off the page at h={h}");
            }
            // No two rows overlap.
            for pair in rects.windows(2) {
                assert!(pair[0][1] + pair[0][3] <= pair[1][1] + 0.01);
            }
        }
    }

    #[test]
    fn a_hit_is_the_row_under_the_pointer_and_nowhere_else() {
        let rects = row_rects(10.0, 360.0, 460.0);
        for (i, rect) in rects.iter().enumerate() {
            let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
            assert_eq!(hit(10.0, 360.0, 460.0, point), Some(ROWS[i]));
        }
        assert_eq!(hit(10.0, 360.0, 460.0, (-4.0, 2.0)), None);
    }

    #[test]
    fn the_summary_names_all_three() {
        let settings = SuiteSettings::default();
        let summary = summary(&settings);
        assert!(summary.contains("Balanced"));
        assert!(summary.contains("health"));
        assert!(summary.contains("Emotes"));
    }
}
