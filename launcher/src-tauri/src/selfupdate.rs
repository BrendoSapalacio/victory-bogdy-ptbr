//! The launcher replaces itself with the newest published one, when the player says so: the file
//! comes from this repository's releases alone and must match the SHA-256 the project web gives for it (the release's `sha256:` digest or its `SHA256.txt`).
//! Windows lets a running program be renamed, so the old one steps aside and is deleted by the new.
//! Linux (launcher 2.2.0) does the same with its own release files ([`LINUX`], [`APPIMAGE`]): a
//! rename in a folder this user may write, the new file made executable first.

use std::path::{Path, PathBuf};

/// The file of a launcher release (the Windows program).
pub const ASSET: &str = "VIctory-Bogdy-Launcher.exe";
pub const CHECKSUM: &str = "SHA256.txt";
/// No launcher is near this big: a download that is ends.
pub const MOST: u64 = 200 << 20;

/// The two files of a release a launcher build updates itself from: the program and its one-line
/// sha256sum record. Each build has its own pair, so `SHA256.txt` keeps the Windows record alone
/// (launchers 2.0.0 and 2.1.0 read it and take exactly one record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub asset: &'static str,
    pub checksum: &'static str,
}

pub const WINDOWS: Kind = Kind { asset: ASSET, checksum: CHECKSUM };
/// Linux, the program of the `tar.gz` (`linux/install.sh` puts it under `~/.local/share`, where this user may replace it).
pub const LINUX: Kind = Kind { asset: "VIctory-Bogdy-Launcher-linux-x86_64", checksum: "SHA256-linux.txt" };
/// Linux, run from an AppImage (`APPIMAGE` set): the AppImage is the file replaced.
pub const APPIMAGE: Kind = Kind { asset: "VIctory-Bogdy-Launcher-x86_64.AppImage", checksum: "SHA256-appimage.txt" };

/// The pair this build takes: Windows', else the AppImage's when it runs from one, else Linux's program.
pub fn kind_for(windows: bool, appimage: Option<&str>) -> Kind {
    if windows {
        WINDOWS
    } else if appimage.is_some_and(|p| p.starts_with('/')) {
        APPIMAGE
    } else {
        LINUX
    }
}

pub fn current() -> Kind {
    kind_for(cfg!(launcher_windows), std::env::var("APPIMAGE").ok().as_deref())
}

/// The file an update replaces: the AppImage when the launcher runs from one (its runtime sets
/// `APPIMAGE`, an absolute path; the running program is then inside a read-only mount), else the program.
pub fn program_of(current_exe: PathBuf, windows: bool, appimage: Option<&str>) -> PathBuf {
    match appimage {
        Some(p) if !windows && p.starts_with('/') => PathBuf::from(p),
        _ => current_exe,
    }
}

/// A single sha256sum record, with optional LF or CRLF.
fn record_len(asset: &str) -> u64 {
    64 + 2 + asset.len() as u64
}

/// `1.2.3` of a tag `launcher-v1.2.3`.
pub fn version_of(tag: &str) -> Option<(u32, u32, u32)> {
    let mut parts = tag.strip_prefix("launcher-v")?.split('.').map(|p| p.parse::<u32>().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    let (a, b, c) = version;
    (parts.next().is_none() && tag == format!("launcher-v{a}.{b}.{c}")).then_some(version)
}

#[cfg(test)]
pub fn checksum_size(size: u64) -> bool {
    checksum_size_for(size, ASSET)
}

/// The size a single record for `asset` has (with an optional LF or CRLF).
pub fn checksum_size_for(size: u64, asset: &str) -> bool {
    let len = record_len(asset);
    (len..=len + 2).contains(&size)
}

#[cfg(test)]
pub fn checksum_record(bytes: &[u8]) -> Option<String> {
    checksum_record_for(bytes, ASSET)
}

/// The SHA-256 of a sidecar that holds one record for `asset` and nothing else.
pub fn checksum_record_for(bytes: &[u8], asset: &str) -> Option<String> {
    if !checksum_size_for(bytes.len() as u64, asset) || !bytes.is_ascii() {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text);
    let (hex, name) = line.split_at(64);
    if name != format!("  {asset}") && name != format!(" *{asset}") {
        return None;
    }
    sha_of(&format!("sha256:{hex}"))
}

/// A `sha256:<hex>` digest as lower-case hex.
pub fn sha_of(digest: &str) -> Option<String> {
    let hex = digest.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

/// Where the program being replaced waits to be deleted.
pub fn old_of(program: &Path) -> PathBuf {
    program.with_extension("old")
}

/// Where the new program is put until it is checked: beside the old one, so that the swap is a rename.
pub fn new_of(program: &Path) -> PathBuf {
    program.with_extension("new")
}

/// Puts the checked `new` in the place of `program`; if it cannot, `program` is as it was.
pub fn swap(program: &Path, new: &Path) -> Result<(), String> {
    let old = old_of(program);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(program, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(new, program) {
        std::fs::rename(&old, program).map_err(|back| format!("{e}; {back}"))?;
        return Err(e.to_string());
    }
    Ok(())
}

/// Deletes the program the last update replaced (it may still be closing), in a thread of its own.
pub fn clean() {
    let Ok(exe) = std::env::current_exe() else { return };
    let program = program_of(exe, cfg!(launcher_windows), std::env::var("APPIMAGE").ok().as_deref());
    let old = old_of(&program);
    if old.is_file() {
        std::thread::spawn(move || {
            for _ in 0..20 {
                if std::fs::remove_file(&old).is_ok() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });
    }
}

/// Written by a launcher as soon as it runs: its version and process id. The program that replaced
/// itself waits for this file to know the new one starts.
pub const STARTED: &str = "launcher-started.txt";
/// The version that was installed and did not start: not tried again automatically.
pub const FAILED: &str = "launcher-update-failed.txt";

pub fn mark_started(dir: &Path, version: &str) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join(STARTED), format!("{version} {}", std::process::id()));
}

fn started_by(dir: &Path, pid: u32, version: &str) -> bool {
    std::fs::read_to_string(dir.join(STARTED)).is_ok_and(|s| says_started(&s, pid, version, !cfg!(launcher_windows)))
}

/// Whether the started file's text (`<version> <pid>`) is the new launcher's. Windows: its process
/// id. Linux also takes the version (the file is deleted before the start, so only the new launcher
/// writes it): an AppImage's runtime may run the program as a process of its own.
fn says_started(text: &str, pid: u32, version: &str, by_version: bool) -> bool {
    let mut words = text.split_whitespace();
    let first = words.next();
    let last = words.last().or(first);
    last == Some(pid.to_string().as_str()) || (by_version && first == Some(version))
}

/// Linux: the downloaded program must be executable before it takes the old one's place.
pub fn make_executable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    let _ = path;
    Ok(())
}

pub fn failed_version(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(FAILED)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Puts the program that stepped aside back in its place (the new one that did not start leaves).
pub fn revert(program: &Path) -> Result<(), String> {
    let old = old_of(program);
    if !old.is_file() {
        return Err("the previous program is not there".into());
    }
    let failed = program.with_extension("failed");
    let _ = std::fs::remove_file(&failed);
    std::fs::rename(program, &failed).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&old, program) {
        let _ = std::fs::rename(&failed, program);
        return Err(e.to_string());
    }
    let _ = std::fs::remove_file(&failed);
    Ok(())
}

/// Starts the new program with `spawn` and waits up to `wait` for it to say it runs ([`mark_started`]).
/// If it exits first, or says nothing in time, it is stopped, the previous program is put back and the
/// version is noted as failed: the error says so, and the caller (still the previous program) goes on.
pub fn start_and_watch(
    program: &Path,
    dir: &Path,
    version: &str,
    wait: std::time::Duration,
    spawn: impl FnOnce() -> std::io::Result<std::process::Child>,
) -> Result<(), String> {
    let _ = std::fs::remove_file(dir.join(STARTED));
    let failed = |why: String| -> String {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(dir.join(FAILED), version);
        match revert(program) {
            Ok(()) => format!("the new launcher {version} did not start ({why}); the previous one was put back"),
            Err(e) => format!("the new launcher {version} did not start ({why}) and the previous one could not be put back: {e}"),
        }
    };
    let mut child = spawn().map_err(|e| failed(e.to_string()))?;
    let end = std::time::Instant::now() + wait;
    loop {
        if started_by(dir, child.id(), version) {
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) => return Err(failed(format!("it ended: {status}"))),
            Ok(None) if std::time::Instant::now() < end => std::thread::sleep(std::time::Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("no sign of life in time".into()));
            }
            Err(e) => return Err(failed(e.to_string())),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_read_only_launcher_versions() {
        assert_eq!(version_of("launcher-v0.1.8"), Some((0, 1, 8)));
        for bad in ["v0.2.0-beta.18", "launcher-v1.2", "launcher-v1.2.3.4", "launcher-v1.2.x", "launcher-v+1.2.3", "launcher-v01.2.3"] {
            assert_eq!(version_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn should_accept_only_a_single_launcher_checksum() {
        let hex = "AB".repeat(32);
        for ending in ["", "\n", "\r\n"] {
            assert_eq!(checksum_record(format!("{hex}  {ASSET}{ending}").as_bytes()), Some(hex.to_lowercase()));
        }
        assert_eq!(checksum_record(format!("{hex} *{ASSET}").as_bytes()), Some(hex.to_lowercase()));
        for bad in [
            format!("{hex}  {ASSET}\n\n"),
            format!("{hex}  {}", ASSET.to_lowercase()),
            format!("{}  {ASSET}", "ZZ".repeat(32)),
            format!("{hex}  {ASSET}\n{hex}  {ASSET}"),
            format!("{hex}  ./{ASSET}"),
            hex,
        ] {
            assert_eq!(checksum_record(bad.as_bytes()), None);
        }
    }

    #[test]
    fn should_keep_one_pair_of_files_per_build() {
        // Windows stays exactly as launchers 2.0.0 and 2.1.0 read it.
        assert_eq!(kind_for(true, Some("/x.AppImage")), Kind { asset: "VIctory-Bogdy-Launcher.exe", checksum: "SHA256.txt" });
        assert_eq!(kind_for(false, None), LINUX);
        assert_eq!(kind_for(false, Some("/home/ana/Apps/VIctory.AppImage")), APPIMAGE);
        assert_eq!(kind_for(false, Some("relative.AppImage")), LINUX, "only an absolute APPIMAGE counts");
        // Three different files, so no sidecar ever holds two records.
        assert!(WINDOWS.checksum != LINUX.checksum && LINUX.checksum != APPIMAGE.checksum && WINDOWS.checksum != APPIMAGE.checksum);
        assert_eq!(program_of(PathBuf::from("/tmp/.mount_x/usr/bin/victory-bogdy-launcher"), false, Some("/home/ana/V.AppImage")), PathBuf::from("/home/ana/V.AppImage"));
        assert_eq!(program_of(PathBuf::from("/home/ana/.local/share/victory-bogdy/launcher/victory-bogdy-launcher"), false, None), PathBuf::from("/home/ana/.local/share/victory-bogdy/launcher/victory-bogdy-launcher"));
        assert_eq!(program_of(PathBuf::from(r"C:\L\VIctory-Bogdy-Launcher.exe"), true, Some("/x")), PathBuf::from(r"C:\L\VIctory-Bogdy-Launcher.exe"));
    }

    #[test]
    fn should_read_a_linux_sidecar_by_its_own_name_only() {
        let hex = "cd".repeat(32);
        for kind in [LINUX, APPIMAGE] {
            let record = format!("{hex}  {}\n", kind.asset);
            assert!(checksum_size_for(record.len() as u64, kind.asset));
            assert_eq!(checksum_record_for(record.as_bytes(), kind.asset), Some(hex.clone()));
            // The Windows name in a Linux sidecar (and the other way) is refused.
            assert_eq!(checksum_record_for(format!("{hex}  {ASSET}\n").as_bytes(), kind.asset), None);
            assert_eq!(checksum_record(record.as_bytes()), None);
        }
    }

    #[test]
    fn should_know_the_new_launcher_started() {
        assert!(says_started("2.3.0 4242", 4242, "2.3.0", false));
        assert!(!says_started("2.3.0 4243", 4242, "2.3.0", false), "Windows: by its process id");
        assert!(says_started("2.3.0 4243", 4242, "2.3.0", true), "Linux: the AppImage may run it as another process");
        assert!(!says_started("2.2.0 4243", 4242, "2.3.0", true), "an older launcher's file is not the new one's");
        assert!(!says_started("", 4242, "2.3.0", true));
    }

    #[test]
    fn should_take_a_whole_sha256_only() {
        assert_eq!(sha_of(&format!("sha256:{}", "AB".repeat(32))), Some("ab".repeat(32)));
        assert_eq!(sha_of("sha256:abcd"), None);
        assert_eq!(sha_of(&"a".repeat(64)), None);
        assert_eq!(sha_of(&format!("sha256:{}", "zz".repeat(32))), None);
    }

    #[test]
    fn should_swap_the_program_or_leave_it() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("launcher.exe");
        std::fs::write(&program, "one").unwrap();
        assert!(swap(&program, &new_of(&program)).is_err());
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "one");
        std::fs::write(new_of(&program), "two").unwrap();
        swap(&program, &new_of(&program)).unwrap();
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "two");
        assert_eq!(std::fs::read_to_string(old_of(&program)).unwrap(), "one");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
