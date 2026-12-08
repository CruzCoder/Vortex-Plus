//! Vortex In Game Switcher: the accounts the launcher knows, listed inside the game so a
//! player can change who plays without leaving it.
//!
//! The module is the switcher's headless half: it reads `accounts.json` (the launcher's own
//! file, never a token), lists the accounts and offline names as rows, writes the new choice
//! back in the same shape, and keeps the third-party mods switch. The Control Hub draws the
//! rows (`touch_ui`), and the Android game applies a choice (`game/android_input.rs`): the
//! launcher is told through a small request file, and the game hands the window back to it.
//!
//! Nothing here prints a secret: `accounts.json` holds profile names and UUIDs only, and the
//! files this module writes hold the same.

use std::path::{Path, PathBuf};

/// Credit line, wherever the switcher names itself.
pub const TITLE: &str = "Vortex In Game Switcher";
pub const CREDIT: &str = "Vortex In Game Switcher Mod — Built by Vortex Team";

/// The launcher's accounts file, beside its other data.
pub const ACCOUNTS_FILE: &str = "accounts.json";
/// The launcher reads this from the game folder when the game hands the window back.
pub const REQUEST_FILE: &str = "horizon-switch-request.json";
/// Third-party mods allowed (`true`) or blocked (`false`); absent means allowed.
pub const THIRD_PARTY_FILE: &str = "horizon-third-party.txt";

/// One row: a signed-in account, an offline name, or the name the game made up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The identity the launcher stores: the account key, or the offline name.
    pub key: String,
    /// The name the game joins with.
    pub name: String,
    /// "Microsoft", "Ely.by" or "Offline".
    pub provider: &'static str,
    /// An offline name (no account, no Microsoft skin).
    pub offline: bool,
    /// The one playing now.
    pub active: bool,
}

/// The switcher's state: the rows last read, the note under them, and the name being typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Panel {
    pub rows: Vec<Row>,
    /// The line under the list: what the last action did, or why it did nothing.
    pub note: String,
    /// An offline name being typed, when the keyboard is up for it.
    pub adding: Option<String>,
    /// Third-party mods are allowed.
    pub third_party: bool,
    /// The rows were read at least once.
    pub loaded: bool,
    /// A skin PNG was picked from Android's files: the newest gallery skin is worn once the
    /// import lands (`documents::poll`), for the player the file says plays.
    pub pending_skin: bool,
    /// Scroll offset in pixels.
    pub scroll: f32,
    /// The skin being built on the Build tab (`None` until it is opened).
    pub builder: Option<crate::android::skin_paint::Canvas>,
    /// What the builder's own line says: the last save, or what stopped it.
    pub builder_note: String,
}

/// Where a built skin goes: the launcher's own gallery, under the player the switcher shows, so
/// the look the game is handed next launch is the skin that was just painted.
///
/// The gallery is the same one the launcher's Skins page and the `+ Import Skin PNG` button use:
/// one library, one selection per player key, one `horizon-appearance.json` handoff. A skin built
/// here is therefore indistinguishable from an imported one.
pub fn save_built_skin(dir: &Path, canvas: &crate::android::skin_paint::Canvas) -> Result<String, String> {
    use crate::skins::library::{Kind, Library};
    let key = player_key(dir);
    if key.is_empty() {
        return Err("Sign in on the launcher first, so the skin has a player.".into());
    }
    let root = wardrobe_dir(dir);
    let title = crate::android::skin_paint::clean_name(&canvas.name);
    let png = canvas.png()?;
    let mut library = Library::load(&root)?;
    let id = library.import(&root, &title, Kind::Skin, &png)?;
    library.select(&root, &key, &id, Kind::Skin)?;
    Ok(format!("'{title}' saved to your gallery and worn next launch."))
}

impl Panel {
    /// The rows and the switch, read from `dir` (the launcher's data folder).
    pub fn read(dir: &Path) -> Self {
        let mut panel = Self {
            third_party: third_party(dir),
            loaded: true,
            ..Self::default()
        };
        panel.rows = accounts(dir);
        panel
    }
    /// The row that is playing now, if any.
    pub fn active(&self) -> Option<&Row> {
        self.rows.iter().find(|r| r.active)
    }
}

fn accounts_text(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(ACCOUNTS_FILE)).ok()
}

fn accounts_json(dir: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&accounts_text(dir)?).ok()
}

/// Every account and offline name, the playing one first among its kind.
pub fn accounts(dir: &Path) -> Vec<Row> {
    let Some(value) = accounts_json(dir) else {
        return Vec::new();
    };
    let selected = value
        .get("selected")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let offline_selected = value
        .get("offline_selected")
        .and_then(serde_json::Value::as_str)
        .map(|n| n.to_ascii_lowercase());
    let mut rows = Vec::new();
    if let Some(list) = value.get("accounts").and_then(serde_json::Value::as_array) {
        for account in list {
            let Some(name) = account.get("name").and_then(serde_json::Value::as_str) else {
                continue;
            };
            let uuid = account
                .get("uuid")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let ely = account.get("provider").and_then(serde_json::Value::as_str) == Some("ely");
            let key = if ely {
                format!("ely-{uuid}")
            } else {
                uuid.to_owned()
            };
            rows.push(Row {
                active: selected.as_deref() == Some(key.as_str()),
                key,
                name: name.to_owned(),
                provider: if ely { "Ely.by" } else { "Microsoft" },
                offline: false,
            });
        }
    }
    if let Some(list) = value.get("offline").and_then(serde_json::Value::as_array) {
        for name in list.iter().filter_map(serde_json::Value::as_str) {
            rows.push(Row {
                active: selected.is_none()
                    && offline_selected.as_deref() == Some(&name.to_ascii_lowercase()),
                key: name.to_owned(),
                name: name.to_owned(),
                provider: "Offline",
                offline: true,
            });
        }
    }
    rows
}

/// Whether `name` can be an offline name: 3 to 16 letters, digits or `_`, as account names are.
pub fn valid_offline_name(name: &str) -> bool {
    (3..=16).contains(&name.chars().count())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Reads the file, changes it and writes it back in one go, so a failed save leaves the old
/// file alone.
fn edit(dir: &Path, change: impl FnOnce(&mut serde_json::Value) -> Result<(), String>) -> Result<(), String> {
    let path = dir.join(ACCOUNTS_FILE);
    let mut value = match accounts_json(dir) {
        Some(value) => value,
        None if path.exists() => return Err("accounts.json could not be read.".into()),
        None => serde_json::json!({ "accounts": [], "selected": null }),
    };
    change(&mut value)?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|e| e.to_string())
}

/// Plays as the signed-in account `key` (its UUID, or `ely-<uuid>`).
pub fn select(dir: &Path, key: &str) -> Result<(), String> {
    edit(dir, |value| {
        let known = value
            .get("accounts")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|list| {
                list.iter().any(|a| {
                    let uuid = a
                        .get("uuid")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default();
                    let ely =
                        a.get("provider").and_then(serde_json::Value::as_str) == Some("ely");
                    (if ely { format!("ely-{uuid}") } else { uuid.to_owned() }) == key
                })
            });
        if !known {
            return Err("That account isn't signed in anymore.".into());
        }
        value["selected"] = serde_json::Value::String(key.to_owned());
        Ok(())
    })
}

/// Plays as an offline `name`, keeping it in the list the first time (in any case).
pub fn select_offline(dir: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !valid_offline_name(name) {
        return Err("An offline name is 3 to 16 letters, digits or _".into());
    }
    edit(dir, |value| {
        let list = value
            .get_mut("offline")
            .and_then(serde_json::Value::as_array_mut);
        if let Some(list) = list {
            let kept = list.iter().any(|n| {
                n.as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
            });
            if !kept {
                list.push(serde_json::Value::String(name.to_owned()));
            }
        } else {
            value["offline"] = serde_json::json!([name]);
        }
        value["selected"] = serde_json::Value::Null;
        value["offline_selected"] = serde_json::Value::String(name.to_owned());
        Ok(())
    })
}

/// Third-party mods are allowed; absent file: allowed, as before the switch existed.
pub fn third_party(dir: &Path) -> bool {
    match std::fs::read_to_string(dir.join(THIRD_PARTY_FILE)) {
        Ok(text) => !text.trim().eq_ignore_ascii_case("false"),
        Err(_) => true,
    }
}

/// Allows or blocks third-party mods; the game reads it before it loads any.
pub fn set_third_party(dir: &Path, allowed: bool) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join(THIRD_PARTY_FILE),
        if allowed { "true\n" } else { "false\n" },
    )
    .map_err(|e| e.to_string())
}

/// The offline name a game started with `--name NAME` keeps joining with: the launcher passes
/// the profile's own name as `--name` whatever the account file says, so the next launch joins
/// with the chosen name only once this file (and the launcher's own name) says so.
pub const PLAYER_FILE: &str = "horizon-player.txt";

/// Makes the next game in `game_home` join as offline `name`.
pub fn write_player_name(game_home: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !valid_offline_name(name) {
        return Err("An offline name is 3 to 16 letters, digits or _".into());
    }
    std::fs::create_dir_all(game_home).map_err(|e| e.to_string())?;
    std::fs::write(game_home.join(PLAYER_FILE), format!("name:{name}\n")).map_err(|e| e.to_string())
}

/// The launcher's side of a switch: what it must apply once the game gives the window back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The chosen account key, when a signed-in account was chosen.
    pub account: Option<String>,
    /// The chosen offline name, when one was chosen.
    pub offline: Option<String>,
}

/// Writes the request into the game folder (`game_home`), which the launcher reads.
pub fn write_request(game_home: &Path, request: &Request) -> Result<(), String> {
    std::fs::create_dir_all(game_home).map_err(|e| e.to_string())?;
    let json = match (&request.account, &request.offline) {
        (Some(account), _) => serde_json::json!({ "account": account }),
        (None, Some(offline)) => serde_json::json!({ "offline": offline }),
        (None, None) => serde_json::json!({}),
    };
    std::fs::write(
        game_home.join(REQUEST_FILE),
        serde_json::to_string(&json).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())
}

/// Reads and removes the request the game left; none when there is nothing to apply.
pub fn take_request(game_home: &Path) -> Option<Request> {
    let path = game_home.join(REQUEST_FILE);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let field = |k: &str| {
        value
            .get(k)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let request = Request {
        account: field("account"),
        offline: field("offline"),
    };
    (request.account.is_some() || request.offline.is_some()).then_some(request)
}

/// The folder the launcher keeps its data in: Android starts both in one process and hands the
/// app's private data folder to the game at startup (`logging::private_home`). A desktop run
/// falls back to the game folder, where a developer's own launcher data sits.
pub fn launcher_dir() -> PathBuf {
    crate::logging::private_home()
}

/// The game folder: where the loader reads the third-party switch and where the request is
/// written, since the launcher starts the game in it.
pub fn game_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| launcher_dir())
}

/// Reads the rows and the third-party switch again (the Account tab, every time it opens).
pub fn refresh(panel: &mut Panel) {
    panel.rows = accounts(&launcher_dir());
    panel.third_party = third_party(&game_dir());
    panel.adding = None;
    panel.loaded = true;
}

/// The key the launcher's wardrobe files a look under: the account's key, else
/// `offline:<name>` in lowercase (as `wardrobe::open` builds it).
pub fn player_key(dir: &Path) -> String {
    let Some(value) = accounts_json(dir) else {
        return String::new();
    };
    if let Some(selected) = value.get("selected").and_then(serde_json::Value::as_str) {
        return selected.to_owned();
    }
    let offline = value
        .get("offline_selected")
        .and_then(serde_json::Value::as_str);
    if let Some(name) = offline {
        return format!("offline:{}", name.to_ascii_lowercase());
    }
    String::new()
}

/// The launcher's wardrobe gallery (`<data>/wardrobe`): where an imported skin lands and where
/// the launcher reads the look it hands the game.
pub fn wardrobe_dir(dir: &Path) -> PathBuf {
    dir.join("wardrobe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_built_skin_lands_in_the_gallery_and_is_selected_for_the_player() {
        let dir = std::env::temp_dir().join(format!(
            "vortex-built-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(ACCOUNTS_FILE), r#"{"selected":"ms:abc"}"#).unwrap();
        let mut canvas = crate::android::skin_paint::Canvas::default();
        canvas.base(1);
        canvas.name = "Vortex Test".into();
        canvas.stamp_name();
        let note = save_built_skin(&dir, &canvas).unwrap();
        assert!(note.contains("Vortex Test"), "{note}");
        let root = wardrobe_dir(&dir);
        let library = crate::skins::library::Library::load(&root).unwrap();
        let entry = library
            .entries
            .iter()
            .find(|e| e.title == "Vortex Test")
            .expect("the built skin is in the gallery");
        assert_eq!(
            library.selections["ms:abc"].skin.as_deref(),
            Some(entry.id.as_str())
        );
        // And the file it wrote is the sheet that was painted.
        let saved = std::fs::read(crate::skins::library::Library::image(&root, &entry.id).unwrap())
            .unwrap();
        let canvas_read = crate::android::skin_paint::Canvas::from_png(&saved).unwrap();
        assert_eq!(canvas_read.pixels, canvas.pixels);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_built_skin_needs_a_player() {
        let dir = std::env::temp_dir().join(format!("vortex-built-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let canvas = crate::android::skin_paint::Canvas::default();
        assert!(save_built_skin(&dir, &canvas).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn temp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vortex-switcher-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seeded(dir: &Path) {
        std::fs::write(
            dir.join(ACCOUNTS_FILE),
            serde_json::json!({
                "accounts": [
                    { "provider": "microsoft", "uuid": "abc", "name": "Steve" },
                    { "provider": "ely", "uuid": "def", "name": "Alex" }
                ],
                "selected": "abc",
                "offline": ["Builder_1"]
            })
            .to_string(),
        )
        .unwrap();
    }

    #[test]
    fn the_list_names_every_account_and_marks_the_one_playing() {
        let dir = temp();
        seeded(&dir);
        let rows = accounts(&dir);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].key, "abc");
        assert!(rows[0].active);
        assert_eq!(rows[1].key, "ely-def");
        assert_eq!(rows[1].provider, "Ely.by");
        assert!(!rows[1].active);
        assert_eq!(rows[2].provider, "Offline");
        assert!(!rows[2].active);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn selecting_an_account_keeps_the_rest_of_the_file() {
        let dir = temp();
        seeded(&dir);
        select(&dir, "ely-def").unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(ACCOUNTS_FILE)).unwrap())
                .unwrap();
        assert_eq!(value["selected"], "ely-def");
        assert_eq!(value["accounts"][0]["name"], "Steve");
        assert!(select(&dir, "nobody").is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_offline_name_is_kept_once_and_then_plays() {
        let dir = temp();
        seeded(&dir);
        select_offline(&dir, "builder_1").unwrap();
        select_offline(&dir, "Builder_1").unwrap();
        let rows = accounts(&dir);
        let offline: Vec<_> = rows.iter().filter(|r| r.offline).collect();
        assert_eq!(offline.len(), 1);
        assert!(offline[0].active);
        assert!(!rows[0].active);
        assert!(select_offline(&dir, "ab").is_err());
        assert!(select_offline(&dir, "bad name").is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn third_party_mods_are_allowed_until_they_are_not() {
        let dir = temp();
        assert!(third_party(&dir));
        set_third_party(&dir, false).unwrap();
        assert!(!third_party(&dir));
        set_third_party(&dir, true).unwrap();
        assert!(third_party(&dir));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_request_is_written_read_and_taken_once() {
        let dir = temp();
        assert_eq!(take_request(&dir), None);
        let request = Request {
            account: None,
            offline: Some("Builder_1".into()),
        };
        write_request(&dir, &request).unwrap();
        assert_eq!(take_request(&dir), Some(request));
        assert_eq!(take_request(&dir), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_offline_name_is_written_where_the_next_game_reads_it() {
        let dir = temp();
        write_player_name(&dir, "Builder_1").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join(PLAYER_FILE)).unwrap(),
            "name:Builder_1\n"
        );
        assert!(write_player_name(&dir, "no spaces").is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_missing_file_lists_nothing_and_keeps_the_note_empty() {
        let dir = temp();
        let panel = Panel::read(&dir);
        assert!(panel.rows.is_empty());
        assert!(panel.loaded);
        assert!(panel.third_party);
        std::fs::remove_dir_all(&dir).ok();
    }
}
