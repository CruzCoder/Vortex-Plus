//! Crash-loop protection for shader packs on Android.
//!
//! A device shader pack can abort the process while its pipelines are built,
//! before any recovery code runs. The launcher therefore writes a marker naming
//! the pack it is about to launch; the game removes it as soon as the pack has
//! finished loading (or safely fallen back). A marker still present at the next
//! launcher start means the pack took the game down, so the pack is turned off
//! instead of being launched again.

use std::path::{Path, PathBuf};

/// Written in the game home directory, next to `options.txt`.
pub const PENDING_FILE: &str = "shader-pack.pending";

pub fn pending_path(game_home: &Path) -> PathBuf {
    game_home.join(PENDING_FILE)
}

/// Notes that `pack` is being launched. The name is stored so a crash report
/// and the recovery message can say which pack was involved.
pub fn mark_pending(game_home: &Path, pack: &str) {
    let pack = pack.trim();
    if pack.is_empty() {
        clear_pending(game_home);
        return;
    }
    let _ = std::fs::write(pending_path(game_home), pack.as_bytes());
}

/// The pack finished loading (or fell back): a later crash is not its fault.
pub fn clear_pending(game_home: &Path) {
    let path = pending_path(game_home);
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
}

pub fn pending(game_home: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(pending_path(game_home)).ok()?;
    let name = raw.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Reads and removes the marker of a launch that never finished loading.
pub fn take_pending(game_home: &Path) -> Option<String> {
    let name = pending(game_home)?;
    clear_pending(game_home);
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-shader-guard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_pack_marker_is_read_once_and_removed() {
        let home = tmp();
        assert_eq!(pending(&home), None);
        mark_pending(&home, "Complementary");
        assert_eq!(pending(&home).as_deref(), Some("Complementary"));
        assert_eq!(take_pending(&home).as_deref(), Some("Complementary"));
        assert_eq!(take_pending(&home), None);
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn clearing_and_blank_names_leave_no_marker() {
        let home = tmp();
        mark_pending(&home, "   ");
        assert_eq!(pending(&home), None);
        mark_pending(&home, "BSL");
        clear_pending(&home);
        assert_eq!(pending(&home), None);
        let _ = std::fs::remove_dir_all(home);
    }
}
