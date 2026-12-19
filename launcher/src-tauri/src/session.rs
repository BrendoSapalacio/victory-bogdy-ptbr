// SPDX-License-Identifier: GPL-3.0-or-later
//! Closing the launcher when the game starts (launcher 2.1.0): the launcher watches for the game,
//! leaves a small "pending session" file in its folder and exits, so it uses nothing while the game
//! runs. Opened again, it picks the session up: once the game has closed, the FPS summary of that
//! session is shown as if the launcher had never gone.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// The file in the launcher's folder.
pub const FILE: &str = "pending-session.json";

/// How often, and for how long, a start is watched for the game to appear.
pub const DETECT_EVERY: Duration = Duration::from_secs(1);
pub const DETECT_FOR: Duration = Duration::from_secs(180);
/// How often a launcher opened over a running game asks whether it has closed.
pub const CLOSED_EVERY: Duration = Duration::from_secs(3);

/// A setting that is on unless a saved configuration says otherwise. It is a plain JSON boolean.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(transparent)]
pub struct On(bool);

impl Default for On {
    fn default() -> Self {
        On(true)
    }
}

impl On {
    pub fn get(self) -> bool {
        self.0
    }
}

/// The session of a game the launcher closed over: what `finish_session` needs to summarize it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Pending {
    pub tag: String,
    pub session_mode: String,
    pub picture: String,
    /// When the start began, milliseconds since 1970 (UTC).
    pub started: u64,
}

impl Pending {
    pub fn new(tag: &str, session_mode: &str, picture: &str, started: SystemTime) -> Self {
        let started = started.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Pending { tag: tag.into(), session_mode: session_mode.into(), picture: picture.into(), started }
    }

    /// When the start began; never in the future, and never a panic for a corrupt number.
    pub fn started_at(&self) -> SystemTime {
        let now = SystemTime::now();
        UNIX_EPOCH.checked_add(Duration::from_millis(self.started)).map_or(now, |at| at.min(now))
    }
}

fn path(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

/// Writes the pending session (a temporary file renamed over, so it is never half written).
pub fn save(dir: &Path, pending: &Pending) -> Result<(), String> {
    let text = serde_json::to_string(pending).map_err(|e| e.to_string())?;
    crate::write_atomic(&path(dir), text.as_bytes())
}

/// The most a pending file may weigh and each of its texts may hold: it is written by the launcher
/// itself, so anything bigger or odder is damaged (or not ours) and is thrown away.
pub const MAX_FILE: u64 = 4096;
pub const MAX_TEXT: usize = 64;

fn sane(text: &str) -> bool {
    text.len() <= MAX_TEXT && !text.chars().any(char::is_control)
}

/// The pending session; `None` when there is none. A file that is too big, unreadable, damaged,
/// without a version or with odd texts is deleted and ignored, so it never gets stuck; a start
/// time in the future is taken as now.
pub fn load(dir: &Path) -> Option<Pending> {
    let file = path(dir);
    let meta = std::fs::metadata(&file).ok()?;
    let parsed = (meta.is_file() && meta.len() <= MAX_FILE)
        .then(|| std::fs::read_to_string(&file).ok())
        .flatten()
        .and_then(|text| serde_json::from_str::<Pending>(&text).ok())
        .filter(|p| !p.tag.is_empty() && sane(&p.tag) && sane(&p.session_mode) && sane(&p.picture));
    let Some(mut pending) = parsed else {
        clear(dir);
        return None;
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    pending.started = pending.started.min(now);
    Some(pending)
}

pub fn clear(dir: &Path) {
    let _ = std::fs::remove_file(path(dir));
}

/// What watching a start for its game found.
#[derive(Debug, PartialEq, Eq)]
pub enum Watch {
    /// The game is running.
    Started,
    /// The start ended before the game appeared (a failed start): nothing to close over.
    StartEnded,
    /// The time ran out with neither.
    TimedOut,
}

/// Asks `game_running` every `every` until the game shows up, the start ends (`start_ended`) or
/// `limit` has passed. `sleep` is injected so the logic can be tested without waiting.
pub fn watch_for_game(
    game_running: impl Fn() -> bool,
    start_ended: impl Fn() -> bool,
    every: Duration,
    limit: Duration,
    sleep: impl Fn(Duration),
) -> Watch {
    let mut waited = Duration::ZERO;
    loop {
        if start_ended() {
            return Watch::StartEnded;
        }
        if game_running() {
            return Watch::Started;
        }
        if waited >= limit {
            return Watch::TimedOut;
        }
        sleep(every);
        waited += every;
    }
}

/// Blocks until `game_running` says the game is not running any more.
pub fn wait_until_closed(game_running: impl Fn() -> bool, every: Duration, sleep: impl Fn(Duration)) {
    while game_running() {
        sleep(every);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("victory-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn should_be_on_unless_a_configuration_says_off() {
        assert!(On::default().get());
        assert!(serde_json::from_str::<On>("true").unwrap().get());
        assert!(!serde_json::from_str::<On>("false").unwrap().get());
        assert_eq!(serde_json::to_string(&On::default()).unwrap(), "true", "a plain boolean for the page");
    }

    #[test]
    fn should_keep_a_pending_session_across_a_restart_and_forget_it_once_cleared() {
        let dir = scratch("roundtrip");
        assert_eq!(load(&dir), None);
        let at = UNIX_EPOCH + Duration::from_millis(1_766_000_123_456);
        let pending = Pending::new("v2.6.0", "normal", "1080p-fsr", at);
        save(&dir, &pending).unwrap();
        // The contract the page's side reads: these four names.
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        for key in ["\"tag\"", "\"session_mode\"", "\"picture\"", "\"started\":1766000123456"] {
            assert!(text.contains(key), "{key} in {text}");
        }
        assert_eq!(load(&dir), Some(pending.clone()));
        assert_eq!(pending.started_at(), at);
        // Saved again: replaced whole, no temporary file left.
        let next = Pending::new("v2.5.0", "rt-lite", "", at);
        save(&dir, &next).unwrap();
        assert_eq!(load(&dir), Some(next));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        clear(&dir);
        assert_eq!(load(&dir), None);
        clear(&dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_ignore_a_damaged_or_empty_pending_file() {
        let dir = scratch("damaged");
        std::fs::write(dir.join(FILE), b"{ not json").unwrap();
        assert_eq!(load(&dir), None);
        assert!(!dir.join(FILE).exists(), "a damaged file is deleted, not left to trip every start");
        std::fs::write(dir.join(FILE), b"{}").unwrap();
        assert_eq!(load(&dir), None, "no version, nothing to summarize");
        assert!(!dir.join(FILE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_throw_away_a_pending_file_that_is_too_big_or_has_odd_texts() {
        let dir = scratch("odd");
        let big = format!(r#"{{"tag":"v2.6.0","picture":"{}"}}"#, "x".repeat(MAX_FILE as usize));
        std::fs::write(dir.join(FILE), big).unwrap();
        assert_eq!(load(&dir), None, "over the size cap");
        assert!(!dir.join(FILE).exists());
        for bad in [
            format!(r#"{{"tag":"{}"}}"#, "v".repeat(MAX_TEXT + 1)),
            r#"{"tag":"v2.6.0\u0000x"}"#.to_string(),
            r#"{"tag":"v2.6.0","session_mode":"a\nb"}"#.to_string(),
            r#"{"tag":"v2.6.0","started":-1}"#.to_string(),
        ] {
            std::fs::write(dir.join(FILE), &bad).unwrap();
            assert_eq!(load(&dir), None, "{bad}");
            assert!(!dir.join(FILE).exists(), "{bad}");
        }
        // A directory in the file's place is not a pending session either, and not a panic.
        std::fs::create_dir(dir.join(FILE)).unwrap();
        assert_eq!(load(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_not_panic_on_a_start_time_that_overflows_or_lies_in_the_future() {
        let dir = scratch("time");
        let before = SystemTime::now();
        for started in [u64::MAX, u64::MAX / 2, 1u64 << 62] {
            let p = Pending { tag: "v2.6.0".into(), started, ..Pending::default() };
            let at = p.started_at();
            assert!(at <= SystemTime::now() && at >= before - Duration::from_secs(1), "{started}");
            save(&dir, &p).unwrap();
            let loaded = load(&dir).expect("a future time is clamped, the session kept");
            assert!(loaded.started < started && loaded.started_at() <= SystemTime::now());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_find_the_game_and_stop_asking_when_the_start_ends_or_time_runs_out() {
        let asked = Cell::new(0u32);
        let slept = Cell::new(Duration::ZERO);
        let sleep = |d: Duration| slept.set(slept.get() + d);
        // The game shows up on the third look.
        let found = watch_for_game(
            || {
                asked.set(asked.get() + 1);
                asked.get() == 3
            },
            || false,
            DETECT_EVERY,
            DETECT_FOR,
            sleep,
        );
        assert_eq!((found, slept.get()), (Watch::Started, Duration::from_secs(2)));
        // A start that ended first (it failed): never closes over it.
        assert_eq!(watch_for_game(|| false, || true, DETECT_EVERY, DETECT_FOR, |_| {}), Watch::StartEnded);
        // Neither: it gives up after the limit and does not look forever.
        slept.set(Duration::ZERO);
        assert_eq!(watch_for_game(|| false, || false, DETECT_EVERY, DETECT_FOR, sleep), Watch::TimedOut);
        assert_eq!(slept.get(), DETECT_FOR);
    }

    #[test]
    fn should_wait_for_the_game_to_close() {
        let left = Cell::new(3u32);
        let slept = Cell::new(0u32);
        wait_until_closed(
            || {
                let more = left.get() > 0;
                left.set(left.get().saturating_sub(1));
                more
            },
            CLOSED_EVERY,
            |_| slept.set(slept.get() + 1),
        );
        assert_eq!(slept.get(), 3);
        wait_until_closed(|| false, CLOSED_EVERY, |_| panic!("the game is already closed"));
    }
}
