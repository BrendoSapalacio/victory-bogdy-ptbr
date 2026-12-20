// SPDX-License-Identifier: GPL-3.0-or-later
//! V3.0 (topic T5): one source of truth for the game's settings. The engine's `settings.ini`
//! (`data\7952987A\`, [`crate::storage::title_dir`]) holds every value; `settings.schema.json` says
//! which settings exist. The contract is `docs/settings-v3.md` of the engine.
//!
//! A version is in "single source mode" when it carries a schema (its own
//! `scripts/settings.schema.json`, else the data folder's copy the engine writes at every start,
//! accepted only when it is that version's own). Every other version keeps the old path
//! (`f10.rs`, environment variables) untouched.
//!
//! Only `std::fs` is used (no Windows-only calls): the same code runs on Windows, Wine/Proton and Linux.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer, Serialize};

use crate::f10::Card;

pub const SCHEMA_FILE: &str = "settings.schema.json";
pub const INI_FILE: &str = "settings.ini";
pub const REQUEST_FILE: &str = "settings.request";
pub const EFFECTIVE_FILE: &str = "effective.json";
/// How long a request to a running game waits for the engine's answer (`effective.json`).
pub const REQUEST_WAIT: Duration = Duration::from_millis(2000);
const SAVE_TRIES: u32 = 6;

// ---------------------------------------------------------------------------------------------
// Schema
// ---------------------------------------------------------------------------------------------

fn nn<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

fn default_text() -> String {
    "default".to_string()
}

/// A text in both languages of the launcher.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    #[serde(deserialize_with = "nn")]
    pub en: String,
    #[serde(deserialize_with = "nn")]
    pub es: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: String,
    #[serde(deserialize_with = "nn")]
    pub label: Text,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requires {
    #[serde(deserialize_with = "nn")]
    pub vendor: Option<String>,
    #[serde(deserialize_with = "nn")]
    pub rt: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setting {
    pub key: String,
    pub group: String,
    /// The `[section]` of `settings.ini` the key lives under.
    pub section: String,
    #[serde(deserialize_with = "nn")]
    pub label: Text,
    #[serde(deserialize_with = "nn")]
    pub about: Text,
    /// `choice` or `info` (read only).
    #[serde(rename = "type", deserialize_with = "nn")]
    pub kind: String,
    #[serde(deserialize_with = "nn")]
    pub values: Vec<String>,
    /// `{ "en": { value: text } , "es": { ... } }`
    #[serde(deserialize_with = "nn")]
    pub value_labels: BTreeMap<String, BTreeMap<String, String>>,
    /// The values offered per vendor (`amd`): the file keeps any value of `values`.
    #[serde(deserialize_with = "nn")]
    pub offers: BTreeMap<String, Vec<String>>,
    #[serde(default = "default_text", deserialize_with = "nn_default_text")]
    pub default: String,
    #[serde(deserialize_with = "nn")]
    pub layer_default: Option<String>,
    /// `live`, `reset` or `restart`.
    #[serde(deserialize_with = "nn")]
    pub apply: String,
    #[serde(deserialize_with = "nn")]
    pub restart_reason: Option<String>,
    #[serde(deserialize_with = "nn")]
    pub requires: Requires,
    #[serde(deserialize_with = "nn")]
    pub force_env: Option<String>,
    #[serde(deserialize_with = "nn")]
    pub alias_env: Option<String>,
    /// Where the row is shown: `launcher`, `f10`, `bm`.
    #[serde(deserialize_with = "nn")]
    pub views: Vec<String>,
    /// `basic`, `advanced`, `expert` or `hidden`.
    #[serde(deserialize_with = "nn")]
    pub level: String,
    #[serde(deserialize_with = "nn")]
    pub read_only: bool,
    /// A change also needs a new preparation (restart + prepare), [`prepared_part`].
    #[serde(deserialize_with = "nn")]
    pub prepare: bool,
    /// Preset rows: value -> `{ key: value }` written together with it (as F10 writes them).
    #[serde(deserialize_with = "nn")]
    pub implies: BTreeMap<String, BTreeMap<String, String>>,
}

fn nn_default_text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_else(default_text))
}

impl Default for Setting {
    fn default() -> Self {
        Setting {
            key: String::new(),
            group: String::new(),
            section: String::new(),
            label: Text::default(),
            about: Text::default(),
            kind: "choice".into(),
            values: Vec::new(),
            value_labels: BTreeMap::new(),
            offers: BTreeMap::new(),
            default: default_text(),
            layer_default: None,
            apply: String::new(),
            restart_reason: None,
            requires: Requires::default(),
            force_env: None,
            alias_env: None,
            views: Vec::new(),
            level: "basic".into(),
            read_only: false,
            prepare: false,
            implies: BTreeMap::new(),
        }
    }
}

impl Setting {
    /// Whether the player may change it.
    pub fn editable(&self) -> bool {
        !self.read_only && self.kind != "info" && !self.values.is_empty()
    }

    /// `default` first, then what a Radeon is offered (else every value).
    pub fn choices(&self) -> Vec<String> {
        if self.kind == "info" {
            return Vec::new();
        }
        let base = self.offers.get("amd").filter(|o| !o.is_empty()).unwrap_or(&self.values);
        let mut out = vec!["default".to_string()];
        for v in base {
            if !out.contains(v) {
                out.push(v.clone());
            }
        }
        out
    }

    /// The file keeps any value of `values` (and `default`).
    pub fn takes(&self, value: &str) -> bool {
        value == "default" || self.values.iter().any(|v| v == value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Schema {
    pub schema: u32,
    #[serde(deserialize_with = "nn")]
    pub engine: String,
    #[serde(deserialize_with = "nn")]
    pub file: String,
    #[serde(deserialize_with = "nn")]
    pub groups: Vec<Group>,
    #[serde(deserialize_with = "nn")]
    pub settings: Vec<Setting>,
}

impl Schema {
    /// Reads a schema (schema 1): a BOM is tolerated, a key listed twice is refused.
    pub fn parse(text: &str) -> Result<Schema, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let schema: Schema = serde_json::from_str(text).map_err(|e| format!("settings.schema.json: {e}"))?;
        if schema.schema != 1 {
            return Err(format!("settings.schema.json: schema {} is not known", schema.schema));
        }
        if schema.settings.is_empty() {
            return Err("settings.schema.json: no settings".into());
        }
        let mut seen = BTreeSet::new();
        for s in &schema.settings {
            if s.key.is_empty() || !seen.insert(s.key.as_str()) {
                return Err(format!("settings.schema.json: key '{}' is empty or listed twice", s.key));
            }
        }
        Ok(schema)
    }

    pub fn setting(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.key == key)
    }

    /// What a text of the schema lacks in one of the two languages (a test and the page's
    /// check use it: every setting and group needs `label` and `about` in `en` and `es`).
    pub fn missing_translations(&self) -> Vec<String> {
        let mut out = Vec::new();
        for g in &self.groups {
            for (lang, text) in [("en", &g.label.en), ("es", &g.label.es)] {
                if text.trim().is_empty() {
                    out.push(format!("group {}: label.{lang}", g.id));
                }
            }
        }
        for s in &self.settings {
            for (what, lang, text) in [
                ("label", "en", &s.label.en),
                ("label", "es", &s.label.es),
                ("about", "en", &s.about.en),
                ("about", "es", &s.about.es),
            ] {
                if text.trim().is_empty() {
                    out.push(format!("{}: {what}.{lang}", s.key));
                }
            }
            if !s.group.is_empty() && !self.groups.iter().any(|g| g.id == s.group) {
                out.push(format!("{}: unknown group {}", s.key, s.group));
            }
        }
        out
    }
}

/// The version's schema: its package's own copy first, else the data folder's (the engine writes
/// it at every start) when it is the engine of `tag`'s own number. The data folder is shared by
/// every version, so an older engine never picks up the schema a newer one left there.
pub fn load_for(tag: &str, version_dir: &Path, title_dir: &Path) -> Option<Schema> {
    let own = std::fs::read_to_string(version_dir.join("scripts").join(SCHEMA_FILE)).ok().and_then(|t| Schema::parse(&t).ok());
    if own.is_some() {
        return own;
    }
    let shared = std::fs::read_to_string(title_dir.join(SCHEMA_FILE)).ok().and_then(|t| Schema::parse(&t).ok())?;
    same_engine(tag, &shared.engine).then_some(shared)
}

/// The first three numbers of a version text (`v3.0.0-test1` -> 3, 0, 0).
fn core_numbers(text: &str) -> Vec<u64> {
    let core = text.trim().trim_start_matches('v').split('-').next().unwrap_or_default();
    core.split('.').take(3).filter_map(|p| p.parse().ok()).collect()
}

fn same_engine(tag: &str, engine: &str) -> bool {
    let (a, b) = (core_numbers(tag), core_numbers(engine));
    a.len() == 3 && a == b
}

// ---------------------------------------------------------------------------------------------
// Rows (what the Play page lists)
// ---------------------------------------------------------------------------------------------

/// One row of the Play page, prepared on this side so a test can hold it against the schema.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub key: String,
    pub group: String,
    pub section: String,
    pub label: Text,
    pub about: Text,
    pub kind: String,
    /// `default` first, then what a Radeon is offered.
    pub choices: Vec<String>,
    pub value_labels: BTreeMap<String, BTreeMap<String, String>>,
    pub level: String,
    pub apply: String,
    pub restart_reason: Option<String>,
    pub read_only: bool,
    /// `ps5`: the preset switch of its own; `rt`: ray tracing (the old toggle is its shortcut).
    pub special: Option<&'static str>,
}

pub const PS5_KEY: &str = "bogdy_preset";
pub const RT_KEY: &str = "ray_tracing";

/// The rows the Play page shows on `card`: the schema's launcher view, never a `hidden` row; a
/// Radeon-only row only on a Radeon, a ray tracing row only where hardware ray tracing works.
/// In the schema's group order.
pub fn rows(schema: &Schema, card: Card) -> Vec<Row> {
    let group_at = |id: &str| schema.groups.iter().position(|g| g.id == id).unwrap_or(usize::MAX);
    let mut rows: Vec<(usize, Row)> = schema
        .settings
        .iter()
        .filter(|s| s.views.iter().any(|v| v == "launcher") && s.level != "hidden")
        .filter(|s| s.requires.vendor.as_deref().is_none_or(|v| !v.eq_ignore_ascii_case("amd") || card.radeon))
        .filter(|s| !s.requires.rt || card.can_ray_trace())
        .map(|s| {
            let special = match s.key.as_str() {
                PS5_KEY => Some("ps5"),
                RT_KEY => Some("rt"),
                _ => None,
            };
            let row = Row {
                key: s.key.clone(),
                group: s.group.clone(),
                section: s.section.clone(),
                label: s.label.clone(),
                about: s.about.clone(),
                kind: s.kind.clone(),
                choices: s.choices(),
                value_labels: s.value_labels.clone(),
                level: s.level.clone(),
                apply: s.apply.clone(),
                restart_reason: s.restart_reason.clone(),
                read_only: !s.editable(),
                special,
            };
            (group_at(&s.group), row)
        })
        .collect();
    rows.sort_by_key(|(g, _)| *g); // stable: the schema's order inside a group
    rows.into_iter().map(|(_, r)| r).collect()
}

// ---------------------------------------------------------------------------------------------
// settings.ini (the engine's format and save protocol)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Blank,
    Comment,
    Section(String),
    Pair(String, String),
    Other,
}

#[derive(Debug, Clone)]
struct Line {
    text: String,
    /// The line end it had (`\r\n`, `\n`, or none on the last line).
    eol: String,
    kind: Kind,
}

/// A `settings.ini`: every line is kept as it is (comments, unknown keys, sections, line ends and
/// a byte order mark), only the keys that are set change.
#[derive(Debug, Clone)]
pub struct Ini {
    lines: Vec<Line>,
    bom: bool,
    eol: String,
}

fn classify(text: &str) -> Kind {
    let t = text.trim();
    if t.is_empty() {
        Kind::Blank
    } else if t.starts_with('#') || t.starts_with(';') {
        Kind::Comment
    } else if t.starts_with('[') && t.ends_with(']') {
        Kind::Section(t[1..t.len() - 1].trim().to_string())
    } else if let Some((k, v)) = t.split_once('=') {
        Kind::Pair(k.trim().to_string(), v.trim().to_string())
    } else {
        Kind::Other
    }
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        let (bom, text) = match text.strip_prefix('\u{feff}') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let mut lines = Vec::new();
        let mut eol = None;
        for chunk in text.split_inclusive('\n') {
            let (body, end) = if let Some(b) = chunk.strip_suffix("\r\n") {
                (b, "\r\n")
            } else if let Some(b) = chunk.strip_suffix('\n') {
                (b, "\n")
            } else {
                (chunk, "")
            };
            if !end.is_empty() && eol.is_none() {
                eol = Some(end.to_string());
            }
            lines.push(Line { text: body.to_string(), eol: end.to_string(), kind: classify(body) });
        }
        Ini { lines, bom, eol: eol.unwrap_or_else(|| "\n".to_string()) }
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        if self.bom {
            out.push('\u{feff}');
        }
        for l in &self.lines {
            out.push_str(&l.text);
            out.push_str(&l.eol);
        }
        out
    }

    /// The value of `key` (the last line that says it), wherever it is.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().rev().find_map(|l| match &l.kind {
            Kind::Pair(k, v) if k == key => Some(v.as_str()),
            _ => None,
        })
    }

    /// Every `key = value` line (the last one wins).
    pub fn pairs(&self) -> BTreeMap<String, String> {
        self.lines
            .iter()
            .filter_map(|l| match &l.kind {
                Kind::Pair(k, v) => Some((k.clone(), v.clone())),
                _ => None,
            })
            .collect()
    }

    /// Sets `key` where it already is, else at the end of `[section]` (made when missing).
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let new_text = format!("{key} = {value}");
        if let Some(at) = self.lines.iter().rposition(|l| matches!(&l.kind, Kind::Pair(k, _) if k == key)) {
            if matches!(&self.lines[at].kind, Kind::Pair(_, v) if v == value) {
                return;
            }
            self.lines[at].text = new_text;
            self.lines[at].kind = Kind::Pair(key.to_string(), value.to_string());
            return;
        }
        let eol = self.eol.clone();
        let new_line = Line { text: new_text, eol: eol.clone(), kind: Kind::Pair(key.to_string(), value.to_string()) };
        let header = self.lines.iter().rposition(|l| matches!(&l.kind, Kind::Section(s) if s.eq_ignore_ascii_case(section)));
        let at = match header {
            Some(h) if !section.is_empty() => {
                // After the last line with content of that section (before the next one).
                let end = self.lines[h + 1..].iter().position(|l| matches!(l.kind, Kind::Section(_))).map_or(self.lines.len(), |p| h + 1 + p);
                let mut at = end;
                while at > h + 1 && self.lines[at - 1].kind == Kind::Blank {
                    at -= 1;
                }
                at
            }
            _ => {
                if !section.is_empty() {
                    let mut add = Vec::new();
                    if self.lines.last().is_some_and(|l| l.kind != Kind::Blank) {
                        add.push(Line { text: String::new(), eol: eol.clone(), kind: Kind::Blank });
                    }
                    add.push(Line { text: format!("[{section}]"), eol: eol.clone(), kind: Kind::Section(section.to_string()) });
                    self.close_last_line();
                    self.lines.extend(add);
                } else {
                    self.close_last_line();
                }
                self.lines.len()
            }
        };
        if at == self.lines.len() {
            self.close_last_line();
        } else if at > 0 {
            self.close_line(at - 1);
        }
        self.lines.insert(at, new_line);
    }

    /// A last line without a line end gets one before something follows it.
    fn close_last_line(&mut self) {
        if let Some(last) = self.lines.len().checked_sub(1) {
            self.close_line(last);
        }
    }

    fn close_line(&mut self, at: usize) {
        if self.lines[at].eol.is_empty() {
            self.lines[at].eol = self.eol.clone();
        }
    }
}

/// One edit of the file: `key` under `[section]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub section: String,
    pub key: String,
    pub value: String,
}

static TEMP_COUNT: AtomicU32 = AtomicU32::new(0);

fn temp_name(path: &Path) -> PathBuf {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    path.with_file_name(format!("{name}.{}.{}.new", std::process::id(), TEMP_COUNT.fetch_add(1, Ordering::Relaxed)))
}

fn read_or_empty(path: &Path) -> Result<Vec<u8>, String> {
    match std::fs::read(path) {
        Ok(b) => Ok(b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Writes `bytes` to a new sibling of `path` (create_new, flushed to the disk) and renames it over `path`.
fn write_new_then<F: FnOnce(&Path) -> Result<bool, String>>(path: &Path, bytes: &[u8], before_rename: F) -> Result<bool, String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = temp_name(path);
    let written = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.flush()?;
        f.sync_all()
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {e}", tmp.display()));
    }
    match before_rename(&tmp) {
        Ok(true) => {}
        Ok(false) => {
            let _ = std::fs::remove_file(&tmp);
            return Ok(false);
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(true)
}

/// The engine's save protocol: read `previous`, set the keys, write a sibling `.new` file, read the
/// file again and, when it is not byte-identical to `previous` (someone else wrote it), drop the
/// temp file and start over; else rename it over the file. `between` runs after the temp file is
/// written and before the second read (a test writes there).
fn save_ini_with(path: &Path, edits: &[Edit], mut between: impl FnMut(u32)) -> Result<(), String> {
    for attempt in 0..SAVE_TRIES {
        let previous = read_or_empty(path)?;
        let text = std::str::from_utf8(&previous).map_err(|_| format!("{}: not UTF-8 text", path.display()))?;
        let mut ini = Ini::parse(text);
        for e in edits {
            ini.set(&e.section, &e.key, &e.value);
        }
        let out = ini.render();
        if out.as_bytes() == previous.as_slice() {
            return Ok(());
        }
        let done = write_new_then(path, out.as_bytes(), |_| {
            between(attempt);
            Ok(read_or_empty(path)? == previous)
        })?;
        if done {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(15 * u64::from(attempt + 1)));
    }
    Err(format!("{} kept changing: nothing was saved", path.display()))
}

pub fn save_ini(path: &Path, edits: &[Edit]) -> Result<(), String> {
    save_ini_with(path, edits, |_| {})
}

/// The ini text at `dir`, empty when there is none.
pub fn read_ini(dir: &Path) -> Ini {
    Ini::parse(&std::fs::read_to_string(dir.join(INI_FILE)).unwrap_or_default())
}

// ---------------------------------------------------------------------------------------------
// Changes: validation, implied keys, the two writers
// ---------------------------------------------------------------------------------------------

/// Whether `value` may be set for `key`: a setting of the schema the player can change, a value of
/// its `values` (or `default`).
pub fn validate(schema: &Schema, key: &str, value: &str) -> Result<(), String> {
    let Some(s) = schema.setting(key) else { return Err("unknown setting".into()) };
    if !s.editable() {
        return Err("read only".into());
    }
    if value.chars().any(char::is_control) || !s.takes(value) {
        return Err(format!("value '{}' not taken", value.chars().take(40).collect::<String>()));
    }
    Ok(())
}

/// The lines a change writes: the key, then what a preset value implies (as F10 writes them).
/// An implied key the schema does not know is left out.
pub fn expand(schema: &Schema, key: &str, value: &str) -> Vec<Edit> {
    let section_of = |k: &str| schema.setting(k).map(|s| s.section.clone());
    let mut out = vec![Edit { section: section_of(key).unwrap_or_default(), key: key.to_string(), value: value.to_string() }];
    if let Some(implied) = schema.setting(key).and_then(|s| s.implies.get(value)) {
        for (k, v) in implied {
            if let Some(section) = section_of(k) {
                if schema.setting(k).is_some_and(|s| s.takes(v)) && !out.iter().any(|e| e.key == *k) {
                    out.push(Edit { section, key: k.clone(), value: v.clone() });
                }
            }
        }
    }
    out
}

/// What became of one key a change asked for.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyResult {
    pub key: String,
    pub value: String,
    /// `saved` (the file, game closed), `applied` (the running game took it), `pending` (kept for
    /// the next start), `sent` (asked, the engine did not answer in time), `refused`.
    pub status: &'static str,
    pub message: Option<String>,
}

fn result(key: &str, value: &str, status: &'static str, message: Option<String>) -> KeyResult {
    KeyResult { key: key.to_string(), value: value.to_string(), status, message }
}

/// Puts `changes` where the game's state says: the file itself when the game is closed
/// (`game_open` false), else a `settings.request` the engine takes (and `effective.json` says
/// what came of it, waited for up to `wait`).
pub fn apply_changes(dir: &Path, schema: &Schema, changes: &BTreeMap<String, String>, game_open: bool, wait: Duration) -> Result<Vec<KeyResult>, String> {
    let mut results = Vec::new();
    let mut edits: Vec<Edit> = Vec::new();
    let mut asked: Vec<(String, String)> = Vec::new();
    for (key, value) in changes {
        match validate(schema, key, value) {
            Err(why) => results.push(result(key, value, "refused", Some(why))),
            Ok(()) => {
                for e in expand(schema, key, value) {
                    if !edits.iter().any(|x| x.key == e.key) {
                        edits.push(e);
                    }
                }
                asked.push((key.clone(), value.clone()));
            }
        }
    }
    if edits.is_empty() {
        return Ok(results);
    }
    if !game_open {
        // A request nobody took (the game closed first) is older than this change: it goes into the
        // file first, so the engine does not apply it over the new values at its next start.
        let request = dir.join(REQUEST_FILE);
        let stale: Vec<Edit> = parse_request(&std::fs::read_to_string(&request).unwrap_or_default())
            .into_iter()
            .filter(|(k, v)| validate(schema, k, v).is_ok())
            .flat_map(|(k, v)| expand(schema, &k, &v))
            .collect();
        let mut all = stale;
        all.extend(edits);
        save_ini(&dir.join(INI_FILE), &all)?;
        let _ = std::fs::remove_file(&request);
        results.extend(asked.iter().map(|(k, v)| result(k, v, "saved", None)));
        return Ok(results);
    }
    let before = effective_written_ms(dir);
    let lines: Vec<(String, String)> = edits.iter().map(|e| (e.key.clone(), e.value.clone())).collect();
    write_request(dir, &lines)?;
    results.extend(wait_for_engine(dir, &asked, before, wait));
    Ok(results)
}

fn parse_request(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            set_pair(&mut out, k.trim(), v.trim());
        }
    }
    out
}

fn set_pair(list: &mut Vec<(String, String)>, key: &str, value: &str) {
    match list.iter_mut().find(|(k, _)| k == key) {
        Some(slot) => slot.1 = value.to_string(),
        None => list.push((key.to_string(), value.to_string())),
    }
}

/// `settings.request`: `key = value` lines merged over an existing request the engine has not taken
/// yet, written atomically (temp file, then rename).
pub fn write_request(dir: &Path, lines: &[(String, String)]) -> Result<(), String> {
    let path = dir.join(REQUEST_FILE);
    let mut merged = parse_request(&std::fs::read_to_string(&path).unwrap_or_default());
    for (k, v) in lines {
        set_pair(&mut merged, k, v);
    }
    let text: String = merged.iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
    write_new_then(&path, text.as_bytes(), |_| Ok(true)).map(|_| ())
}

fn read_json(path: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)).ok()
}

fn effective_written_ms(dir: &Path) -> u64 {
    read_json(&dir.join(EFFECTIVE_FILE)).and_then(|v| v.get("written_ms")?.as_u64()).unwrap_or(0)
}

fn listed(list: Option<&serde_json::Value>) -> Vec<String> {
    list.and_then(|l| l.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// Polls `effective.json` until it answers every asked key (`last_request`: `ok` holds `key=value`,
/// `refused` holds `key=value: why`) or `wait` is over.
fn wait_for_engine(dir: &Path, asked: &[(String, String)], before_ms: u64, wait: Duration) -> Vec<KeyResult> {
    let deadline = Instant::now() + wait;
    loop {
        let eff = read_json(&dir.join(EFFECTIVE_FILE));
        let fresh = eff.as_ref().and_then(|v| v.get("written_ms")?.as_u64()).is_some_and(|ms| ms > before_ms);
        let mut out = Vec::new();
        if fresh {
            let last = eff.as_ref().and_then(|v| v.get("last_request"));
            let ok = listed(last.and_then(|l| l.get("ok")));
            let refused = listed(last.and_then(|l| l.get("refused")));
            for (k, v) in asked {
                let line = format!("{k}={v}");
                if let Some(why) = refused.iter().find(|r| r.starts_with(&format!("{k}="))) {
                    out.push(result(k, v, "refused", Some(why.split_once(": ").map_or(why.clone(), |(_, w)| w.to_string()))));
                } else if ok.contains(&line) {
                    let pending = eff.as_ref().and_then(|e| e.get("settings")?.get(k.as_str())?.get("pending")?.as_bool()).unwrap_or(false);
                    out.push(result(k, v, if pending { "pending" } else { "applied" }, None));
                }
            }
        }
        if out.len() == asked.len() {
            return out;
        }
        if Instant::now() >= deadline {
            // Whatever it did not answer was asked and waits in the engine's hands.
            return asked
                .iter()
                .map(|(k, v)| out.iter().find(|r| r.key == *k).cloned().unwrap_or_else(|| result(k, v, "sent", Some("the game did not answer yet".into()))))
                .collect();
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

// ---------------------------------------------------------------------------------------------
// Values (what the page shows)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Values {
    /// Every key of the schema: the file's value, `default` when the file does not say it.
    pub file: BTreeMap<String, String>,
    /// `effective.json` (the value in use, where it comes from, the lock), only while the game
    /// that wrote it is running.
    pub effective: Option<serde_json::Value>,
    pub game_open: bool,
    /// A request the engine has not taken yet.
    pub request_waiting: bool,
}

pub fn values(dir: &Path, schema: &Schema, game_open: bool) -> Values {
    let ini = read_ini(dir);
    let pairs = ini.pairs();
    let file = schema.settings.iter().map(|s| (s.key.clone(), pairs.get(&s.key).cloned().unwrap_or_else(|| "default".into()))).collect();
    let effective = read_json(&dir.join(EFFECTIVE_FILE)).filter(|_| game_open);
    Values { file, effective, game_open, request_waiting: dir.join(REQUEST_FILE).is_file() }
}

/// The console a start asks for: Series S pictures are `series-s*`, every other (or none) Series X.
pub fn console_of(picture_mode: &str) -> &'static str {
    if picture_mode.starts_with("series-s") { "series-s" } else { "series-x" }
}

// ---------------------------------------------------------------------------------------------
// Migration of the launcher's old choices into settings.ini (once per version)
// ---------------------------------------------------------------------------------------------

/// The launcher's old choices (`config.json`) a first single-source start brings over.
#[derive(Debug, Clone, Default)]
pub struct Legacy<'a> {
    pub preset_ps5: bool,
    pub ray_tracing: bool,
    pub rt_chosen: bool,
    pub frame_generator: &'a str,
    pub own_picture: &'a str,
    pub hdr_on: bool,
    pub hdr_off: bool,
    pub ultrawide: &'a str,
    pub f10: BTreeMap<String, String>,
}

/// The edits that carry `legacy` into the file: only for keys whose value is still `default` (the
/// file already says what the player chose in the game), each one valid for the schema, the first
/// word on a key wins (the specific launcher switches before the game menu map).
pub fn migration_edits(schema: &Schema, ini: &Ini, legacy: &Legacy) -> Vec<Edit> {
    let mut wanted: Vec<(String, String)> = vec![(PS5_KEY.into(), if legacy.preset_ps5 { "ps5" } else { "off" }.into())];
    if legacy.rt_chosen {
        wanted.push((RT_KEY.into(), if legacy.ray_tracing { "full" } else { "off" }.into()));
    }
    match legacy.frame_generator {
        "fsr" | "xess" => wanted.push(("frame_generator".into(), legacy.frame_generator.into())),
        "off" => wanted.push(("frame_generation".into(), "off".into())),
        _ => {}
    }
    if !legacy.own_picture.is_empty() {
        wanted.push(("picture_mode".into(), legacy.own_picture.into()));
    }
    if legacy.hdr_off {
        wanted.push(("hdr".into(), "off".into()));
    } else if legacy.hdr_on {
        wanted.push(("hdr".into(), "on".into()));
    }
    if matches!(legacy.ultrawide, "on" | "off") {
        wanted.push(("ultrawide".into(), legacy.ultrawide.into()));
    }
    wanted.extend(legacy.f10.iter().map(|(k, v)| (k.clone(), v.clone())));
    let mut out: Vec<Edit> = Vec::new();
    for (key, value) in wanted {
        if out.iter().any(|e| e.key == key) || validate(schema, &key, &value).is_err() {
            continue;
        }
        if ini.get(&key).is_some_and(|v| v != "default") {
            continue;
        }
        let section = schema.setting(&key).map(|s| s.section.clone()).unwrap_or_default();
        out.push(Edit { section, key, value });
    }
    out
}

/// The settings that shape what a preparation makes (the pipelines depend on the output size, the
/// picture mode, the screen effects, HDR, the frame generator and the upscaler mode), as
/// `key=value;...` from the file: a change asks for a new preparation, as the same choices did
/// when they went by the environment. Every row the schema marks `"prepare": true` counts too.
pub fn prepared_part(schema: &Schema, ini: &Ini) -> String {
    const SHAPING: [&str; 9] = ["resolution", "picture_mode", "depth_of_field", "vignette", "dark_edges", "heat_haze", "hdr", "frame_generator", "upscaler_mode"];
    let marked = schema.settings.iter().filter(|s| s.prepare && !SHAPING.contains(&s.key.as_str())).map(|s| s.key.as_str());
    SHAPING
        .iter()
        .copied()
        .chain(marked)
        .filter(|k| schema.setting(k).is_some())
        .map(|k| format!("{k}={}", ini.get(k).unwrap_or("default")))
        .collect::<Vec<_>>()
        .join(";")
}

/// The environment that makes a start safe after a crash (this session only): the engine's own
/// `VICTORY_FORCE_<KEY>` variables of the schema, for the keys that exist there.
pub fn safe_force_env(schema: &Schema, pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all: Vec<(&str, &str)> = pairs.to_vec();
    all.push((PS5_KEY, "off"));
    all.into_iter()
        .filter_map(|(k, v)| {
            let s = schema.setting(k).filter(|s| s.takes(v))?;
            Some((s.force_env.clone()?, v.to_string()))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// The contract's schema (docs/settings-v3.md), a small copy with the rows the launcher cares about.
    const FIXTURE: &str = include_str!("testdata/settings.schema.json");

    fn schema() -> Schema {
        Schema::parse(FIXTURE).unwrap()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bybogdy-gs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())).collect()
    }

    fn edit(section: &str, key: &str, value: &str) -> Edit {
        Edit { section: section.into(), key: key.into(), value: value.into() }
    }

    fn radeon() -> Card {
        Card::of(Some("AMD Radeon RX 9060 XT"))
    }

    // ---- schema ----

    #[test]
    fn should_read_the_schema_of_the_contract() {
        let s = schema();
        assert_eq!((s.schema, s.engine.as_str(), s.file.as_str()), (1, "3.0.0", "settings.ini"));
        let fg = s.setting("frame_generation").unwrap();
        assert_eq!(fg.values, ["off", "2x", "3x", "4x", "6x"]);
        assert_eq!(fg.offers["amd"], ["off", "2x"]);
        assert_eq!(fg.requires, Requires { vendor: Some("amd".into()), rt: false });
        assert_eq!(fg.force_env.as_deref(), Some("VICTORY_FORCE_FRAME_GENERATION"));
        assert_eq!(fg.restart_reason, None);
        assert!(s.setting("picture_mode").unwrap().implies["series-s"].contains_key("upscaler"));
    }

    #[test]
    fn should_tolerate_a_bom_nulls_and_unknown_fields_in_the_schema() {
        let text = format!("\u{feff}{}", r#"{"schema":1,"future":{"x":1},"settings":[{"key":"a","label":null,"about":null,"values":null,"offers":null,"requires":null,"views":["launcher"],"new_field":7}]}"#);
        let s = Schema::parse(&text).unwrap();
        assert_eq!(s.settings[0].default, "default");
        assert!(s.settings[0].values.is_empty());
        assert!(Schema::parse(r#"{"schema":2,"settings":[{"key":"a"}]}"#).is_err());
        assert!(Schema::parse(r#"{"schema":1,"settings":[]}"#).is_err());
        assert!(Schema::parse(r#"{"schema":1,"settings":[{"key":"a"},{"key":"a"}]}"#).is_err());
        assert!(Schema::parse("not json").is_err());
    }

    #[test]
    fn should_find_a_missing_translation() {
        assert_eq!(schema().missing_translations(), Vec::<String>::new());
        let mut broken = schema();
        broken.settings[0].about.es.clear();
        broken.settings[1].label.en = "  ".into();
        broken.settings[2].group = "nowhere".into();
        broken.groups[0].label.es.clear();
        let missing = broken.missing_translations();
        assert!(missing.contains(&format!("{}: about.es", broken.settings[0].key)), "{missing:?}");
        assert!(missing.contains(&format!("{}: label.en", broken.settings[1].key)));
        assert!(missing.contains(&format!("{}: unknown group nowhere", broken.settings[2].key)));
        assert!(missing.iter().any(|m| m.starts_with("group ") && m.ends_with("label.es")));
    }

    #[test]
    fn should_offer_default_and_what_a_radeon_is_offered() {
        let s = schema();
        assert_eq!(s.setting("frame_generation").unwrap().choices(), ["default", "off", "2x"]);
        // No offers: every value.
        assert_eq!(s.setting("hdr").unwrap().choices(), ["default", "off", "on", "auto"]);
        // Info rows are not set.
        assert!(s.setting("engine_version").unwrap().choices().is_empty());
        assert!(!s.setting("engine_version").unwrap().editable());
        // The file keeps any value of `values`, also those not offered.
        assert!(s.setting("frame_generation").unwrap().takes("6x"));
    }

    #[test]
    fn should_take_the_package_schema_first_and_the_data_folder_one_only_for_its_own_engine() {
        let version = scratch("ver");
        let title = scratch("title");
        assert!(load_for("v3.0.0", &version, &title).is_none(), "no schema: the old path");
        std::fs::write(title.join(SCHEMA_FILE), FIXTURE).unwrap();
        assert!(load_for("v3.0.0", &version, &title).is_some(), "the data folder copy of the same engine");
        assert!(load_for("v3.0.0-test2", &version, &title).is_some(), "a test tag counts as its version");
        assert!(load_for("v2.8.0", &version, &title).is_none(), "an older engine never takes a newer one's copy");
        std::fs::create_dir_all(version.join("scripts")).unwrap();
        std::fs::write(version.join("scripts").join(SCHEMA_FILE), FIXTURE).unwrap();
        assert!(load_for("v2.8.0", &version, &title).is_some(), "the package's own copy decides");
        std::fs::write(version.join("scripts").join(SCHEMA_FILE), "{ broken").unwrap();
        assert!(load_for("v2.8.0", &version, &title).is_none(), "a broken copy is no single source");
        let _ = std::fs::remove_dir_all(version);
        let _ = std::fs::remove_dir_all(title);
    }

    // ---- the engine's real schema (copy of scripts/settings.schema.json of the V3.0 A engine) ----
    // `testdata/settings.schema.json` above is the hand-written contract fixture (edge cases the real
    // schema does not have: an info row, hidden and F10-only rows, an implied key the schema lacks).
    // Refresh this file, not that one, from the engine.

    const ENGINE: &str = include_str!("testdata/engine_settings.schema.json");

    #[test]
    fn should_show_the_engines_radeon_and_ray_tracing_rows_only_where_they_work() {
        let s = Schema::parse(ENGINE).unwrap();
        let has = |card: Card, key: &str| rows(&s, card).iter().any(|r| r.key == key);
        for key in ["antilag2", "antilag2_max_fps", "fsr_version", "fsr_hudless", "bogdy_preset"] {
            assert_eq!(s.setting(key).unwrap().requires.vendor.as_deref(), Some("amd"), "{key}");
            assert!(has(radeon(), key), "{key} on a Radeon");
            assert!(!has(Card::of(None), key), "{key} is Radeon only");
        }
        for key in ["ray_tracing", "host_ray_tracing", "rt_directional_shadows"] {
            assert!(s.setting(key).unwrap().requires.rt, "{key}");
            assert!(has(radeon(), key), "{key} on RDNA 4");
            assert!(!has(Card::of(Some("AMD Radeon RX 5700 XT")), key), "{key}: RDNA 1 has no hardware ray tracing");
        }
        // Rows bound to no card show on every card.
        assert!(has(Card::of(None), "hdr") && has(Card::of(None), "frame_generation"));
    }

    #[test]
    fn should_ask_for_a_new_preparation_when_the_engines_fixed_texture_sharpness_changes() {
        let s = Schema::parse(ENGINE).unwrap();
        assert!(s.setting("mip_bias_static").unwrap().prepare);
        let a = prepared_part(&s, &Ini::parse("[textures]\nmip_bias_static = -0.5\n"));
        let b = prepared_part(&s, &Ini::parse("[textures]\nmip_bias_static = off\n"));
        assert_ne!(a, b);
        assert!(a.contains("mip_bias_static=-0.5") && a.contains("resolution=default") && a.contains("hdr=default"), "{a}");
        // A live row is not part of the pipelines.
        assert_eq!(prepared_part(&s, &Ini::parse("[picture]\nvsync = on\n")), prepared_part(&s, &Ini::parse("")));
    }

    #[test]
    fn should_write_what_the_engines_preset_rows_imply() {
        let s = Schema::parse(ENGINE).unwrap();
        let pairs = |key: &str, value: &str| expand(&s, key, value).into_iter().map(|e| (e.key, e.value)).collect::<Vec<_>>();
        let series_s = pairs("picture_mode", "series-s");
        assert_eq!(series_s[0], ("picture_mode".into(), "series-s".into()));
        assert!(series_s.contains(&("upscaler".into(), "off".into())) && series_s.contains(&("frame_generation".into(), "off".into())));
        assert!(pairs("picture_mode", "1080p-fsr").contains(&("upscaler_mode".into(), "ultra quality".into())));
        let eight = pairs("texture_preset", "8gb");
        assert!(eight.contains(&("texture_detail".into(), "1 level down".into())) && eight.contains(&("vram_target".into(), "75%".into())));
        // The implied line goes in the section the schema gives its key.
        let line = expand(&s, "picture_mode", "series-s").into_iter().find(|e| e.key == "upscaler").unwrap();
        assert_eq!(line.section, s.setting("upscaler").unwrap().section);
    }

    #[test]
    fn should_read_the_engines_real_schema_with_every_text_in_both_languages() {
        let s = Schema::parse(ENGINE).unwrap();
        assert!(s.settings.len() > 100, "{}", s.settings.len());
        assert_eq!(s.missing_translations(), Vec::<String>::new());
        for key in ["bogdy_preset", "ray_tracing", "frame_generation", "texture_preset", "vram_target", "picture_mode", "hdr", "frame_generator"] {
            let row = s.setting(key).unwrap_or_else(|| panic!("{key} is not in the engine's schema"));
            assert!(row.views.iter().any(|v| v == "launcher"), "{key} is not shown in the launcher");
            assert!(row.editable(), "{key}");
        }
        // The PS5 preset is off / ps5, ray tracing off / lite / full: what the launcher's switches write.
        assert_eq!(s.setting("bogdy_preset").unwrap().values, ["off", "ps5"]);
        assert!(s.setting("ray_tracing").unwrap().takes("full") && s.setting("ray_tracing").unwrap().takes("off"));
        // No forced 2x: the multiplier offers what a Radeon can do.
        assert_eq!(s.setting("frame_generation").unwrap().choices(), ["default", "off", "2x"]);
    }

    #[test]
    fn should_render_a_row_for_every_launcher_setting_of_the_engines_schema() {
        let s = Schema::parse(ENGINE).unwrap();
        // The newest Radeon: every card-bound row applies.
        let all = rows(&s, Card::of(Some("AMD Radeon RX 9070 XT")));
        let wanted: Vec<&Setting> = s.settings.iter().filter(|x| x.views.iter().any(|v| v == "launcher") && x.level != "hidden").collect();
        assert!(!wanted.is_empty());
        assert_eq!(all.len(), wanted.len());
        for setting in wanted {
            let row = all.iter().find(|r| r.key == setting.key).unwrap_or_else(|| panic!("{} has no row", setting.key));
            assert!(!row.label.en.is_empty() && !row.label.es.is_empty() && !row.about.en.is_empty() && !row.about.es.is_empty(), "{}", setting.key);
            assert!(!row.group.is_empty() && s.groups.iter().any(|g| g.id == row.group), "{} group", setting.key);
            if setting.kind != "info" {
                assert_eq!(row.choices[0], "default", "{}", setting.key);
                assert!(row.choices.iter().skip(1).all(|c| setting.takes(c)), "{} offers a value it does not take", setting.key);
            }
        }
        // A card without ray tracing loses exactly the ray tracing rows; a PC with no Radeon found, the Radeon-only ones.
        let rdna1 = rows(&s, Card::of(Some("AMD Radeon RX 5700 XT")));
        assert!(rdna1.len() < all.len() && !rdna1.iter().any(|r| r.key == "ray_tracing") && rdna1.iter().any(|r| r.key == "hdr"));
    }

    #[test]
    fn should_only_imply_keys_and_values_the_engines_schema_has() {
        let s = Schema::parse(ENGINE).unwrap();
        let mut seen = 0;
        for setting in &s.settings {
            for (value, implied) in &setting.implies {
                assert!(setting.takes(value), "{}={value} implies but is not a value", setting.key);
                for (k, v) in implied {
                    seen += 1;
                    let target = s.setting(k).unwrap_or_else(|| panic!("{}={value} implies unknown {k}", setting.key));
                    assert!(target.takes(v), "{}={value} implies {k}={v}, which {k} does not take", setting.key);
                }
            }
        }
        assert!(seen > 0, "the preset rows imply keys");
        let lines = expand(&s, "picture_mode", "series-s");
        assert!(lines.len() > 1 && lines[0].key == "picture_mode");
    }

    #[test]
    fn should_migrate_the_old_choices_against_the_engines_schema() {
        let s = Schema::parse(ENGINE).unwrap();
        let l = Legacy { preset_ps5: true, rt_chosen: true, ray_tracing: true, frame_generator: "fsr", own_picture: "1080p-fsr", hdr_off: true, ..Default::default() };
        let got: BTreeMap<_, _> = migration_edits(&s, &Ini::parse(""), &l).into_iter().map(|e| (e.key, e.value)).collect();
        assert_eq!(got["bogdy_preset"], "ps5");
        assert_eq!(got["ray_tracing"], "full");
        assert_eq!(got["frame_generator"], "fsr");
        assert_eq!(got["picture_mode"], "1080p-fsr");
        assert_eq!(got["hdr"], "off");
    }
    // ---- rows ----

    #[test]
    fn should_give_every_launcher_row_a_rendered_row_with_both_languages() {
        let s = schema();
        let all = rows(&s, radeon());
        for setting in s.settings.iter().filter(|x| x.views.iter().any(|v| v == "launcher") && x.level != "hidden") {
            let row = all.iter().find(|r| r.key == setting.key).unwrap_or_else(|| panic!("{} has no row", setting.key));
            assert!(!row.label.en.is_empty() && !row.label.es.is_empty(), "{} label", setting.key);
            assert!(!row.about.en.is_empty() && !row.about.es.is_empty(), "{} about", setting.key);
            assert!(setting.kind == "info" || row.choices.first().is_some_and(|c| c == "default"), "{}", setting.key);
        }
        // Hidden and file-only rows are never listed.
        assert!(!all.iter().any(|r| r.key == "internal_flag" || r.key == "f10_only"));
        // The two special rows.
        assert_eq!(all.iter().find(|r| r.key == "bogdy_preset").unwrap().special, Some("ps5"));
        assert_eq!(all.iter().find(|r| r.key == "ray_tracing").unwrap().special, Some("rt"));
    }

    #[test]
    fn should_keep_the_schemas_order_of_groups() {
        let s = schema();
        let order: Vec<usize> = rows(&s, radeon()).iter().map(|r| s.groups.iter().position(|g| g.id == r.group).unwrap()).collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "{order:?}");
    }

    #[test]
    fn should_show_a_radeon_row_only_on_a_radeon_and_a_ray_tracing_row_only_where_it_works() {
        let s = schema();
        let has = |card: Card, key: &str| rows(&s, card).iter().any(|r| r.key == key);
        assert!(has(radeon(), "frame_generation") && has(radeon(), "ray_tracing"));
        assert!(!has(Card::of(None), "frame_generation"), "Radeon only");
        assert!(has(Card::of(None), "hdr"), "every card");
        assert!(!has(Card::of(Some("AMD Radeon RX 5700 XT")), "ray_tracing"), "RDNA 1: no hardware ray tracing");
        assert!(has(Card::of(Some("AMD Radeon RX 5700 XT")), "frame_generation"));
    }

    // ---- ini ----

    #[test]
    fn should_round_trip_a_file_byte_for_byte() {
        for text in ["", "\n", "# c\n[a]\nk = v\n", "# c\r\n[a]\r\nk = v\r\n\r\n[b]\r\nx=1", "\u{feff}[a]\nk = v\n", "junk line\n[a]\n  k  =  v  \n"] {
            assert_eq!(Ini::parse(text).render(), text, "{text:?}");
        }
    }

    #[test]
    fn should_set_a_key_in_place_and_keep_everything_else() {
        let text = "# VIctory settings\n[picture]\nhdr = default\n# a note\nunknown_key = 5\n[upscaling]\nupscaler = fsr\n";
        let mut ini = Ini::parse(text);
        ini.set("picture", "hdr", "on");
        ini.set("upscaling", "upscaler", "fsr");
        assert_eq!(ini.render(), "# VIctory settings\n[picture]\nhdr = on\n# a note\nunknown_key = 5\n[upscaling]\nupscaler = fsr\n");
        assert_eq!(ini.get("unknown_key"), Some("5"));
        assert_eq!(ini.get("nothing"), None);
    }

    #[test]
    fn should_add_a_new_key_at_the_end_of_its_section_or_in_a_new_section() {
        let mut ini = Ini::parse("[picture]\nhdr = on\n\n[upscaling]\nupscaler = fsr\n");
        ini.set("picture", "vsync", "off");
        ini.set("latency", "antilag2", "on");
        assert_eq!(ini.render(), "[picture]\nhdr = on\nvsync = off\n\n[upscaling]\nupscaler = fsr\n\n[latency]\nantilag2 = on\n");
        let mut fresh = Ini::parse("");
        fresh.set("picture", "hdr", "off");
        assert_eq!(fresh.render(), "[picture]\nhdr = off\n");
        // A file whose last line has no line end.
        let mut open = Ini::parse("[picture]\nhdr = on");
        open.set("picture", "vsync", "on");
        assert_eq!(open.render(), "[picture]\nhdr = on\nvsync = on\n");
    }

    #[test]
    fn should_keep_crlf_and_a_bom_when_writing() {
        let mut ini = Ini::parse("\u{feff}# c\r\n[picture]\r\nhdr = default\r\n");
        ini.set("picture", "hdr", "on");
        ini.set("picture", "vsync", "off");
        ini.set("upscaling", "upscaler", "xess");
        let out = ini.render();
        assert!(out.starts_with('\u{feff}'));
        assert_eq!(out.matches("\r\n").count(), out.matches('\n').count(), "every line end is CRLF: {out:?}");
        assert_eq!(Ini::parse(&out).get("vsync"), Some("off"));
        assert_eq!(Ini::parse(&out).get("hdr"), Some("on"));
    }

    #[test]
    fn should_read_a_file_with_a_bom_without_losing_the_first_key() {
        let ini = Ini::parse("\u{feff}hdr = on\n");
        assert_eq!(ini.get("hdr"), Some("on"));
    }

    #[test]
    fn should_save_atomically_and_leave_no_temp_file() {
        let dir = scratch("save");
        let path = dir.join(INI_FILE);
        save_ini(&path, &[edit("picture", "hdr", "on")]).unwrap();
        save_ini(&path, &[edit("picture", "vsync", "off"), edit("upscaling", "upscaler", "fsr")]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "[picture]\nhdr = on\nvsync = off\n\n[upscaling]\nupscaler = fsr\n");
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        assert_eq!(left, [INI_FILE], "no .new file stays");
        // The same value again changes nothing (not even the modified time's content).
        save_ini(&path, &[edit("picture", "hdr", "on")]).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn should_detect_a_conflict_and_retry_on_the_newer_file() {
        let dir = scratch("conflict");
        let path = dir.join(INI_FILE);
        std::fs::write(&path, "[picture]\nhdr = default\n").unwrap();
        let mut tries = 0;
        // The engine saves another key between our temp write and our second read, once.
        save_ini_with(&path, &[edit("picture", "vsync", "on")], |attempt| {
            tries += 1;
            if attempt == 0 {
                std::fs::write(&path, "[picture]\nhdr = default\n[game]\nweather_fix = on\n").unwrap();
            }
        })
        .unwrap();
        assert_eq!(tries, 2, "it started over once");
        let ini = read_ini(&dir);
        assert_eq!(ini.get("vsync"), Some("on"));
        assert_eq!(ini.get("weather_fix"), Some("on"), "the engine's own line is not lost");
        assert!(std::fs::read_dir(&dir).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".new")));
        // A file that never stops changing is given up, with nothing written.
        let always = save_ini_with(&path, &[edit("picture", "frame_rate", "60")], |n| {
            std::fs::write(&path, format!("[picture]\nn = {n}\n")).unwrap();
        });
        assert!(always.is_err());
        assert_eq!(read_ini(&dir).get("frame_rate"), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn should_refuse_a_file_that_is_not_text_instead_of_damaging_it() {
        let dir = scratch("binary");
        let path = dir.join(INI_FILE);
        std::fs::write(&path, [0xff, 0xfe, 0x00, 0x01]).unwrap();
        assert!(save_ini(&path, &[edit("a", "b", "c")]).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0x00, 0x01]);
        let _ = std::fs::remove_dir_all(dir);
    }

    // ---- validation and implied keys ----

    #[test]
    fn should_refuse_an_invalid_value_unknown_key_or_read_only_row() {
        let s = schema();
        assert!(validate(&s, "hdr", "on").is_ok() && validate(&s, "hdr", "default").is_ok());
        assert!(validate(&s, "hdr", "maybe").is_err());
        assert!(validate(&s, "hdr", "on\nvsync = off").is_err(), "no second line smuggled in");
        assert!(validate(&s, "no_such_key", "on").is_err());
        assert!(validate(&s, "engine_version", "3").is_err(), "info rows are read only");
        assert!(validate(&s, "frame_generation", "6x").is_ok(), "the file keeps any value, also those not offered");
    }

    #[test]
    fn should_write_what_a_preset_row_implies() {
        let s = schema();
        let lines = expand(&s, "picture_mode", "series-s");
        let keys: Vec<(&str, &str)> = lines.iter().map(|e| (e.key.as_str(), e.value.as_str())).collect();
        assert_eq!(keys[0], ("picture_mode", "series-s"));
        assert!(keys.contains(&("upscaler", "off")) && keys.contains(&("frame_generation", "off")));
        assert_eq!(lines.iter().find(|e| e.key == "upscaler").unwrap().section, "upscaling");
        // A value without implied keys, an implied key the schema does not know.
        assert_eq!(expand(&s, "hdr", "on").len(), 1);
        assert!(!expand(&s, "picture_mode", "series-x").iter().any(|e| e.key == "ghost"));
    }

    #[test]
    fn should_save_the_file_when_the_game_is_closed_and_report_each_key() {
        let dir = scratch("closed");
        let r = apply_changes(&dir, &schema(), &map(&[("hdr", "on"), ("hdr_x", "1"), ("vsync", "sideways")]), false, Duration::ZERO).unwrap();
        let by = |k: &str| r.iter().find(|x| x.key == k).unwrap();
        assert_eq!(by("hdr").status, "saved");
        assert_eq!(by("hdr_x").status, "refused");
        assert_eq!(by("vsync").status, "refused");
        let ini = read_ini(&dir);
        assert_eq!(ini.get("hdr"), Some("on"));
        assert_eq!(ini.get("vsync"), None, "a refused value is never written");
        assert!(!dir.join(REQUEST_FILE).exists());
        // A preset writes its implied keys too.
        apply_changes(&dir, &schema(), &map(&[("picture_mode", "series-s")]), false, Duration::ZERO).unwrap();
        assert_eq!(read_ini(&dir).get("upscaler"), Some("off"));
        let _ = std::fs::remove_dir_all(dir);
    }

    // ---- the request channel ----

    #[test]
    fn should_merge_a_request_over_one_the_engine_has_not_taken() {
        let dir = scratch("merge");
        write_request(&dir, &[("hdr".into(), "on".into()), ("vsync".into(), "off".into())]).unwrap();
        write_request(&dir, &[("hdr".into(), "off".into()), ("upscaler".into(), "fsr".into())]).unwrap();
        let text = std::fs::read_to_string(dir.join(REQUEST_FILE)).unwrap();
        assert_eq!(text, "hdr = off\nvsync = off\nupscaler = fsr\n");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "only the request file is left");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// An engine that takes the request and answers in `effective.json`.
    fn fake_engine(dir: PathBuf, ok: &'static [&'static str], refused: &'static [&'static str], pending: Option<&'static str>) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            for _ in 0..200 {
                if dir.join(REQUEST_FILE).is_file() {
                    std::fs::remove_file(dir.join(REQUEST_FILE)).unwrap();
                    let mut settings = serde_json::Map::new();
                    if let Some(k) = pending {
                        settings.insert(k.into(), serde_json::json!({"pending": true, "origin": "file"}));
                    }
                    let eff = serde_json::json!({"schema": 1, "pid": 1, "written_ms": 1_000_000u64, "settings": settings, "last_request": {"ok": ok, "refused": refused}});
                    std::fs::write(dir.join(EFFECTIVE_FILE), eff.to_string()).unwrap();
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        })
    }

    #[test]
    fn should_send_a_request_to_a_running_game_and_read_its_answer() {
        let dir = scratch("open");
        std::fs::write(dir.join(EFFECTIVE_FILE), r#"{"schema":1,"written_ms":5,"last_request":{"ok":["hdr=on"]}}"#).unwrap();
        let engine = fake_engine(dir.clone(), &["hdr=on", "vsync=off"], &["upscaler=dlss: value not taken"], Some("vsync"));
        let r = apply_changes(&dir, &schema(), &map(&[("hdr", "on"), ("vsync", "off"), ("upscaler", "fsr")]), true, Duration::from_secs(3)).unwrap();
        engine.join().unwrap();
        let by = |k: &str| r.iter().find(|x| x.key == k).unwrap();
        // A stale answer of an earlier request (written_ms 5) never counts: the engine's is newer.
        assert_eq!(by("hdr").status, "applied");
        assert_eq!(by("vsync").status, "pending", "the engine keeps it for the next start");
        assert_eq!(by("upscaler").status, "refused");
        assert_eq!(by("upscaler").message.as_deref(), Some("value not taken"));
        assert!(!dir.join(INI_FILE).exists(), "a running game's file is the engine's to write");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn should_say_sent_when_the_engine_does_not_answer_in_time() {
        let dir = scratch("silent");
        let r = apply_changes(&dir, &schema(), &map(&[("hdr", "on")]), true, Duration::from_millis(120)).unwrap();
        assert_eq!(r[0].status, "sent");
        assert!(dir.join(REQUEST_FILE).is_file(), "the request waits for the engine");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn should_fold_a_request_nobody_took_into_the_file_before_a_newer_change() {
        let dir = scratch("stale");
        std::fs::write(dir.join(REQUEST_FILE), "hdr = on\nvsync = off\nbogus = 1\n").unwrap();
        apply_changes(&dir, &schema(), &map(&[("vsync", "on")]), false, Duration::ZERO).unwrap();
        let ini = read_ini(&dir);
        assert_eq!(ini.get("hdr"), Some("on"), "the older request is kept");
        assert_eq!(ini.get("vsync"), Some("on"), "the newer change wins over the older request");
        assert_eq!(ini.get("bogus"), None);
        assert!(!dir.join(REQUEST_FILE).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn should_count_a_row_the_schema_marks_for_a_new_preparation() {
        let mut s = schema();
        let row = s.settings.iter_mut().find(|r| r.key == "vsync").unwrap();
        row.prepare = true;
        let a = prepared_part(&s, &Ini::parse("[picture]\nvsync = on\n"));
        let b = prepared_part(&s, &Ini::parse("[picture]\nvsync = off\n"));
        assert_ne!(a, b, "a row with \"prepare\": true asks for a new preparation");
        assert!(a.contains("vsync=on"), "{a}");
    }

    #[test]
    fn should_name_the_settings_that_change_what_a_preparation_makes() {
        let s = schema();
        let a = prepared_part(&s, &Ini::parse("[picture]\nhdr = on\nvsync = on\n"));
        let b = prepared_part(&s, &Ini::parse("[picture]\nhdr = on\nvsync = off\n"));
        let c = prepared_part(&s, &Ini::parse("[picture]\nhdr = off\n"));
        assert_eq!(a, b, "V-Sync is not part of the pipelines");
        assert_ne!(a, c);
        assert!(a.contains("hdr=on") && a.contains("picture_mode=default"), "{a}");
        assert!(!a.contains("resolution="), "only keys the schema has");
    }

    #[test]
    fn should_write_the_implied_keys_in_the_request_too() {
        let dir = scratch("implied");
        apply_changes(&dir, &schema(), &map(&[("picture_mode", "series-s")]), true, Duration::ZERO).unwrap();
        let text = std::fs::read_to_string(dir.join(REQUEST_FILE)).unwrap();
        assert!(text.starts_with("picture_mode = series-s\n") && text.contains("upscaler = off\n"), "{text}");
        let _ = std::fs::remove_dir_all(dir);
    }

    // ---- values ----

    #[test]
    fn should_read_values_and_trust_effective_only_while_the_game_runs() {
        let dir = scratch("values");
        std::fs::write(dir.join(INI_FILE), "\u{feff}[picture]\r\nhdr = on\r\n").unwrap();
        std::fs::write(dir.join(EFFECTIVE_FILE), r#"{"schema":1,"pid":4242,"written_ms":9,"settings":{"hdr":{"origin":"file","value":"on"}}}"#).unwrap();
        let s = schema();
        let closed = values(&dir, &s, false);
        assert_eq!(closed.file["hdr"], "on");
        assert_eq!(closed.file["vsync"], "default", "not in the file: default");
        assert!(closed.effective.is_none(), "a closed game's effective.json is old");
        let open = values(&dir, &s, true);
        assert_eq!(open.effective.unwrap()["settings"]["hdr"]["origin"], "file");
        assert!(!open.request_waiting);
        let _ = std::fs::remove_dir_all(dir);
    }

    // ---- console, migration, safe start ----

    #[test]
    fn should_derive_the_console_from_the_picture_mode() {
        assert_eq!(console_of("series-s-fsr"), "series-s");
        assert_eq!(console_of("series-s"), "series-s");
        for x in ["series-x", "1080p-fsr", "native-1440p", "1080p-to-1440p", "default", ""] {
            assert_eq!(console_of(x), "series-x", "{x}");
        }
    }

    fn legacy<'a>() -> Legacy<'a> {
        Legacy { preset_ps5: true, ray_tracing: true, rt_chosen: true, frame_generator: "xess", own_picture: "series-s-fsr", hdr_off: true, f10: map(&[("upscaler", "xess"), ("ray_tracing", "lite"), ("vsync", "on"), ("reflex", "on")]), ..Default::default() }
    }

    #[test]
    fn should_bring_the_old_choices_into_the_file_for_keys_still_at_default() {
        let s = schema();
        let edits = migration_edits(&s, &Ini::parse(""), &legacy());
        let got: BTreeMap<_, _> = edits.iter().map(|e| (e.key.as_str(), e.value.as_str())).collect();
        assert_eq!(got["bogdy_preset"], "ps5");
        assert_eq!(got["ray_tracing"], "full", "the switch wins over the menu map's row");
        assert_eq!(got["frame_generator"], "xess");
        assert_eq!(got["picture_mode"], "series-s-fsr");
        assert_eq!(got["hdr"], "off");
        assert_eq!(got["upscaler"], "xess");
        assert_eq!(got["vsync"], "on");
        assert!(!got.contains_key("reflex"), "a key the schema does not know is left behind");
        assert_eq!(edits.iter().find(|e| e.key == "hdr").unwrap().section, "picture");
    }

    #[test]
    fn should_write_an_explicit_off_for_the_ps5_preset_and_for_ray_tracing() {
        let s = schema();
        let l = Legacy { rt_chosen: true, ..Default::default() };
        let got: BTreeMap<_, _> = migration_edits(&s, &Ini::parse(""), &l).into_iter().map(|e| (e.key, e.value)).collect();
        assert_eq!((got["bogdy_preset"].as_str(), got["ray_tracing"].as_str()), ("off", "off"));
        // Never chosen: ray tracing is left to the game.
        assert!(!migration_edits(&s, &Ini::parse(""), &Legacy::default()).iter().any(|e| e.key == "ray_tracing"));
    }

    #[test]
    fn should_not_touch_a_key_the_file_already_has() {
        let s = schema();
        let ini = Ini::parse("[picture]\nhdr = on\npicture_mode = series-x\n[x]\nbogdy_preset = default\n");
        let keys: Vec<String> = migration_edits(&s, &ini, &legacy()).into_iter().map(|e| e.key).collect();
        assert!(!keys.contains(&"hdr".to_string()) && !keys.contains(&"picture_mode".to_string()), "{keys:?}");
        assert!(keys.contains(&"bogdy_preset".to_string()), "a `default` line counts as not chosen");
    }

    #[test]
    fn should_turn_the_old_frame_generator_off_into_frame_generation_off() {
        let s = schema();
        let l = Legacy { frame_generator: "off", ..Default::default() };
        let got: BTreeMap<_, _> = migration_edits(&s, &Ini::parse(""), &l).into_iter().map(|e| (e.key, e.value)).collect();
        assert_eq!(got["frame_generation"], "off");
        assert!(!got.contains_key("frame_generator"));
    }

    #[test]
    fn should_force_the_safe_values_by_the_schemas_own_variables() {
        let s = schema();
        let env = safe_force_env(&s, &[("frame_generation", "off"), ("upscaler", "fsr"), ("ghost", "x")]);
        assert!(env.contains(&("VICTORY_FORCE_FRAME_GENERATION".to_string(), "off".to_string())));
        assert!(env.contains(&("VICTORY_FORCE_BOGDY_PRESET".to_string(), "off".to_string())), "a crash start raises nothing");
        assert!(!env.iter().any(|(k, _)| k.contains("GHOST")));
    }
}
