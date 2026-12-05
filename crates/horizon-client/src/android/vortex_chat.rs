//! The chat page's own state: the conversation, the Helper's configuration, the Ask box's text and
//! the reply a worker is fetching. Kept out of the 13 000-line page file so the page only draws and
//! the launcher only polls.
//!
//! Nothing here can fail the launcher: a missing file is a fresh conversation, a bad file is a
//! fresh conversation, and a failed request becomes one System bubble the player can read.

use crate::vortex_launcher_kit::helper::{self, HelperConfig, Message};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How many bubbles a saved conversation keeps: enough for a follow-up, small enough that the
/// file stays trivial.
const KEEP: usize = 120;

/// The chat page as the launcher owns it.
pub struct ChatState {
    pub config: HelperConfig,
    pub messages: Vec<Message>,
    /// What is typed in the Ask box.
    pub typed: String,
    /// A reply is on its way.
    pub thinking: bool,
    /// The worker's answer, polled once a frame (`Launcher::poll_helper_reply`).
    pub reply: Option<mpsc::Receiver<Result<String, String>>>,
    /// The last error, shown as a System bubble once and then cleared.
    pub error: Option<String>,
    /// The page's own last touch, for the typing caret and the "thinking" dots.
    pub touched: Instant,
}

impl ChatState {
    /// Reads `vortex-chat.json` beside the rest of the launcher's files, plus the Helper's keys
    /// from `vortex-helper.json`. Either file missing is the default, never an error.
    pub fn load(game_home: &std::path::Path) -> Self {
        let messages = std::fs::read_to_string(Self::path(game_home))
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<Message>>(&text).ok())
            .filter(|messages| !messages.is_empty())
            .unwrap_or_else(Self::greeting);
        Self {
            config: HelperConfig::load(game_home),
            messages,
            typed: String::new(),
            thinking: false,
            reply: None,
            error: None,
            touched: Instant::now(),
        }
    }

    fn path(game_home: &std::path::Path) -> std::path::PathBuf {
        game_home.join("vortex-chat.json")
    }

    /// The bubbles a player sees on a fresh install: one from the Helper that says what it can do.
    fn greeting() -> Vec<Message> {
        vec![
            Message::helper("Hi! I'm the Minecraft Helper."),
            Message::helper(
                "Ask me about crafting, redstone, settings, shaders, mods or servers. Add a key in \
Settings › Vortex Settings › Minecraft Helper for full answers; without one I answer the \
common questions myself.",
            ),
        ]
    }

    /// Saves the conversation atomically. A failure is logged once and the page keeps working.
    pub fn save(&self, game_home: &std::path::Path) {
        let path = Self::path(game_home);
        let recent: Vec<&Message> = self.messages.iter().rev().take(KEEP).rev().collect();
        let Ok(text) = serde_json::to_string_pretty(&recent) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let temporary = path.with_extension("json.part");
        if std::fs::write(&temporary, text).is_err() || std::fs::rename(&temporary, &path).is_err() {
            log::warn!("The Helper's conversation could not be saved");
        }
    }

    /// Pushes what the player typed, starts the answer and returns the question that was asked.
    /// A worker is started by the caller (this type owns no threads), so the page never blocks.
    pub fn send_question(&mut self, game_home: &std::path::Path) -> Option<(HelperConfig, Vec<Message>)> {
        let question = self.typed.trim().to_owned();
        if question.is_empty() || self.thinking {
            return None;
        }
        self.typed.clear();
        // The history the endpoint sees is what was there before this question.
        let history = self.messages.clone();
        self.messages.push(Message::you(question));
        self.thinking = true;
        self.touched = Instant::now();
        self.save(game_home);
        Some((self.config.clone(), history))
    }

    /// The answer, as the page should show it: one Helper bubble, or one System bubble saying what
    /// went wrong in words, and — when no key is configured — the local answer instead of an error.
    pub fn receive(&mut self, answer: Result<String, String>, game_home: &std::path::Path) {
        self.thinking = false;
        self.reply = None;
        match answer {
            Ok(text) => self.messages.push(Message::helper(text)),
            Err(error) => {
                self.error = Some(error);
                // A failure still answers, so the page is never a dead end.
                let question = self
                    .messages
                    .iter()
                    .rev()
                    .find(|message| message.speaker == helper::Speaker::You)
                    .map(|message| message.text.clone())
                    .unwrap_or_default();
                self.messages.push(Message::helper(helper::local_answer(&question)));
            }
        }
        self.touched = Instant::now();
        self.save(game_home);
    }

    /// Starts a new conversation from the greeting, keeping the player's endpoint settings. The
    /// greeting comes back rather than an empty page: a cleared chat still says what it can do.
    pub fn clear(&mut self, game_home: &std::path::Path) {
        self.messages = Self::greeting();
        self.typed.clear();
        self.thinking = false;
        self.reply = None;
        self.error = None;
        self.touched = Instant::now();
        self.save(game_home);
    }

    /// Saves the key, base URL and model, and returns what to tell the player.
    pub fn save_config(&mut self, game_home: &std::path::Path) -> String {
        match self.config.save(game_home) {
            Ok(()) if self.config.ready() => {
                "Helper connected to your endpoint. Ask away.".to_owned()
            }
            Ok(()) => "Saved. Add the other two fields to connect the Helper.".to_owned(),
            Err(error) => format!("Could not save the Helper's settings: {error}"),
        }
    }
}

/// Runs the request off the draw thread: the same shape the diagnostics export and the music
/// search use. A panic in the worker must not take the launcher with it, so the body is boxed.
pub fn spawn_ask(
    config: HelperConfig,
    history: Vec<Message>,
    question: String,
) -> mpsc::Receiver<Result<String, String>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let answer = if config.ready() {
            helper::ask(&config, &history, &question)
        } else {
            Err("no key".to_owned())
        };
        let _ = sender.send(answer);
    });
    receiver
}

/// A short wait a caller can use to poll the worker without spinning: the chat page is redrawn at
/// the launcher's own pace, this is only the upper bound.
pub const POLL: Duration = Duration::from_millis(80);

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vortex-chat-{}-{}", std::process::id(), line!()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn a_fresh_state_greets_the_player_and_has_no_error() {
        let dir = home();
        let state = ChatState::load(&dir);
        assert!(!state.messages.is_empty());
        assert_eq!(state.messages[0].speaker, helper::Speaker::Helper);
        assert!(state.error.is_none());
        assert!(!state.thinking);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_question_is_pushed_saved_and_remembered_for_the_next_load() {
        let dir = home();
        let mut state = ChatState::load(&dir);
        state.typed = "  how do hoppers work?  ".into();
        let asked = state.send_question(&dir).expect("a question");
        assert_eq!(asked.0, state.config);
        assert_eq!(asked.1.len(), state.messages.len() - 1);
        assert!(state.typed.is_empty());
        assert!(state.thinking);
        // A second send while thinking is refused: one request at a time.
        state.typed = "again".into();
        assert!(state.send_question(&dir).is_none());
        let reloaded = ChatState::load(&dir);
        assert!(reloaded.messages.iter().any(|m| m.text == "how do hoppers work?"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_question_is_not_sent() {
        let dir = home();
        let mut state = ChatState::load(&dir);
        state.typed = "   ".into();
        assert!(state.send_question(&dir).is_none());
        assert!(!state.thinking);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failure_still_answers_with_the_local_helper_and_keeps_the_error() {
        let dir = home();
        let mut state = ChatState::load(&dir);
        state.typed = "why is my fps low".into();
        state.send_question(&dir);
        state.receive(Err("no key".into()), &dir);
        assert!(!state.thinking);
        assert_eq!(state.error.as_deref(), Some("no key"));
        let last = state.messages.last().expect("an answer");
        assert_eq!(last.speaker, helper::Speaker::Helper);
        assert!(last.text.contains("render distance"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_good_answer_is_one_helper_bubble() {
        let dir = home();
        let mut state = ChatState::load(&dir);
        state.typed = "hi".into();
        state.send_question(&dir);
        let before = state.messages.len();
        state.receive(Ok("Hello!".into()), &dir);
        assert_eq!(state.messages.len(), before + 1);
        assert_eq!(state.messages.last().map(|m| m.text.as_str()), Some("Hello!"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_is_a_fresh_conversation_and_a_long_one_is_trimmed() {
        let dir = home();
        std::fs::write(ChatState::path(&dir), "{not json").expect("write");
        assert!(!ChatState::load(&dir).messages.is_empty());
        let mut state = ChatState::load(&dir);
        for i in 0..(KEEP + 40) {
            state.messages.push(Message::you(format!("m{i}")));
        }
        state.save(&dir);
        let reloaded = ChatState::load(&dir);
        assert_eq!(reloaded.messages.len(), KEEP);
        // The newest is the one kept, not the oldest.
        assert_eq!(reloaded.messages.last().map(|m| m.text.as_str()), Some(format!("m{}", KEEP + 39).as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saving_a_config_without_a_key_says_so_instead_of_claiming_a_connection() {
        let dir = home();
        let mut state = ChatState::load(&dir);
        assert!(state.save_config(&dir).contains("Add the other two"));
        state.config = HelperConfig {
            base_url: "https://x/v1".into(),
            model: "m".into(),
            api_key: "k".into(),
        };
        assert!(state.save_config(&dir).contains("connected"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
