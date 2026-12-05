//! The three new launcher surfaces, in one file so nothing here has to be found in the 13 000-line
//! page file:
//!
//! * [`theme_gallery`] — the theme shelf: every preset drawn as a live swatch, one tap to apply.
//! * [`helper`] — the Minecraft Helper's conversation state and its OpenAI-compatible client.
//! * [`sprite`] — Steve and Alex, drawn texel by texel in code (no image assets), with arms that
//!   swing and heads that look at the pointer.
//!
//! Nothing in this file draws a whole page: the page file asks for a card, a bubble or a
//! character and places it. That keeps this file free of `Launcher` and of `Action`, and lets the
//! pure parts be tested on the desktop (see each module's tests).

// ---------------------------------------------------------------------------------------------
// Theme shelf
// ---------------------------------------------------------------------------------------------

/// One preset as a swatch: the background, the two surfaces and the accent the theme resolves to,
/// so the shelf shows the real colours instead of a name to imagine them from.
pub mod theme_gallery {
    use horizon_client::ui_theme::{LauncherThemeConfig, ThemePreset};

    /// The colours a preset draws with, resolved through the launcher's own theme code (the same
    /// `resolve()` the whole launcher uses), not a hand-written table that could drift from it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Swatch {
        pub preset: ThemePreset,
        pub bg: u32,
        pub surface: u32,
        pub accent: u32,
        pub text: u32,
        pub light: bool,
    }

    impl Swatch {
        pub fn of(preset: ThemePreset) -> Self {
            let mut config = LauncherThemeConfig::default();
            config.apply_preset(preset);
            let resolved = config.resolve();
            Self {
                preset,
                bg: resolved.bg_solid,
                surface: resolved.surface,
                accent: resolved.accent,
                text: resolved.text_primary,
                light: resolved.is_light,
            }
        }
    }

    /// Every swatch, in the order the shelf shows them: the presets with a colour, then "Custom"
    /// last (it has no colour of its own; it reads the three the player typed).
    pub fn shelf() -> Vec<Swatch> {
        ThemePreset::ALL.into_iter().map(Swatch::of).collect()
    }

    /// The swatch under a pointer. `rects` come back from the same layout the drawing uses, so a
    /// hit test can never disagree with what was drawn.
    pub fn hit(rects: &[([f32; 4], ThemePreset)], point: (f32, f32)) -> Option<ThemePreset> {
        rects
            .iter()
            .find(|([x, y, w, h], _)| {
                point.0 >= *x
                    && point.0 <= *x + *w
                    && point.1 >= *y
                    && point.1 <= *y + *h
            })
            .map(|(_, preset)| *preset)
    }

    /// The shelf's grid: `columns` cards of `card_w` by `card_h` starting at `(x, y)`, with `gap`
    /// between them. Returned as rects and presets together, which is what `hit` takes.
    pub fn layout(
        x: f32,
        y: f32,
        width: f32,
        columns: usize,
        card_h: f32,
        gap: f32,
    ) -> Vec<([f32; 4], ThemePreset)> {
        let columns = columns.max(1);
        let card_w = ((width - gap * (columns as f32 - 1.0)) / columns as f32).max(48.0);
        ThemePreset::ALL
            .into_iter()
            .enumerate()
            .map(|(i, preset)| {
                let col = i % columns;
                let row = i / columns;
                (
                    [
                        x + col as f32 * (card_w + gap),
                        y + row as f32 * (card_h + gap),
                        card_w,
                        card_h,
                    ],
                    preset,
                )
            })
            .collect()
    }

    /// How tall the shelf is for a given card size: the rows it needs, so the settings page can
    /// reserve the space before drawing it.
    pub fn height(columns: usize, card_h: f32, gap: f32) -> f32 {
        let columns = columns.max(1);
        let rows = ThemePreset::ALL.len().div_ceil(columns);
        rows as f32 * card_h + (rows.saturating_sub(1)) as f32 * gap
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_preset_has_a_swatch_and_none_is_blank() {
            let shelf = shelf();
            assert_eq!(shelf.len(), ThemePreset::ALL.len());
            for swatch in shelf {
                assert_ne!(swatch.accent, 0, "{:?} has no accent", swatch.preset);
                assert_ne!(swatch.bg, 0, "{:?} has no background", swatch.preset);
            }
        }

        #[test]
        fn the_layout_covers_every_preset_once_and_hits_the_right_one() {
            let rects = layout(10.0, 20.0, 320.0, 3, 64.0, 8.0);
            assert_eq!(rects.len(), ThemePreset::ALL.len());
            for (rect, preset) in &rects {
                let centre = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
                assert_eq!(hit(&rects, centre), Some(*preset));
            }
            assert_eq!(hit(&rects, (-50.0, -50.0)), None);
        }

        #[test]
        fn the_shelf_height_matches_the_rows_it_draws() {
            // Eight presets in three columns is three rows.
            assert_eq!(height(3, 64.0, 8.0), 3.0 * 64.0 + 2.0 * 8.0);
            let rects = layout(0.0, 0.0, 300.0, 3, 64.0, 8.0);
            let last = rects.last().expect("a shelf");
            assert!(last[0][1] + last[0][3] <= height(3, 64.0, 8.0) + 0.01);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Minecraft Helper
// ---------------------------------------------------------------------------------------------

/// The Helper: a conversation that can be answered by an OpenAI-compatible endpoint the player
/// configures (key, base URL, model) or, when it is not configured, by a small local set of the
/// questions a launcher is most asked. The key never leaves the device except to the endpoint the
/// player typed.
pub mod helper {
    use serde::{Deserialize, Serialize};
    use std::time::Duration;

    /// Who said a bubble.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Speaker {
        You,
        Helper,
        /// The launcher's own notices (an error, or "thinking").
        System,
    }

    /// One bubble.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Message {
        pub speaker: Speaker,
        pub text: String,
    }

    impl Message {
        pub fn you(text: impl Into<String>) -> Self {
            Self { speaker: Speaker::You, text: text.into() }
        }
        pub fn helper(text: impl Into<String>) -> Self {
            Self { speaker: Speaker::Helper, text: text.into() }
        }
        pub fn system(text: impl Into<String>) -> Self {
            Self { speaker: Speaker::System, text: text.into() }
        }
    }

    /// Where the Helper's answers come from, as the player configured it.
    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    pub struct HelperConfig {
        /// An OpenAI-compatible base URL, e.g. `https://api.openai.com/v1`.
        pub base_url: String,
        /// The model name, e.g. `gpt-4o-mini`.
        pub model: String,
        /// The bearer token. Stored on the device only, in `vortex-helper.json`.
        pub api_key: String,
    }

    impl HelperConfig {
        /// Whether there is enough here to ask the endpoint anything.
        pub fn ready(&self) -> bool {
            !self.base_url.trim().is_empty()
                && !self.model.trim().is_empty()
                && !self.api_key.trim().is_empty()
        }

        /// The chat-completions URL for this base URL: `/chat/completions` appended, with or
        /// without the trailing slash the player typed.
        pub fn chat_url(&self) -> String {
            let base = self.base_url.trim().trim_end_matches('/');
            format!("{base}/chat/completions")
        }

        fn path(game_home: &std::path::Path) -> std::path::PathBuf {
            game_home.join("vortex-helper.json")
        }

        /// Reads the file; a missing or broken one is the defaults, never an error.
        pub fn load(game_home: &std::path::Path) -> Self {
            std::fs::read_to_string(Self::path(game_home))
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default()
        }

        /// Writes the file atomically (`.json.part` then rename), like the suite's own store.
        pub fn save(&self, game_home: &std::path::Path) -> Result<(), String> {
            let path = Self::path(game_home);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
            let temporary = path.with_extension("json.part");
            std::fs::write(&temporary, text).map_err(|e| e.to_string())?;
            std::fs::rename(&temporary, &path).map_err(|e| e.to_string())
        }
    }

    /// The system prompt: the Helper is a Minecraft launcher's assistant, not a general chatbot.
    pub const SYSTEM_PROMPT: &str = "You are the Minecraft Helper inside the Vortex+ launcher. \
Answer in the player's language, briefly (at most 6 short lines), about Minecraft: crafting, \
redstone, survival, settings, servers, mods, resource packs and shaders. If a question is not \
about Minecraft or this launcher, say so in one line. Never invent item ids or commands: when you \
are unsure, say what to check in game.";

    /// The body an OpenAI-compatible `/chat/completions` takes, built from the conversation.
    pub fn request_body(config: &HelperConfig, history: &[Message], question: &str) -> String {
        let mut messages = vec![serde_json::json!({"role": "system", "content": SYSTEM_PROMPT})];
        // The last few bubbles, so a follow-up ("and with a hopper?") has something to follow.
        for message in history.iter().rev().take(8).rev() {
            let role = match message.speaker {
                Speaker::You => "user",
                Speaker::Helper => "assistant",
                Speaker::System => continue,
            };
            messages.push(serde_json::json!({"role": role, "content": message.text}));
        }
        messages.push(serde_json::json!({"role": "user", "content": question}));
        serde_json::json!({
            "model": config.model.trim(),
            "messages": messages,
            "temperature": 0.4,
            "max_tokens": 500,
        })
        .to_string()
    }

    /// The reply text out of a chat-completions answer. `Err` carries what went wrong in words a
    /// player can act on.
    pub fn parse_reply(json: &str) -> Result<String, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|_| "The endpoint did not answer with JSON.".to_owned())?;
        if let Some(error) = value.get("error") {
            let text = error
                .get("message")
                .and_then(|m| m.as_str())
                .or_else(|| error.as_str())
                .unwrap_or("The endpoint refused the request.");
            return Err(text.to_owned());
        }
        value
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|choice| choice.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "The endpoint answered with no text.".to_owned())
    }

    /// Asks the configured endpoint. Blocking, so call it from `Launcher::spawn_worker` (the same
    /// place the music search and the updater do their network work), never from the draw.
    pub fn ask(config: &HelperConfig, history: &[Message], question: &str) -> Result<String, String> {
        if !config.ready() {
            return Err("Add a key, a base URL and a model in the Helper's settings.".to_owned());
        }
        let agent = ureq::AgentBuilder::new()
            .resolver(horizon_port_pack::net::PreferIpv4Resolver)
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(60))
            .build();
        let body = request_body(config, history, question);
        let answer = agent
            .post(&config.chat_url())
            .set("Content-Type", "application/json")
            .set("Authorization", &format!("Bearer {}", config.api_key.trim()))
            .send_string(&body)
            .map_err(|error| match error {
                ureq::Error::Status(401, _) => "The key was refused (401). Check it in Settings.".to_owned(),
                ureq::Error::Status(429, _) => "The endpoint is rate-limiting this key. Wait a moment.".to_owned(),
                ureq::Error::Status(code, _) => format!("The endpoint answered {code}."),
                ureq::Error::Transport(t) => format!("Could not reach the endpoint: {t}"),
            })?;
        let text = answer
            .into_string()
            .map_err(|error| format!("The answer could not be read: {error}"))?;
        parse_reply(&text)
    }

    /// The questions a launcher is most asked, answered without a network or a key. Small on
    /// purpose: it is the fallback for a player who has not configured the Helper, not a second
    /// knowledge base. A miss says how to get a real answer.
    pub fn local_answer(question: &str) -> String {
        let q = question.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| q.contains(word));
        if has(&["hole", "crash", "band ho", "band kyun"]) {
            return "If the game closes on launch: open Settings › Diagnostics, copy the log, and \
check the last line. The usual causes are a shader pack for another GPU and a mod built for \
another Minecraft version."
                .to_owned();
        }
        if has(&["lag", "fps", "slow", "ruka", "rukta"]) {
            return "For a steady frame rate: Settings › Video, lower render distance to 8, turn \
Clouds to Fast, and set Particles to Decreased. Vortex Settings › Battery Saver › Balanced also \
lowers them only while the device is warm."
                .to_owned();
        }
        if has(&["install", "download", "minecraft nahi", "kaise install"]) {
            return "Tap Download Minecraft 26.3 on the Home page. The launcher fetches the game, \
checks it and installs it; the button becomes Play Minecraft 26.3 when it is done."
                .to_owned();
        }
        if has(&["shader"]) {
            return "Shaders live in the Shaders page: pick one and tap Download. After installing, \
choose it in Settings › Video › Shader Pack. If frames drop, a lighter pack from the same page \
will run on a phone."
                .to_owned();
        }
        if has(&["mod", "hmod", "hnmod"]) {
            return "Mods are on the Mods page. Install one and it is enabled; a mod that needs a \
newer launcher says so instead of breaking the game."
                .to_owned();
        }
        if has(&["server", "multiplayer", "join", "dost"]) {
            return "To join a friend: Worlds › Servers › Add server, then type the address they gave \
you (the part before the port is the host, the number after the colon is the port)."
                .to_owned();
        }
        if has(&["theme", "rang", "colour", "color"]) {
            return "Themes are in Settings › Theme: tap a colour card to apply it at once. The \
custom section takes your own background, surface and accent colours."
                .to_owned();
        }
        format!(
            "I can answer that properly once a key is added: Settings › Vortex Settings › Minecraft \
Helper. Offline I can help with: crashes, lag and fps, installing Minecraft, shaders, mods, \
servers and themes."
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_chat_url_survives_a_trailing_slash_and_a_missing_one() {
            let mut config = HelperConfig {
                base_url: "https://api.example.com/v1/".into(),
                ..Default::default()
            };
            assert_eq!(config.chat_url(), "https://api.example.com/v1/chat/completions");
            config.base_url = "https://api.example.com/v1".into();
            assert_eq!(config.chat_url(), "https://api.example.com/v1/chat/completions");
        }

        #[test]
        fn a_config_without_any_of_the_three_parts_is_not_ready() {
            assert!(!HelperConfig::default().ready());
            let full = HelperConfig {
                base_url: "https://x/v1".into(),
                model: "m".into(),
                api_key: "k".into(),
            };
            assert!(full.ready());
            let mut missing_key = full.clone();
            missing_key.api_key.clear();
            assert!(!missing_key.ready());
        }

        #[test]
        fn the_body_carries_the_system_prompt_the_history_and_the_question() {
            let config = HelperConfig {
                base_url: "https://x/v1".into(),
                model: "m".into(),
                api_key: "k".into(),
            };
            let history = [
                Message::you("how do I make a hopper"),
                Message::helper("Five iron and a chest."),
                Message::system("ignored"),
            ];
            let body: serde_json::Value =
                serde_json::from_str(&request_body(&config, &history, "and a dropper?")).expect("json");
            let messages = body["messages"].as_array().expect("messages");
            assert_eq!(messages[0]["role"], "system");
            assert_eq!(messages[1]["content"], "how do I make a hopper");
            assert_eq!(messages[2]["role"], "assistant");
            // The system bubble is not sent to the endpoint.
            assert_eq!(messages.len(), 4);
            assert_eq!(messages[3]["content"], "and a dropper?");
            assert_eq!(body["model"], "m");
        }

        #[test]
        fn a_reply_is_the_first_choices_message_and_an_error_is_its_message() {
            let ok = r#"{"choices":[{"message":{"content":"  Five iron and a chest. "}}]}"#;
            assert_eq!(parse_reply(ok).as_deref(), Ok("Five iron and a chest."));
            let refused = r#"{"error":{"message":"Invalid API key"}}"#;
            assert_eq!(parse_reply(refused), Err("Invalid API key".to_owned()));
            assert!(parse_reply("not json").is_err());
            assert!(parse_reply(r#"{"choices":[]}"#).is_err());
        }

        #[test]
        fn the_local_fallback_answers_the_common_questions_and_never_returns_nothing() {
            assert!(local_answer("my game keeps crashing").contains("Diagnostics"));
            assert!(local_answer("fps is low").contains("render distance"));
            for question in ["", "qwerty", "what is the meaning of life"] {
                assert!(!local_answer(question).trim().is_empty());
            }
            // A miss points at the setting that makes the Helper real.
            assert!(local_answer("qwerty").contains("Helper"));
        }

        #[test]
        fn the_config_round_trips_and_a_broken_file_is_the_defaults() {
            let dir = std::env::temp_dir().join(format!("vortex-helper-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("temp dir");
            let config = HelperConfig {
                base_url: "https://x/v1".into(),
                model: "m".into(),
                api_key: "secret".into(),
            };
            config.save(&dir).expect("save");
            assert_eq!(HelperConfig::load(&dir), config);
            std::fs::write(HelperConfig::path(&dir), "{not json").expect("write");
            assert_eq!(HelperConfig::load(&dir), HelperConfig::default());
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Steve and Alex
// ---------------------------------------------------------------------------------------------

/// Steve and Alex as texel grids: the same blocky 8 × 8 pixels per body part the game's skin is
/// made of, drawn from a table in code, so the launcher needs no image file for them.
///
/// Each part is a row-major grid of pixels; `None` is transparent, `Some(rgb)` a texel. The two
/// characters share one pose function, so an arm swing or a head turn is one expression.
pub mod sprite {
    /// `0xRRGGBB` per texel, `None` for transparent.
    pub type Pixel = Option<u32>;

    /// Steve's palette.
    pub const STEVE_SKIN: u32 = 0xC69A6B;
    pub const STEVE_HAIR: u32 = 0x3B2A1E;
    pub const STEVE_SHIRT: u32 = 0x00A0A0;
    pub const STEVE_PANTS: u32 = 0x3B3BA0;
    pub const STEVE_SHOE: u32 = 0x4A4A4A;

    /// Alex's palette: the same shape, her own colours.
    pub const ALEX_SKIN: u32 = 0xF0C8A0;
    pub const ALEX_HAIR: u32 = 0xD8722A;
    pub const ALEX_SHIRT: u32 = 0x2E8B3D;
    pub const ALEX_PANTS: u32 = 0x6A4A2A;
    pub const ALEX_SHOE: u32 = 0x4A4A4A;

    /// Which of the two a call means.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Who {
        Steve,
        Alex,
    }

    /// The pose a drawing uses: how much an arm has swung (radians, ±`MAX_SWING`) and how far the
    /// head has turned toward the pointer (fraction of a head, ±1).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Pose {
        pub arm_swing: f32,
        pub head_turn: f32,
        /// The breathing bob, in fractions of a texel: 0 at rest, 1 at the top of the breath.
        pub breath: f32,
    }

    /// No arm can swing further than this: the game's own walk animation tops out at 45°.
    pub const MAX_SWING: f32 = std::f32::consts::FRAC_PI_4;

    impl Pose {
        /// The pose for `elapsed` seconds of idling: a slow breath and the arms still. `wave` is
        /// true while the player is looking at the character, which raises the near arm.
        pub fn idle(elapsed: f32, wave: bool) -> Self {
            let breath = ((elapsed * 1.9).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let swing = if wave {
                (elapsed * 3.1).sin() * 0.35 + 0.35
            } else {
                0.0
            };
            Self { arm_swing: swing.clamp(-1.0, 1.0) * MAX_SWING, head_turn: 0.0, breath }
        }
    }

    /// A head's grid, 8 wide by 8 tall, for `who`, looking `turn` toward the pointer (0 is ahead).
    /// The eyes slide one texel at most, so a turn reads at any size and never comes off the face.
    pub fn head(who: Who, turn: f32) -> Vec<Pixel> {
        let (skin, hair, eye) = match who {
            Who::Steve => (STEVE_SKIN, STEVE_HAIR, 0x2B2B2B),
            Who::Alex => (ALEX_SKIN, ALEX_HAIR, 0x2B6B2B),
        };
        let shift = turn.clamp(-1.0, 1.0).round() as i32;
        let mut out = vec![None; 64];
        for y in 0..8 {
            for x in 0..8 {
                let pixel = if y < 2 {
                    // The hair: a fringe, a little lower at the sides.
                    if y == 1 && (2..6).contains(&x) { skin } else { hair }
                } else if (y == 3 || y == 4) && (x == 2 || x == 5) {
                    // The eyes, one texel wide, shifted by the turn.
                    let tx = x as i32 + shift;
                    if (1..7).contains(&tx) { eye } else { skin }
                } else if y == 6 && (3..5).contains(&x) {
                    // The mouth.
                    0x8B5A3C
                } else {
                    skin
                };
                out[y * 8 + x] = Some(pixel);
            }
        }
        out
    }

    /// A body's grid, 8 wide by 8 tall: the shirt over the top, the belt and pants under it, for
    /// `who`. Steve's is a plain tee; Alex's has the two-tone top she wears.
    pub fn body(who: Who) -> Vec<Pixel> {
        let (shirt, pants, second) = match who {
            Who::Steve => (STEVE_SHIRT, STEVE_PANTS, STEVE_SHIRT),
            Who::Alex => (ALEX_SHIRT, ALEX_PANTS, 0x7A5230),
        };
        (0..64)
            .map(|i| {
                let y = i / 8;
                Some(if y < 5 {
                    shirt
                } else if y == 5 {
                    second
                } else {
                    pants
                })
            })
            .collect()
    }

    /// One arm or leg: 4 wide by 8 tall, in `color`, with the shoe at the foot when `shoe` is set.
    pub fn limb(color: u32, shoe: Option<u32>) -> Vec<Pixel> {
        (0..32)
            .map(|i| {
                let y = i / 4;
                Some(match shoe {
                    Some(shoe) if y >= 7 => shoe,
                    _ => color,
                })
            })
            .collect()
    }

    /// The parts of a character at `scale` pixels per texel, for a `Pose`, as drawable cells:
    /// `(x, y, w, h, color)`, relative to the character's own left edge and feet (`y` grows down).
    ///
    /// This is the whole geometry in one function, so the launcher draws and a test can check that
    /// every part is inside the character's box and that a swing actually moves an arm.
    pub fn parts(who: Who, scale: f32, pose: &Pose) -> Vec<[f32; 4]> {
        let s = scale.max(0.5);
        let bob = (pose.breath * 0.5 * s).round();
        // The body: 8 texels wide, 8 tall, standing at the top of the legs.
        let body_x = 4.0 * s;
        let body_y = 8.0 * s - bob;
        // The legs: two 4-wide legs from the body's foot.
        let leg_y = body_y + 8.0 * s;
        // The arms: at the body's sides, swung by `arm_swing` (a horizontal shift, which is what
        // a swing looks like at this size; a rotation would need a transform the launcher's HUD
        // batcher does not have).
        let swing = (pose.arm_swing / MAX_SWING).clamp(-1.0, 1.0) * 1.6 * s;
        let head_x = 4.0 * s + pose.head_turn.clamp(-1.0, 1.0) * s;
        vec![
            // head (8 × 8)
            [head_x, 0.0, 8.0 * s, 8.0 * s],
            // body (8 × 8)
            [body_x, body_y, 8.0 * s, 8.0 * s],
            // left leg, right leg (4 × 8 each)
            [body_x, leg_y, 4.0 * s, 8.0 * s],
            [body_x + 4.0 * s, leg_y, 4.0 * s, 8.0 * s],
            // the near arm (4 × 8), swung; the far arm stays behind the body
            [body_x - 4.0 * s + swing, body_y, 4.0 * s, 8.0 * s],
            [body_x + 8.0 * s + swing * 0.4, body_y, 4.0 * s, 8.0 * s],
        ]
    }

    /// The character's full box at `scale`: width and height in pixels.
    pub fn size(scale: f32) -> (f32, f32) {
        (16.0 * scale, 24.0 * scale)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_grid_is_the_size_the_skin_is() {
            assert_eq!(head(Who::Steve, 0.0).len(), 64);
            assert_eq!(body(Who::Alex).len(), 64);
            assert_eq!(limb(STEVE_SHIRT, None).len(), 32);
        }

        #[test]
        fn the_two_characters_differ_and_each_has_transparent_corners_allowed() {
            let steve = head(Who::Steve, 0.0);
            let alex = head(Who::Alex, 0.0);
            assert_ne!(steve, alex);
            // Every texel of a head is painted: no holes in a face.
            assert!(steve.iter().all(Option::is_some));
        }

        #[test]
        fn a_head_turn_moves_the_eyes_and_never_leaves_the_face() {
            let ahead = head(Who::Steve, 0.0);
            let left = head(Who::Steve, -1.0);
            let right = head(Who::Steve, 1.0);
            assert_ne!(ahead, left);
            assert_ne!(ahead, right);
            // Extreme turns still paint a full head.
            assert!(head(Who::Steve, -9.0).iter().all(Option::is_some));
            assert!(head(Who::Steve, 9.0).iter().all(Option::is_some));
        }

        #[test]
        fn a_swing_moves_the_near_arm_and_an_idle_pose_does_not() {
            let still = parts(Who::Steve, 3.0, &Pose::default());
            let swung = parts(Who::Steve, 3.0, &Pose { arm_swing: MAX_SWING, ..Pose::default() });
            assert_ne!(still[4], swung[4], "the near arm must move");
            assert_eq!(still[1], swung[1], "the body must not");
        }

        #[test]
        fn every_part_stays_inside_the_characters_box() {
            for scale in [1.0f32, 3.0, 7.5] {
                for pose in [Pose::default(), Pose::idle(2.0, true), Pose { arm_swing: -MAX_SWING, head_turn: -1.0, breath: 1.0 }] {
                    let (w, h) = size(scale);
                    for [x, y, pw, ph] in parts(Who::Alex, scale, &pose) {
                        // A swung arm may reach one arm-width past the box; nothing else may.
                        assert!(x >= -4.0 * scale - 0.01, "part {x} left of the box at scale {scale}");
                        assert!(x + pw <= w + 4.0 * scale + 0.01);
                        assert!(y >= -0.01 && y + ph <= h + 0.01);
                        assert!(pw > 0.0 && ph > 0.0);
                    }
                }
            }
        }

        #[test]
        fn the_idle_pose_breathes_within_its_bounds() {
            for t in [0.0f32, 0.4, 1.3, 2.7, 9.9] {
                let pose = Pose::idle(t, false);
                assert!((0.0..=1.0).contains(&pose.breath));
                assert!(pose.arm_swing.abs() <= MAX_SWING + 0.001);
            }
        }
    }
}
