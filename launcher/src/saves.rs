//! Backups of the player's files in the game folder: the saved games (`SavedGames`), the
//! settings and bindings (`registry.txt`) and the save state (`savestate.bin`). A backup is a
//! folder `backup-<seconds>` in `rustcoil-backups` beside the launcher (not in `game_files`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BACKUP_DIR: &str = "rustcoil-backups";
/// What a backup holds, by name in the game folder (`SavedGames` is a folder).
pub const SAVED: [&str; 3] = ["SavedGames", "registry.txt", "savestate.bin"];

fn err(kind: std::io::ErrorKind, msg: &str) -> std::io::Error {
    std::io::Error::new(kind, msg)
}

/// `name` in `dir`, in any case (the game's own files keep the CD's case).
fn named(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|e| e.path())
}

/// Copy a file, or a folder with everything in it.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)?.flatten() {
            copy(&e.path(), &to.join(e.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(drop)
    }
}

/// A backup's name as `backup` makes it: nothing that could leave the backup folder.
pub fn valid_name(name: &str) -> bool {
    name.strip_prefix("backup-")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '-'))
}

/// Copy the player's files of the game folder `game` into a new folder of `root`. Existing
/// backups are never touched. Fails when there is nothing to back up (`UnexpectedEof`).
pub fn backup(game: &Path, root: &Path) -> std::io::Result<PathBuf> {
    let found: Vec<(&str, PathBuf)> = SAVED.iter().filter_map(|&n| Some((n, named(game, n)?))).collect();
    if found.is_empty() {
        return Err(err(std::io::ErrorKind::UnexpectedEof, "there are no saved games or settings to back up"));
    }
    std::fs::create_dir_all(root)?;
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut dir = None;
    for n in 0..1000u32 {
        let p = root.join(if n == 0 { format!("backup-{secs}") } else { format!("backup-{secs}-{n}") });
        match std::fs::create_dir(&p) {
            Ok(()) => {
                dir = Some(p);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    let dir = dir.ok_or_else(|| err(std::io::ErrorKind::Other, "cannot make a backup folder"))?;
    for (name, from) in found {
        if let Err(e) = copy(&from, &dir.join(name)) {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(e);
        }
    }
    Ok(dir)
}

/// The backups in `root`, newest first.
pub fn list(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| valid_name(n))
        .collect();
    let key = |name: &str| {
        let mut parts = name.trim_start_matches("backup-").split('-');
        let secs = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let seq = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        (secs, seq)
    };
    names.sort_by_key(|n| std::cmp::Reverse(key(n)));
    names
}

/// When a backup was made, as local-free text (UTC): "2026-12-05 21:30".
pub fn when(name: &str) -> String {
    let Some(secs) = name.trim_start_matches("backup-").split('-').next().and_then(|s| s.parse::<u64>().ok()) else {
        return name.into();
    };
    // days since 1970 to a date (Howard Hinnant's civil_from_days)
    let (days, rest) = ((secs / 86400) as i64, secs % 86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y}-{m:02}-{d:02} {:02}:{:02} UTC", rest / 3600, rest / 60 % 60)
}

/// Put backup `name` (in `root`) back into the game folder `game`. The current files are
/// backed up first, so a restore can be undone; then each saved thing is replaced whole (the
/// saved games folder holds what the backup holds). Returns how many things were restored.
pub fn restore(root: &Path, name: &str, game: &Path) -> std::io::Result<usize> {
    if !valid_name(name) {
        return Err(err(std::io::ErrorKind::InvalidInput, "not a backup name"));
    }
    let from = root.join(name);
    if !from.is_dir() {
        return Err(err(std::io::ErrorKind::NotFound, "the backup does not exist"));
    }
    if !game.is_dir() {
        return Err(err(std::io::ErrorKind::NotFound, "the game is not installed"));
    }
    if !SAVED.iter().any(|n| from.join(n).exists()) {
        return Err(err(std::io::ErrorKind::InvalidData, "the backup holds nothing"));
    }
    match backup(game, root) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {}
        Err(e) => return Err(e),
    }
    let mut restored = 0;
    for name in SAVED {
        let src = from.join(name);
        if !src.exists() {
            continue;
        }
        let to = named(game, name).unwrap_or_else(|| game.join(name));
        if to.is_dir() {
            std::fs::remove_dir_all(&to)?;
        }
        copy(&src, &to)?;
        restored += 1;
    }
    Ok(restored)
}

/// The saved games in the game folder, by name.
pub fn saved_games(game: &Path) -> Vec<String> {
    let Some(dir) = named(game, "SavedGames") else { return Vec::new() };
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|d| d.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("rustcoil-launcher-{tag}-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn backup_and_restore_round_trip_and_keep_the_current_files() {
        let root = temp("saves");
        let game = root.join("game");
        let backups = root.join("backups");
        std::fs::create_dir_all(game.join("SavedGames")).unwrap();
        std::fs::write(game.join("SavedGames").join("Level 2"), "old").unwrap();
        std::fs::write(game.join("registry.txt"), "reg").unwrap();

        let first = backup(&game, &backups).unwrap();
        assert_eq!(std::fs::read_to_string(first.join("SavedGames").join("Level 2")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(first.join("registry.txt")).unwrap(), "reg");

        std::fs::write(game.join("SavedGames").join("Level 2"), "new").unwrap();
        std::fs::write(game.join("SavedGames").join("Later"), "later").unwrap();
        let name = first.file_name().unwrap().to_str().unwrap().to_string();
        assert_eq!(restore(&backups, &name, &game).unwrap(), 2);
        assert_eq!(std::fs::read_to_string(game.join("SavedGames").join("Level 2")).unwrap(), "old");
        // the folder holds what the backup holds
        assert!(!game.join("SavedGames").join("Later").exists());
        // the files replaced were backed up first
        let all = list(&backups);
        assert_eq!(all.len(), 2);
        let kept = all.iter().find(|n| **n != name).unwrap();
        assert_eq!(std::fs::read_to_string(backups.join(kept).join("SavedGames").join("Later")).unwrap(), "later");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_to_back_up_and_bad_names_are_refused() {
        let root = temp("refuse");
        let game = root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        assert!(backup(&game, &root.join("backups")).is_err());
        assert!(list(&root.join("backups")).is_empty());
        for bad in ["", "backup-", "../backup-1", "backup-1/..", "backup-x", "other"] {
            assert!(!valid_name(bad), "{bad:?}");
            assert!(restore(&root, bad, &game).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn dates_of_backups() {
        assert_eq!(when("backup-0"), "1970-01-01 00:00 UTC");
        assert_eq!(when("backup-1764970200-2"), "2025-12-05 21:30 UTC");
    }
}
