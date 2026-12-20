// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyboard and mouse controls that survive updates (launcher 2.2.0, engine V2.8 on).
//!
//! The engine keeps the player's remap (F10 -> Controls) in `bindings.ini`, by default beside the
//! program of each version, so a new version started with factory keys and uninstalling the old one
//! lost the remap. The launcher now names one shared file, `VIctoryBogdy\bindings.ini` under the
//! launcher's data folder, in `BOGDY_MNK_BINDINGS` (a runtime-only switch: never part of the
//! preparation mark). The first time, the newest `bindings.ini` of the installed versions is copied
//! there, so nothing the player already remapped is lost.

use std::path::{Path, PathBuf};

/// The engine's switch naming the bindings file.
pub const ENV_KEY: &str = "BOGDY_MNK_BINDINGS";
/// The file name the engine reads and writes.
pub const FILE_NAME: &str = "bindings.ini";
/// The first engine version whose controls page writes the remap the launcher keeps.
pub const MIN_ENGINE: (u64, u64, u64) = (2, 8, 0);

/// Whether the engine `tag` gets the shared file.
pub fn engine_takes(tag: &str) -> bool {
    crate::providers::at_least(tag, MIN_ENGINE)
}

/// The shared file below the launcher's data folder (`private` = `...\VIctoryBogdy`).
pub fn shared_file(private: &Path) -> PathBuf {
    private.join(FILE_NAME)
}

/// How the engine must be told the path: as it is on Windows; on Linux the game runs under Proton,
/// where a folder is named by its Windows path (`Z:\home\...`), as the Linux scripts expect.
pub fn engine_path(path: &Path, windows: bool) -> String {
    let s = path.display().to_string();
    if windows || !s.starts_with('/') {
        s
    } else {
        format!("Z:{}", s.replace('/', "\\"))
    }
}

/// The environment a start of `tag` adds: the shared file, for V2.8 on only.
pub fn env(tag: &str, private: &Path, windows: bool) -> Option<(String, String)> {
    engine_takes(tag).then(|| (ENV_KEY.to_string(), engine_path(&shared_file(private), windows)))
}

/// The newest `bindings.ini` the engine wrote before the shared file existed: beside the program of
/// each installed version (`root\<tag>\bindings.ini`), or in the engine's own fallback folders.
pub fn newest_existing(roots: &[PathBuf], fallbacks: &[PathBuf]) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            for cand in [dir.join(FILE_NAME), dir.join("bin").join(FILE_NAME)] {
                if cand.is_file() {
                    found.push(cand);
                }
            }
        }
    }
    found.extend(fallbacks.iter().filter(|p| p.is_file()).cloned());
    found
        .into_iter()
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).unwrap_or(std::time::SystemTime::UNIX_EPOCH))
}

/// Makes sure the shared file holds the player's remap: when it does not exist yet, the newest
/// per-version file is copied there. Nothing exists anywhere: nothing is written (the engine creates
/// the file with factory keys at its first start). Returns the file copied from, if any.
pub fn ensure(private: &Path, roots: &[PathBuf], fallbacks: &[PathBuf]) -> Option<PathBuf> {
    let target = shared_file(private);
    if target.exists() {
        return None;
    }
    let from = newest_existing(roots, fallbacks)?;
    std::fs::create_dir_all(private).ok()?;
    std::fs::copy(&from, &target).ok()?;
    Some(from)
}

/// "Restore": keeps a copy of the current file (`bindings.ini.bak`, replacing an older copy) and
/// removes it, so the engine writes the factory keys at its next start. Returns the backup's path,
/// or `None` when there was nothing to restore.
pub fn reset(private: &Path) -> Result<Option<PathBuf>, String> {
    let target = shared_file(private);
    if !target.is_file() {
        return Ok(None);
    }
    let backup = private.join(format!("{FILE_NAME}.bak"));
    std::fs::copy(&target, &backup).map_err(|e| format!("could not back up {}: {e}", target.display()))?;
    std::fs::remove_file(&target).map_err(|e| format!("could not remove {}: {e}", target.display()))?;
    Ok(Some(backup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("victory-controls-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn should_send_the_shared_file_only_to_v2_8_or_newer() {
        let p = Path::new(r"C:\Users\x\AppData\Local\VIctoryBogdy");
        assert_eq!(env("v2.8.0", p, true), Some((ENV_KEY.to_string(), format!(r"{}\bindings.ini", p.display()))));
        assert!(env("v2.8.0-test2", p, true).is_some());
        assert_eq!(env("v2.7.0", p, true), None);
        assert_eq!(env("", p, true), None);
    }

    #[test]
    fn should_name_a_linux_path_as_proton_sees_it() {
        assert_eq!(engine_path(Path::new("/home/p/.local/share/VIctoryBogdy/bindings.ini"), false), r"Z:\home\p\.local\share\VIctoryBogdy\bindings.ini");
        assert_eq!(engine_path(Path::new(r"C:\a\bindings.ini"), true), r"C:\a\bindings.ini");
    }

    #[test]
    fn should_copy_the_newest_version_file_once() {
        let base = temp("ensure");
        let private = base.join("VIctoryBogdy");
        let root = base.join("versions");
        for (tag, keys) in [("v2.6.0", "old"), ("v2.7.0", "new")] {
            std::fs::create_dir_all(root.join(tag)).unwrap();
            std::fs::write(root.join(tag).join(FILE_NAME), keys).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let from = ensure(&private, std::slice::from_ref(&root), &[]).expect("copied");
        assert!(from.ends_with(Path::new("v2.7.0").join(FILE_NAME)));
        assert_eq!(std::fs::read_to_string(shared_file(&private)).unwrap(), "new");
        // Never over the player's shared file.
        std::fs::write(shared_file(&private), "mine").unwrap();
        assert_eq!(ensure(&private, &[root], &[]), None);
        assert_eq!(std::fs::read_to_string(shared_file(&private)).unwrap(), "mine");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn should_write_nothing_when_no_file_exists() {
        let base = temp("none");
        let private = base.join("VIctoryBogdy");
        assert_eq!(ensure(&private, &[base.join("versions")], &[base.join("bogdy").join(FILE_NAME)]), None);
        assert!(!shared_file(&private).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn should_back_up_before_restoring() {
        let base = temp("reset");
        assert_eq!(reset(&base).unwrap(), None);
        std::fs::write(shared_file(&base), "remap").unwrap();
        let backup = reset(&base).unwrap().expect("backup");
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "remap");
        assert!(!shared_file(&base).exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
