// SPDX-License-Identifier: GPL-3.0-or-later
//! VIctory Bogdy launcher: lists the project's releases (on its web, see [`project`]), installs one
//! after checking its SHA-256 against the catalog's pin and its build
//! manifest, keeps the F10 menu's settings file, and starts the release's own
//! PowerShell launcher. It never ships or downloads game files.
//!
//! Linux (experimental): the same launcher starts the package's `linux/play.sh` under Proton; the
//! Windows-only pieces are behind `cfg(launcher_windows)` (see `build.rs`, `platform.rs`, `linux.rs`).
#![cfg_attr(not(launcher_windows), allow(dead_code))]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

mod advice;
mod catalog;
mod deps;
mod memory;
mod mobile;
#[cfg(launcher_windows)]
mod pcinfo;
#[cfg(not(launcher_windows))]
#[path = "pcinfo_linux.rs"]
mod pcinfo;
mod linux;
mod platform;
mod perf;
mod prepare;
mod redact;
mod report;
mod issue;
mod providers;
mod safemode;
mod saves;
mod storage;
mod selfupdate;
mod settings;
mod cachestate;
mod cachesize;
mod elevate;
mod engineprep;
mod f10;
mod gamesettings;
mod gpu;
mod levels;
mod preplay;
mod ps5;
mod controls;
mod menus;
mod menuremote;
mod project;
mod session;
mod webmods;
#[cfg(test)]
mod uiacl;

const DISCORD: &str = "https://discord.gg/Q2qbVBvW9c";
/// The project's web (see [`project`]): every release download and project link.
const WEB: &str = project::WEB;
const USER_AGENT: &str = "VIctoryBogdyLauncher/0.1";
const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// LEGACY (versions before V2.2, `amd-settings.txt`): the old in-game menu's keys and values, exactly as
/// `scripts/PLAY_AMD.ps1` accepts them. A version with a settings schema never uses it ([`gamesettings`]).
const MENU_ALLOWED: &[(&str, &[&str])] = &[
    ("VICTORY_MENU_PICTURE", &["series-s-fsr", "series-s", "1080p-to-1440p", "native-1440p", "series-x", "1080p-fsr"]),
    ("VICTORY_MENU_FSR_QUALITY", &["quality", "balanced", "performance"]),
    ("VICTORY_FSR_VERSION", &["", "3.1", "4"]),
    ("VICTORY_MENU_FRAMEGEN", &["0", "2"]),
    ("VICTORY_FPS_LINE", &["0", "1"]),
    ("VICTORY_PANEL", &["0", "1"]),
    ("VICTORY_AMBIENT_FLOOR", &["0", "low", "medium", "high"]),
    ("VICTORY_FULLSCREEN", &["", "1"]),
    ("VICTORY_MOUSE_CAPTURE", &["", "0", "1"]),
    ("VICTORY_FPS_CAP", &["", "20", "24", "30", "40", "50", "60", "90", "120", "144"]),
    ("VICTORY_IME_ENGLISH", &["", "1"]),
    ("VICTORY_DISCORD_PRESENCE", &["", "0"]),
    ("VICTORY_ANISOTROPY", &["", "16", "title"]),
    // Mouse camera, and which key or pad button is each face button (F10's own lines).
    ("VICTORY_MOUSE_SENSITIVITY", &["0.5", "1", "1.5", "2", "3"]),
    ("VICTORY_MOUSE_INVERT_Y", &["0", "1"]),
    ("VICTORY_KEY_A", &["", "32", "69", "70"]),
    ("VICTORY_KEY_B", &["", "27", "71", "81"]),
    ("VICTORY_KEY_X", &["", "82", "69", "70"]),
    ("VICTORY_KEY_Y", &["", "84", "81", "71"]),
    ("VICTORY_PAD_A", &["", "B", "X", "Y"]),
    ("VICTORY_PAD_B", &["", "A", "X", "Y"]),
    ("VICTORY_PAD_X", &["", "A", "B", "Y"]),
    ("VICTORY_PAD_Y", &["", "A", "B", "X"]),
];

/// The table of the chosen version's own `scripts/PLAY_AMD.ps1` (what that version applies at
/// a start), when it is installed and has one.
fn version_table() -> Option<settings::Table> {
    let tag = read_config().selected;
    if !valid_tag(&tag) {
        return None;
    }
    let script = std::fs::read_to_string(version_dir(&tag).ok()?.join("scripts").join("PLAY_AMD.ps1")).ok()?;
    Some(settings::table_of_script(&script)).filter(|t| !t.is_empty())
}

/// What the settings page offers: the chosen version's table, else the launcher's own; nothing
/// for a version that keeps all of them in its F10 menu (its start never reads the settings file).
fn shown_table() -> settings::Table {
    if shown_facts(&read_config()).is_some_and(|f| f.settings_in_game) {
        return settings::Table::new();
    }
    version_table().unwrap_or_else(|| settings::table_of(MENU_ALLOWED))
}

/// What the start script of the version the Play page shows does with the launcher's choices.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct ScriptFacts {
    /// Self-contained (beta.23 on): see [`self_contained_by`].
    own: bool,
    /// It hands the Play page's frame generator, HDR and picture quality to the engine
    /// (`VICTORY_LAUNCHER_SWITCHES`, V1.8 on); earlier scripts clear them.
    launcher_switches: bool,
    /// Its settings (picture, FSR, mouse, keys...) live only in the game's F10 menu: a
    /// self-contained script without a `$menuAllowed` table never reads `amd-settings.txt`.
    settings_in_game: bool,
    /// The texture room argument is only declared (accepted for the launcher's sake) and never
    /// used: its slider would do nothing.
    texture_room_unused: bool,
    /// It takes `GPU_VENDOR` (engine V2.0 on): a start tells it "AMD"; with an earlier one the
    /// page stays as launcher 1.3.0's.
    gpu_vendor: bool,
    vehicle_auto_center: bool,
    /// V2.3 on: its engine and scripts take `VICTORY_PICTURE_MODE` (Xbox Series S / X with their
    /// picture); V2.2 reads only the console from it, so its picture list stays hidden.
    picture_modes: bool,
    /// V2.4 on: its start takes the Ultrawide On / Off (`ULTRAWIDE`), and a size picked in the
    /// F10 menu wins over the picture mode's.
    ultrawide: bool,
    /// V2.4 on: its start takes the game menu options ([`f10`]: `VICTORY_F10_START`, `RESOLUTION`).
    /// V3.0: also true for a version with a settings schema (its game menu is F10 as well).
    f10: bool,
    /// V3.0: the version has a settings schema, so `settings.ini` is the one source of the game
    /// settings ([`gamesettings`]) and the old environment path is not used for it.
    single_source: bool,
}

/// Whether a script uses `$var` beyond declaring it (the `param` block names it once).
fn script_uses(script: &str, var: &str) -> bool {
    script.matches(var).count() > 1
}

/// The keys a start script lets through from `VICTORY_LAUNCHER_SWITCHES`: its
/// `$k -in @('XESS_FG', 'HDR', ...)` list; empty without one.
fn switch_keys(script: &str) -> Vec<String> {
    let Some(at) = script.find("$k -in @(") else { return Vec::new() };
    let list = &script[at + "$k -in @(".len()..];
    let Some(end) = list.find(')') else { return Vec::new() };
    list[..end]
        .split(',')
        .map(|s| s.trim().trim_matches('\'').trim_matches('"').to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
        .collect()
}

fn script_facts(own: bool, script: &str) -> ScriptFacts {
    let keys = switch_keys(script);
    let launcher_switches = script.contains("VICTORY_LAUNCHER_SWITCHES");
    ScriptFacts {
        own,
        launcher_switches,
        settings_in_game: own && !script.contains("$menuAllowed"),
        texture_room_unused: own && !script_uses(script, "$TextureRoomPercent"),
        gpu_vendor: launcher_switches && (keys.iter().any(|k| k == "GPU_VENDOR") || script.contains("$k -eq 'GPU_VENDOR'")),
        vehicle_auto_center: launcher_switches
            && (keys.iter().any(|k| k == "VEHICLE_AUTO_CENTER") || script.contains("$k -eq 'VEHICLE_AUTO_CENTER'")),
        picture_modes: script.contains("BOGDY-PICTURE-MODES"),
        ultrawide: launcher_switches && script.contains("$k -eq 'ULTRAWIDE'"),
        f10: launcher_switches && script.contains("VICTORY_F10_START"),
        single_source: false,
    }
}

/// [`script_facts`] of version `tag`: a version with a settings schema is in single source mode.
fn facts_for(tag: &str, own: bool, script: &str) -> ScriptFacts {
    let mut facts = script_facts(own, script);
    if game_schema(tag).is_some() {
        facts.single_source = true;
        facts.f10 = true;
    }
    facts
}

/// The data folder the engine keeps `settings.ini`, the schema copy, `effective.json` and the
/// request file in (`data\7952987A` of the launcher's private folder; the same on Linux).
fn game_title_dir() -> Result<PathBuf, String> {
    Ok(storage::title_dir(&private_dir()?))
}

/// The settings schema of version `tag` (its package's copy, else the engine's own data folder
/// one): `Some` means single source mode for that version ([`gamesettings::load_for`]).
fn game_schema(tag: &str) -> Option<gamesettings::Schema> {
    if !valid_tag(tag) {
        return None;
    }
    gamesettings::load_for(tag, &version_dir(tag).ok()?, &game_title_dir().ok()?)
}

/// This PC's graphics adapters, read once.
fn gpu_adapters() -> &'static [gpu::Adapter] {
    static ADAPTERS: std::sync::OnceLock<Vec<gpu::Adapter>> = std::sync::OnceLock::new();
    ADAPTERS.get_or_init(pcinfo::adapters)
}

/// The vendor a start asks the engine for: always AMD (launcher 2.1.0), whatever the card found
/// or an older saved configuration said.
const VENDOR: &str = "AMD";

/// What a start adds to `VICTORY_LAUNCHER_SWITCHES` for the graphics card, after
/// [`launcher_switches`]: nothing for a script without `GPU_VENDOR` (launcher 1.3.0's start),
/// else `GPU_VENDOR=AMD`.
fn vendor_switches(facts: &ScriptFacts) -> Vec<String> {
    if facts.gpu_vendor {
        vec![format!("GPU_VENDOR={VENDOR}")]
    } else {
        Vec::new()
    }
}

impl ScriptFacts {
    /// A profile changes something only where the start reads the settings file or takes the
    /// Play page's switches: on V1.5-V1.7 its keys, texture room and ray tracing are all unused.
    fn profiles_useful(self) -> bool {
        !self.single_source && (!self.settings_in_game || self.launcher_switches)
    }
}

/// [`script_facts`] of the version the Play page shows; `None` when none is installed.
fn shown_facts(config: &Config) -> Option<ScriptFacts> {
    let tag = shown_tag(config)?;
    start_script(&tag).ok().map(|(dir, script)| facts_for(&tag, self_contained(&tag, &dir, &script), &script))
}

/// What a save may hold: a value the launcher's table or the chosen version's takes.
fn saved_tables() -> Vec<settings::Table> {
    std::iter::once(settings::table_of(MENU_ALLOWED)).chain(version_table()).collect()
}

#[cfg(launcher_windows)]
fn local_app_data() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or_else(|| "LOCALAPPDATA is not set".into())
}
/// Linux: the XDG data folder (`~/.local/share`), under which the same `VIctoryBogdy/...` layout is kept.
#[cfg(not(launcher_windows))]
fn local_app_data() -> Result<PathBuf, String> {
    platform::data_home(&|k| std::env::var(k).ok()).ok_or_else(|| "HOME is not set".into())
}
fn launcher_dir() -> Result<PathBuf, String> {
    Ok(local_app_data()?.join("VIctoryBogdy").join("launcher"))
}
/// Where the launcher keeps versions unless the player chose another folder or disk.
fn default_versions_dir() -> Result<PathBuf, String> {
    Ok(launcher_dir()?.join("versions"))
}
/// The folder the player chose for new versions (`install_dir` of the config), when there is one.
/// Read straight from the file: nothing that reads the PC is started for it.
fn custom_versions_dir() -> Option<PathBuf> {
    let text = std::fs::read_to_string(config_file().ok()?).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let dir = v.get("install_dir")?.as_str()?.trim();
    (!dir.is_empty() && Path::new(dir).is_absolute()).then(|| PathBuf::from(dir))
}
/// Where a new version is installed: the player's folder, else the default one.
fn install_root() -> Result<PathBuf, String> {
    custom_versions_dir().map_or_else(default_versions_dir, Ok)
}
/// Where a version is looked for: the chosen folder first, then the default one (versions
/// installed before the folder was changed stay where they are and keep working).
fn version_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = custom_versions_dir().into_iter().collect();
    if let Ok(default) = default_versions_dir() {
        if !roots.contains(&default) {
            roots.push(default);
        }
    }
    roots
}
/// The root a new version goes to (alias of [`install_root`], for what installs, lists or cleans).
fn versions_dir() -> Result<PathBuf, String> {
    install_root()
}
/// The folder of version `tag`: where it is installed, else where it would be.
fn version_dir(tag: &str) -> Result<PathBuf, String> {
    for root in version_roots() {
        if root.join(tag).join("victory-amd.exe").is_file() {
            return Ok(root.join(tag));
        }
    }
    Ok(install_root()?.join(tag))
}
fn settings_file() -> Result<PathBuf, String> {
    Ok(local_app_data()?.join("VIctoryBogdy").join("amd-settings.txt"))
}
fn config_file() -> Result<PathBuf, String> {
    Ok(launcher_dir()?.join("config.json"))
}
fn default_tables() -> Result<PathBuf, String> {
    Ok(local_app_data()?.join("VIctoryBogdy").join("providers").join("format-tables").join("bcpack-tables.bin"))
}

/// The first version whose program carries the BCPack tables inside it and makes its own
/// pipelines in the game at its first start: no table file, no preparation by the launcher.
const SELF_CONTAINED_FROM: &str = "v0.2.0-beta.23";

/// Whether a version is of that kind: by its number, or by what its folder holds (the
/// replacement shaders beside the program, or a start script that gives the program its own
/// data folder), so a test package under another name is told apart too.
fn self_contained_by(tag: &str, has_shader_replace: bool, script: &str) -> bool {
    // BOGDY_DATA_DIR: the engine's switches since its rename; LARP_DATA_DIR: the first beta.23 packages.
    version_key(tag) >= version_key(SELF_CONTAINED_FROM) || has_shader_replace || script.contains("BOGDY_DATA_DIR") || script.contains("LARP_DATA_DIR")
}

fn self_contained(tag: &str, dir: &Path, script: &str) -> bool {
    self_contained_by(tag, dir.join("shader-replace").is_dir(), script)
}

/// The pipeline cache of the versions that make their pipelines in the game (see
/// [`cachesize::engine_cache_in`]).
fn engine_cache_dir() -> Result<PathBuf, String> {
    Ok(cachesize::engine_cache_in(&local_app_data()?.join("VIctoryBogdy")))
}

/// The launcher's switches the engine leaves out of its warm pipeline manifest identity.
/// (The launcher's version too: telling the engine which launcher it is changes no pipeline.)
const RUNTIME_ONLY_ENV: [&str; 3] = [ps5::ENV_KEY, controls::ENV_KEY, LAUNCHER_VERSION_ENV];

/// The launcher's preparation mark for `mode`: the mode plus the Play page's choices that change
/// the engine's warm pipeline manifest identity (HDR, render scale, frame generator, card/RAM
/// budgets), so changing one of them asks for a new preparation instead of a cold first game.
/// The exact engine environment PREPARE and PLAY share (sorted) and the graphics driver installed
/// are part of it too: a driver update or any switch the start would send differently asks again.
fn engine_mark(config: &Config, mode: &str, env: &[(String, String)], driver: &str) -> String {
    use sha2::Digest;
    // Ultrawide only patches the title's picture shape: the engine leaves it out of the identity.
    let without_ultrawide = |v: &str| v.split(';').filter(|p| !p.starts_with("ULTRAWIDE=")).collect::<Vec<_>>().join(";");
    let mut env: Vec<String> = env
        .iter()
        // Switches the engine reads at run time only (RUNTIME_ONLY in its manifest): toggling the PS5
        // preset or naming the shared bindings file never asks for a new preparation.
        .filter(|(k, _)| !RUNTIME_ONLY_ENV.contains(&k.as_str()))
        // Of the game menu options only the screen effects are in what a preparation makes.
        .map(|(k, v)| (k, if k == "VICTORY_F10_START" { f10::prepared_part(v) } else { v.clone() }))
        .filter(|(k, v)| !(k.as_str() == "VICTORY_F10_START" && v.is_empty()))
        .map(|(k, v)| format!("{k}={}", if k == "VICTORY_LAUNCHER_SWITCHES" { without_ultrawide(&v) } else { v }))
        .collect();
    env.sort();
    let identity = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|env:{}|driver:{driver}",
        config.hdr_off,
        config.quality,
        config.frame_generator,
        config.vram_manual,
        config.texture_room,
        config.kept_mips_mb,
        config.stream_budget_mb,
        config.inflate_cache_mb,
        env.join("\u{1f}")
    );
    format!("{mode}+{}", &hex::encode(sha2::Sha256::digest(identity.as_bytes()))[..12])
}

/// The environment a preparation of `dir` runs with now and the mark it earns when it ends well,
/// both from the same settings read, so the mark always names the environment really prepared.
fn prepare_identity(config: &Config, dir: &Path, mode: &str) -> (Vec<(String, String)>, String) {
    let tag = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let env = prepare_env(config, tag, dir);
    // V3.0: the settings that shape the prepared pipelines live in settings.ini now, not in the environment.
    let mut marked = env.clone();
    if let (Some(schema), Ok(title)) = (game_schema(tag), game_title_dir()) {
        marked.push(("SETTINGS_INI".to_string(), gamesettings::prepared_part(&schema, &gamesettings::read_ini(&title))));
    }
    let mark = engine_mark(config, mode, &marked, &pcinfo::driver_identity());
    (env, mark)
}

/// V2.2 prepares shaders even on a fresh install without a recorded list.
fn engine_prepare_needed(config: &Config, dir: &Path, mode: &str) -> bool {
    let required = dir.file_name().and_then(|n| n.to_str()).is_some_and(providers::is_v22_or_later);
    if !required && config.skip_preparation {
        return false;
    }
    let Ok(cache) = engine_cache_dir() else { return required };
    let has_script = engineprep::script_of(dir).is_some();
    let has_list = engineprep::has_list(&cache);
    let marked = || engineprep::sha256_of(&dir.join("victory-amd.exe")).is_some_and(|sha| engineprep::prepared_when(&cache, &sha, &prepare_identity(config, dir, mode).1).is_some());
    if required {
        // Once per program and choices: an older version's cache is not enough, as the program
        // would remake its whole list inside the game, far slower than the preparation does.
        // Only V2.2 wrote the inventory `imported` reads; after it that file is a leftover.
        let v22 = dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("v2.2"));
        return !has_script || (!marked() && !(v22 && dir.join("victory-amd.exe").is_file() && engineprep::imported(&cache)));
    }
    engineprep::needed(has_script, has_list, has_script && has_list && marked())
}

#[test]
fn should_ask_a_new_preparation_when_a_choice_in_the_manifest_identity_changes() {
    let a = Config::default();
    let b = Config { hdr_off: !a.hdr_off, ..Default::default() };
    let c = Config { quality: "quality".into(), ..Default::default() };
    let m = |c: &Config, mode: &str| engine_mark(c, mode, &[], "1002:7590=32.0.1.1");
    assert_eq!(m(&a, "normal"), m(&Config::default(), "normal"));
    assert!(m(&a, "normal").starts_with("normal+"));
    assert_ne!(m(&a, "normal"), m(&b, "normal"));
    assert_ne!(m(&a, "normal"), m(&c, "normal"));
    assert_ne!(m(&a, "normal"), m(&a, "cap-20"));
}

#[test]
fn should_ask_a_new_preparation_when_the_driver_or_the_engine_environment_changes() {
    let c = Config::default();
    let env = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), "UPSCALER_SCALE=0.667".to_string())];
    let base = engine_mark(&c, "normal", &env, "1002:7590=32.0.1.1");
    assert_ne!(base, engine_mark(&c, "normal", &env, "1002:7590=32.0.1.2"));
    assert_ne!(base, engine_mark(&c, "normal", &[("VICTORY_LAUNCHER_SWITCHES".into(), "HDR=0".into())], "1002:7590=32.0.1.1"));
    // The order the environment is built in does not matter.
    let two = [("A".to_string(), "1".to_string()), ("B".to_string(), "2".to_string())];
    let swapped = [two[1].clone(), two[0].clone()];
    assert_eq!(engine_mark(&c, "normal", &two, "d"), engine_mark(&c, "normal", &swapped, "d"));
}

#[test]
fn should_not_ask_a_new_preparation_for_the_ps5_preset_or_the_shared_bindings() {
    let c = Config::default();
    let env = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), "HDR=0".to_string())];
    let base = engine_mark(&c, "normal", &env, "d");
    let mut with = env.clone();
    with.push((ps5::ENV_KEY.to_string(), "1".to_string()));
    with.push((controls::ENV_KEY.to_string(), r"C:\x\VIctoryBogdy\bindings.ini".to_string()));
    assert_eq!(base, engine_mark(&c, "normal", &with, "d"), "runtime-only in the engine (manifest RUNTIME_ONLY)");
}

#[test]
fn v22_cannot_skip_a_missing_preparation() {
    let config = Config { skip_preparation: true, ..Default::default() };
    assert!(engine_prepare_needed(&config, Path::new("v2.2.0-test2"), "normal"));
    assert!(!engine_prepare_needed(&config, Path::new("v2.1.0"), "normal"));
}

/// The version the Play page shows: the chosen one when it is installed, else the newest.
fn shown_tag(config: &Config) -> Option<String> {
    let installed = installed_tags();
    if installed.contains(&config.selected) {
        Some(config.selected.clone())
    } else {
        installed.last().cloned()
    }
}

/// Of the version the Play page shows: `Some(true)` when it is self-contained, `None` when
/// none is installed.
fn shown_self_contained(config: &Config) -> Option<bool> {
    shown_facts(config).map(|f| f.own)
}

/// A release tag such as `v0.2.0-beta.9`: digits, dots, one dash part of letters, digits and dots.
fn valid_tag(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix('v') else { return false };
    let (core, pre) = match rest.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (rest, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        && pre.is_none_or(|p| !p.is_empty() && p.len() <= 32 && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'))
        && tag.len() <= 48
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Config {
    game_dir: String,
    /// Linux: the Proton folder to use (one with `proton` in it); empty: PROTONPATH, else the newest GE-Proton or Proton Experimental.
    #[serde(skip_serializing_if = "String::is_empty")]
    linux_proton: String,
    tables_path: String,
    selected: String,
    skip_preparation: bool,
    texture_room: u32,
    /// A named comparison set of the version's own launcher script
    /// (`-Experiment`); empty: none.
    experiment: String,
    /// Ray tracing (experimental, off by default): the version's `rt-lite`
    /// set, over the test mode above.
    ray_tracing: bool,
    /// The player set the ray tracing switch himself (launcher 1.6.0). V2.2 on, only then is it
    /// sent: an inherited or default "off" leaves ray tracing to the game's own menu.
    rt_chosen: bool,
    /// Frame generation of the Play page: "" or "fsr" (AMD FSR 2X, the game's own menu decides), "xess" (Intel XeSS 2X, V1.8 on)
    /// or "off".
    frame_generator: String,
    /// HDR of the Play page (launcher 1.3.0): off only when the player turns it off; on, the engine
    /// outputs HDR10 while Windows shows the display in HDR (V1.8's auto).
    hdr_off: bool,
    /// Picture quality of the Play page (launcher 1.3.0): "" or "performance" (AMD FSR upscales, the
    /// F10 menu's own render size), "quality" (native render size, sharper, slower).
    quality: String,
    /// Ray tracing starts prepared so far, by version (kept by the launcher,
    /// not by the settings page).
    rt_prepared: BTreeMap<String, u32>,
    /// The player's own saved profiles, by name (kept by the launcher, not by the settings page).
    profiles: BTreeMap<String, Profile>,
    /// The build to install: "znver2", "generic", or empty for the one this processor is for.
    cpu_build: String,
    /// Which default picture was already given (kept by the launcher): [`DEFAULTS_ROUND`].
    defaults_round: u32,
    /// Skip the intro (versions from beta.23: `VICTORY_SKIP_INTRO=1`); off by default.
    skip_intro: bool,
    /// The picture the player chose for the versions from beta.23 (kept by the launcher);
    /// empty: not chosen, so [`OWN_DEFAULT_PICTURE`].
    own_picture: String,
    /// Close the launcher when the game has started (launcher 2.1.0), so it uses nothing while
    /// playing; on unless a saved configuration says otherwise ([`session::On`]).
    close_on_play: session::On,
    vehicle_auto_center: String,
    /// Ultrawide (engine V2.4 on): "" Auto (on screens wider than 16:9, or what the game's F10
    /// menu says), "on", "off".
    ultrawide: String,
    /// HDR "always on" of the Play page (with `hdr_off` false); both false: as the game menu says.
    hdr_on: bool,
    /// Game menu options chosen on the Play page ([`f10`]); a row not here is "as in the game menu".
    f10: BTreeMap<String, String>,
    /// V3.0: the versions whose old choices (preset, ray tracing, frame generator, picture, HDR, game menu
    /// rows) were carried into `settings.ini` already, once each ([`gamesettings::migration_edits`]).
    gs_migrated: Vec<String>,
    /// V2.2 on: the card memory target by the card found ([`memory::auto_vram_pct`]); off: `texture_room`.
    /// Stored inverted so a config of an older launcher starts on Auto.
    vram_manual: bool,
    /// V2.2 on: kept finer texture levels, MB (0: the start's own).
    kept_mips_mb: u32,
    /// V2.2 on: the title's stream budget, MB, lower only (0: the title's own).
    stream_budget_mb: u32,
    /// V2.2 on: RAM for decompressed streaming data, MB (0: the engine's own, by the PC's RAM).
    inflate_cache_mb: u32,
    /// The version played before the current one (kept installed): what "go back" returns to.
    /// Kept by the launcher whenever the chosen version changes ([`next_previous`]), never by the page.
    previous_engine: String,
    /// The folder new versions are installed in (launcher 1.8.0); empty: the default one under the
    /// user folder. Set only by [`set_install_dir`].
    install_dir: String,
    /// RX 9000 (issue 16, PR 38): the Medium and High levels keep the ray-traced local shadows at low
    /// unless this is set. Stored inverted so a config of an earlier launcher keeps the setting on.
    clean_local_shadows_off: bool,
    /// The launcher updates itself when a newer stable one is published on the project web. Stored
    /// inverted so a config without the key (an earlier launcher's) has it on.
    auto_update_off: bool,
    /// "PS5 preset (quality)" (launcher 2.2.0, engine V2.8 on, [`ps5`]): off unless the player turns
    /// it on; a config without the key (an earlier launcher's) keeps it off.
    preset_ps5: bool,
}

/// The switches of the versions from beta.23 a start hands on from the launcher's own
/// environment as they are: neither the launcher nor that version's script clears them.
const PASSED_THROUGH: &[&str] = &[
    "VICTORY_SKIP_INTRO",
    "VICTORY_MIMALLOC",
    "VICTORY_TITLE_USED_MB",
    "VICTORY_TITLE_DEFAULTS",
    "VICTORY_RDNA4_CULL_SKIP",
    "VICTORY_BC_HISTORY_REUSE",
    "VICTORY_SAMPLER_IN_VIEWS",
    "VICTORY_ANTILAG2",
    "VICTORY_AUDIO_WORKER",
    "VICTORY_INTERIOR_LIGHT",
];

/// The environment a start of a version from beta.23 gets on top of the launcher's own: the
/// switches above as `parent` has them, and the intro skipped when the player asked for it
/// (that choice wins over the environment's).
fn own_start_env(skip_intro: bool, parent: impl Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = PASSED_THROUGH
        .iter()
        .filter_map(|k| parent(k).filter(|v| !v.is_empty()).map(|v| (k.to_string(), v)))
        .filter(|(k, _)| !(skip_intro && k == "VICTORY_SKIP_INTRO"))
        .collect();
    if skip_intro {
        out.push(("VICTORY_SKIP_INTRO".into(), "1".into()));
    }
    out
}

/// The picture a player starts with: Series S + AMD FSR with 2X frame generation.
const DEFAULT_PICTURE: &str = "series-s-fsr";
const DEFAULT_FRAMEGEN: &str = "2";
/// Raised when the defaults change, to give them once to the players who have the old ones.
const DEFAULTS_ROUND: u32 = 1;
/// The picture the versions from beta.23 start with until the player chooses another for them:
/// the engine's own Series X, without PC FSR (what their PLAY_AMD.ps1 does by default too).
const OWN_DEFAULT_PICTURE: &str = "series-x";

/// The picture a start uses: for a version from beta.23 its own choice (or [`OWN_DEFAULT_PICTURE`]),
/// for the earlier ones the F10 menu's (or [`DEFAULT_PICTURE`]).
fn start_picture(own: bool, own_picture: &str, menu_picture: Option<&str>) -> String {
    if own {
        if own_picture.is_empty() { OWN_DEFAULT_PICTURE } else { own_picture }.to_string()
    } else {
        menu_picture.filter(|p| !p.is_empty()).unwrap_or(DEFAULT_PICTURE).to_string()
    }
}

/// Whether a picture is one the launcher knows (the F10 menu's list).
fn known_picture(picture: &str) -> bool {
    MENU_ALLOWED.iter().any(|(k, v)| *k == "VICTORY_MENU_PICTURE" && v.contains(&picture))
}

/// The picture mode a V2.3 start sends and its console: the player's choice; `None` while the
/// game's own menu decides (nothing chosen) or for a version without picture modes.
fn launcher_picture_mode<'a>(facts: &ScriptFacts, own_picture: &'a str) -> Option<(&'a str, &'static str)> {
    if !facts.picture_modes || !known_picture(own_picture) {
        return None;
    }
    Some((own_picture, if own_picture.starts_with("series-s") { "series-s" } else { "series-x" }))
}

/// Saves the picture chosen for the versions from beta.23 (the earlier ones keep the F10 menu's).
#[tauri::command]
fn set_own_picture(picture: String) -> Result<State, String> {
    // Empty: as the game's own menu says (V2.3).
    if !picture.is_empty() && !known_picture(&picture) {
        return Err("invalid picture".into());
    }
    let mut c = read_config();
    c.own_picture = picture;
    write_config(&c)?;
    Ok(get_state())
}

/// The settings with the default picture given once: to new players, to those on the old
/// default (1080p to 1440p) and, as 2X, to those whose picture has FSR. Another picture is
/// the player's own choice and stays. `None`: nothing to change.
fn with_default_picture(current: &BTreeMap<String, String>) -> Option<BTreeMap<String, String>> {
    let picture = current.get("VICTORY_MENU_PICTURE").map_or("", String::as_str);
    let new = match picture {
        "" | "1080p-to-1440p" => DEFAULT_PICTURE,
        p if providers::picture_has_fsr(p) => p,
        _ => return None,
    };
    let mut out = current.clone();
    out.insert("VICTORY_MENU_PICTURE".into(), new.into());
    out.insert("VICTORY_MENU_FRAMEGEN".into(), DEFAULT_FRAMEGEN.into());
    (out != *current).then_some(out)
}

/// Gives the default picture once; whether an existing player's settings changed (the page says so).
#[tauri::command]
fn give_default_picture() -> Result<bool, String> {
    let mut config = read_config();
    if config.defaults_round >= DEFAULTS_ROUND {
        return Ok(false);
    }
    let current = read_settings();
    let changed = with_default_picture(&current);
    if let Some(new) = &changed {
        write_settings(new)?;
    }
    config.defaults_round = DEFAULTS_ROUND;
    write_config(&config)?;
    Ok(changed.is_some() && !current.is_empty())
}

/// A saved set of choices: the picture keys of the F10 menu, texture room and ray tracing, and
/// (launcher 1.3.0) the Play page's picture quality, frame generator and HDR. Profiles saved by
/// earlier launchers have none of the last three: empty / `None` leaves the current choice.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    settings: BTreeMap<String, String>,
    texture_room: u32,
    ray_tracing: bool,
    /// [`Config::rt_chosen`]; false in profiles saved by earlier launchers.
    rt_chosen: bool,
    quality: String,
    frame_generator: String,
    hdr_off: Option<bool>,
    hdr_on: bool,
    /// `None` (profiles saved by earlier launchers, and the built-in ones): the current choices stay.
    f10: Option<BTreeMap<String, String>>,
}

/// The F10 menu keys a profile holds (the picture and texture choices, not the game switches).
const PROFILE_KEYS: &[&str] = &["VICTORY_MENU_PICTURE", "VICTORY_MENU_FSR_QUALITY", "VICTORY_MENU_FRAMEGEN", "VICTORY_ANISOTROPY"];
const PROFILES_MAX: usize = 20;

/// The launcher's own profiles: "Calidad", "Rendimiento" and "RT bonito". On a version whose start
/// takes the Play page's choices (V1.8 on) the F10 keys do nothing, so each also sets the picture
/// quality: "Calidad" the native render size, the others AMD FSR's; AMD FSR's frame generator and
/// HDR as the game decides, in all three.
fn builtin_profiles() -> Vec<(&'static str, Profile)> {
    let p = |picture: &str, fsr: &str, aniso: &str, room: u32, rt: bool, quality: &str| Profile {
        settings: BTreeMap::from([
            ("VICTORY_MENU_PICTURE".to_string(), picture.to_string()),
            ("VICTORY_MENU_FSR_QUALITY".to_string(), fsr.to_string()),
            ("VICTORY_MENU_FRAMEGEN".to_string(), "2".to_string()),
            ("VICTORY_ANISOTROPY".to_string(), aniso.to_string()),
        ]),
        texture_room: room,
        ray_tracing: rt,
        // Only "on" counts as a choice: a profile never turns ray tracing off behind the player.
        rt_chosen: rt,
        quality: quality.to_string(),
        frame_generator: "fsr".to_string(),
        hdr_off: Some(false),
        hdr_on: false,
        f10: None,
    };
    vec![
        ("quality", p("1080p-fsr", "quality", "16", 85, false, "quality")),
        ("performance", p("series-s-fsr", "balanced", "", 80, false, "performance")),
        ("rt-pretty", p("series-s-fsr", "quality", "16", 80, true, "")),
    ]
}

/// Puts a profile's Play page choices over the config, only where the version's start takes them
/// (`switches`) and only those the profile holds (an older profile keeps the current ones).
fn apply_play_choices(c: &mut Config, profile: &Profile, switches: bool) {
    if !switches {
        return;
    }
    // config.json can be edited by hand: only the values save_config itself takes.
    if matches!(profile.quality.as_str(), "performance" | "quality") {
        c.quality = profile.quality.clone();
    }
    if matches!(profile.frame_generator.as_str(), "fsr" | "xess" | "off") {
        c.frame_generator = profile.frame_generator.clone();
    }
    if let Some(off) = profile.hdr_off {
        c.hdr_off = off;
        c.hdr_on = profile.hdr_on && !off;
    }
    if let Some(chosen) = &profile.f10 {
        c.f10 = chosen.iter().filter(|(k, v)| f10::known(k, v)).map(|(k, v)| (k.clone(), v.clone())).collect();
    }
}

fn valid_profile_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n == name && n.chars().count() <= 32 && !n.chars().any(char::is_control) && !builtin_profiles().iter().any(|(id, _)| *id == n)
}

/// The comparison set the ray tracing option starts.
const RT_SET: &str = "rt-lite";
/// Ray tracing starts that prepare first, whatever "skip preparation" says:
/// the first prepares the set's shaders, the second the ray tracing
/// pipelines the first run recorded (a run without the set never makes them).
const RT_PREPARED_STARTS: u32 = 2;

/// The release script's arguments for a picture of the F10 menu (or the launcher).
fn picture_args(picture: &str, script_text: &str) -> Vec<String> {
    let mut args = picture_args_only(picture, script_text);
    // A script that can start without PC FSR when AMD's SDK is missing, instead of stopping.
    if script_text.contains("FsrFallback") && args.iter().any(|a| a == "-FsrFrameGeneration") {
        args.push("-FsrFallback".to_string());
    }
    args
}

fn picture_args_only(picture: &str, script_text: &str) -> Vec<String> {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    match picture {
        // The 1080p scene upscaled to 1440p by AMD FSR (frame generation as saved: VICTORY_MENU_FRAMEGEN).
        "1080p-fsr" if script_text.contains("'1080p-fsr'") => {
            v(&["-Console", "series-x", "-Picture", "1080p-fsr", "-FsrFrameGeneration", "-FrameGenerationStartOff"])
        }
        // An older script: the Series X default.
        "1080p-fsr" => v(&["-Console", "series-x"]),
        "1080p-to-1440p" | "native-1440p" if script_text.contains("'1080p-to-1440p'") => {
            v(&["-Console", "series-x", "-Picture", picture])
        }
        "series-x" | "1080p-to-1440p" | "native-1440p" => v(&["-Console", "series-x"]),
        "series-s" => v(&["-Console", "series-s"]),
        _ => v(&["-Console", "series-s", "-FsrFrameGeneration", "-FrameGenerationStartOff"]),
    }
}

/// The environment a start's frame generator choice adds (and the script arguments it takes away):
/// FSR (or nothing chosen) leaves the game's own menu in charge; Intel XeSS makes its own swap chain
/// (`BOGDY_XESS_FG`, the DLLs in the version's `xess` folder; the swap chain keeps FSR's generator from running), so the FSR generator's switches go; off
/// turns the game's frame generation off (the environment wins over the F10 menu's row).
/// `switches`: the version's start takes the Play page's choices (V1.8 on); an earlier one has no
/// XeSS, so taking FSR's switches away there would only turn frame generation off.
fn frame_generator_env(choice: &str, switches: bool, args: &mut Vec<String>) -> Vec<(&'static str, &'static str)> {
    match choice {
        "xess" if switches => {
            args.retain(|a| a != "-FsrFrameGeneration" && a != "-FrameGenerationStartOff");
            vec![("BOGDY_XESS_FG", "2")]
        }
        "off" => vec![("BOGDY_FRAME_GENERATION", "off")],
        _ => Vec::new(),
    }
}

/// The Play page's choices as the start script's `VICTORY_LAUNCHER_SWITCHES` (`KEY=value;...`,
/// V1.8 on): the start script clears inherited `BOGDY_*`, so only this list reaches the engine.
/// HDR is always sent: on is the engine's auto (`HDR=1`, HDR10 while Windows shows the display in
/// HDR), so the switch the launcher shows wins over an `hdr=off` saved in the F10 menu.
/// V2.2 on (`v22`): HDR is sent only when the player turned it off on the Play page (on leaves the
/// engine's menu in charge).
fn launcher_switches(frame_env: &[(&'static str, &'static str)], hdr_off: bool, quality: &str, v22: bool) -> String {
    let mut parts: Vec<String> =
        frame_env.iter().filter_map(|(k, v)| k.strip_prefix("BOGDY_").map(|k| format!("{k}={v}"))).collect();
    if hdr_off {
        parts.push("HDR=0".into());
    } else if !v22 {
        parts.push("HDR=1".into());
    }
    // V2.2 on the scale goes by its own variable ([`engine_env`]): a suggestion loses to settings.ini.
    if quality == "quality" && !v22 {
        parts.push("UPSCALER_SCALE=1".into());
    }
    parts.join(";")
}

fn v20_play_options(config: &Config, facts: &ScriptFacts, switches: &mut String) {
    if facts.vehicle_auto_center && matches!(config.vehicle_auto_center.as_str(), "on" | "off" | "auto") {
        switches.push_str(";VEHICLE_AUTO_CENTER=");
        switches.push_str(&config.vehicle_auto_center);
    }
    // Auto sends nothing: the start script then goes by the F10 menu's value, auto by default.
    if facts.ultrawide && matches!(config.ultrawide.as_str(), "on" | "off") {
        switches.push_str(";ULTRAWIDE=");
        switches.push_str(&config.ultrawide);
    }
}

/// What a start adds after its picture: preparation and comparison set.
/// Returns the arguments and whether it is a ray tracing start that prepares.
fn mode_args(config: &Config, tag: &str, script_text: &str) -> (Vec<String>, bool) {
    let sets = experiments_of(script_text);
    let rt = config.ray_tracing && sets.iter().any(|s| s == RT_SET);
    // A script that prepares with the start's own set (PLAY_AMD.ps1 -> PREPARE_AMD.ps1 -RuntimeSwitches).
    let prepares_set = script_text.contains("RuntimeSwitches");
    let rt_prepare = rt && prepares_set && config.rt_prepared.get(tag).copied().unwrap_or(0) < RT_PREPARED_STARTS;
    let mut args = Vec::new();
    if config.skip_preparation && !rt_prepare {
        args.push("-SkipPreparation".to_string());
    }
    if rt {
        // Ray tracing wins over the test mode.
        args.extend(["-Experiment".to_string(), RT_SET.to_string()]);
    } else if !config.experiment.is_empty() && sets.contains(&config.experiment) {
        // Only a set this version's own script names: anything else is dropped.
        args.extend(["-Experiment".to_string(), config.experiment.clone()]);
    }
    (args, rt_prepare)
}

/// The `-Experiment` names a version's `scripts/PLAY_AMD.ps1` accepts (its
/// `ValidateSet`), without `none`; empty for versions that have none.
fn experiments_of(script: &str) -> Vec<String> {
    let Some(at) = script.find("[string]$Experiment") else { return Vec::new() };
    let head = &script[..at];
    let Some(set) = head.rfind("[ValidateSet(") else { return Vec::new() };
    let list = &head[set + "[ValidateSet(".len()..];
    let Some(end) = list.find(")]") else { return Vec::new() };
    list[..end]
        .split(',')
        .map(|s| s.trim().trim_matches('\'').to_string())
        .filter(|s| !s.is_empty() && s != "none" && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .collect()
}

#[tauri::command]
fn experiments(tag: String) -> Vec<String> {
    if !valid_tag(&tag) {
        return Vec::new();
    }
    version_dir(&tag)
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join("scripts").join("PLAY_AMD.ps1")).ok())
        .map(|s| experiments_of(&s))
        .unwrap_or_default()
}

/// The settings of a PC that has none yet. On AMD ray tracing starts on, as V2.2 was tested, and the
/// picture is the 1440p one with AMD FSR and its 2X frame generation (V2.4's tested setup); other
/// cards start with ray tracing off and everything else "as the game's menu says".
fn first_config(amd: bool) -> Config {
    if amd {
        return Config { ray_tracing: true, own_picture: "1080p-fsr".into(), frame_generator: "fsr".into(), ..Config::default() };
    }
    Config::default()
}

#[cfg(test)]
mod first_config_tests {
    use super::*;

    #[test]
    fn amd_starts_with_the_fsr_picture_and_frame_generation_others_with_the_game_menu() {
        let amd = first_config(true);
        assert_eq!((amd.own_picture.as_str(), amd.frame_generator.as_str(), amd.ray_tracing), ("1080p-fsr", "fsr", true));
        assert!(known_picture(&amd.own_picture));
        let other = first_config(false);
        assert!(other.own_picture.is_empty() && other.frame_generator.is_empty() && !other.ray_tracing);
    }
}

fn read_config() -> Config {
    let saved = config_file()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok());
    let mut c: Config = saved.unwrap_or_else(|| first_config(gpu::detected_vendor(gpu_adapters()) == "AMD"));
    if c.texture_room == 0 {
        c.texture_room = advice::DEFAULT_TEXTURE_ROOM;
    }
    // A choice of an earlier launcher the game menu list no longer has (NVIDIA's rows and values
    // went in 2.1.0) is dropped, so saving the page's configuration never trips over it.
    c.f10.retain(|key, value| f10::known(key, value));
    c
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn read_settings() -> BTreeMap<String, String> {
    let Ok(text) = settings_file().and_then(|p| std::fs::read_to_string(p).map_err(|e| e.to_string())) else {
        return BTreeMap::new();
    };
    let tables = saved_tables();
    settings::known(&text, &tables.iter().collect::<Vec<_>>())
}

#[derive(Serialize)]
pub struct State {
    launcher_version: &'static str,
    config: Config,
    settings: BTreeMap<String, String>,
    /// The keys and values the settings page offers ([`shown_table`]).
    allowed: BTreeMap<String, Vec<String>>,
    installed: Vec<String>,
    game_ok: bool,
    tables_ok: bool,
    /// The version the Play page shows needs the player's table file (versions before beta.23).
    tables_needed: bool,
    /// That version keeps its picture options in the game's own menu and makes its pipelines
    /// in the game (beta.23 on).
    self_contained: bool,
    /// Its start takes the Play page's frame generator, HDR and picture quality (V1.8 on);
    /// those controls are hidden for the others ([`ScriptFacts::launcher_switches`]).
    launcher_switches: bool,
    vehicle_auto_center_supported: bool,
    ultrawide_supported: bool,
    /// The card is an RX 9000 on a version with the game menu options: the page offers the switch for
    /// the clean local shadows of the Medium and High levels (Config::clean_local_shadows_off).
    local_shadows_switch: bool,
    /// The "PS5 preset (quality)" option for the version the page shows ([`ps5::status`]).
    preset_ps5: ps5::Status,
    /// V2.4 on: the game menu options that work on this card ([`f10::rows`]); empty for an
    /// earlier version and for a version with a settings schema ([`State::game_settings`]).
    f10: Vec<f10::Row>,
    /// V3.0: the version the page shows has a settings schema: the Play page builds its rows from it
    /// ([`game_settings_schema`]) and `settings.ini` is the one source of the game settings.
    game_settings: bool,
    /// Whether Windows HDR is on for a display (`None`: not known).
    windows_hdr: Option<bool>,
    /// V2.3 on: the Play page offers the Xbox Series S / X picture modes ([`ScriptFacts::picture_modes`]).
    picture_modes: bool,
    /// Its settings are only in the game's F10 menu: the settings page points there.
    settings_in_game: bool,
    /// Its start ignores the texture room / VRAM reserve: their sliders are hidden.
    texture_room_unused: bool,
    /// A profile would change something for it ([`ScriptFacts::profiles_useful`]); else the
    /// Play page hides the profile choice.
    profiles_useful: bool,
    /// The graphics card side of the Play page (launcher 1.4.0): see [`GpuState`].
    gpu: GpuState,
    pwsh_ok: bool,
    /// The folder new versions are installed in now ([`install_root`]).
    versions_path: String,
    /// "windows" or "linux" (experimental): the Play page names what runs a start.
    platform: &'static str,
    /// Linux: the Proton a start would use (its folder name; empty: none found) and whether it is older than advised.
    proton: String,
    proton_old: bool,
    discord: &'static str,
    web: &'static str,
}

/// A tag's numbers in order (`v0.2.0-beta.8.1` → 0, 2, 0, 8, 1); a release
/// without a pre-release part sorts after its betas. Of two pre-releases of the same version a
/// candidate (`rc`) sorts after a test or beta (`v2.5.0-test9` < `v2.5.0-rc1` < `v2.5.0`), whatever
/// their numbers: the kind is the first number of the pre-release part.
fn version_key(tag: &str) -> (Vec<u64>, bool, Vec<u64>) {
    let numbers = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect()
    };
    let (core, pre) = tag.split_once('-').map_or((tag, None), |(c, p)| (c, Some(p)));
    let pre_key = pre
        .map(|p| {
            let mut key = vec![pre_rank(p)];
            key.extend(numbers(p));
            key
        })
        .unwrap_or_default();
    (numbers(core), pre.is_none(), pre_key)
}

/// The kind of a pre-release part: alpha, then beta / test / anything else, then release candidate.
fn pre_rank(pre: &str) -> u64 {
    let word: String = pre.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_lowercase();
    match word.as_str() {
        "alpha" | "a" => 0,
        "rc" | "candidate" => 2,
        _ => 1,
    }
}

fn installed_tags() -> Vec<String> {
    installed_tags_in(&version_roots())
}

/// The versions with a program in any of `roots` (a tag in two of them counts once).
fn installed_tags_in(roots: &[PathBuf]) -> Vec<String> {
    let mut tags: Vec<String> = roots
        .iter()
        .flat_map(|root| {
            std::fs::read_dir(root)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|t| valid_tag(t))
                .filter(|t| root.join(t).join("victory-amd.exe").is_file())
                .collect::<Vec<_>>()
        })
        .collect();
    tags.sort();
    tags.dedup();
    // By version, not as text: v0.2.0-beta.9 comes before v0.2.0-beta.11.
    tags.sort_by_key(|t| version_key(t));
    tags
}

fn game_ok(dir: &str) -> bool {
    !dir.is_empty() && Path::new(dir).join("game_scarlett_master.exe").is_file()
}

fn tables_path(c: &Config) -> Option<PathBuf> {
    if !c.tables_path.is_empty() && Path::new(&c.tables_path).is_file() {
        return Some(PathBuf::from(&c.tables_path));
    }
    default_tables().ok().filter(|p| p.is_file())
}

/// The size of a BCPack table file the runtime accepts (victory-formats `TABLES_SIZE`):
/// 128 x 9 u16 model frequencies, the rank tables, 512 u16 BC7 control words and
/// 255 dictionary entries per format.
const TABLES_SIZE: u64 = (128 * 9 * 2 + 256 + 64 + 256 + 64 + 64 + 512 * 2 + 255 * (6 + 16 + 8 + 32 + 2 + 16 + 4 + 32 + 25 + 33 + 50 + 66)) as u64;

/// Whether `bytes` look like the runtime's table file: the exact size, and every
/// frequency model tiles 65536 with no empty bucket (the runtime's own first check).
fn tables_bytes_valid(bytes: &[u8]) -> bool {
    if bytes.len() as u64 != TABLES_SIZE {
        return false;
    }
    (0..128).all(|m| {
        let used = m / 16 + 2;
        let mut at = 0u32;
        for b in 0..used {
            let at_byte = (m * 9 + b) * 2;
            let f = u32::from(u16::from_le_bytes([bytes[at_byte], bytes[at_byte + 1]]));
            if f == 0 {
                return false;
            }
            at += f << b.saturating_sub(1);
        }
        at == 1 << 16
    })
}

fn tables_file_valid(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == TABLES_SIZE)
        && std::fs::read(path).is_ok_and(|b| tables_bytes_valid(&b))
}

/// Looks for the player's own table file where people usually leave it: the game
/// folder, Downloads, Desktop and Documents (and their OneDrive copies), two
/// folders deep. Only `.bin` files of the exact size are read; nothing is
/// downloaded and nothing leaves the PC.
fn find_own_tables(c: &Config) -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if !c.game_dir.is_empty() {
        roots.push(PathBuf::from(&c.game_dir));
    }
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        for d in ["Downloads", "Desktop", "Documents", "OneDrive/Desktop", "OneDrive/Documents", "OneDrive/Escritorio", "OneDrive/Documentos", "Escritorio", "Documentos", "Descargas"] {
            roots.push(home.join(d));
        }
    }
    let mut budget = 20_000usize;
    fn walk(dir: &Path, depth: u32, budget: &mut usize) -> Option<PathBuf> {
        let entries = std::fs::read_dir(dir).ok()?;
        let mut dirs = Vec::new();
        for e in entries.flatten() {
            if *budget == 0 {
                return None;
            }
            *budget -= 1;
            let path = e.path();
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_dir() && !kind.is_symlink() {
                dirs.push(path);
            } else if kind.is_file()
                && path.extension().is_some_and(|x| x.eq_ignore_ascii_case("bin"))
                && e.metadata().is_ok_and(|m| m.len() == TABLES_SIZE)
                && tables_file_valid(&path)
            {
                return Some(path);
            }
        }
        if depth == 0 {
            return None;
        }
        dirs.into_iter().find_map(|d| walk(&d, depth - 1, budget))
    }
    roots.iter().filter(|r| r.is_dir()).find_map(|r| walk(r, 2, &mut budget))
}

#[derive(Serialize)]
pub struct TablesFound {
    /// "ok" (already in place), "copied" (found and put in place), "invalid" (the
    /// chosen file is not a table file), "missing" (none found).
    status: &'static str,
    path: String,
    state: State,
}

/// Puts the player's own tables in the launcher's place if they are anywhere usual.
#[tauri::command]
fn detect_tables() -> Result<TablesFound, String> {
    let mut c = read_config();
    if let Some(p) = tables_path(&c) {
        if tables_file_valid(&p) {
            return Ok(TablesFound { status: "ok", path: p.display().to_string(), state: get_state() });
        }
        if !c.tables_path.is_empty() {
            return Ok(TablesFound { status: "invalid", path: p.display().to_string(), state: get_state() });
        }
    }
    let Some(found) = find_own_tables(&c) else {
        return Ok(TablesFound { status: "missing", path: String::new(), state: get_state() });
    };
    let target = default_tables()?;
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::copy(&found, &target).map_err(|e| e.to_string())?;
    if !tables_file_valid(&target) {
        return Err("the copied table file does not read back".into());
    }
    c.tables_path = target.display().to_string();
    write_atomic(&config_file()?, serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?.as_bytes())?;
    Ok(TablesFound { status: "copied", path: found.display().to_string(), state: get_state() })
}

/// What the Play page says is missing when nothing can run a start.
#[cfg(launcher_windows)]
const RUNNER_MISSING: &str = "PowerShell 7 is required";
#[cfg(not(launcher_windows))]
const RUNNER_MISSING: &str = "bash and umu-run (umu-launcher) are required";

/// Linux: the Proton a start would use ([`linux::find_proton`]); on Windows there is none.
fn proton_pick(config: &Config) -> Option<platform::ProtonPick> {
    if cfg!(launcher_windows) {
        return None;
    }
    linux::find_proton(&|k| std::env::var(k).ok(), &config.linux_proton)
}

/// Linux, V2.8 on: a PC whose cards were all read and none is AMD's does not start (the engine's own
/// AMD-only text). Windows leaves it to the engine (exit code 25); under Proton the engine may take
/// another maker's card for an AMD one, so the launcher says it first ([`platform::not_amd`]).
fn linux_amd_only(tag: &str) -> Result<(), String> {
    if cfg!(launcher_windows) {
        return Ok(());
    }
    amd_only_refusal(true, tag, gpu_adapters())
}

fn amd_only_refusal(linux: bool, tag: &str, adapters: &[gpu::Adapter]) -> Result<(), String> {
    if linux && providers::at_least(tag, (2, 8, 0)) && platform::not_amd(adapters) {
        Err(platform::AMD_ONLY_TEXT.into())
    } else {
        Ok(())
    }
}

#[test]
fn should_refuse_a_linux_v28_start_without_an_amd_card_only() {
    let card = |vendor_id: u32| gpu::Adapter { name: String::new(), vendor_id, device_id: 1, vram_mb: 8192 };
    let nvidia = [card(0x10de)];
    assert_eq!(amd_only_refusal(true, "v2.8.0", &nvidia).unwrap_err(), platform::AMD_ONLY_TEXT);
    assert!(amd_only_refusal(true, "v2.8.0-test2", &nvidia).is_err());
    assert!(amd_only_refusal(true, "v2.9.1", &nvidia).is_err());
    // Older versions, Windows, a Radeon (hybrid too) or no card read: as before.
    assert!(amd_only_refusal(true, "v2.7.0", &nvidia).is_ok());
    assert!(amd_only_refusal(false, "v2.8.0", &nvidia).is_ok());
    assert!(amd_only_refusal(true, "v2.8.0", &[card(0x10de), card(0x1002)]).is_ok());
    assert!(amd_only_refusal(true, "v2.8.0", &[]).is_ok());
}

#[cfg(launcher_windows)]
mod pwsh;

#[cfg(launcher_windows)]
fn pwsh() -> Option<PathBuf> {
    pwsh::find()
}

/// Linux: what runs a start where Windows has PowerShell 7 - `bash` (absolute, from PATH) and
/// `umu-run` (umu-launcher, which starts Proton).
#[cfg(not(launcher_windows))]
fn pwsh() -> Option<PathBuf> {
    let found = |name: &str| {
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(|p| p.is_file())
    };
    found("umu-run")?;
    found("bash")
}

/// The graphics card side of the Play page (launcher 2.1.0: AMD only).
#[derive(Serialize, Default)]
pub struct GpuState {
    /// The version the page shows takes `GPU_VENDOR` (engine V2.0 on).
    supported: bool,
    /// What a start asks for: always "AMD".
    vendor: &'static str,
    /// "AMD" when this PC has a Radeon, "" when it has none (another maker's or Intel's card: the
    /// check before PLAY warns that the card is not supported, and the player may play anyway).
    detected: &'static str,
}

fn gpu_state(facts: &ScriptFacts) -> GpuState {
    GpuState { supported: facts.gpu_vendor, vendor: VENDOR, detected: gpu::detected_vendor(gpu_adapters()) }
}

#[tauri::command]
fn get_state() -> State {
    let config = read_config();
    let facts = shown_facts(&config);
    let own = facts.map(|f| f.own);
    let facts = facts.unwrap_or_default();
    State {
        gpu: gpu_state(&facts),
        launcher_version: LAUNCHER_VERSION,
        game_ok: game_ok(&config.game_dir),
        tables_ok: tables_path(&config).is_some_and(|p| tables_file_valid(&p)),
        tables_needed: own == Some(false),
        self_contained: own == Some(true),
        launcher_switches: facts.launcher_switches,
        vehicle_auto_center_supported: facts.vehicle_auto_center,
        ultrawide_supported: facts.ultrawide,
        local_shadows_switch: facts.f10 && f10_card().rdna4,
        preset_ps5: ps5::status(config.preset_ps5, &config.selected, card_vram_mb(gpu_adapters())),
        f10: if facts.f10 && !facts.single_source { f10::rows(f10_card()) } else { Vec::new() },
        game_settings: facts.single_source,
        windows_hdr: pcinfo::windows_hdr(),
        picture_modes: facts.picture_modes,
        settings_in_game: facts.settings_in_game,
        texture_room_unused: facts.texture_room_unused,
        profiles_useful: facts.profiles_useful(),
        pwsh_ok: pwsh().is_some(),
        versions_path: install_root().map(|p| p.display().to_string()).unwrap_or_default(),
        platform: if cfg!(launcher_windows) { "windows" } else { "linux" },
        proton: proton_pick(&config).map(|p| p.name).unwrap_or_default(),
        proton_old: proton_pick(&config).is_some_and(|p| p.old),
        settings: read_settings(),
        allowed: shown_table().into_iter().collect(),
        installed: installed_tags(),
        config,
        discord: DISCORD,
        web: WEB,
    }
}

#[tauri::command]
fn save_config(config: Config) -> Result<State, String> {
    let mut c = config;
    if !c.selected.is_empty() && !valid_tag(&c.selected) {
        return Err("invalid version".into());
    }
    if !matches!(c.frame_generator.as_str(), "" | "fsr" | "xess" | "off") {
        return Err("invalid frame generator".into());
    }
    if !matches!(c.quality.as_str(), "" | "performance" | "quality") {
        return Err("invalid quality".into());
    }
    if !matches!(c.vehicle_auto_center.as_str(), "" | "on" | "off" | "auto") {
        return Err("invalid vehicle camera setting".into());
    }
    if !matches!(c.ultrawide.as_str(), "" | "on" | "off") {
        return Err("invalid ultrawide setting".into());
    }
    if let Some((key, _)) = c.f10.iter().find(|(k, v)| !f10::known(k, v)) {
        return Err(format!("invalid game menu option: {key}"));
    }
    c.hdr_on &= !c.hdr_off;
    if c.experiment.len() > 40 || !c.experiment.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-') {
        return Err("invalid test mode".into());
    }
    if !["", "znver2", "generic"].contains(&c.cpu_build.as_str()) {
        return Err("invalid build".into());
    }
    c.texture_room = c.texture_room.clamp(50, 97);
    memory::check_mb("kept textures", c.kept_mips_mb, memory::KEPT_MIPS_RANGE)?;
    memory::check_mb("stream budget", c.stream_budget_mb, memory::STREAM_BUDGET_RANGE)?;
    memory::check_mb("streaming RAM", c.inflate_cache_mb, memory::INFLATE_CACHE_RANGE)?;
    let saved = read_config();
    // The game folder: empty or an existing folder. Only a new value is checked, so a folder that
    // went away (an unplugged drive) does not stop every other choice from being saved.
    if !game_dir_acceptable(&c.game_dir, &saved.game_dir) {
        return Err("the game folder does not exist".into());
    }
    // The table file is handed to the program (VICTORY_BCPACK_TABLES): only a real one is taken.
    // As the game folder, only a new value is checked: the page sends the whole config on every
    // save, and a saved file on an unplugged drive must not be lost to an unrelated toggle. A new
    // file that is not valid keeps the one saved before.
    if c.tables_path != saved.tables_path && !c.tables_path.is_empty() && !tables_file_valid(Path::new(&c.tables_path)) {
        c.tables_path = saved.tables_path.clone();
    }
    // The launcher's own count, never the page's copy.
    c.previous_engine = next_previous(&saved.selected, &c.selected, &saved.previous_engine, &installed_tags());
    c.install_dir = saved.install_dir;
    c.rt_prepared = saved.rt_prepared;
    c.profiles = saved.profiles;
    c.defaults_round = saved.defaults_round;
    c.own_picture = saved.own_picture;
    c.gs_migrated = saved.gs_migrated;
    write_config(&c)?;
    Ok(get_state())
}

/// The error for a change the chosen version only takes in its own F10 menu (translated by the page).
const IN_GAME_MENU_ONLY: &str = "this version takes these settings only in the game's F10 menu";

fn game_dir_acceptable(dir: &str, saved: &str) -> bool {
    dir.is_empty() || dir == saved || Path::new(dir).is_dir()
}

fn write_config(c: &Config) -> Result<(), String> {
    write_atomic(&config_file()?, serde_json::to_string_pretty(c).map_err(|e| e.to_string())?.as_bytes())
}

/// Saves the settings given over the file's: the page sends the one it changed, so a choice
/// made in the F10 menu since the page was drawn is not written over.
#[tauri::command]
fn save_settings(settings: BTreeMap<String, String>) -> Result<State, String> {
    write_settings(&settings)?;
    Ok(get_state())
}

/// Puts `settings` over the file's lines; the others stay, also those this launcher does not
/// know ([`settings::merged`]). The file is read again here, as the F10 menu may have saved since.
fn write_settings(settings: &BTreeMap<String, String>) -> Result<(), String> {
    let path = settings_file()?;
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let tables = saved_tables();
    let new = settings::merged(&text, settings, &tables.iter().collect::<Vec<_>>())?;
    write_atomic(&path, new.as_bytes())
}

/// The current settings with a profile's keys put over them.
fn merged_with(current: &BTreeMap<String, String>, profile: &Profile) -> BTreeMap<String, String> {
    let mut out = current.clone();
    for k in PROFILE_KEYS {
        if let Some(v) = profile.settings.get(*k) {
            out.insert((*k).to_string(), v.clone());
        }
    }
    out
}

#[tauri::command]
fn apply_profile(id: String) -> Result<State, String> {
    let mut c = read_config();
    let profile = builtin_profiles()
        .into_iter()
        .find(|(b, _)| *b == id)
        .map(|(_, p)| p)
        .or_else(|| c.profiles.get(&id).cloned())
        .ok_or("unknown profile")?;
    let facts = shown_facts(&c).unwrap_or_default();
    // The page hides profiles then; a call anyway must not report as applied what changed nothing.
    if !facts.profiles_useful() {
        return Err(IN_GAME_MENU_ONLY.into());
    }
    write_settings(&merged_with(&read_settings(), &profile))?;
    c.texture_room = profile.texture_room.clamp(50, 97);
    c.ray_tracing = profile.ray_tracing;
    c.rt_chosen = profile.rt_chosen;
    apply_play_choices(&mut c, &profile, facts.launcher_switches);
    write_config(&c)?;
    Ok(get_state())
}

#[tauri::command]
fn save_profile(name: String) -> Result<State, String> {
    if !valid_profile_name(&name) {
        return Err("invalid profile name".into());
    }
    let mut c = read_config();
    if !c.profiles.contains_key(&name) && c.profiles.len() >= PROFILES_MAX {
        return Err("too many profiles".into());
    }
    let current = read_settings();
    let settings = PROFILE_KEYS.iter().filter_map(|k| current.get(*k).map(|v| ((*k).to_string(), v.clone()))).collect();
    let profile = Profile {
        settings,
        texture_room: c.texture_room,
        ray_tracing: c.ray_tracing,
        rt_chosen: c.rt_chosen,
        quality: c.quality.clone(),
        frame_generator: c.frame_generator.clone(),
        hdr_off: Some(c.hdr_off),
        hdr_on: c.hdr_on,
        f10: Some(c.f10.clone()),
    };
    c.profiles.insert(name, profile);
    write_config(&c)?;
    Ok(get_state())
}

#[tauri::command]
fn delete_profile(name: String) -> Result<State, String> {
    let mut c = read_config();
    c.profiles.remove(&name);
    write_config(&c)?;
    Ok(get_state())
}

#[derive(Deserialize, Debug, PartialEq)]
struct GhAsset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}
#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    prerelease: bool,
    draft: bool,
    published_at: Option<String>,
    body: Option<String>,
    html_url: String,
    assets: Vec<GhAsset>,
}

#[derive(Serialize, Clone)]
pub struct ReleaseInfo {
    tag: String,
    name: String,
    prerelease: bool,
    published: String,
    notes: String,
    url: String,
    zip_size: u64,
    installable: bool,
    installed: bool,
    /// The version's first start makes its shaders again (the catalog says so).
    reprepare: bool,
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .https_only(true)
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())
}

// Every engine version, its parts, sizes and SHA-256 come from the catalog ([`catalog`]): the one
// inside the program (always there, so an API outage never blocks an install) plus the published
// one when its SHA-256 is known (the release's own digest or its sidecar file).

#[test]
fn offline_engine_catalog_is_complete() {
    let engine = catalog::entry("v2.4.0").expect("V2.4.0 is in the program's own catalog");
    assert_eq!(engine.parts.len(), 4);
    assert_eq!(engine.parts.iter().map(|p| p.size).sum::<u64>(), 158760692);
    assert_eq!(engine.zip_size, 158760692);
}
fn project_client() -> Result<reqwest::Client, String> {
    build_client(true)
}

/// https_only is false only in tests, against a server of their own.
fn build_client(https_only: bool) -> Result<reqwest::Client, String> {
    reqwest::Client::builder().user_agent(USER_AGENT).https_only(https_only)
        .connect_timeout(std::time::Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            let allowed = match url.host_str() {
                host @ Some(_) => project::redirect_allowed(host, url.path()),
                None => false,
            };
            if allowed && url.scheme() == "https" && attempt.previous().len() < 4 {
                attempt.follow()
            } else { attempt.error("unexpected redirect outside the project web") }
        })).timeout(std::time::Duration::from_secs(600)).build().map_err(|e| e.to_string())
}

async fn fetch_releases() -> Result<Vec<GhRelease>, String> {
    project_client()?.get(project::releases_api())
        .send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

/// Downloads the engine's parts, one after the other, into `path` as the ZIP they make. Each part is
/// checked against its size and SHA-256 and the whole against the ZIP's ([`catalog::PartVerifier`]);
/// from this repository's release of the engine's tag only.
async fn download_engine(engine: &catalog::Engine, path: &Path, progress: impl Fn(u64,u64) + Send + Sync) -> Result<(), String> {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;
    let http = project_client()?;
    let mut file = tokio::fs::File::create(path).await.map_err(|e| e.to_string())?;
    let mut verify = catalog::PartVerifier::new(engine);
    let mut done = 0u64;
    let total = engine.zip_size;
    for part in &engine.parts {
        let url = engine.part_url(part);
        let mut attempts = 0;
        let response = loop {
            attempts += 1;
            match http.get(&url).send().await.and_then(|r| r.error_for_status()) {
                Ok(response) => break response,
                Err(e) if attempts < 3 && (e.is_timeout() || e.is_connect() || e.status().is_some_and(|s| s.is_server_error())) => {
                    tokio::time::sleep(std::time::Duration::from_millis(500 * attempts)).await;
                }
                Err(e) => return Err(format!("{}: {e}", part.name)),
            }
        };
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| e.to_string())?;
            verify.feed(&chunk)?;
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            done += chunk.len() as u64;
            progress(done, total);
        }
        verify.end_part()?;
    }
    file.flush().await.map_err(|e| e.to_string())?;
    verify.finish()
}

#[test]
#[ignore = "Downloads the official V2.4.0 release from the project web into a temporary directory"]
fn project_web_live_install() {
    tauri::async_runtime::block_on(async {
        let engine = catalog::entry("v2.4.0").unwrap();
        let tag = engine.tag.as_str();
        let root = std::env::temp_dir().join(format!("victory-web-test-{}",std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("v2.4.0.zip.part");
        download_engine(&engine,&path,|_,_|{}).await.unwrap();
        let dir = install_checked_zip(tag,&root,path,root.join("stage"),&|_|{}).await.unwrap();
        assert_eq!(sha256_file(&dir.join("victory-amd.exe")).unwrap(),"66268d7dfc09e19093f3befa908aad7b6cf305d33fcaf890a3e593bb47e63348");
        let cache = root.join(format!("{}.zip", engine.zip_sha256));
        assert!(providers::file_ok(&cache, &engine.zip_sha256));
        for (name, _) in providers::v22_pins() {
            std::fs::write(dir.join(name), b"corrupt").unwrap();
        }
        std::fs::remove_file(dir.join("xess/libxess.dll")).unwrap();
        std::fs::write(dir.join("keep.ini"), b"keep").unwrap();
        providers::install_runtime(&client().unwrap(), tag, &dir).await.unwrap();
        assert!(!providers::runtime_repair_needed(tag, &dir));
        std::fs::remove_file(cache).unwrap();
        std::fs::remove_file(dir.join("fsr/amd_fidelityfx_loader_dx12.dll")).unwrap();
        providers::install_runtime(&client().unwrap(), tag, &dir).await.unwrap();
        assert!(!providers::runtime_repair_needed(tag, &dir));
        assert_eq!(std::fs::read(dir.join("keep.ini")).unwrap(), b"keep");
        std::fs::remove_dir_all(&root).unwrap();
    });
}

#[test]
#[ignore = "Downloads the official V2.5.0 release from the project web into a temporary directory"]
fn project_web_live_install_v250() {
    tauri::async_runtime::block_on(async {
        let engine = catalog::entry("v2.5.0").unwrap();
        let tag = engine.tag.as_str();
        let root = std::env::temp_dir().join(format!("victory-web-test250-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("v2.5.0.zip.part");
        download_engine(&engine, &path, |_, _| {}).await.unwrap();
        let dir = install_checked_zip(tag, &root, path, root.join("stage"), &|_| {}).await.unwrap();
        assert_eq!(sha256_file(&dir.join("victory-amd.exe")).unwrap(), "c65f9bd6954e8eb4e6e6829306ce56f2aef4939e7f18e5d30e713796220a34aa");
        assert!(providers::file_ok(&root.join(format!("{}.zip", engine.zip_sha256)), &engine.zip_sha256));
        assert!(!providers::runtime_repair_needed(tag, &dir));
        std::fs::remove_dir_all(&root).unwrap();
    });
}/// Whether this processor is one the znver2 builds are made for: they hold SSE4a, which Intel
/// never had, and may hold what came with Zen 2 ([`zen2_marks`]).
fn runs_znver2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::is_x86_feature_detected!("sse4a")
            && std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi2")
            && std::arch::is_x86_feature_detected!("fma")
            && has_zen2_marks()
    }
    #[cfg(not(target_arch = "x86_64"))]
    false
}

/// CLWB and RDPID in CPUID leaf 7's EBX and ECX: Zen 2 brought both. Zen and Zen+ have neither,
/// and the Ryzen 3 3200G and Ryzen 5 3400G are Zen+ whatever their number says.
fn zen2_marks(ebx: u32, ecx: u32) -> bool {
    ebx & (1 << 24) != 0 && ecx & (1 << 22) != 0
}

/// [`zen2_marks`] of this processor.
#[cfg(target_arch = "x86_64")]
#[allow(unused_unsafe)]
fn has_zen2_marks() -> bool {
    // SAFETY: every x86-64 processor has CPUID; leaf 7 is read only where there is one.
    unsafe {
        if std::arch::x86_64::__cpuid(0).eax < 7 {
            return false;
        }
        let leaf = std::arch::x86_64::__cpuid_count(7, 0);
        zen2_marks(leaf.ebx, leaf.ecx)
    }
}

#[cfg(test)]
#[test]
fn should_take_a_processor_for_zen2_only_with_clwb_and_rdpid() {
    let (clwb, rdpid) = (1u32 << 24, 1u32 << 22);
    assert!(zen2_marks(clwb | 1 << 5, rdpid | 1));
    assert!(!zen2_marks(1 << 5, 0));
    assert!(!zen2_marks(clwb, 0));
    assert!(!zen2_marks(0, rdpid));
}

/// The ZIP for this processor: znver2 where it runs, else the generic one. A
/// release with only the other is still offered (`preflight` says what that means).
fn zip_asset(r: &GhRelease) -> Option<&GhAsset> {
    zip_asset_for(r, wants_znver2(&read_config().cpu_build, runs_znver2()))
}

/// The player's choice of build, else what the processor is for.
fn wants_znver2(choice: &str, runs: bool) -> bool {
    match choice {
        "znver2" => true,
        "generic" => false,
        _ => runs,
    }
}

/// What an installed version was built for ("znver2" or the generic target), as its manifest says.
fn built_for(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("build-info.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(v.get("cpuTarget")?.as_str()?.to_string())
}

#[cfg(test)]
#[test]
fn should_follow_the_players_build_before_the_processor() {
    assert!(wants_znver2("", true) && !wants_znver2("", false));
    assert!(wants_znver2("znver2", false) && !wants_znver2("generic", true));
}

fn zip_asset_for(r: &GhRelease, znver2: bool) -> Option<&GhAsset> {
    let head = format!("victory-bogdy-{}-windows-x64-", r.tag_name);
    let zips = || {
        r.assets.iter().filter(|a| {
            a.name.starts_with(&head)
                && a.name.ends_with(".zip")
                && a.digest.as_deref().is_some_and(|d| d.starts_with("sha256:") && d.len() == 71)
        })
    };
    let wanted = format!("{head}{}.zip", if znver2 { "znver2" } else { "generic" });
    // Since V1.4 there is one build for x86-64-v3 (AVX2, BMI2, FMA, MOVBE): Ryzen and Intel Haswell on.
    let v3 = format!("{head}x86-64-v3.zip");
    zips().find(|a| a.name == wanted).or_else(|| zips().find(|a| a.name == v3)).or_else(|| zips().next())
}

#[cfg(test)]
#[test]
fn should_take_the_x86_64_v3_zip_when_the_release_has_only_that_one() {
    let asset = |name: &str| GhAsset { name: name.into(), size: 1, digest: Some(format!("sha256:{}", "0".repeat(64))), browser_download_url: String::new() };
    let release = |names: &[&str]| GhRelease {
        tag_name: "v1.5.0".into(),
        name: None,
        prerelease: false,
        draft: false,
        published_at: None,
        body: None,
        html_url: String::new(),
        assets: names.iter().map(|n| asset(n)).collect(),
    };
    let v3 = "victory-bogdy-v1.5.0-windows-x64-x86-64-v3.zip";
    let only_v3 = release(&["victory-amd.exe", v3]);
    assert_eq!(zip_asset_for(&only_v3, true).unwrap().name, v3);
    assert_eq!(zip_asset_for(&only_v3, false).unwrap().name, v3);
    let all = release(&[v3, "victory-bogdy-v1.5.0-windows-x64-generic.zip", "victory-bogdy-v1.5.0-windows-x64-znver2.zip"]);
    assert_eq!(zip_asset_for(&all, true).unwrap().name, "victory-bogdy-v1.5.0-windows-x64-znver2.zip");
    assert_eq!(zip_asset_for(&all, false).unwrap().name, "victory-bogdy-v1.5.0-windows-x64-generic.zip");
}

/// The name PACKAGE_RELEASE_AMD.ps1 gives V2.2's ZIP (`victory-bogdy-v<Version>-windows-x64-<cpuTarget>.zip`,
/// cpuTarget from build-info.json) is the one the launcher installs, on any processor; without
/// a SHA-256 digest (or its sidecar file) it is not offered.
#[cfg(test)]
#[test]
fn should_install_the_v220_zip_the_packaging_script_names() {
    let zip = "victory-bogdy-v2.2.0-windows-x64-x86-64-v3.zip";
    let release = |digest: Option<String>| GhRelease {
        tag_name: "v2.2.0".into(),
        name: Some("V2.2".into()),
        prerelease: false,
        draft: false,
        published_at: None,
        body: None,
        html_url: String::new(),
        assets: vec![
            GhAsset { name: "SHA256SUMS.txt".into(), size: 1, digest: digest.clone(), browser_download_url: String::new() },
            GhAsset { name: zip.into(), size: 1, digest, browser_download_url: String::new() },
        ],
    };
    let r = release(Some(format!("sha256:{}", "a".repeat(64))));
    assert!(valid_tag(&r.tag_name));
    assert_eq!(zip_asset_for(&r, true).unwrap().name, zip);
    assert_eq!(zip_asset_for(&r, false).unwrap().name, zip);
    assert!(zip_asset_for(&release(None), false).is_none());
    assert!(version_key("v2.2.0") > version_key("v2.2.0-test2") && version_key("v2.2.0") > version_key("v2.1.0"));
}

/// Whether this processor runs x86-64-v3 builds (what Rust's `x86-64-v3` target asks for).
fn runs_x86_64_v3() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::is_x86_feature_detected as has;
        has!("avx2") && has!("bmi1") && has!("bmi2") && has!("fma") && has!("lzcnt") && has!("movbe") && has!("f16c") && has!("xsave")
    }
    #[cfg(not(target_arch = "x86_64"))]
    false
}

/// What would stop this version on this PC: "vcruntime" (Visual C++ runtime
/// missing), "cpu" (a znver2 build on a processor that does not run it), "d3d12"
/// (Windows 10 without shader model 6.6: Microsoft's runtime can be fetched); and what
/// would leave frame generation off without a word: "fsr" (AMD's SDK missing), "fgpic"
/// (2X with a picture without FSR).
#[tauri::command]
fn preflight(tag: String) -> Result<Vec<&'static str>, String> {
    let (dir, script) = start_script(&tag)?;
    let own = self_contained(&tag, &dir, &script);
    let mut out = Vec::new();
    if let Some(root) = std::env::var_os("SystemRoot").map(PathBuf::from) {
        let system = root.join("System32");
        if ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"].iter().any(|d| !system.join(d).is_file() && !dir.join(d).is_file()) {
            out.push("vcruntime");
        }
    }
    if built_for(&dir).as_deref() == Some("x86-64-v3") && !runs_x86_64_v3() {
        out.push("cpu3");
    }
    if built_for(&dir).as_deref() == Some("znver2") && !runs_znver2() {
        out.push("cpu");
    }
    if providers::needs_d3d12(pcinfo::windows_build(), pcinfo::shader_model_66(), &dir) {
        out.push("d3d12");
    }
    if own {
        // AMD's libraries come in the version's own `fsr` folder, and the picture options are
        // the game's own menu's: only a package that lost those libraries is said.
        if providers::fsr_missing(&dir.join("fsr")) {
            out.push("fsr");
        }
        return Ok(out);
    }
    let settings = read_settings();
    let get = |k: &str, or: &str| settings.get(k).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| or.into());
    let sdk_missing = local_app_data().is_ok_and(|l| providers::fsr_missing(&providers::fsr_dir(&l)));
    out.extend(providers::picture_warnings(&get("VICTORY_MENU_PICTURE", DEFAULT_PICTURE), &get("VICTORY_MENU_FRAMEGEN", DEFAULT_FRAMEGEN), sdk_missing));
    Ok(out)
}

/// Dedicated memory of the Radeon a start runs on (the largest), MiB; 0 when unknown or none.
fn card_vram_mb(adapters: &[gpu::Adapter]) -> u64 {
    gpu::amd_adapter(adapters).map_or(0, |a| a.vram_mb)
}

/// The card the game menu options are for: the Radeon a start runs on.
fn f10_card() -> f10::Card {
    f10::Card::of(gpu::amd_adapter(gpu_adapters()).map(|a| a.name.as_str()))
}

/// Replaces the value after `-TextureRoomPercent` (the start's VRAM target argument).
fn set_texture_room_arg(args: &mut [String], pct: u32) {
    if let Some(i) = args.iter().position(|a| a == "-TextureRoomPercent") {
        if let Some(v) = args.get_mut(i + 1) {
            *v = pct.to_string();
        }
    }
}

/// The settings page's card memory facts: the chosen card's memory, the recommended target, ranges.
#[tauri::command]
fn memory_advice() -> memory::Advice {
    let config = read_config();
    let script = start_script(&config.selected).map(|(_, s)| s).unwrap_or_default();
    memory::advice(card_vram_mb(gpu_adapters()), memory::reach(&script))
}

/// Use a local PowerShell installation or provision the verified portable runtime.
#[tauri::command]
async fn ensure_pwsh() -> Result<bool, String> {
    #[cfg(launcher_windows)]
    if pwsh().is_none() {
        pwsh::ensure().await?;
        return pwsh().map(|_| true).ok_or_else(|| RUNNER_MISSING.to_owned());
    }
    Ok(false)
}

/// Said once per launcher session when the player turned down (or Windows refused) the Visual C++ update.
static VC_OLD_TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[tauri::command]
async fn repair_runtime(tag: String) -> Result<bool, String> {
    let (dir, _) = start_script(&tag)?;
    ensure_pwsh().await?;
    // V3.0: a Visual C++ runtime older than the minimum is installed over, once per session and without ever
    // holding the start (the dependencies panel says what is left).
    if providers::vc_runtime_old(&dir) && !VC_OLD_TRIED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        if let Err(e) = providers::install_vc_runtime(&client()?, &dir).await {
            deps::log(&format!("old Visual C++ not updated: {e}"));
        }
    }
    if !providers::runtime_repair_needed(&tag, &dir) {
        return Ok(false);
    }
    providers::install_runtime(&client()?, &tag, &dir).await?;
    Ok(true)
}

/// The dependencies of this PC and what the launcher does about each (see [`deps`]); nothing is installed here.
#[tauri::command]
async fn deps_report(tag: String) -> Result<deps::Report, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let pc = pcinfo::read();
        let dir = if tag.is_empty() { None } else { start_script(&tag).ok().map(|(d, _)| d) };
        let report = deps::build_report(&deps::read_facts(&tag, dir.as_deref(), &pc));
        if let (Ok(folder), Ok(text)) = (launcher_dir(), serde_json::to_string_pretty(&report)) {
            let _ = write_atomic(&folder.join("deps-report.json"), text.as_bytes());
        }
        report
    })
    .await
    .map_err(|e| e.to_string())
}

/// Installs one dependency the panel marked as installable: "vc" (Visual C++, Linux "compiler": the shader
/// compiler), "webview2", "pwsh" (the portable PowerShell 7) or "bundled" (the version's own libraries, by SHA-256).
/// AMD's driver, Lossless Scaling and Media Foundation are never installed from here.
#[tauri::command]
async fn deps_install(code: String, tag: String) -> Result<(), String> {
    let dir = if tag.is_empty() { None } else { start_script(&tag).ok().map(|(d, _)| d) };
    let base = dir.or_else(|| launcher_dir().ok()).ok_or("no folder to check")?;
    let result = match code.as_str() {
        "vc" | "compiler" => providers::install_vc_runtime(&client()?, &base).await,
        "webview2" => deps::install_webview2(&client()?).await,
        "pwsh" => ensure_pwsh().await.map(|_| ()),
        "bundled" => repair_runtime(tag).await.map(|_| ()),
        _ => Err("unknown dependency".into()),
    };
    if let Err(e) = &result {
        deps::log(&format!("install {code}: {e}"));
        if deps::looks_offline(e) {
            return Err(format!("Sin conexión a internet: conéctate una vez para descargarlo / No internet connection: connect once to download it ({e})"));
        }
    }
    result
}

/// Fetches what a start lacks, when the player says so: "fsr" (AMD's SDK, by the version's own
/// script) or "d3d12" (Microsoft's runtime, beside the version's program). See [`providers`].
#[tauri::command]
async fn install_provider(tag: String, which: String) -> Result<(), String> {
    let (dir, script) = start_script(&tag)?;
    match which.as_str() {
        "fsr" if providers::runtime_repair_for(&tag) => providers::install_runtime(&client()?, &tag, &dir).await,
        "fsr" if self_contained(&tag, &dir, &script) => {
            Err("AMD's FSR files are missing from this version's folder: uninstall it and install it again".into())
        }
        "fsr" => {
            let script = dir.join("scripts").join("INSTALL_AMD_FSR.ps1");
            if !script.is_file() {
                return Err("this version has no AMD SDK installer".into());
            }
            let shell = pwsh().ok_or("PowerShell 7 is required")?;
            tauri::async_runtime::spawn_blocking(move || providers::install_fsr(&shell, &script)).await.map_err(|e| e.to_string())??;
            if providers::fsr_missing(&providers::fsr_dir(&local_app_data()?)) {
                return Err("AMD's SDK is still missing after its installer".into());
            }
            Ok(())
        }
        "d3d12" => providers::install_d3d12(client()?, dir).await,
        _ => Err("unknown library".into()),
    }
}

/// A catalog entry as the versions page shows it.
fn catalog_info(e: &catalog::Engine, installed: &[String], lang: &str) -> ReleaseInfo {
    let mut notes = e.note(lang).to_string();
    if !notes.is_empty() {
        notes.push_str("\n\n");
    }
    notes.push_str(&format!("{} · Windows x64 · {} parts · SHA-256", project::HOST, e.parts.len()));
    ReleaseInfo {
        tag: e.tag.clone(),
        name: e.name.clone(),
        prerelease: e.channel() != catalog::Channel::Stable,
        published: e.published.clone(),
        notes,
        url: format!("{WEB}/releases/tag/{}", e.tag),
        zip_size: e.zip_size,
        installable: e.launcher_ok(LAUNCHER_VERSION),
        installed: installed.contains(&e.tag),
        reprepare: e.reprepare,
    }
}

/// The versions page's list: the catalog (published one when its SHA-256 checks, else the
/// program's own), and the test zips of `VICTORY_LOCAL_RELEASE_DIR` when it is set (they take the
/// place of a catalog entry of the same tag). Newest first.
fn release_list(engines: &[catalog::Engine], installed: &[String], local: Vec<ReleaseInfo>, lang: &str) -> Vec<ReleaseInfo> {
    let mut out: Vec<ReleaseInfo> = engines.iter().filter(|e| !local.iter().any(|l| l.tag == e.tag)).map(|e| catalog_info(e, installed, lang)).collect();
    out.extend(local);
    out.sort_by(|a, b| version_key(&b.tag).cmp(&version_key(&a.tag)));
    out
}

#[tauri::command]
async fn list_releases(lang: Option<String>, force: Option<bool>, cached: Option<bool>) -> Result<Vec<ReleaseInfo>, String> {
    // `cached`: no network at all, only what the launcher already knows (the last fetch or the embedded
    // catalog), so the page can show the list at once while the slow fetch runs in a second call.
    if cached.unwrap_or(false) {
    } else if force.unwrap_or(false) {
        catalog::refresh_now().await;
    } else {
        catalog::refresh().await;
    }
    let installed = installed_tags();
    let local = local_release_infos(&installed);
    Ok(release_list(&catalog::engines(), &installed, local, lang.as_deref().unwrap_or("es")))
}
/// The test zips of `VICTORY_LOCAL_RELEASE_DIR` (`<tag>.zip` with its `<tag>.zip.sha256`); none when unset.
/// Test hook of debug builds only: the released launcher never reads the variable.
fn local_release_infos(installed: &[String]) -> Vec<ReleaseInfo> {
    #[cfg(debug_assertions)]
    {
        let Some(dir) = std::env::var_os("VICTORY_LOCAL_RELEASE_DIR").filter(|d| !d.is_empty()) else { return Vec::new() };
        local_release_infos_in(Path::new(&dir), installed)
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = installed;
        Vec::new()
    }
}

fn local_release_infos_in(dir: &Path, installed: &[String]) -> Vec<ReleaseInfo> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(tag) = name.strip_suffix(".zip") else { continue };
        if !valid_tag(tag) || !matches!(local_release_in(dir, tag), Ok(Some(_))) {
            continue;
        }
        out.push(ReleaseInfo {
            tag: tag.to_string(),
            name: format!("{tag} (local test)"),
            prerelease: true,
            published: String::new(),
            notes: "Local test build.".into(),
            url: String::new(),
            zip_size: entry.metadata().map_or(0, |m| m.len()),
            installable: true,
            installed: installed.iter().any(|t| t == tag),
            reprepare: false,
        });
    }
    out
}

#[derive(Serialize, Clone)]
struct Progress {
    tag: String,
    stage: &'static str,
    done: u64,
    total: u64,
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

/// Where a version's files come from.
#[derive(Debug)]
enum InstallSource {
    /// A test zip of `VICTORY_LOCAL_RELEASE_DIR`, with the SHA-256 of its `.sha256` file.
    Local(PathBuf, String),
    /// A catalog entry: downloaded from the project web, part by part.
    Catalog(Box<catalog::Engine>),
}

/// What `tag` installs from: a local test zip when the test folder has one, else its catalog
/// entry; nothing else (a version the catalog does not list is never downloaded, whatever its
/// number: test tags such as `v2.5.0-test1` come as local zips until they are in the catalog).
fn install_source(tag: &str, local: Result<Option<(PathBuf, String)>, String>, engines: &[catalog::Engine], launcher: &str) -> Result<InstallSource, String> {
    if !valid_tag(tag) {
        return Err("invalid version".into());
    }
    if let Some((zip, sha)) = local? {
        return Ok(InstallSource::Local(zip, sha));
    }
    let engine = engines.iter().find(|e| e.tag == tag).ok_or_else(|| format!("{tag} is not in the engine catalog"))?;
    if !engine.launcher_ok(launcher) {
        return Err(format!("{tag} needs launcher {} or newer: update the launcher first", engine.min_launcher));
    }
    Ok(InstallSource::Catalog(Box::new(engine.clone())))
}

#[tauri::command]
async fn install_release(app: AppHandle, tag: String) -> Result<State, String> {
    // The published catalog when it can be verified, else the program's own: never a reason to fail.
    // A local test zip needs neither.
    let local = local_release_zip(&tag);
    if !matches!(local, Ok(Some(_))) {
        catalog::refresh().await;
    }
    let engine = match install_source(&tag, local, &catalog::engines(), LAUNCHER_VERSION)? {
        InstallSource::Local(zip, sha) => {
            refuse_while_game_runs().await?;
            return install_local_release(app, tag, zip, sha).await;
        }
        InstallSource::Catalog(engine) => engine,
    };
    refuse_while_game_runs().await?;
    let root = install_root()?;
    tokio::fs::create_dir_all(&root).await.map_err(|e| e.to_string())?;
    let zip_path = root.join(format!("{tag}.zip.part"));
    let staging = root.join(format!("{tag}.staging"));
    // Whatever way this returns, no half download or half extraction is left behind (on success
    // the download is gone and the staging folder has become the version's).
    let _leftovers = PartialInstall { zip: zip_path.clone(), staging: staging.clone() };
    download_engine(&engine, &zip_path, |done,total| {
        let _ = app.emit("install-progress", Progress { tag: tag.clone(), stage: "download", done, total });
    }).await?;
    finish_install(app, tag, root, zip_path, staging).await
}
/// Test installs only: `VICTORY_LOCAL_RELEASE_DIR` holding `<tag>.zip` and `<tag>.zip.sha256` (first word:
/// its SHA-256, as a release digest would be). Unset (every player): `None`, the normal download.
fn local_release_zip(tag: &str) -> Result<Option<(PathBuf, String)>, String> {
    #[cfg(debug_assertions)]
    {
        let Some(dir) = std::env::var_os("VICTORY_LOCAL_RELEASE_DIR").filter(|d| !d.is_empty()) else { return Ok(None) };
        local_release_in(Path::new(&dir), tag)
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = tag;
        Ok(None)
    }
}

fn local_release_in(dir: &Path, tag: &str) -> Result<Option<(PathBuf, String)>, String> {
    let zip = dir.join(format!("{tag}.zip"));
    if !zip.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(dir.join(format!("{tag}.zip.sha256"))).map_err(|_| "the local test zip has no .sha256 file")?;
    let sha = text.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
    if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("the local test zip's .sha256 file holds no SHA-256".into());
    }
    Ok(Some((zip, sha)))
}

/// A local test zip, copied and checked like a download, then installed the same way.
async fn install_local_release(app: AppHandle, tag: String, zip: PathBuf, expected: String) -> Result<State, String> {
    let root = install_root()?;
    tokio::fs::create_dir_all(&root).await.map_err(|e| e.to_string())?;
    let zip_path = root.join(format!("{tag}.zip.part"));
    let staging = root.join(format!("{tag}.staging"));
    let _leftovers = PartialInstall { zip: zip_path.clone(), staging: staging.clone() };
    tokio::fs::copy(&zip, &zip_path).await.map_err(|e| e.to_string())?;
    let total = std::fs::metadata(&zip_path).map_or(0, |m| m.len());
    let _ = app.emit("install-progress", Progress { tag: tag.clone(), stage: "download", done: total, total });
    if sha256_file(&zip_path)? != expected {
        let _ = std::fs::remove_file(&zip_path);
        return Err("the local test zip does not match its SHA-256: nothing was installed".into());
    }
    finish_install(app, tag, root, zip_path, staging).await
}

/// After a checked ZIP: extraction, the program against its manifest, the swap, the runtime, the F2
/// menu and the background preparation (the same for a download and a local test zip).
async fn finish_install(app: AppHandle, tag: String, root: PathBuf, zip_path: PathBuf, staging: PathBuf) -> Result<State, String> {
    let emit = |p: Progress| drop(app.emit("install-progress", p));
    let final_dir = install_checked_zip(&tag, &root, zip_path, staging, &emit).await?;
    // V2.2 on: the F2 menu (Bogdy Menu, whose own repository it is installed from, SHA-256
    // checked) installed and chosen the first time, and updated when older than V2.2 needs (0.3.1).
    if providers::is_v22_or_later(&tag) && (menus::never_installed() || menus::bogdy_too_old_for(&tag)) {
        let kept = menus::choice_before_update();
        match menus::install(&client()?, "bogdy", std::slice::from_ref(&final_dir)).await {
            Ok(_) => {
                if let Some(choice) = kept {
                    let _ = menus::choose(&choice, std::slice::from_ref(&final_dir));
                }
            }
            // The game is installed; the Mods page offers the menu again.
            Err(e) => eprintln!("mod menu: {e}"),
        }
    }
    emit(Progress { tag: tag.clone(), stage: "done", done: 1, total: 1 });
    if !providers::is_v22_or_later(&tag) {
        start_background_prepare(app.clone(), tag.clone());
    }
    Ok(get_state())
}

/// The version "go back" returns to once the chosen version changes from `old` to `new`: the one
/// just left, when it is installed; else what was kept before.
fn next_previous(old: &str, new: &str, kept: &str, installed: &[String]) -> String {
    if old != new && valid_tag(old) && installed.iter().any(|t| t == old) {
        old.to_string()
    } else {
        kept.to_string()
    }
}

/// A newer engine than the one played, from the catalog (the published one when its SHA-256 can be
/// verified, else the program's own), for the update notice. Never silent: the page asks the player.
#[tauri::command]
async fn engine_update(lang: Option<String>) -> Result<Option<catalog::Update>, String> {
    catalog::refresh().await;
    let config = read_config();
    let Some(current) = shown_tag(&config) else { return Ok(None) };
    Ok(catalog::update_for(&catalog::engines(), &installed_tags(), &current, LAUNCHER_VERSION, lang.as_deref().unwrap_or("es")))
}

/// The version a "go back" goes to: the one the page shows (`asked`, if it is installed and is not
/// the current one), else the one kept as the previous. Never one that is not installed.
fn rollback_target(asked: Option<&str>, kept: &str, current: &str, installed: &[String]) -> Result<String, String> {
    let usable = |t: &str| valid_tag(t) && t != current && installed.iter().any(|i| i == t);
    match asked.map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) if usable(t) => Ok(t.to_string()),
        _ if usable(kept) => Ok(kept.to_string()),
        _ => Err("there is no previous version to go back to".into()),
    }
}

/// Back to the version played before (kept installed, with its shader marks and the game's
/// settings, which live outside the versions). Choosing it again goes forward again. The page's
/// "play the previous one" button goes through here, so a running game is refused the same way.
#[tauri::command]
async fn rollback_engine(tag: Option<String>) -> Result<State, String> {
    refuse_while_game_runs().await?;
    let mut c = read_config();
    let installed = installed_tags();
    let current = shown_tag(&c).unwrap_or_default();
    let target = rollback_target(tag.as_deref(), &c.previous_engine, &current, &installed)?;
    c.previous_engine = next_previous(&current, &target, &c.previous_engine, &installed);
    c.selected = target;
    write_config(&c)?;
    Ok(get_state())
}

/// The folder versions go in for a folder the player picked: a drive's own path, never a network
/// path, without `..`, and inside a `VIctoryBogdy` folder (made when the picked one is not it).
fn install_dir_for(picked: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(picked.trim());
    let text = p.display().to_string();
    if !p.is_absolute() || text.starts_with(r"\\") || text.starts_with("//") || p.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err("choose a folder on a local drive".into());
    }
    let named = p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("VIctoryBogdy"));
    Ok(if named { p } else { p.join("VIctoryBogdy") })
}

/// Chooses the folder (or disk) new versions are installed in; empty goes back to the default.
/// Versions already installed stay where they are and keep working.
#[tauri::command]
async fn set_install_dir(dir: String) -> Result<State, String> {
    refuse_while_game_runs().await?;
    let mut c = read_config();
    c.install_dir = if dir.trim().is_empty() {
        String::new()
    } else {
        let target = install_dir_for(&dir)?;
        std::fs::create_dir_all(&target).map_err(|e| format!("cannot use that folder: {e}"))?;
        // A folder the launcher cannot write in would only fail in the middle of an install.
        let probe = target.join(format!(".write-test-{}", std::process::id()));
        std::fs::write(&probe, b"x").map_err(|e| format!("cannot write in that folder: {e}"))?;
        let _ = std::fs::remove_file(&probe);
        target.display().to_string()
    };
    write_config(&c)?;
    Ok(get_state())
}

/// Which stretch of card memory the start script's memory plan put this PC in. Information only:
/// the script (ENV_AMD) decides; this repeats its thresholds to say which one applied.
#[derive(Serialize)]
struct VramTierInfo {
    /// "low", "mid", "high" or "unknown".
    tier: &'static str,
    vram_mb: u64,
    /// The chosen version's script has the memory plan (`Get-BogdyVramPlan`): else it has no tiers.
    plan_in_script: bool,
    /// `VICTORY_VRAM_SAVING=0` in the launcher's environment turns the plan off.
    saving_off: bool,
}

#[tauri::command]
fn vram_tier_info() -> VramTierInfo {
    let config = read_config();
    let vram_mb = card_vram_mb(gpu_adapters());
    let script = shown_tag(&config)
        .and_then(|t| version_dir(&t).ok())
        .and_then(|d| std::fs::read_to_string(d.join("scripts").join("ENV_AMD.ps1")).ok())
        .unwrap_or_default();
    VramTierInfo {
        tier: memory::vram_tier(vram_mb),
        vram_mb,
        plan_in_script: script.contains("Get-BogdyVramPlan"),
        saving_off: std::env::var("VICTORY_VRAM_SAVING").is_ok_and(|v| v.trim() == "0"),
    }
}
/// A checked ZIP into `<root>\<tag>`: extraction, the program against its build manifest, the swap and
/// the runtime the version needs for the chosen card. The installed folder.
async fn install_checked_zip(tag: &str, root: &Path, zip_path: PathBuf, staging: PathBuf, emit: &(dyn Fn(Progress) + Send + Sync)) -> Result<PathBuf, String> {
    let tag = tag.to_string();
    let _leftovers = PartialInstall { zip: zip_path.clone(), staging: staging.clone() };
    emit(Progress { tag: tag.clone(), stage: "extract", done: 0, total: 1 });
    let final_dir = root.join(&tag);
    let zp = zip_path.clone();
    let st = staging.clone();
    tauri::async_runtime::spawn_blocking(move || extract(&zp, &st))
        .await
        .map_err(|e| e.to_string())??;
    // Keep a verified repair source outside the version, even when offline.
    if let Some(engine) = catalog::entry(&tag) {
        if providers::file_ok(&zip_path, &engine.zip_sha256) {
            let _ = std::fs::rename(&zip_path, root.join(format!("{}.zip", engine.zip_sha256)));
        }
    }
    // The executable must be the one its build manifest names.
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(staging.join("build-info.json")).map_err(|_| "the release has no build manifest")?,
    )
    .map_err(|e| e.to_string())?;
    let want = manifest.get("sha256").and_then(|v| v.as_str()).unwrap_or_default().to_ascii_lowercase();
    let got = sha256_file(&staging.join("victory-amd.exe"))?;
    if want.len() != 64 || got != want {
        let _ = std::fs::remove_dir_all(&staging);
        return Err("the executable does not match its build manifest: nothing was installed".into());
    }
    // Asked again: the game may have been started during the download.
    refuse_while_game_runs().await?;
    if final_dir.exists() {
        std::fs::remove_dir_all(&final_dir).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&staging, &final_dir).map_err(|e| e.to_string())?;
    // V2.0's ZIP lacks AMD's FSR and Microsoft's D3D12Core: fetched now from their makers. A failure
    // here is not the install's: PLAY tries again and only then says what is missing.
    ensure_pwsh().await?;
    if providers::runtime_repair_needed(&tag, &final_dir) {
        emit(Progress { tag: tag.clone(), stage: "extract", done: 0, total: 1 });
        let result = providers::install_runtime(&client()?, &tag, &final_dir).await;
        if providers::is_v22_or_later(&tag) {
            result?;
        }
    }
    Ok(final_dir)
}

/// The leftovers of an install that did not finish, removed when the install returns.
struct PartialInstall {
    zip: PathBuf,
    staging: PathBuf,
}

impl Drop for PartialInstall {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.zip);
        let _ = std::fs::remove_dir_all(&self.staging);
    }
}

/// Installing or removing a version deletes its folder: with `victory-amd.exe` running (the game or
/// a preparation) Windows locks it and the delete stops halfway, leaving a broken version. The same
/// check as [`cleanup_delete`]'s.
fn game_blocks_versions() -> Result<(), String> {
    if prepare::running() || prepare::game_running() {
        return Err("close the game (or wait for the preparation) before installing or removing a version".into());
    }
    Ok(())
}

async fn refuse_while_game_runs() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(game_blocks_versions).await.map_err(|e| e.to_string())?
}

/// A preparation the launcher started on its own after a download (see [`start_background_prepare`]).
static BACKGROUND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What a background preparation is for: a version that makes its own pipelines, with a list
/// from earlier starts (the previous version's) not yet made for this program in its start mode.
fn background_job(tag: &str) -> Option<(PathBuf, String)> {
    let (dir, script) = start_script(tag).ok()?;
    if !self_contained(tag, &dir, &script) {
        return None;
    }
    let config = read_config();
    let mode = start_mode(&config, &script);
    engine_prepare_needed(&config, &dir, &mode).then_some((dir, mode))
}

/// Right after a new version is downloaded: its pipelines made in the background from the list
/// earlier versions left ("bg-prepare-progress" events). Cancelled by Play ([`stop_background`]).
fn start_background_prepare(app: AppHandle, tag: String) {
    if prepare::running() || prepare::game_running() {
        return;
    }
    std::thread::spawn(move || {
        let Some((dir, mode)) = background_job(&tag) else { return };
        let Ok(logs) = runtime_logs_dir() else { return };
        if BACKGROUND.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let emit = |p| drop(app.emit("bg-prepare-progress", p));
        if controls::engine_takes(&tag) {
            ensure_shared_bindings();
        }
        let (env, mark) = prepare_identity(&read_config(), &dir, &mode);
        let result = engineprep::run(&tag, &dir, &mode, &logs, &env, &emit);
        if result.is_ok() {
            if let (Ok(cache), Some(sha)) = (engine_cache_dir(), engineprep::sha256_of(&dir.join("victory-amd.exe"))) {
                let _ = engineprep::mark(&cache, &sha, &mark, now_secs());
            }
        }
        BACKGROUND.store(false, std::sync::atomic::Ordering::SeqCst);
        let _ = app.emit("bg-prepare-end", result.err().map(|f| f.why));
    });
}

/// Stops a background preparation and waits (up to 15 s) for it to leave, so a start is never held.
fn stop_background() {
    if !BACKGROUND.load(std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    prepare::cancel();
    for _ in 0..60 {
        if !BACKGROUND.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

#[tauri::command]
async fn stop_background_prepare() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(stop_background).await.map_err(|e| e.to_string())
}

/// Extracts every entry under `to`; a name that would leave the folder is refused.
fn extract(zip_path: &Path, to: &Path) -> Result<(), String> {
    if to.exists() {
        std::fs::remove_dir_all(to).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    let f = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    // A V2.2 package has ~420 entries; 4096 keeps headroom and still refuses a zip bomb of names.
    if archive.len() > 4096 {
        return Err("unexpected archive".into());
    }
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else {
            return Err("unsafe path in the archive".into());
        };
        let out = to.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(p) = out.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut w).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn uninstall_release(tag: String) -> Result<State, String> {
    if !valid_tag(&tag) {
        return Err("invalid version".into());
    }
    game_blocks_versions()?;
    let dir = version_dir(&tag)?;
    if dir.is_dir() {
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
    }
    Ok(get_state())
}

/// A start right after the launcher's own preparation does not prepare again
/// (a ray tracing start's second preparation comes at the next start, after a run recorded its pipelines).
fn prepared_by_launcher((mut args, rt_prepare): (Vec<String>, bool), prepared: bool) -> (Vec<String>, bool) {
    if !prepared {
        return (args, rt_prepare);
    }
    if !args.iter().any(|a| a == "-SkipPreparation") {
        args.insert(0, "-SkipPreparation".to_string());
    }
    (args, false)
}

/// The mode a start runs in, as the preparation markers and the history name it:
/// the comparison set it starts with, or "normal".
fn start_mode(config: &Config, script_text: &str) -> String {
    let sets = experiments_of(script_text);
    if config.ray_tracing && sets.iter().any(|s| s == RT_SET) {
        RT_SET.to_string()
    } else if !config.experiment.is_empty() && sets.contains(&config.experiment) {
        config.experiment.clone()
    } else {
        "normal".to_string()
    }
}

fn runtime_logs_dir() -> Result<PathBuf, String> {
    Ok(local_app_data()?.join("VIctoryBogdy").join("amd-preload-v1").join("logs"))
}

fn history_file() -> Result<PathBuf, String> {
    Ok(launcher_dir()?.join("history.json"))
}

fn read_history() -> Vec<perf::Session> {
    history_file().ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The newest runtime log written since `since` (its tracing file or the stdout file next to it,
/// whichever holds more frame-time windows), summarized.
fn newest_summary(since: std::time::SystemTime) -> Option<perf::Summary> {
    Some(summary_of_log(&newest_log_since(&runtime_logs_dir().ok()?, since)?))
}

/// The newest runtime log of `logs` written since `since`.
fn newest_log_since(logs: &Path, since: std::time::SystemTime) -> Option<PathBuf> {
    std::fs::read_dir(logs)
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with("-runtime.log"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|(m, _)| *m >= since)
        .max_by_key(|(m, _)| *m)
        .map(|(_, p)| p)
}

/// A start that ended with an error before it played: what the page shows (the console the
/// start had closes with it, and its words with it).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct StartFailure {
    tag: String,
    code: Option<i32>,
    /// "dll", "olddll", "cpu", "crash", "memory", "internal", "error" or "other" (the page words it).
    why: &'static str,
    /// The end of what the start wrote: its script's errors, the log, the console's copy.
    parts: Vec<TailPart>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct TailPart {
    /// "script", "log" or "console".
    source: &'static str,
    lines: Vec<String>,
}

/// A start that ran for less than this and ended with an error code is shown as failed even
/// if it drew a few frames.
const EARLY_EXIT: std::time::Duration = std::time::Duration::from_secs(60);
/// Lines of each file shown, and how much of its end is read.
const TAIL_LINES: usize = 30;
const TAIL_BYTES: u64 = 64 << 10;

/// Whether a start that ended with `code` after `elapsed` failed before the game was played.
fn failed_early(code: Option<i32>, elapsed: std::time::Duration, played: bool) -> bool {
    code != Some(0) && (!played || elapsed < EARLY_EXIT)
}

/// What an exit code says, as a word the page translates.
fn exit_why(code: Option<i32>) -> &'static str {
    match code.map(|c| c as u32) {
        Some(0xC000_0135) => "dll",
        Some(0xC000_0139) => "olddll",
        Some(0xC000_001D) => "cpu",
        Some(0xC000_0005) => "crash",
        Some(0xC000_0017 | 0xC000_012D) => "memory",
        Some(0xC000_0409) => "internal",
        Some(1 | 101) => "error",
        // V2.8: a Radeon is there but without AMD's driver (also a Ryzen iGPU on "Basic Display").
        Some(22) => "nodriver",
        // V2.8: the PC has no AMD card (the engine's own AMD-only refusal), on Windows and Linux.
        Some(25) => "notamd",
        // V2.7 on: a processor without x86-64-v3 (the start scripts' own check, code 30).
        Some(30) => "cpu",
        // V2.8: the start scripts of two versions in one folder (PLAY_AMD.ps1 / linux/play.sh).
        Some(32) => "mixed",
        _ => "other",
    }
}

#[test]
fn should_explain_the_v28_exit_codes() {
    assert_eq!(exit_why(Some(25)), "notamd");
    assert_eq!(exit_why(Some(22)), "nodriver");
    assert_eq!(exit_why(Some(32)), "mixed");
    assert_eq!(exit_why(Some(30)), "cpu");
    // What was there stays as it was.
    assert_eq!(exit_why(Some(0xC000_0005_u32 as i32)), "crash");
    assert_eq!(exit_why(Some(1)), "error");
    assert_eq!(exit_why(Some(26)), "other");
    assert_eq!(exit_why(None), "other");
    // An early exit with either code is a failed start (the failure screen says why).
    assert!(failed_early(Some(25), std::time::Duration::from_secs(2), false));
    assert!(failed_early(Some(32), std::time::Duration::from_secs(1), false));
}

/// The last `n` lines of `text` that say something, without the console's colour codes, each
/// at most 400 characters.
fn tail_lines(text: &str, n: usize) -> Vec<String> {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for x in chars.by_ref() {
                    if x.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if c == '\r' || (c.is_control() && c != '\n' && c != '\t') {
            continue;
        }
        plain.push(c);
    }
    let lines: Vec<String> = plain.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).map(|l| l.chars().take(400).collect()).collect();
    let skip = lines.len().saturating_sub(n);
    lines.into_iter().skip(skip).collect()
}

/// The end of a file (at most [`TAIL_BYTES`]), as lines.
fn file_tail(path: &Path) -> Vec<String> {
    use std::io::{Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() };
    let len = f.metadata().map_or(0, |m| m.len());
    let from = len.saturating_sub(TAIL_BYTES);
    if f.seek(SeekFrom::Start(from)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if f.take(TAIL_BYTES).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    // A cut line at the start is dropped.
    let text = if from > 0 { text.split_once('\n').map_or("", |(_, rest)| rest) } else { &text };
    tail_lines(text, TAIL_LINES)
}

/// What a failed start left: its script's error file and the newest runtime log since `since`
/// with its console copy, the files that hold anything.
fn failure_parts(script_err: Option<&Path>, logs: &Path, since: std::time::SystemTime) -> Vec<TailPart> {
    let mut parts = Vec::new();
    if let Some(p) = script_err {
        parts.push(TailPart { source: "script", lines: file_tail(p) });
    }
    if let Some(log) = newest_log_since(logs, since) {
        let mut console = log.clone().into_os_string();
        console.push(".stdout.log");
        parts.push(TailPart { source: "log", lines: file_tail(&log) });
        parts.push(TailPart { source: "console", lines: file_tail(Path::new(&console)) });
    }
    parts.retain(|p| !p.lines.is_empty());
    parts
}

/// A runtime log summarized, streamed: its tracing file or the console's copy next to it
/// (`<log>.stdout.log`), whichever holds more frame-time windows.
fn summary_of_log(log: &Path) -> perf::Summary {
    let mut stdout = log.to_path_buf().into_os_string();
    stdout.push(".stdout.log");
    [log.to_path_buf(), PathBuf::from(stdout)].iter().filter_map(|p| perf::summarize_file(p).ok()).max_by_key(|s| s.windows).unwrap_or_default()
}

/// One run of the game, as its runtime log tells it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RunInfo {
    /// When the log was last written (seconds since 1970): the end of the run.
    when: u64,
    bytes: u64,
    /// The picture and the comparison set it started with (the start's own note beside the log); empty: not known.
    picture: String,
    mode: String,
    summary: perf::Summary,
}

/// The newest run and the one to compare it with.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct LastRun {
    last: Option<RunInfo>,
    /// The newest earlier run that was played at all (starts that never drew the game are passed over).
    previous: Option<RunInfo>,
    delta: Option<perf::Delta>,
    /// Both ran with the same picture and set: only then is the comparison a fair one.
    same_settings: bool,
}

/// Earlier logs looked at to find a played run to compare with.
const PREVIOUS_TRIED: usize = 8;

/// A word of the start's note, kept only if it is a plain one.
fn plain_word(v: Option<&serde_json::Value>) -> String {
    v.and_then(|v| v.as_str()).filter(|s| s.len() <= 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))).unwrap_or_default().to_string()
}

fn run_info(log: &Path) -> Option<RunInfo> {
    let meta = std::fs::metadata(log).ok()?;
    let mut note = log.to_path_buf().into_os_string();
    note.push(".launch.json");
    let note = PathBuf::from(note);
    // The start's own note (`PLAY_AMD.ps1` writes it): a small file, or it is not read.
    let launch: serde_json::Value = std::fs::metadata(&note)
        .ok()
        .filter(|m| m.len() <= 256 << 10)
        .and_then(|_| std::fs::read(&note).ok())
        .and_then(|b| serde_json::from_slice(b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&b)).ok())
        .unwrap_or_default();
    let set = plain_word(launch.get("Experiment"));
    Some(RunInfo {
        when: meta.modified().ok().and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()),
        bytes: meta.len(),
        picture: plain_word(launch.get("Picture")),
        mode: if set.is_empty() || set == "none" { "normal".into() } else { set },
        summary: summary_of_log(log),
    })
}

/// Reads the newest runtime log of `logs` and the played one before it. Blocking (the logs
/// are streamed, tens of megabytes each): call it off the UI thread.
fn last_runs(logs: &Path) -> LastRun {
    let mut all: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with("-runtime.log"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    all.sort_by(|a, b| b.cmp(a));
    let mut paths = all.into_iter().map(|(_, p)| p);
    let Some(last) = paths.next().and_then(|p| run_info(&p)) else { return LastRun::default() };
    let previous = paths.take(PREVIOUS_TRIED).filter_map(|p| run_info(&p)).find(|r| r.summary.windows > 0);
    let delta = previous.as_ref().filter(|_| last.summary.windows > 0).map(|p| perf::delta(&last.summary, &p.summary));
    let same_settings = previous.as_ref().is_some_and(|p| p.picture == last.picture && p.mode == last.mode);
    LastRun { last: Some(last), previous, delta, same_settings }
}

/// The last run's FPS screen: session length, real FPS, its breakdown, errors, and the run before.
#[tauri::command]
async fn last_run() -> Result<LastRun, String> {
    let logs = runtime_logs_dir()?;
    tauri::async_runtime::spawn_blocking(move || last_runs(&logs)).await.map_err(|e| e.to_string())
}

/// Summarizes the start that just ended and keeps it in the history (when it played at all).
fn finish_session(tag: &str, mode: &str, picture: &str, started: std::time::SystemTime) -> perf::Session {
    // The log's modification time can be a little before the process's own start time is noted.
    let since = started.checked_sub(std::time::Duration::from_secs(5)).unwrap_or(started);
    let session = perf::Session { tag: tag.into(), mode: mode.into(), picture: picture.into(), when: now_secs(), summary: newest_summary(since).unwrap_or_default() };
    if session.summary.windows > 0 {
        let mut h = read_history();
        h.push(session.clone());
        let skip = h.len().saturating_sub(perf::HISTORY_MAX);
        let h: Vec<_> = h.into_iter().skip(skip).collect();
        if let Ok(p) = history_file() {
            let _ = serde_json::to_string_pretty(&h).map(|t| write_atomic(&p, t.as_bytes()));
        }
    }
    session
}

#[tauri::command]
fn history() -> Vec<perf::Session> {
    read_history()
}

#[tauri::command]
fn compare_versions() -> Vec<perf::CompareRow> {
    perf::compare(&read_history())
}

#[derive(Serialize)]
pub struct Analysis {
    pc: advice::PcInfo,
    recommendation: advice::Recommendation,
    checks: Vec<advice::Check>,
}

fn pc_file() -> Result<PathBuf, String> {
    Ok(launcher_dir()?.join("pc.json"))
}

/// Reads the PC (DXGI, D3D12, registry...), recommends and checks. Local only.
#[tauri::command]
async fn analyse_pc() -> Result<Analysis, String> {
    let pc = tauri::async_runtime::spawn_blocking(pcinfo::read).await.map_err(|e| e.to_string())?;
    let c = read_config();
    // A version that carries its own tables (or none installed yet) has nothing to check here.
    let tables_ok = (shown_self_contained(&c) == Some(false)).then(|| tables_path(&c).is_some_and(|p| tables_file_valid(&p)));
    if let Ok(p) = pc_file() {
        let _ = serde_json::to_string_pretty(&pc).map(|t| write_atomic(&p, t.as_bytes()));
    }
    Ok(Analysis { recommendation: advice::recommend(&pc), checks: advice::system_check(&pc, tables_ok), pc })
}

/// Applies the recommended preset for this PC: only F10 menu keys, only those the chosen
/// version takes ([`advice::preset_for`]), and the texture room. Ray tracing stays as it is.
#[tauri::command]
async fn apply_recommendation() -> Result<State, String> {
    // V1.7/V1.8 read neither the F10 keys from the settings file nor the texture room: the preset
    // would change nothing, so say so instead of reporting it as applied.
    if shown_facts(&read_config()).is_some_and(|f| f.settings_in_game) {
        return Err(IN_GAME_MENU_ONLY.into());
    }
    let pc = tauri::async_runtime::spawn_blocking(pcinfo::read).await.map_err(|e| e.to_string())?;
    let rec = advice::recommend(&pc);
    write_settings(&advice::preset_for(&rec, &shown_table()))?;
    let mut c = read_config();
    c.texture_room = rec.texture_room.clamp(50, 97);
    write_config(&c)?;
    Ok(get_state())
}

/// Low / Medium / High as they would be on this PC and card, with the recommended one marked.
#[tauri::command]
async fn preset_levels() -> Result<Vec<levels::Level>, String> {
    let pc = tauri::async_runtime::spawn_blocking(pcinfo::read).await.map_err(|e| e.to_string())?;
    let config = read_config();
    let (card, clean_shadows) = (f10_card(), !config.clean_local_shadows_off);
    Ok(levels::LEVELS.iter().filter_map(|l| levels::level(l, &pc, card, clean_shadows)).collect())
}

/// Puts the level the player pressed on the Play page's choices ([`levels`]); nothing else.
#[tauri::command]
async fn apply_level(level: String) -> Result<State, String> {
    if !shown_facts(&read_config()).is_some_and(|f| f.f10) {
        return Err("the chosen version does not take these levels / la versión elegida no admite estos niveles".into());
    }
    let pc = tauri::async_runtime::spawn_blocking(pcinfo::read).await.map_err(|e| e.to_string())?;
    let mut c = read_config();
    let level = levels::level(&level, &pc, f10_card(), !c.clean_local_shadows_off).ok_or("unknown level")?;
    put_level(&mut c, &level);
    write_config(&c)?;
    Ok(get_state())
}

fn put_level(c: &mut Config, level: &levels::Level) {
    c.own_picture = level.picture.into();
    c.quality = String::new();
    c.ray_tracing = level.ray_tracing;
    c.rt_chosen = true;
    c.f10 = levels::choices(&c.f10, level);
}

/// The checks shown before PLAY for the chosen version (`tag` may be empty): see [`preplay`].
#[tauri::command]
async fn preplay_checks(tag: String) -> Result<Vec<preplay::Check>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let c = read_config();
        let private = local_app_data().ok().map(|l| l.join("VIctoryBogdy"));
        // The caches' own folder when it exists, else the drive it will be made on.
        let cache_drive = private.as_ref().map(|p| p.join("amd-preload-v1")).filter(|p| p.is_dir()).or_else(|| local_app_data().ok());
        let memory = pcinfo::memory_now();
        let found = start_script(&tag).ok();
        let own = found.as_ref().is_some_and(|(dir, script)| self_contained(&tag, dir, script));
        let prepare_first = own && found.as_ref().is_some_and(|(dir, script)| engine_prepare_needed(&c, dir, &start_mode(&c, script)));
        let prepared = match &found {
            // Made in the game at the first start, and kept: the pipelines' file says whether that start has been.
            // A new program with pipelines listed by earlier starts waits for its own preparation.
            Some(_) if own => Some(engine_cache_dir().is_ok_and(|d| cachestate::read_engine(&d).library_bytes > 0) && !prepare_first),
            Some((dir, script)) => Some(prepare::is_prepared(dir, &start_mode(&c, script))),
            None => None,
        };
        let system32 = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32"));
        let missing_dlls = found.as_ref().filter(|_| own).map(|(dir, _)| preplay::missing_dlls(dir, system32.as_deref()));
        preplay::checks(&preplay::Facts {
            pipelines_in_game: own,
            missing_dlls,
            prepare_first,
            game_running: prepare::game_running(),
            game_folder_ok: game_ok(&c.game_dir),
            game_files: game_ok(&c.game_dir).then(|| preplay::GameFiles::read(Path::new(&c.game_dir))),
            free_disk_gb: cache_drive.and_then(|p| pcinfo::free_gb(&p)),
            free_ram_mb: memory.map(|m| m.0),
            commit_free_mb: memory.map(|m| m.1),
            prepared,
            driver: pcinfo::driver_present(),
            gpu: pcinfo::gpu_support().and_then(|g| preplay::gpu_supported(&g.name, g.vendor, g.mesh_shaders)),
        })
    })
    .await
    .map_err(|e| e.to_string())
}

/// Values that would identify the player, hidden from any report.
fn private_values() -> Vec<String> {
    let mut out: Vec<String> = ["USERPROFILE", "LOCALAPPDATA", "APPDATA", "TEMP", "USERNAME", "COMPUTERNAME", "USERDOMAIN", "LOGONSERVER", "ONEDRIVE"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .collect();
    let c = read_config();
    out.extend([c.game_dir, c.tables_path].into_iter().filter(|s| !s.is_empty()));
    out
}

fn build_report() -> String {
    let c = read_config();
    let history = read_history();
    let pc: Option<advice::PcInfo> = pc_file().ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok());
    let settings = read_settings();
    let tag = history.last().map_or(c.selected.as_str(), |s| s.tag.as_str());
    let built = version_dir(tag).ok().filter(|_| valid_tag(tag)).and_then(|d| built_for(&d));
    perf::report(
        &perf::ReportInput {
            launcher: LAUNCHER_VERSION,
            selected: &c.selected,
            build: built.as_deref().unwrap_or("-"),
            session: history.last(),
            pc: pc.as_ref(),
            settings: &settings,
            texture_room: c.texture_room,
        },
        &private_values(),
    )
}

/// The sanitized performance report (shown and copied by the page; never sent).
#[tauri::command]
fn perf_report() -> String {
    build_report()
}

/// "Create report": one ZIP on this PC with the logs, the last exits, the launcher's and the
/// game menu's settings and the PC's facts, every text redacted ([`redact`]). Nothing is sent
/// anywhere. Its path.
#[tauri::command]
async fn create_report(app: AppHandle) -> Result<String, String> {
    let (path, _) = tauri::async_runtime::spawn_blocking(|| make_report(false)).await.map_err(|e| e.to_string())??;
    use tauri_plugin_opener::OpenerExt;
    let _ = app.opener().reveal_item_in_dir(&path);
    Ok(path.display().to_string())
}

fn reports_folder() -> Result<PathBuf, String> {
    storage::default_backups().and_then(|d| d.parent().map(|p| p.join("BY BOGDY Reports"))).ok_or_else(|| "no Documents folder".to_string())
}

/// The engine's own crash files: `crashes.log` and the small `crash.dmp` beside it.
fn engine_crash_files() -> Result<(PathBuf, PathBuf), String> {
    let dir = storage::title_dir(&private_dir()?);
    Ok((dir.join("crashes.log"), dir.join("crash.dmp")))
}

/// The ZIP of the report; the engine's dump goes in only when `include_dump` (the player's box).
fn make_report(include_dump: bool) -> Result<(PathBuf, report::DumpState), String> {
    let folder = reports_folder()?;
    let private = private_dir()?;
    let pc = pcinfo::read();
    if let Ok(p) = pc_file() {
        let _ = serde_json::to_string_pretty(&pc).map(|t| write_atomic(&p, t.as_bytes()));
    }
    let (crash_log, crash_dump) = engine_crash_files()?;
    let parts = report::Parts {
        summary: build_report(),
        pc: serde_json::to_string_pretty(&pc).unwrap_or_default(),
        config: config_for_report(&read_config()),
        logs_dir: runtime_logs_dir()?,
        files: vec![
            ("start-errors.txt".into(), script_err_file()?),
            ("settings/amd-settings.txt".into(), settings_file()?),
            ("settings/settings.ini".into(), storage::title_dir(&private).join("settings.ini")),
            ("engine/crashes.log".into(), crash_log),
        ],
        dump: include_dump.then_some(crash_dump),
    };
    report::write_with_dump(&folder, &parts, &private_values(), now_secs())
}

/// What the report dialog shows before anything is made.
#[derive(Serialize)]
struct ReportPreview {
    /// A short reason read from the engine's `crashes.log` ("" when there is none).
    reason: String,
    has_log: bool,
    has_dump: bool,
    dump_bytes: u64,
    /// The most a dump may weigh to go in.
    dump_limit: u64,
}

#[tauri::command]
fn report_preview() -> ReportPreview {
    let (log, dump) = engine_crash_files().unwrap_or_default();
    let crash = report::end_of(&log).and_then(|t| issue::last_crash(&t));
    let dump_bytes = std::fs::symlink_metadata(&dump).ok().filter(|m| m.is_file()).map_or(0, |m| m.len());
    ReportPreview {
        reason: crash.map(|c| perf::sanitize(&c.reason, &private_values())).unwrap_or_default(),
        has_log: log.is_file(),
        has_dump: dump_bytes > 0,
        dump_bytes,
        dump_limit: report::DUMP_MAX,
    }
}

/// A report that was made: where it is, how big, and what became of the dump.
#[derive(Serialize)]
struct ReportMade {
    path: String,
    name: String,
    bytes: u64,
    /// "not_asked", "included", "missing", "too_big" or "personal" ([`report::DumpState::code`]).
    dump: &'static str,
}

/// Step 1 of the guided report: the ZIP, with the engine's dump only if `include_dump`.
#[tauri::command]
async fn report_make(include_dump: bool) -> Result<ReportMade, String> {
    let (path, state) = tauri::async_runtime::spawn_blocking(move || make_report(include_dump)).await.map_err(|e| e.to_string())??;
    Ok(ReportMade {
        bytes: std::fs::metadata(&path).map_or(0, |m| m.len()),
        name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        path: path.display().to_string(),
        dump: state.code(),
    })
}

/// The full path of a report the launcher made (for "Copy path"); only its own report names.
#[tauri::command]
fn report_path(name: String) -> Result<String, String> {
    if !issue::valid_report_name(&name) {
        return Err("not a report of this launcher".into());
    }
    Ok(reports_folder()?.join(name).display().to_string())
}

/// Opens the reports folder, with the report selected when there is one.
#[tauri::command]
fn open_report_folder(app: AppHandle, name: Option<String>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let folder = reports_folder()?;
    if let Some(file) = name.filter(|n| issue::valid_report_name(n)).map(|n| folder.join(n)).filter(|f| f.is_file()) {
        return app.opener().reveal_item_in_dir(file).map_err(|e| e.to_string());
    }
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    app.opener().open_path(folder.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// The launcher's config as a report holds it: no folders, no profile names.
fn config_for_report(c: &Config) -> String {
    let Ok(mut v) = serde_json::to_value(c) else { return String::new() };
    if let Some(o) = v.as_object_mut() {
        for key in ["game_dir", "tables_path"] {
            let set = o.get(key).and_then(|v| v.as_str()).is_some_and(|s| !s.is_empty());
            o.insert(key.into(), if set { "<set>".into() } else { "".into() });
        }
        o.insert("profiles".into(), c.profiles.len().into());
    }
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// The repository's new-issue page with the performance template and the report prefilled;
/// the player reads it and submits it, or not.
fn issue_url(report: &str) -> Result<String, String> {
    let title = report.lines().nth(1).map(|l| l.trim_start_matches("- ").to_string()).unwrap_or_default();
    let url = reqwest::Url::parse_with_params(
        &format!("{WEB}/issues/new"),
        &[("title", format!("[perf] {title}").as_str()), ("body", report)],
    )
    .map_err(|e| e.to_string())?;
    if url.as_str().len() > 8000 {
        return Err("the report is too long for a link".into());
    }
    Ok(url.into())
}

#[tauri::command]
fn open_issue(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = issue_url(&build_report())?;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// The facts a `[crash]` / `[bug]` issue carries: versions, card and driver, the memory stretch
/// the engine applied, the profile and the picture choices. Read from files; not yet cleaned.
fn issue_facts() -> issue::Facts {
    let c = read_config();
    let history = read_history();
    let pc: Option<advice::PcInfo> = pc_file().ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok());
    let settings = read_settings();
    let engine = history.last().map_or(c.selected.clone(), |s| s.tag.clone());
    let build = version_dir(&engine).ok().filter(|_| valid_tag(&engine)).and_then(|d| built_for(&d)).unwrap_or_default();
    let get = |k: &str| settings.get(k).cloned().unwrap_or_default();
    let tier = vram_tier_info();
    let fsr = [get("VICTORY_MENU_FSR_QUALITY"), get("VICTORY_FSR_VERSION")].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" v");
    issue::Facts {
        launcher: LAUNCHER_VERSION.to_string(),
        build,
        gpu: pc.as_ref().map(|p| p.gpu.clone()).unwrap_or_default(),
        driver: pc.as_ref().map(|p| p.driver.clone()).unwrap_or_default(),
        vram_mb: pc.as_ref().map_or(tier.vram_mb, |p| p.vram_mb),
        vram_tier: if tier.tier == "na" { String::new() } else { tier.tier.to_string() },
        profile: String::new(),
        picture: history.last().map_or_else(|| get("VICTORY_MENU_PICTURE"), |s| s.picture.clone()),
        upscaler: fsr,
        framegen: get("VICTORY_MENU_FRAMEGEN"),
        quality: c.quality.clone(),
        engine,
    }
}

/// The new-issue link for `kind` ("perf", "crash" or "bug"): the summary written in, to be read
/// and sent by the player with his own account on the project web. `zip` is the name of the report he made
/// (named in the text so he knows what to attach); `note` is what he typed.
fn issue_link(kind: &str, note: &str, zip: Option<&str>) -> Result<String, String> {
    let kind = issue::Kind::parse(kind).ok_or("unknown kind of issue")?;
    let zip = zip.filter(|z| issue::valid_report_name(z));
    if kind == issue::Kind::Perf {
        let extra = zip.map(|z| format!("\n- Informe adjunto / Attached report: {z}\n")).unwrap_or_default();
        return issue_url(&format!("{}{extra}", build_report()));
    }
    let secrets = private_values();
    let clean = |s: &str| perf::sanitize(s, &secrets);
    let crash = engine_crash_files().ok().and_then(|(log, _)| report::end_of(&log)).and_then(|t| issue::last_crash(&t));
    let sections = issue::sections(kind, &issue_facts(), crash.as_ref(), note, zip, &clean);
    let reason = match (&crash, note.trim()) {
        (Some(c), _) => clean(&c.reason),
        (None, n) if !n.is_empty() => clean(n),
        _ => String::new(),
    };
    issue::url(WEB, kind, &reason, &sections)
}

#[tauri::command]
fn open_issue_kind(app: AppHandle, kind: String, note: Option<String>, zip: Option<String>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = issue_link(&kind, note.as_deref().unwrap_or(""), zip.as_deref())?;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct PrepareStatus {
    mode: String,
    prepared: bool,
}

/// Read the capability declarations the installed script actually imports.
/// Keep PLAY first so argument detection uses its parameter block.
fn start_source(dir: &Path) -> std::io::Result<String> {
    let scripts = dir.join("scripts");
    let mut text = std::fs::read_to_string(scripts.join("PLAY_AMD.ps1"))?;
    if text.contains("ENV_AMD.ps1") {
        if let Ok(shared) = std::fs::read_to_string(scripts.join("ENV_AMD.ps1")) {
            text.push('\n');
            text.push_str(&shared);
        }
    }
    Ok(text)
}

fn start_script(tag: &str) -> Result<(PathBuf, String), String> {
    if !valid_tag(tag) {
        return Err("invalid version".into());
    }
    let dir = version_dir(tag)?;
    let text = start_source(&dir).map_err(|_| "this version is not installed")?;
    Ok((dir, text))
}

/// Whether the version was prepared by the launcher for the mode it would start in now.
#[tauri::command(async)]
fn prepare_status(tag: String) -> Result<PrepareStatus, String> {
    let (dir, script) = start_script(&tag)?;
    let mode = start_mode(&read_config(), &script);
    // A version that makes its pipelines in the game is prepared by its own script, when it has one
    // and the game has listed pipelines already; else it starts directly.
    let prepared = if self_contained(&tag, &dir, &script) { !engine_prepare_needed(&read_config(), &dir, &mode) } else { prepare::is_prepared(&dir, &mode) };
    Ok(PrepareStatus { prepared, mode })
}

/// What is kept of the shaders and pipelines, for the Play page.
#[derive(Serialize)]
pub struct CacheReport {
    #[serde(flatten)]
    state: cachestate::CacheState,
    /// Whether the launcher prepared the chosen version for the mode it would start in, and when.
    prepared: bool,
    prepared_when: u64,
    mode: String,
    /// The version makes its pipelines in the game at its first start (beta.23 on): the
    /// state is that cache's.
    in_game: bool,
}

/// Reads the cache's state (nothing is written): the newest finished preparation's own
/// numbers, the pipeline library's file and the launcher's marker for `tag` (may be empty).
#[tauri::command]
async fn cache_state(tag: String) -> Result<CacheReport, String> {
    if let Ok((dir, script)) = start_script(&tag) {
        if self_contained(&tag, &dir, &script) {
            let cache = engine_cache_dir()?;
            let config = read_config();
            let mode = start_mode(&config, &script);
            let (state, waiting) = {
                let mode = mode.clone();
                tauri::async_runtime::spawn_blocking(move || (cachestate::read_engine(&cache), engine_prepare_needed(&config, &dir, &mode)))
                    .await
                    .map_err(|e| e.to_string())?
            };
            let made = state.library_bytes > 0 && !waiting;
            return Ok(CacheReport { prepared: made, prepared_when: state.library_when, mode, in_game: true, state });
        }
    }
    let home = local_app_data()?.join("VIctoryBogdy").join("amd-preload-v1");
    let state = tauri::async_runtime::spawn_blocking(move || cachestate::read(&home)).await.map_err(|e| e.to_string())?;
    let (mode, when) = match start_script(&tag) {
        Ok((dir, script)) => {
            let mode = start_mode(&read_config(), &script);
            let when = prepare::prepared_when(&dir, &mode);
            (mode, when)
        }
        Err(_) => (String::new(), None),
    };
    Ok(CacheReport { state, prepared: when.is_some(), prepared_when: when.unwrap_or(0), mode, in_game: false })
}

/// Prepares the version for the mode it would start in now ("prepare-progress" events).
#[tauri::command]
async fn prepare_version(app: AppHandle, tag: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(stop_background).await.map_err(|e| e.to_string())?;
    repair_runtime(tag.clone()).await?;
    let (dir, script) = start_script(&tag)?;
    if self_contained(&tag, &dir, &script) {
        // The package's own preparation (engineprep): "prepare-failed" with the end of its logs when it fails.
        let mode = start_mode(&read_config(), &script);
        let logs = runtime_logs_dir()?;
        return tauri::async_runtime::spawn_blocking(move || {
            let emit = |p| drop(app.emit("prepare-progress", p));
            if controls::engine_takes(&tag) {
                ensure_shared_bindings();
            }
            migrate_game_settings(&tag)?;
            let (env, mark) = prepare_identity(&read_config(), &dir, &mode);
            match engineprep::run(&tag, &dir, &mode, &logs, &env, &emit) {
                Ok(()) => {
                    // Marked where the script left the cache (it renames the engine's earlier one).
                    let cache = engine_cache_dir()?;
                    let sha = engineprep::sha256_of(&dir.join("victory-amd.exe")).ok_or("this version is not installed")?;
                    engineprep::mark(&cache, &sha, &mark, now_secs())
                }
                Err(f) if f.why == prepare::CANCELLED => Err(f.why),
                Err(f) => {
                    let why = f.why.clone();
                    let _ = app.emit("prepare-failed", f);
                    Err(why)
                }
            }
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    let c = read_config();
    if !game_ok(&c.game_dir) {
        return Err("choose the folder that holds game_scarlett_master.exe first".into());
    }
    let mode = start_mode(&c, &script);
    let switches = prepare::run_switches(&script, &mode).ok_or("this version's script does not name that set")?;
    let game = PathBuf::from(c.game_dir);
    tauri::async_runtime::spawn_blocking(move || prepare::run(&tag, &dir, &game, &mode, &switches, &|p| drop(app.emit("prepare-progress", p))))
        .await
        .map_err(|e| e.to_string())?
}

/// Stops the running preparation (what it finished is kept).
#[tauri::command]
fn cancel_prepare() {
    prepare::cancel();
}

fn save_places() -> Result<saves::Places, String> {
    Ok(saves::places(&local_app_data()?.join("VIctoryBogdy")))
}

#[tauri::command]
fn list_saves() -> Result<saves::Saves, String> {
    Ok(saves::list(&save_places()?))
}

/// One change of the saved games (`saves`): never while the game runs. The page asks the player first.
#[tauri::command]
async fn change_saves(action: String, id: String) -> Result<saves::Saves, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if prepare::game_running() {
            return Err("close the game before changing the saved games".to_string());
        }
        let p = save_places()?;
        match action.as_str() {
            "keep" => drop(saves::keep(&p, &id, false)?.ok_or("there are no saved games yet")?),
            "restore" => saves::restore(&p, &id)?,
            "start-over" => saves::start_over(&p)?,
            "delete-slot" => saves::delete_slot(&p, &id)?,
            "delete-copy" => saves::delete_copy(&p, &id)?,
            _ => return Err("unknown action".into()),
        }
        Ok(saves::list(&p))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Brings saved games from a folder or a `.zip` the player chose into the copies (`saves::import`):
/// the game's own saves are not touched. The list and the new copy's id.
#[tauri::command]
async fn import_saves(path: String) -> Result<(saves::Saves, String), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = save_places()?;
        let id = saves::import(&p, std::path::Path::new(&path))?;
        Ok((saves::list(&p), id))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Something the launcher itself put on the disk that can go.
#[derive(Serialize, Debug, PartialEq)]
pub struct CleanItem {
    id: String,
    /// "version", "partial", "logs", "marks".
    kind: &'static str,
    label: String,
    bytes: u64,
}

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else { return 0 };
    entries
        .flatten()
        .filter_map(|e| Some((e.file_type().ok()?, e)))
        .map(|(t, e)| if t.is_dir() && !t.is_symlink() { dir_size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) })
        .sum()
}

pub const OLD_LOG_DAYS: u64 = 30;

/// Runtime and preparation logs older than 30 days (files only, never folders or caches).
fn old_logs(logs: &Path, now: std::time::SystemTime) -> Vec<(PathBuf, u64)> {
    let limit = std::time::Duration::from_secs(OLD_LOG_DAYS * 86_400);
    std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            n.ends_with(".log") || n.ends_with(".json") || n.ends_with(".txt")
        })
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let age = now.duration_since(m.modified().ok()?).ok()?;
            (age > limit).then(|| (e.path(), m.len()))
        })
        .collect()
}

/// Downloads that never finished: `<tag>.zip.part` and `<tag>.staging`.
fn partial_name(name: &str) -> bool {
    name.strip_suffix(".zip.part").or_else(|| name.strip_suffix(".staging")).is_some_and(valid_tag)
}

fn clean_items(selected: &str) -> Vec<CleanItem> {
    let mut out = Vec::new();
    if let Ok(root) = versions_dir() {
        for e in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if valid_tag(&name) && name != selected && e.path().is_dir() {
                out.push(CleanItem { id: format!("version:{name}"), kind: "version", bytes: dir_size(&e.path()), label: name });
            } else if partial_name(&name) {
                let bytes = if e.path().is_dir() { dir_size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) };
                out.push(CleanItem { id: format!("partial:{name}"), kind: "partial", bytes, label: name });
            }
        }
    }
    if let Ok(logs) = runtime_logs_dir() {
        let old = old_logs(&logs, std::time::SystemTime::now());
        if !old.is_empty() {
            out.push(CleanItem { id: "logs:old".into(), kind: "logs", label: old.len().to_string(), bytes: old.iter().map(|(_, b)| b).sum() });
        }
    }
    // The launcher's "prepared" marks of programs that are gone (a few bytes: listed to keep the file true).
    let marks = versions_dir().map_or(0, |v| prepare::orphan_marks(&v));
    if marks > 0 {
        out.push(CleanItem { id: "marks:orphan".into(), kind: "marks", label: marks.to_string(), bytes: 0 });
    }
    out.sort_by(|a, b| a.kind.cmp(b.kind).then_with(|| version_key(&a.label).cmp(&version_key(&b.label))));
    out
}

/// The size of the port's folders, caches included (shown, never deleted: [`cachesize`]).
#[tauri::command]
async fn cache_sizes() -> Result<Vec<cachesize::Part>, String> {
    let private = local_app_data()?.join("VIctoryBogdy");
    tauri::async_runtime::spawn_blocking(move || cachesize::parts(&private)).await.map_err(|e| e.to_string())
}

/// What the launcher could free: versions not selected, unfinished downloads, logs older than 30 days.
/// Shader caches are never listed.
#[tauri::command]
fn cleanup_scan() -> Vec<CleanItem> {
    clean_items(&read_config().selected)
}

/// Deletes the chosen items (each checked again); the bytes freed.
#[tauri::command]
fn cleanup_delete(ids: Vec<String>) -> Result<u64, String> {
    // Never while the game or a preparation runs (both are `victory-amd.exe`; ours is also flagged).
    if prepare::running() || prepare::game_running() {
        return Err("close the game first".into());
    }
    let private = local_app_data()?.join("VIctoryBogdy");
    let selected = read_config().selected;
    let allowed = clean_items(&selected);
    let mut freed = 0;
    for id in ids.iter().take(200) {
        let Some(item) = allowed.iter().find(|i| &i.id == id) else { continue };
        match item.kind {
            "version" | "partial" => {
                let p = versions_dir()?.join(&item.label);
                if !cachesize::may_delete(&p, &private) {
                    continue;
                }
                let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
                r.map_err(|e| e.to_string())?;
            }
            "logs" => {
                for (p, _) in old_logs(&runtime_logs_dir()?, std::time::SystemTime::now()) {
                    if cachesize::may_delete(&p, &private) {
                        let _ = std::fs::remove_file(p);
                    }
                }
            }
            "marks" => drop(prepare::forget_orphan_marks(&versions_dir()?)?),
            _ => continue,
        }
        freed += item.bytes;
    }
    Ok(freed)
}

/// A start of a version, ready to spawn: what `play` and `--play` share.
struct StartPlan {
    cmd: std::process::Command,
    tag: String,
    rt_prepare: bool,
    marker_counts: bool,
    session_mode: String,
    picture: String,
    /// Where the start script's own errors go (versions from beta.23, whose script does not
    /// wait for a key on a failure): read when the start fails early.
    script_err: Option<PathBuf>,
}

/// The last start's script errors, kept for the failure screen.
fn script_err_file() -> Result<PathBuf, String> {
    Ok(launcher_dir()?.join("last-start-errors.txt"))
}

/// The table file the start hands to the program: only for versions that do not carry it.
fn tables_for_start(own: bool, found: Option<PathBuf>) -> Option<PathBuf> {
    if own {
        None
    } else {
        found
    }
}

/// Builds the start of the version with the player's settings.
/// `prepared`: the launcher has just prepared it, so this start does not prepare again.
fn start_plan(tag: &str, prepared: Option<bool>, safe: bool) -> Result<StartPlan, String> {
    #[cfg(launcher_windows)]
    use std::os::windows::process::CommandExt;
    let tag = tag.to_string();
    if !valid_tag(&tag) {
        return Err("invalid version".into());
    }
    let config = read_config();
    if !game_ok(&config.game_dir) {
        return Err("choose the folder that holds game_scarlett_master.exe first".into());
    }
    let dir = version_dir(&tag)?;
    let exe = dir.join("victory-amd.exe");
    let script = dir.join("scripts").join("PLAY_AMD.ps1");
    if !exe.is_file() || !script.is_file() {
        return Err("this version is not installed".into());
    }
    let shell = pwsh().ok_or(RUNNER_MISSING)?;
    linux_amd_only(&tag)?;
    let script_text = start_source(&dir).map_err(|e| e.to_string())?;
    // Ray tracing preparations counted when they complete (the script's marker), not when started.
    let marker_counts = script_text.contains("prepared-sets.txt");
    let mut config = config;
    if marker_counts {
        let done = completed_preparations(&dir.join("prepared-sets.txt"), RT_SET);
        config.rt_prepared.insert(tag.clone(), done);
    }
    let own = self_contained(&tag, &dir, &script_text);
    // Shared by the GUI and --play. Never trust a client-supplied prepared flag.
    if providers::is_v22_or_later(&tag) {
        config.skip_preparation = false;
        // Never start V2.2 with a runtime file missing (D3D12Core, SDL3, XeSS, VC++, FSR).
        if providers::runtime_repair_needed(&tag, &dir) {
            return Err("RUNTIME missing / Faltan componentes del juego: pulsa Reintentar para descargarlos".into());
        }
        if engine_prepare_needed(&config, &dir, &start_mode(&config, &script_text)) {
            return Err("PREPARE required / Preparación pendiente".into());
        }
        // The player's own saves (the data folder earlier versions used): copied once before this
        // version's first start, the newest five copies kept, the originals never touched.
        saves::backup_before_version(&save_places()?, &tag, now_secs())?;
    }
    // V2.2 on: the game's own menu decides the picture unless a V2.3 mode is chosen.
    let picture = if providers::is_v22_or_later(&tag) {
        launcher_picture_mode(&script_facts(own, &script_text), &config.own_picture).filter(|_| !facts_for(&tag, own, &script_text).single_source).map_or("f10", |(m, _)| m).to_string()
    } else {
        start_picture(own, &config.own_picture, read_settings().get("VICTORY_MENU_PICTURE").map(String::as_str))
    };
    let mut args: Vec<String> = vec![
        "-NoProfile".into(),
        "-ExecutionPolicy".into(),
        "RemoteSigned".into(),
        "-File".into(),
        script.display().to_string(),
        "-Executable".into(),
        exe.display().to_string(),
        "-GameDirectory".into(),
        config.game_dir.clone(),
        "-PerformanceProfile".into(),
        "portable".into(),
        "-TextureRoomPercent".into(),
        config.texture_room.clamp(50, 97).to_string(),
        "-NoConsole".into(),
    ];
    // V2.2 on: the engine's own menu picks the picture (and the Xbox console); a V2.3 mode chosen
    // here goes with the engine environment ([`engine_env`]).
    if !providers::is_v22_or_later(&tag) {
        args.extend(picture_args(&picture, &script_text));
    }
    let (mode, rt_prepare) = prepared_by_launcher(mode_args(&config, &tag, &script_text), prepared.unwrap_or(false));
    args.extend(mode);
    args.extend(cachesize::cache_args(&private_dir()?, &script_text));
    if controls::engine_takes(&tag) {
        ensure_shared_bindings();
    }
    // V3.0: the launcher's old choices go into settings.ini once, before the first start of a version with a schema.
    migrate_game_settings(&tag)?;
    let mut engine = engine_env(&config, &tag, &script_text, own, &mut args);
    // After a crash, when the player takes the offer: gentler values for this run only.
    if safe && facts_for(&tag, own, &script_text).f10 {
        if let Some(schema) = game_schema(&tag) {
            // V3.0: this session only, by the engine's own FORCE variables; settings.ini stays as it is.
            engine.extend(gamesettings::safe_force_env(&schema, &safemode::SAFE));
        } else {
            safemode::make_safe(&mut engine);
            // A safe start raises nothing: no PS5 preset for this run (the saved choice stays).
            ps5::strip(&mut engine);
        }
    }
    #[cfg(launcher_windows)]
    let mut cmd = {
        // V3.0: the script and the game find the PowerShell 7 resolved here (the engine's Discord helper looks on PATH).
        let pwsh_env = deps::pwsh_child_env(&shell, std::env::var_os("PATH"));
        let mut cmd = std::process::Command::new(shell);
        cmd.envs(engine);
        cmd.envs(pwsh_env);
        cmd.args(&args).current_dir(&dir).env("NoDefaultCurrentDirectoryInExePath", "1");
        cmd
    };
    // Linux: the package's own script (linux/play.sh) under Proton, with the same engine environment.
    #[cfg(not(launcher_windows))]
    let mut cmd = {
        let script = platform::play_script(&dir).ok_or("this version has no Linux start (linux/play.sh): use a V2.4 package or newer")?;
        let mut cmd = linux::start_command(
            shell,
            &script,
            &dir,
            &config.game_dir,
            linux::console_of(&args),
            false,
            !config.skip_intro,
            &private_dir()?,
            &runtime_logs_dir()?,
            proton_pick(&config).as_ref().map(|p| p.path.as_path()),
        );
        cmd.envs(engine);
        cmd
    };
    // From beta.23 the program carries its BCPack tables: the player's file is neither needed nor handed on.
    if let Some(t) = tables_for_start(own, tables_path(&config)) {
        cmd.env("VICTORY_BCPACK_TABLES", t);
    } else {
        cmd.env_remove("VICTORY_BCPACK_TABLES");
    }
    if own {
        cmd.envs(own_start_env(config.skip_intro, |k| std::env::var(k).ok()));
    }
    // A console of its own, as the release's .cmd launchers have: what the start says stays readable.
    #[cfg(launcher_windows)]
    {
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    // That console closes with the start: a script that does not wait for a key on a failure
    // has its errors kept in a file, for the failure screen (what it writes to the console stays there).
    let mut script_err = None;
    if own {
        if let Ok(path) = script_err_file() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(file) = std::fs::File::create(&path) {
                cmd.stderr(file);
                script_err = Some(path);
            }
        }
    }
    let session_mode = start_mode(&config, &script_text);
    Ok(StartPlan { cmd, tag, rt_prepare, marker_counts, session_mode, picture, script_err })
}

/// V2.2 on: the player's VRAM/RAM choices ([`memory::plan`]): the switches they add to
/// `switches` and the environment they set; the texture room argument is adjusted in `args`.
fn v22_memory(config: &Config, script_text: &str, args: &mut [String], switches: &mut String) -> Vec<(&'static str, String)> {
    let mut memory_env = Vec::new();
    let card_mb = card_vram_mb(gpu_adapters());
    // Auto sends no budget and the unchanged texture room (80), whatever the old slider holds.
    // By hand the percentage goes once: as the card budget where the script takes one (the room
    // then stays 80, or the engine would take the percentage of it again), else as the room.
    let pct = memory::manual_vram_pct(config.vram_manual, config.texture_room);
    let reach = memory::reach(script_text);
    let room = pct.filter(|_| !(reach.card_budget && card_mb > 0)).unwrap_or(80);
    set_texture_room_arg(args, room);
    // PREPARE takes no arguments from here: the same value by the variable ENV_AMD.ps1 reads.
    memory_env.push(("VICTORY_TEXTURE_ROOM_PERCENT", room.to_string()));
    let (extra, env) = memory::plan(reach, card_mb, pct, config.kept_mips_mb, config.stream_budget_mb, config.inflate_cache_mb);
    for s in extra {
        switches.push(';');
        switches.push_str(&s);
    }
    memory_env.extend(env);
    memory_env
}

/// V3.0, a version with a settings schema ([`gamesettings`]): `settings.ini` holds every game
/// setting, so none of them goes by the environment any more: no `VICTORY_F10_START`, no PS5 switch,
/// no `RT=` / `FRAME_GENERATION=2x` / HDR / `UPSCALER_SCALE` / picture mode lock. What stays is
/// what is not a game setting: the vendor, the vehicle camera, the VRAM/RAM budgets, the shared
/// bindings, and the `-Console` the picture mode in the file says.
fn engine_env_single(config: &Config, tag: &str, script_text: &str, own: bool, args: &mut Vec<String>, schema: &gamesettings::Schema, picture_mode: &str) -> Vec<(String, String)> {
    let facts = script_facts(own, script_text);
    let mut switches = String::new();
    // The ultrawide choice of an older launcher is carried into the file when the schema has the row.
    let mut options = config.clone();
    if schema.setting("ultrawide").is_some() {
        options.ultrawide.clear();
    }
    v20_play_options(&options, &facts, &mut switches);
    let mut switches = switches.trim_start_matches(';').to_string();
    let memory_env = if providers::is_v22_or_later(tag) { v22_memory(config, script_text, args, &mut switches) } else { Vec::new() };
    for extra in vendor_switches(&facts) {
        switches.push(';');
        switches.push_str(&extra);
    }
    let switches = switches.trim_start_matches(';').to_string();
    let mut env = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), switches), ("VICTORY_NO_AUTO_DEPS".to_string(), "1".to_string())];
    args.extend(["-Console".to_string(), gamesettings::console_of(picture_mode).to_string()]);
    env.extend(memory_env.into_iter().map(|(k, v)| (k.to_string(), v)));
    if let Ok(private) = private_dir() {
        env.extend(controls::env(tag, &private, cfg!(launcher_windows)));
    }
    env
}
/// The settings.ini row of the PS5 preset.
const PS5_KEY: &str = "bogdy_preset";

/// V3.0: `BOGDY_PRESET_PS5` always sent, `1` or `0`, as the file's `bogdy_preset` says (the engine's
/// strict PS5 check wants it; with one source it only repeats the file, which still decides).
fn ps5_env_of(file: Option<&str>) -> (String, String) {
    let on = file.is_some_and(|v| v.trim().eq_ignore_ascii_case("ps5"));
    (ps5::ENV_KEY.to_string(), if on { "1" } else { "0" }.to_string())
}

/// The engine environment a V2.2-style start sets (VICTORY_LAUNCHER_SWITCHES, frame generator,
/// memory), with the start arguments it adjusts. Shared by PLAY and the launcher's preparation, so
/// PREPARE builds its warm pipeline manifest with the same switches the first game start uses.
///
/// Launcher 3.0 also says which launcher it is ([`LAUNCHER_VERSION_ENV`]): an engine from V3.0 on forces
/// (`VICTORY_FORCE_<KEY>`) the environment choices of a launcher older than 3.0, which writes no settings.ini,
/// and leaves this one's to the file.
fn engine_env(config: &Config, tag: &str, script_text: &str, own: bool, args: &mut Vec<String>) -> Vec<(String, String)> {
    let mut env = engine_env_choices(config, tag, script_text, own, args);
    env.push(launcher_version_env());
    env
}

/// The variable that tells the engine's start scripts this launcher's version (3.0 on).
const LAUNCHER_VERSION_ENV: &str = "VICTORY_LAUNCHER_VERSION";

/// [`LAUNCHER_VERSION_ENV`] with this launcher's version.
fn launcher_version_env() -> (String, String) {
    (LAUNCHER_VERSION_ENV.to_string(), env!("CARGO_PKG_VERSION").to_string())
}

/// [`engine_env`] without the launcher's version.
fn engine_env_choices(config: &Config, tag: &str, script_text: &str, own: bool, args: &mut Vec<String>) -> Vec<(String, String)> {
    // V3.0: a version with a settings schema takes no game setting by the environment.
    if let Some(schema) = game_schema(tag) {
        let ini = game_title_dir().map(|d| gamesettings::read_ini(&d)).ok();
        let picture = ini.as_ref().and_then(|ini| ini.get("picture_mode").map(str::to_string)).unwrap_or_default();
        let mut env = engine_env_single(config, tag, script_text, own, args, &schema, &picture);
        env.push(ps5_env_of(ini.as_ref().and_then(|ini| ini.get(PS5_KEY))));
        return env;
    }
    let facts = script_facts(own, script_text);
    let frame_env = frame_generator_env(&config.frame_generator, facts.launcher_switches, args);
    let mut switches = launcher_switches(&frame_env, config.hdr_off, &config.quality, providers::is_v22_or_later(tag));
    v20_play_options(config, &facts, &mut switches);
    // "Always on" is sent by name: the game menu's own HDR row may say off.
    if providers::is_v22_or_later(tag) && config.hdr_on && !config.hdr_off {
        switches.push_str(";HDR=1");
    }
    // The game menu options (V2.4 on): the output size by its switch, the rest apart.
    let rt_off = config.rt_chosen && !config.ray_tracing;
    let (size, mut f10_start) = if facts.f10 { f10::plan(&config.f10, f10_card(), rt_off) } else { (None, None) };
    if let Some(size) = size {
        switches.push_str(";RESOLUTION=");
        switches.push_str(&size);
    }
    // Only the player's own choice: a saved default "off" would lock ray tracing off in the game.
    if providers::is_v22_or_later(tag) && config.rt_chosen {
        switches.push_str(if config.ray_tracing { ";RT=hardware" } else { ";RT=off" });
    }
    // V2.2 on: AMD FSR or XeSS chosen here is asked for by name (a fresh settings.ini says XeSS).
    if providers::is_v22_or_later(tag) && matches!(config.frame_generator.as_str(), "fsr" | "xess") {
        switches.push_str(";FRAME_GENERATOR=");
        switches.push_str(&config.frame_generator);
        switches.push_str(";FRAME_GENERATION=2x");
    }
    // V2.2 on: the player's VRAM/RAM choices, by the names the engine reads ([`memory::plan`]).
    let memory_env = if providers::is_v22_or_later(tag) { v22_memory(config, script_text, args, &mut switches) } else { Vec::new() };
    for extra in vendor_switches(&facts) {
        switches.push(';');
        switches.push_str(&extra);
    }
    // V2.2 on: the script takes FRAME_GENERATION and UPSCALER_SCALE from the switches as suggestions
    // only, which settings.ini wins over; an explicit choice goes by the engine's own variable too.
    let v22 = providers::is_v22_or_later(tag);
    let mut fixed = Vec::new();
    if v22 {
        // V2.5 on: FRAME_GENERATION stays a switch only (ENV_AMD.ps1 turns it into BOGDY_FRAME_GENERATION_DEFAULT, the
        // value while settings.ini says default) and FRAME_GENERATOR becomes BOGDY_FRAME_GENERATOR_START: neither locks
        // its F10 row, and what the player changes there is saved in settings.ini (FRAME_GENERATION wins at the next
        // start; the generator is the Play page's choice at each start). V2.4 gives FRAME_GENERATION as a VICTORY_F10_START
        // value instead (also open in F10); older versions keep the fixed variable.
        // On V2.5 the Play page's "off" stays a fixed choice (a file saying 2x must not win over it).
        if let Some(fg) = switches.split(';').find_map(|s| s.strip_prefix("FRAME_GENERATION=")) {
            let v25 = providers::is_v25_or_later(tag);
            if v25 && fg != "off" {
                // V2.5 on: the switch above only (see the note).
            } else if facts.f10 && !v25 {
                // V2.4 (the game menu options): this start's value, which the F10 row keeps open to
                // change. The engine's own variable would fix the row ("Fixed by the launcher", issue #222).
                f10_start = Some(with_start_choice(f10_start, "frame_generation", fg));
            } else {
                fixed.push(("BOGDY_FRAME_GENERATION".to_string(), fg.to_string()));
            }
        }
        // A picture mode sets its own render size.
        let scale = match config.quality.as_str() {
            "quality" => Some("0.667"),
            "performance" => Some("0.5"),
            _ => None,
        };
        // A picture mode sets its own, and an upscaler mode chosen among the game menu options wins.
        let chosen_mode = facts.f10 && config.f10.contains_key("upscaler_mode");
        if let Some(scale) = scale.filter(|_| !chosen_mode && launcher_picture_mode(&facts, &config.own_picture).is_none()) {
            fixed.push(("BOGDY_UPSCALER_SCALE".to_string(), scale.to_string()));
        }
    }
    let mut env = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), switches), ("VICTORY_NO_AUTO_DEPS".to_string(), "1".to_string())];
    // V2.3: the Xbox picture mode, for PLAY and PREPARE alike (it sets the output size, part of the
    // pipeline manifest identity); the console is the start script's argument.
    if let Some((mode, console)) = launcher_picture_mode(&facts, &config.own_picture) {
        env.push(("VICTORY_PICTURE_MODE".to_string(), mode.to_string()));
        args.extend(["-Console".to_string(), console.to_string()]);
    }
    env.extend(frame_env.into_iter().filter(|(k, _)| !(v22 && *k == "BOGDY_FRAME_GENERATION")).map(|(k, v)| (k.to_string(), v.to_string())));
    env.extend(fixed);
    env.extend(memory_env.into_iter().map(|(k, v)| (k.to_string(), v.to_string())));
    env.extend(f10_start.map(|s| ("VICTORY_F10_START".to_string(), s)));
    // Launcher 2.2.0: the PS5 preset, one fixed switch, only for an engine that has it (V2.8 on).
    env.extend(ps5::env(config.preset_ps5, tag).map(|(k, v)| (k.to_string(), v.to_string())));
    // Launcher 2.2.0: one bindings.ini for every version (V2.8 on), so a remap survives updates.
    if let Ok(private) = private_dir() {
        env.extend(controls::env(tag, &private, cfg!(launcher_windows)));
    }
    env
}

/// V3.0: once per version with a settings schema, the launcher's old choices (`config.json`) go into
/// `settings.ini`, only for keys the file still has at `default`; the version is then noted in the
/// configuration so it never repeats ([`gamesettings::migration_edits`]).
fn migrate_game_settings(tag: &str) -> Result<(), String> {
    let Some(schema) = game_schema(tag) else { return Ok(()) };
    let mut config = read_config();
    if config.gs_migrated.iter().any(|t| t == tag) {
        return Ok(());
    }
    let dir = game_title_dir()?;
    let edits = {
        let legacy = gamesettings::Legacy {
            preset_ps5: config.preset_ps5,
            ray_tracing: config.ray_tracing,
            rt_chosen: config.rt_chosen,
            frame_generator: &config.frame_generator,
            own_picture: &config.own_picture,
            hdr_on: config.hdr_on && !config.hdr_off,
            hdr_off: config.hdr_off,
            ultrawide: &config.ultrawide,
            f10: config.f10.clone(),
        };
        gamesettings::migration_edits(&schema, &gamesettings::read_ini(&dir), &legacy)
    };
    if !edits.is_empty() {
        gamesettings::save_ini(&dir.join(gamesettings::INI_FILE), &edits)?;
    }
    config.gs_migrated.push(tag.to_string());
    write_config(&config)
}

/// What the Play page needs of a version's settings schema: the schema itself (groups, labels,
/// values) and the rows prepared for this card ([`gamesettings::rows`]). `single_source` false: the
/// version has none and the page keeps the old controls.
#[derive(Serialize)]
pub struct GameSettingsSchema {
    single_source: bool,
    schema: Option<gamesettings::Schema>,
    rows: Vec<gamesettings::Row>,
    /// Texts missing in one language (should be empty).
    missing: Vec<String>,
}

#[tauri::command]
fn game_settings_schema(tag: String) -> Result<GameSettingsSchema, String> {
    let Some(schema) = game_schema(&tag) else {
        return Ok(GameSettingsSchema { single_source: false, schema: None, rows: Vec::new(), missing: Vec::new() });
    };
    let rows = gamesettings::rows(&schema, f10_card());
    let missing = schema.missing_translations();
    Ok(GameSettingsSchema { single_source: true, schema: Some(schema), rows, missing })
}

/// The values of version `tag`'s settings: the file's, and what the running game says it uses
/// (`effective.json`, trusted only while the game runs).
#[tauri::command(async)]
fn game_settings_values(tag: String) -> Result<gamesettings::Values, String> {
    let schema = game_schema(&tag).ok_or("this version has no settings schema")?;
    Ok(gamesettings::values(&game_title_dir()?, &schema, prepare::game_running()))
}

/// Changes settings: written to `settings.ini` with the game closed, sent as a request to a running game.
#[tauri::command(async)]
fn game_settings_set(tag: String, changes: BTreeMap<String, String>) -> Result<Vec<gamesettings::KeyResult>, String> {
    let schema = game_schema(&tag).ok_or("this version has no settings schema")?;
    gamesettings::apply_changes(&game_title_dir()?, &schema, &changes, prepare::game_running(), gamesettings::REQUEST_WAIT)
}

/// Before a start or a preparation: the shared bindings file takes the newest per-version one the
/// first time ([`controls::ensure`]), before the engine could write factory keys there.
fn ensure_shared_bindings() {
    let Ok(private) = private_dir() else { return };
    let fallbacks = [local_app_data().map(|l| l.join("bogdy").join(controls::FILE_NAME)).unwrap_or_default()];
    let _ = controls::ensure(&private, &version_roots(), &fallbacks);
}

/// The Settings page's "Controls" card: open the shared bindings file (created empty when missing,
/// the engine fills it at its next start).
#[tauri::command]
fn open_bindings(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    ensure_shared_bindings();
    let path = controls::shared_file(&private_dir()?);
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, b"").map_err(|e| e.to_string())?;
    }
    app.opener().open_path(path.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// "Restore": a copy of the file is kept (bindings.ini.bak), then the factory keys come back at the
/// next start. Whether there was a file to restore.
#[tauri::command]
fn reset_bindings() -> Result<bool, String> {
    if prepare::game_running() {
        return Err("close the game first".into());
    }
    Ok(controls::reset(&private_dir()?)?.is_some())
}
/// `VICTORY_F10_START` (`key=value;...`) with `key` set to `value`, unless the player's own game
/// menu options already choose that row.
fn with_start_choice(start: Option<String>, key: &str, value: &str) -> String {
    match start {
        Some(s) if s.split(';').any(|p| p.split_once('=').is_some_and(|(k, _)| k == key)) => s,
        Some(s) => format!("{s};{key}={value}"),
        None => format!("{key}={value}"),
    }
}

/// The environment the launcher's preparation of `tag` runs with: exactly the one its PLAY start
/// would set now ([`engine_env`]), so the warm pipeline manifest PREPARE writes is the one PLAY reads.
fn prepare_env(config: &Config, tag: &str, dir: &Path) -> Vec<(String, String)> {
    let Ok(text) = start_source(&dir) else { return Vec::new() };
    let own = self_contained(tag, dir, &text);
    engine_env(config, tag, &text, own, &mut Vec::new())
}

/// A ray tracing start that prepares, counted here when the script does not note it itself.
fn note_rt_start(plan: &StartPlan) -> Result<(), String> {
    if plan.rt_prepare && !plan.marker_counts {
        let mut c = read_config();
        *c.rt_prepared.entry(plan.tag.clone()).or_insert(0) += 1;
        write_atomic(&config_file()?, serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?.as_bytes())?;
    }
    Ok(())
}

/// The last run's log name when it ended in a crash and `tag` can start safely ([`safemode`]).
#[tauri::command]
async fn crash_offer(tag: String) -> Option<String> {
    let (dir, script) = start_script(&tag).ok()?;
    if !facts_for(&tag, self_contained(&tag, &dir, &script), &script).f10 {
        return None;
    }
    let logs = runtime_logs_dir().ok()?;
    tauri::async_runtime::spawn_blocking(move || safemode::last_crash(&logs)).await.ok()?
}

/// Starts the version; `true` when it is a ray tracing start that prepares first.
/// `prepared`: the launcher has just prepared it, so this start does not prepare again.
#[tauri::command(async)]
fn play(app: AppHandle, tag: String, prepared: Option<bool>, safe: Option<bool>) -> Result<bool, String> {
    if CACHE_BUSY.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(CACHE_BUSY_WHY.into());
    }
    stop_background();
    // The one check that stops a start: a second game over the first one's caches and saved games.
    // A preparation that has just ended or been cancelled may take a moment to leave: asked
    // again for up to three seconds before the start is refused.
    let still_running = (0..6).all(|again| {
        if again > 0 {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        prepare::game_running()
    });
    if still_running {
        return Err("the game is already running".into());
    }
    let mut plan = start_plan(&tag, prepared, safe.unwrap_or(false))?;
    sync_mods(&plan.tag)?;
    // A start that fails keeps its console until Enter, with the reason in it (PLAY_AMD.ps1 from
    // beta.22 on; older versions' scripts ignore the variable). Not for the start without a
    // window (`play_headless`): nobody is there to press the key.
    plan.cmd.env("VICTORY_PAUSE_ON_FAILURE", "1");
    let mut child = plan.cmd.spawn().map_err(|e| e.to_string())?;
    // When the start ends (the game closed), its FPS summary from the runtime's own log; a start
    // that ended with an error before the game was played shows the end of what it wrote instead.
    let started = std::time::SystemTime::now();
    let clock = std::time::Instant::now();
    let (app2, tag2, mode2, picture2, err2) = (app.clone(), plan.tag.clone(), plan.session_mode.clone(), plan.picture.clone(), plan.script_err.clone());
    // A session left over by an earlier close-on-play is out of date once a new start begins.
    if let Ok(dir) = launcher_dir() {
        session::clear(&dir);
    }
    let start_ended = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if read_config().close_on_play.get() {
        close_when_game_runs(app.clone(), session::Pending::new(&plan.tag, &plan.session_mode, &plan.picture, started), start_ended.clone());
    }
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code());
        start_ended.store(true, std::sync::atomic::Ordering::SeqCst);
        let session = finish_session(&tag2, &mode2, &picture2, started);
        if failed_early(code, clock.elapsed(), session.summary.windows > 0) {
            let since = started.checked_sub(std::time::Duration::from_secs(5)).unwrap_or(started);
            let parts = runtime_logs_dir().map(|logs| failure_parts(err2.as_deref(), &logs, since)).unwrap_or_default();
            let _ = app2.emit("game-failed", StartFailure { tag: tag2, code, why: exit_why(code), parts });
        } else {
            let _ = app2.emit("game-closed", session);
        }
    });
    note_rt_start(&plan)?;
    Ok(plan.rt_prepare)
}

/// Close-on-play (launcher 2.1.0): a light thread asks once a second, for up to three minutes,
/// whether the game is running. When it is, the session is saved to disk and the launcher exits,
/// the game (which has its own console and is not the launcher's job) going on alone. A start that
/// ends first (`start_ended`: it failed) is left to the usual `game-failed` flow, the launcher stays.
fn close_when_game_runs(app: AppHandle, pending: session::Pending, start_ended: std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::Ordering::SeqCst;
    std::thread::spawn(move || {
        let found = session::watch_for_game(
            prepare::game_running,
            || start_ended.load(SeqCst),
            session::DETECT_EVERY,
            session::DETECT_FOR,
            std::thread::sleep,
        );
        if found != session::Watch::Started {
            return;
        }
        let Ok(dir) = launcher_dir() else { return };
        // Without the saved session the summary would be lost: then the launcher stays open.
        if session::save(&dir, &pending).is_err() {
            return;
        }
        // The game closed in the very moment: the normal flow shows its summary.
        if start_ended.load(SeqCst) {
            session::clear(&dir);
            return;
        }
        app.exit(0);
    });
}

/// Set while a thread waits for a game that was running when the launcher opened.
static WAITING_FOR_CLOSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The session of a game the launcher closed over (close-on-play), asked once at startup, after the
/// page listens for `game-closed`.
/// - No pending session: `null`.
/// - The game is still running: `null`, the session stays saved, and a light thread (one look every
///   three seconds) emits `game-closed` with the session once the game has closed.
/// - The game has closed: the session (the same payload `game-closed` carries: `perf::Session`
///   `{tag, mode, picture, when, summary}`) and the saved session is deleted.
#[tauri::command(async)]
fn pending_session(app: AppHandle) -> Option<perf::Session> {
    use std::sync::atomic::Ordering::SeqCst;
    let dir = launcher_dir().ok()?;
    let pending = session::load(&dir)?;
    if prepare::game_running() {
        if !WAITING_FOR_CLOSE.swap(true, SeqCst) {
            std::thread::spawn(move || {
                // Whatever happens below (even a panic), the next launch may wait again.
                struct Done;
                impl Drop for Done {
                    fn drop(&mut self) {
                        WAITING_FOR_CLOSE.store(false, std::sync::atomic::Ordering::SeqCst);
                    }
                }
                let _done = Done;
                session::wait_until_closed(prepare::game_running, session::CLOSED_EVERY, std::thread::sleep);
                session::clear(&dir);
                let done = finish_session(&pending.tag, &pending.session_mode, &pending.picture, pending.started_at());
                let _ = app.emit("game-closed", done);
            });
        }
        return None;
    }
    session::clear(&dir);
    Some(finish_session(&pending.tag, &pending.session_mode, &pending.picture, pending.started_at()))
}

/// The chosen mod menu (Off / Kerosene / Bogdy Menu) into the version's `mods` folder, the other one out.
fn sync_mods(tag: &str) -> Result<(), String> {
    let dir = version_dir(tag)?;
    menus::sync_into(&menus::store()?, &dir).map_err(|e| format!("mod menu: {e}"))
}

/// A Bogdy Menu newer than the installed one in the menu's own repository: (its tag, the installed tag).
/// Only says so: the page asks the player, then `mods_install` does it.
#[tauri::command]
async fn menu_update() -> Option<(String, String)> {
    menus::update_available().await
}

#[tauri::command]
fn mods_state() -> Result<menus::State, String> {
    menus::state(&installed_version_dirs())
}

#[tauri::command]
async fn mods_install(id: String) -> Result<menus::State, String> {
    if id != menus::BOGDY.id {
        return Err("only Bogdy Menu can be installed / solo se puede instalar Bogdy Menu".into());
    }
    menus::install(&client()?, &id, &installed_version_dirs()).await
}

#[tauri::command]
async fn webmods_list() -> Result<webmods::List, String> {
    webmods::list(&client()?, &menus::store()?).await
}

#[tauri::command]
fn webmods_installed() -> Result<Vec<webmods::Installed>, String> {
    Ok(webmods::installed(&menus::store()?))
}

#[tauri::command]
async fn webmods_install(id: String) -> Result<webmods::Installed, String> {
    let client = client()?;
    let store = menus::store()?;
    let list = webmods::list(&client, &store).await?;
    let entry = list.mods.iter().find(|m| m.id == id).ok_or("this mod is not in the list")?;
    webmods::download(&client, &store, entry).await
}

#[tauri::command]
fn webmods_remove(id: String) -> Result<(), String> {
    webmods::remove(&menus::store()?, &id)
}

#[tauri::command]
fn webmods_open(app: AppHandle, id: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = webmods::folder(&menus::store()?, &id)?;
    app.opener().open_path(dir.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// Folders of the installed game versions (they may bring a Bogdy Menu zip in `mods`).
fn installed_version_dirs() -> Vec<PathBuf> {
    installed_tags().iter().filter_map(|t| version_dir(t).ok()).collect()
}

/// "off", "kerosene" or "bogdy" (installed): the menu the next start puts in the game.
#[tauri::command]
fn mods_choose(choice: String) -> Result<menus::State, String> {
    if choice != menus::BOGDY.id && choice != "off" {
        return Err("only Bogdy Menu can be chosen / solo se puede elegir Bogdy Menu".into());
    }
    menus::choose(&choice, &installed_version_dirs())
}

#[tauri::command]
fn mods_uninstall(id: String) -> Result<menus::State, String> {
    if prepare::game_running() {
        return Err("close the game first".into());
    }
    menus::uninstall(&id, &installed_version_dirs())
}

/// The licence texts that came in a menu's zip.
#[tauri::command]
fn mods_licences(app: AppHandle, id: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = menus::licences_dir(&id)?;
    app.opener().open_path(dir.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// The version `--play` starts: the one given, or the one chosen in the launcher.
fn headless_tag(given: Option<&str>, chosen: &str) -> Option<String> {
    let tag = given.unwrap_or(chosen).trim();
    valid_tag(tag).then(|| tag.to_string())
}

/// `--play [version]`, for Sunshine (play from a phone): starts the chosen version with the
/// player's settings, without the launcher's window, and returns only when the game closes,
/// so the stream ends with it. Exit code 0 when the game ran; problems go to `mobile-play.log`.
fn play_headless(given: Option<&str>) -> i32 {
    let run = || -> Result<(), String> {
        if prepare::game_running() {
            return Err("the game is already running".into());
        }
        stop_background();
        let tag = headless_tag(given, &read_config().selected).ok_or("no version chosen in the launcher")?;
        tauri::async_runtime::block_on(repair_runtime(tag.clone()))?;
        let mut plan = start_plan(&tag, None, false)?;
        sync_mods(&plan.tag)?;
        let started = std::time::SystemTime::now();
        let mut child = plan.cmd.spawn().map_err(|e| e.to_string())?;
        note_rt_start(&plan)?;
        child.wait().map_err(|e| e.to_string())?;
        let _ = finish_session(&plan.tag, &plan.session_mode, &plan.picture, started);
        Ok(())
    };
    match run() {
        Ok(()) => {
            if let Ok(dir) = launcher_dir() {
                let _ = std::fs::remove_file(dir.join("mobile-play.log"));
            }
            0
        }
        Err(e) => {
            if let Ok(dir) = launcher_dir() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(dir.join("mobile-play.log"), format!("--play: {e}\n"));
            }
            1
        }
    }
}

/// Sunshine, the gamepad driver and the command Moonlight starts.
#[tauri::command]
async fn mobile_state() -> Result<mobile::MobileState, String> {
    Ok(mobile::state(&std::env::current_exe().map_err(|e| e.to_string())?))
}

/// Adds "BY BOGDY AMD PORT PC EDITION" to Sunshine with the login the player typed (never saved).
#[tauri::command]
async fn mobile_add(user: String, pass: String) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    mobile::add_to_sunshine(&user, &pass, &mobile::play_command(&exe)).await
}

/// How many preparations with `set` a version's script noted as completed.
fn completed_preparations(marker: &std::path::Path, set: &str) -> u32 {
    std::fs::read_to_string(marker)
        .map(|t| t.lines().filter(|l| l.trim().trim_start_matches('\u{feff}') == set).count() as u32)
        .unwrap_or(0)
}

/// The address a link name of the page opens; `None` for a name the launcher does not know.
fn link_url(which: &str) -> Option<String> {
    Some(match which {
        "discord" => DISCORD.to_string(),
        "kofi" => "https://ko-fi.com/K1U42C8FO0".into(),
        "web" => WEB.to_string(),
        "releases" => format!("{WEB}/releases"),
        // Play from a phone: the official pages, and Sunshine's own page on this PC (PIN, login).
        "sunshine" => "https://docs.lizardbyte.dev/projects/sunshine/latest/".into(),
        "sunshine-web" => "https://localhost:47990".into(),
        "sunshine-gamepad" => "https://docs.lizardbyte.dev/projects/sunshine/latest/md_docs_2getting__started.html".into(),
        "moonlight" => "https://moonlight-stream.org".into(),
        "bogdy-menu" => menuremote::page(),
        "portwatch-mods" => "https://portwatch-vi.xyz/mods/".into(),
        // V3.0 dependencies panel: official pages only (nothing here installs anything).
        "amd-drivers" => deps::AMD_DRIVER_PAGE.into(),
        "webview2" => "https://developer.microsoft.com/microsoft-edge/webview2/".into(),
        "vcredist" => "https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist".into(),
        "mediafeature" => "https://support.microsoft.com/windows/media-feature-pack-for-windows-n".into(),
        "lossless" => "https://store.steampowered.com/app/993090/Lossless_Scaling/".into(),
        _ => return None,
    })
}

#[tauri::command]
fn open_link(app: AppHandle, which: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = link_url(&which).ok_or("unknown link")?;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn should_close_on_play_unless_the_saved_configuration_says_otherwise() {
        assert!(serde_json::from_str::<Config>("{}").unwrap().close_on_play.get(), "an older configuration has no such key");
        assert!(Config::default().close_on_play.get());
        assert!(!serde_json::from_str::<Config>(r#"{"close_on_play":false}"#).unwrap().close_on_play.get());
        let saved = serde_json::to_value(Config::default()).unwrap();
        assert_eq!(saved["close_on_play"], serde_json::Value::Bool(true), "the page reads a plain boolean");
    }

    #[test]
    fn should_load_a_configuration_saved_with_nvidia_choices_and_forget_them() {
        let old = r#"{"game_dir":"D:\\Games\\X","selected":"v2.5.0","gpu_vendor":"NVIDIA","nv_frame_generation":"mfg","mfg_unlocker":true,"ray_tracing":true}"#;
        let c: Config = serde_json::from_str(old).unwrap();
        assert_eq!((c.selected.as_str(), c.ray_tracing), ("v2.5.0", true));
        // Saved again, none of the NVIDIA keys comes back.
        let text = serde_json::to_string(&c).unwrap().to_ascii_lowercase();
        for key in ["gpu_vendor", "nv_frame_generation", "mfg_unlocker", "nvidia"] {
            assert!(!text.contains(key), "{key} in {text}");
        }
        // A game menu choice only NVIDIA had is not one of the list any more.
        assert!(!f10::known("upscaler", "dlss") && !f10::known("reflex", "on") && f10::known("upscaler", "fsr"));
    }
}

#[cfg(test)]
mod link_tests {
    use super::link_url;

    #[test]
    fn kofi_opens_the_donation_page_over_https() {
        assert_eq!(link_url("kofi").as_deref(), Some("https://ko-fi.com/K1U42C8FO0"));
        assert_eq!(link_url("discord").as_deref(), Some(super::DISCORD));
        // VIctory Bogdy is AMD only: the page has no link to another project.
        assert_eq!(link_url("suspect"), None);
        // Every address the page can open is https, and the code site named is only the project's own.
        for name in ["discord", "kofi", "web", "releases", "sunshine", "sunshine-gamepad", "moonlight", "portwatch-mods", "amd-drivers", "webview2", "vcredist", "mediafeature", "lossless"] {
            let url = link_url(name).unwrap();
            assert!(url.starts_with("https://"), "{name}: {url}");
            if url.contains("victorybogdy.com") {
                assert!(url.starts_with("https://git.victorybogdy.com/"), "{name}: {url}");
            }
        }
        assert_eq!(link_url("nothing"), None);
    }
}

#[tauri::command]
fn open_folder(app: AppHandle, which: String, path: Option<String>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let path = match which.as_str() {
        "versions" => versions_dir()?,
        "logs" => local_app_data()?.join("VIctoryBogdy").join("amd-preload-v1").join("logs"),
        "game" => PathBuf::from(read_config().game_dir),
        "saves" => storage::title_dir(&private_dir()?).join("saves"),
        "settings" => storage::title_dir(&private_dir()?),
        // The backup folder the player chose (an existing folder only), else the Documents one.
        "backups" => match path.map(PathBuf::from).filter(|p| p.is_absolute() && p.is_dir()) {
            Some(own) => own,
            None => storage::default_backups().ok_or("no Documents folder")?,
        },
        other => match storage::cache_dirs(&private_dir()?).into_iter().find(|(id, _)| format!("cache-{id}") == other) {
            Some((_, path)) => path,
            None => return Err("unknown folder".into()),
        },
    };
    std::fs::create_dir_all(&path).ok();
    app.opener().open_path(path.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

fn private_dir() -> Result<PathBuf, String> {
    Ok(local_app_data()?.join("VIctoryBogdy"))
}

/// Whether an image named `exe` runs (Windows' own list of processes).
#[cfg(not(launcher_windows))]
fn process_running(exe: &str) -> bool {
    // A pgrep pattern: the dots of a file name are literal.
    platform_pattern(exe).is_some_and(|p| linux::running(&p))
}

/// `exe` as an extended regular expression that matches that name only (letters, digits, `_`, `-` and `.` are allowed).
#[cfg(not(launcher_windows))]
fn platform_pattern(exe: &str) -> Option<String> {
    exe.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')).then(|| exe.replace('.', r"\."))
}

#[cfg(launcher_windows)]
fn process_running(exe: &str) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Some(root) = std::env::var_os("SystemRoot").map(PathBuf::from) else { return false };
    std::process::Command::new(root.join("System32").join("tasklist.exe"))
        .args(["/FI", &format!("IMAGENAME eq {exe}"), "/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains(&exe.to_ascii_lowercase()))
}

/// The game (the port's program or the title's own executable) or a preparation runs: the
/// caches and the saved games are not to be touched then.
/// Set while caches are being deleted or moved: nothing may start over them.
static CACHE_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct CacheBusy;

impl CacheBusy {
    fn take() -> Self {
        CACHE_BUSY.store(true, std::sync::atomic::Ordering::SeqCst);
        CacheBusy
    }
}

impl Drop for CacheBusy {
    fn drop(&mut self) {
        CACHE_BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

const CACHE_BUSY_WHY: &str = "the caches are being deleted: wait for it to finish";

fn game_busy() -> Option<&'static str> {
    if CACHE_BUSY.load(std::sync::atomic::Ordering::SeqCst) {
        Some(CACHE_BUSY_WHY)
    } else if prepare::running() {
        Some("a shader preparation is running: wait for it or cancel it first")
    } else if prepare::game_running() || process_running("game_scarlett_master.exe") {
        Some("close the game first")
    } else {
        None
    }
}

/// The Storage page: places, and their sizes when `measure` (off the UI thread).
#[tauri::command]
async fn storage_state(measure: bool, backups: Option<String>) -> Result<storage::StorageState, String> {
    let private = private_dir()?;
    let folder = backups.filter(|b| !b.trim().is_empty()).map(PathBuf::from).or_else(storage::default_backups).ok_or("no Documents folder")?;
    tauri::async_runtime::spawn_blocking(move || storage::state(&private, &folder, measure)).await.map_err(|e| e.to_string())
}

/// Deletes one cache (asked first on the page). The next start prepares again: deleting the
/// engine's cache takes its "prepared" marks with it; deleting the older versions' cache forgets
/// the launcher's own marks for them.
#[tauri::command]
async fn storage_delete_cache(id: String) -> Result<u64, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(why) = game_busy() {
            return Err(why.to_string());
        }
        let _busy = CacheBusy::take();
        stop_background();
        let private = private_dir()?;
        let freed = storage::delete_cache(&private, &id)?;
        if id == "preload" {
            prepare::forget_all_marks()?;
        }
        Ok(freed)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Moves the engine's cache to a folder of the player's (None: back to the usual one). The old
/// one is left where it is.
#[tauri::command]
async fn storage_set_cache_dir(folder: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(why) = game_busy() {
            return Err(why.to_string());
        }
        stop_background();
        cachesize::choose_cache(&private_dir()?, folder.as_deref().map(Path::new))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Deletes every shader and pipeline cache (asked first on the page); `driver` adds the graphics
/// driver's own, which every game shares.
#[tauri::command]
async fn storage_purge(driver: bool) -> Result<u64, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(why) = game_busy() {
            return Err(why.to_string());
        }
        let _busy = CacheBusy::take();
        stop_background();
        let freed = storage::purge(&private_dir()?, &local_app_data()?, driver)?;
        prepare::forget_all_marks()?;
        Ok(freed)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Zips the saved games into `folder` (the Documents one when empty); the file's path.
#[tauri::command]
async fn storage_backup(folder: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(why) = game_busy() {
            return Err(why.to_string());
        }
        let folder = folder.filter(|f| !f.trim().is_empty()).map(PathBuf::from).or_else(storage::default_backups).ok_or("no Documents folder")?;
        let zip = storage::backup(&private_dir()?, &folder, "")?.ok_or("there are no saved games yet")?;
        Ok(zip.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Puts a backup in place of the saved games (asked first on the page); the path of the automatic
/// backup of the saves that were there (empty when there were none).
#[tauri::command]
async fn storage_restore(path: String, folder: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(why) = game_busy() {
            return Err(why.to_string());
        }
        let folder = folder.filter(|f| !f.trim().is_empty()).map(PathBuf::from).or_else(storage::default_backups).ok_or("no Documents folder")?;
        let auto = storage::restore(&private_dir()?, Path::new(&path), &folder)?;
        Ok(auto.map(|p| p.display().to_string()).unwrap_or_default())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Deserialize)]
struct GhContent {
    name: String,
    download_url: Option<String>,
}

/// The newest notice the project posted to Discord (docs/updates/NNNN.<lang>.md).
#[tauri::command]
async fn latest_news(lang: String) -> Result<String, String> {
    let lang = if lang == "en" { "en" } else { "es" };
    let url = format!("{WEB}/raw/branch/main/docs/updates/0110.{lang}.md");
    project_client()?.get(url).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?
        .text().await.map(|s| s.chars().take(4000).collect()).map_err(|e| e.to_string())
}

/// Where launcher releases are looked for and downloaded from: the project web, or (tests only) a
/// server of the test's own. A release's files must be at exactly the addresses `asset_url` gives.
struct Web {
    releases_api: String,
    asset_url: Box<dyn Fn(&str, &str) -> String + Send + Sync>,
    https_only: bool,
}

impl Web {
    fn project() -> Self {
        Web { releases_api: project::releases_api(), asset_url: Box::new(|tag, name| project::asset_url(tag, name)), https_only: true }
    }

    fn client(&self) -> Result<reqwest::Client, String> {
        build_client(self.https_only)
    }

    async fn releases(&self) -> Result<Vec<GhRelease>, String> {
        self.client()?.get(&self.releases_api)
            .send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?
            .json().await.map_err(|e| e.to_string())
    }
}

/// A newer launcher on the releases page (tags `launcher-vX.Y.Z`), if any. Offline or any error: none.
#[tauri::command]
async fn launcher_update() -> Result<Option<String>, String> {
    // Linux (2.2.0 on): a release that carries this build's own file ([`selfupdate::current`]); one
    // without it (every launcher release before 2.2.0) offers nothing here.
    // A catalogue outage must not block the pinned engine installer.
    let Ok(list) = Web::project().releases().await else { return Ok(None) };
    Ok(newest_launcher(&list).map(|update| update.version))
}

enum LauncherChecksum<'a> {
    Digest(String),
    Sidecar(&'a GhAsset),
}

struct LauncherUpdate<'a> {
    version: String,
    asset: &'a GhAsset,
    checksum: LauncherChecksum<'a>,
}

/// Bind both downloads to one stable, canonical release in this repository.
fn newest_launcher(list: &[GhRelease]) -> Option<LauncherUpdate<'_>> {
    newest_launcher_at(list, &|tag, name| project::asset_url(tag, name), selfupdate::current())
}

fn newest_launcher_at<'a>(list: &'a [GhRelease], asset_url: &dyn Fn(&str, &str) -> String, kind: selfupdate::Kind) -> Option<LauncherUpdate<'a>> {
    let mine = selfupdate::version_of(&format!("launcher-v{LAUNCHER_VERSION}"))?;
    list
        .iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| {
            let version = selfupdate::version_of(&r.tag_name)?;
            if version <= mine {
                return None;
            }
            let exact = |name: &str| {
                let mut matches = r.assets.iter().filter(|a| a.name == name);
                let asset = matches.next()?;
                let expected = asset_url(&r.tag_name, name);
                (matches.next().is_none() && asset.browser_download_url == expected).then_some(asset)
            };
            let asset = exact(kind.asset)?;
            if !(1..=selfupdate::MOST).contains(&asset.size) {
                return None;
            }
            let checksum = match asset.digest.as_deref() {
                Some(digest) => LauncherChecksum::Digest(selfupdate::sha_of(digest)?),
                None => {
                    let sidecar = exact(kind.checksum)?;
                    if !selfupdate::checksum_size_for(sidecar.size, kind.asset) {
                        return None;
                    }
                    LauncherChecksum::Sidecar(sidecar)
                }
            };
            let update = LauncherUpdate { version: r.tag_name.strip_prefix("launcher-v")?.into(), asset, checksum };
            Some((version, update))
        })
        .max_by_key(|(version, _)| *version)
        .map(|(_, update)| update)
}

async fn launcher_sha(http: &reqwest::Client, checksum: LauncherChecksum<'_>, kind: selfupdate::Kind) -> Result<String, String> {
    let sidecar = match checksum {
        LauncherChecksum::Digest(sha) => return Ok(sha),
        LauncherChecksum::Sidecar(file) => file,
    };
    let mut response = http.get(&sidecar.browser_download_url).send().await.map_err(|e| e.to_string())?;
    if response.status() != reqwest::StatusCode::OK || response.content_length().is_some_and(|n| n != sidecar.size) {
        return Err("unexpected SHA256.txt response".into());
    }
    let mut bytes = Vec::with_capacity(sidecar.size as usize);
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > sidecar.size as usize {
            return Err("oversized SHA256.txt".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() != sidecar.size as usize {
        return Err("incomplete SHA256.txt".into());
    }
    selfupdate::checksum_record_for(&bytes, kind.asset).ok_or_else(|| format!("invalid {}", kind.checksum))
}
#[test]
fn only_stable_launcher_updates_with_matching_assets() {
    let tag = "launcher-v1000.2.3";
    let asset = |name: &str| GhAsset {
        name: name.into(), size: 64 + 2 + selfupdate::current().asset.len() as u64, digest: None,
        browser_download_url: project::asset_url(tag, name),
    };
    let mut releases = [GhRelease {
        tag_name: tag.into(), name: None, prerelease: false, draft: false,
        published_at: None, body: None, html_url: String::new(),
        assets: vec![asset(selfupdate::current().asset), asset(selfupdate::current().checksum)],
    }];
    assert!(matches!(newest_launcher(&releases).unwrap().checksum, LauncherChecksum::Sidecar(_)));
    releases[0].draft = true;
    assert!(newest_launcher(&releases).is_none());
    releases[0].draft = false;
    releases[0].prerelease = true;
    assert!(newest_launcher(&releases).is_none());
    releases[0].prerelease = false;
    for i in [0, 1] {
        let url = releases[0].assets[i].browser_download_url.clone();
        releases[0].assets[i].browser_download_url = url.replace(tag, "launcher-v1000.2.4");
        assert!(newest_launcher(&releases).is_none());
        releases[0].assets[i].browser_download_url = url;
    }
    releases[0].assets[1].size = 999;
    assert!(newest_launcher(&releases).is_none());
    releases[0].assets[1].size = 64 + 2 + selfupdate::current().asset.len() as u64;
    releases[0].assets[0].digest = Some("sha256:bad".into());
    assert!(newest_launcher(&releases).is_none());
    releases[0].assets.pop();
    releases[0].assets[0].digest = Some(format!("sha256:{}", "ab".repeat(32)));
    assert!(matches!(newest_launcher(&releases).unwrap().checksum, LauncherChecksum::Digest(_)));
}

/// Finds the newest stable launcher on `web`, downloads it beside `program` as `<program>.new` and
/// checks it against the SHA-256 of its own release (obligatory: no hash, no install). Returns its
/// version; on any failure nothing is left behind. `skip`: a version not to take again.
async fn stage_launcher_update(
    web: &Web,
    program: &Path,
    skip: Option<&str>,
    progress: impl Fn(&str, u64, u64),
) -> Result<String, String> {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;
    let releases = web.releases().await?;
    let kind = selfupdate::current();
    let LauncherUpdate { version, asset, checksum } = newest_launcher_at(&releases, &*web.asset_url, kind).ok_or("no newer launcher")?;
    if skip == Some(version.as_str()) {
        return Err(format!("launcher {version} did not start here before: not tried again by itself"));
    }
    let http = web.client()?;
    let want = launcher_sha(&http, checksum, kind).await?;
    let new = selfupdate::new_of(program);
    let resp = http.get(&asset.browser_download_url).send().await.map_err(|e| e.to_string())?;
    if resp.status() != reqwest::StatusCode::OK || resp.content_length().is_some_and(|n| n != asset.size) {
        return Err(format!("download answered {}", resp.status()));
    }
    let mut file = tokio::fs::File::create(&new).await.map_err(|e| e.to_string())?;
    let (mut hasher, mut done) = (Sha256::new(), 0u64);
    let mut stream = resp.bytes_stream();
    let got: Result<(), String> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| e.to_string())?;
            done += chunk.len() as u64;
            if done > asset.size {
                return Err("unexpected download".into());
            }
            hasher.update(&chunk);
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            progress(&version, done, asset.size);
        }
        file.sync_all().await.map_err(|e| e.to_string())
    }
    .await;
    drop(file);
    let checked = got.and_then(|()| {
        if done == asset.size && hex::encode(hasher.finalize()) == want {
            Ok(())
        } else {
            Err("the download does not match the project web's SHA-256: nothing was changed".to_string())
        }
    });
    // Linux: the checked program must be executable to take the old one's place (no-op on Windows).
    let checked = checked.and_then(|()| selfupdate::make_executable(&new));
    match checked {
        Ok(()) => Ok(version),
        Err(e) => {
            let _ = std::fs::remove_file(&new);
            Err(e)
        }
    }
}

/// Replaces this launcher with the newest one and starts it: see [`selfupdate`]. Never while the
/// game runs (its summary would be lost) or prepares. `auto`: started by the launcher itself (not by
/// the player's button): a version that already failed to start here is not tried again. If the new
/// launcher does not start, the previous one is put back and this one goes on.
#[tauri::command]
async fn update_launcher(app: AppHandle, auto: Option<bool>) -> Result<(), String> {
    if tauri::async_runtime::spawn_blocking(prepare::game_running).await.map_err(|e| e.to_string())? {
        return Err("close the game first".into());
    }
    // Linux: the AppImage itself when the launcher runs from one, else its program (see `linux/install.sh`).
    let appimage = std::env::var("APPIMAGE").ok();
    let program = selfupdate::program_of(std::env::current_exe().map_err(|e| e.to_string())?, cfg!(launcher_windows), appimage.as_deref());
    let dir = launcher_dir()?;
    let skip = if auto == Some(true) { selfupdate::failed_version(&dir) } else { None };
    let version = stage_launcher_update(&Web::project(), &program, skip.as_deref(), |tag, done, total| {
        let _ = app.emit("launcher-progress", Progress { tag: tag.to_string(), stage: "download", done, total });
    })
    .await?;
    let new = selfupdate::new_of(&program);
    if let Err(e) = selfupdate::swap(&program, &new) {
        let _ = std::fs::remove_file(&new);
        if cfg!(not(launcher_windows)) {
            return Err(format!("{e}: the launcher's folder cannot be changed by this user; download the new one from the releases page"));
        }
        return Err(e);
    }
    let (p, d, v) = (program.clone(), dir, version);
    tauri::async_runtime::spawn_blocking(move || {
        selfupdate::start_and_watch(&p, &d, &v, std::time::Duration::from_secs(30), || {
            let mut cmd = std::process::Command::new(&p);
            // Linux: the new launcher starts outside the old AppImage's mount (nothing on Windows).
            if cfg!(not(launcher_windows)) {
                linux::leave_appimage(&mut cmd);
            }
            cmd.spawn()
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    app.exit(0);
    Ok(())
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--play") {
        std::process::exit(play_headless(args.get(2).map(String::as_str)));
    }
    // V3.0: the window needs WebView2: checked (and installed from Microsoft) before it exists.
    deps::webview2_before_window();
    selfupdate::clean();
    if let Ok(dir) = launcher_dir() {
        selfupdate::mark_started(&dir, LAUNCHER_VERSION);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_state,
            game_settings_schema,
            game_settings_values,
            game_settings_set,
            save_config,
            memory_advice,
            save_settings,
            list_releases,
            engine_update,
            rollback_engine,
            set_install_dir,
            vram_tier_info,
            install_release,
            uninstall_release,
            play,
            mobile_state,
            mobile_add,
            mods_state,
            menu_update,
            mods_install,
            mods_choose,
            mods_uninstall,
            mods_licences,
            webmods_list,
            webmods_installed,
            webmods_install,
            webmods_remove,
            webmods_open,
            stop_background_prepare,
            open_link,
            open_folder,
            experiments,
            latest_news,
            launcher_update,
            update_launcher,
            detect_tables,
            apply_profile,
            save_profile,
            delete_profile,
            analyse_pc,
            history,
            compare_versions,
            perf_report,
            create_report,
            report_preview,
            report_make,
            report_path,
            open_report_folder,
            open_issue_kind,
            preset_levels,
            apply_level,
            open_bindings,
            reset_bindings,
            crash_offer,
            open_issue,
            prepare_status,
            cache_state,
            prepare_version,
            cancel_prepare,
            preflight,
            install_provider,
            ensure_pwsh,
            repair_runtime,
            deps_report,
            deps_install,
            give_default_picture,
            set_own_picture,
            list_saves,
            change_saves,
            import_saves,
            cleanup_scan,
            cleanup_delete,
            cache_sizes,
            last_run,
            apply_recommendation,
            preplay_checks,
            storage_state,
            storage_delete_cache,
            storage_set_cache_dir,
            storage_purge,
            storage_backup,
            storage_restore,
            pending_session
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if prepare::running() {
                    api.prevent_close();
                    prepare::cancel();
                    let window = window.clone();
                    std::thread::spawn(move || {
                        for _ in 0..150 {
                            if !prepare::running() {
                                let _ = window.destroy();
                                return;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(100));
                        }
                    });
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running the launcher");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_play_the_given_version_or_the_chosen_one_from_the_phone() {
        assert_eq!(headless_tag(None, "v0.2.0-beta.19").as_deref(), Some("v0.2.0-beta.19"));
        assert_eq!(headless_tag(Some("v0.2.0-beta.18"), "v0.2.0-beta.19").as_deref(), Some("v0.2.0-beta.18"));
        assert_eq!(headless_tag(None, ""), None);
        assert_eq!(headless_tag(Some("../x"), "v0.2.0-beta.19"), None);
    }

    #[test]
    fn should_give_the_default_picture_only_over_the_old_defaults() {
        let s = |p: &str, f: &str| {
            let all = [("VICTORY_MENU_PICTURE", p), ("VICTORY_MENU_FRAMEGEN", f), ("VICTORY_FPS_LINE", "0")];
            all.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>()
        };
        let want = Some(s("series-s-fsr", "2"));
        assert_eq!(with_default_picture(&s("", "")), want);
        assert_eq!(with_default_picture(&s("1080p-to-1440p", "0")), want);
        assert_eq!(with_default_picture(&s("series-s-fsr", "0")), want);
        assert_eq!(with_default_picture(&s("1080p-fsr", "0")), Some(s("1080p-fsr", "2")));
        assert_eq!(with_default_picture(&s("series-s-fsr", "2")), None);
        for own in ["native-1440p", "series-x", "series-s"] {
            assert_eq!(with_default_picture(&s(own, "0")), None, "{own}");
        }
    }

    /// A table file of the right shape: each used bucket shares 65536 evenly
    /// enough to tile it (synthetic numbers, not the format's tables).
    fn synthetic_tables() -> Vec<u8> {
        let mut t = vec![0u8; TABLES_SIZE as usize];
        for m in 0..128 {
            let used = m / 16 + 2;
            // Buckets b > 0 count 2^(b-1) symbols; give bucket 0 the rest.
            let mut freqs = vec![0u32; used];
            let mut rest = 1u32 << 16;
            for b in (1..used).rev() {
                freqs[b] = 1;
                rest -= 1 << (b - 1);
            }
            freqs[0] = rest;
            if freqs[0] > u32::from(u16::MAX) {
                // Move weight into bucket 1 (one symbol) until bucket 0 fits a u16.
                let over = freqs[0] - u32::from(u16::MAX);
                freqs[0] -= over;
                freqs[1] += over;
            }
            for (b, f) in freqs.iter().enumerate() {
                let at = (m * 9 + b) * 2;
                t[at..at + 2].copy_from_slice(&(*f as u16).to_le_bytes());
            }
        }
        t
    }

    #[test]
    fn table_files_are_recognised_by_size_and_models() {
        let good = synthetic_tables();
        assert!(tables_bytes_valid(&good));
        assert!(!tables_bytes_valid(&good[..good.len() - 1]));
        let mut empty_bucket = good.clone();
        empty_bucket[0] = 0;
        empty_bucket[1] = 0;
        assert!(!tables_bytes_valid(&empty_bucket));
        assert!(!tables_bytes_valid(&vec![0u8; TABLES_SIZE as usize]));
    }

    #[test]
    fn the_table_size_is_the_runtimes() {
        assert_eq!(TABLES_SIZE, 77_982);
    }


    #[test]
    fn tags_are_checked() {
        assert!(valid_tag("v0.2.0-beta.9"));
        assert!(valid_tag("v0.2.0-beta.8.1"));
        assert!(valid_tag("v1.0.0"));
        assert!(!valid_tag("v0.2.0-beta.9/../x"));
        assert!(!valid_tag("launcher-v0.1.0"));
        assert!(!valid_tag("v0.2"));
        assert!(!valid_tag("v0.2.0-"));
    }

    #[test]
    fn versions_sort_by_number() {
        let mut tags = vec!["v0.2.0-beta.9", "v0.2.0-beta.11", "v0.2.0-beta.8.1", "v0.2.0-beta.10", "v0.2.0"];
        tags.sort_by_key(|t| version_key(t));
        assert_eq!(tags, ["v0.2.0-beta.8.1", "v0.2.0-beta.9", "v0.2.0-beta.10", "v0.2.0-beta.11", "v0.2.0"]);
    }

    #[test]
    fn experiments_come_from_the_script_set() {
        let script = include_str!("testdata/play_amd_legacy.ps1");
        let sets = experiments_of(script);
        assert!(sets.contains(&"fewer-threads".to_string()), "{sets:?}");
        assert!(!sets.contains(&"none".to_string()));
        assert!(experiments_of("param([string]$GameDirectory)").is_empty());
    }

    #[test]
    fn pictures_map_to_the_script_arguments() {
        let script = include_str!("testdata/play_amd_legacy.ps1");
        assert_eq!(
            picture_args("1080p-fsr", script),
            ["-Console", "series-x", "-Picture", "1080p-fsr", "-FsrFrameGeneration", "-FrameGenerationStartOff", "-FsrFallback"]
        );
        // A script without the picture: the Series X default, never an argument it would refuse.
        let old = "[ValidateSet('default','1080p-to-1440p','native-1440p')][string]$Picture='default'";
        assert_eq!(picture_args("1080p-fsr", old), ["-Console", "series-x"]);
        assert_eq!(picture_args("1080p-to-1440p", script), ["-Console", "series-x", "-Picture", "1080p-to-1440p"]);
        assert_eq!(picture_args("series-s-fsr", script), ["-Console", "series-s", "-FsrFrameGeneration", "-FrameGenerationStartOff", "-FsrFallback"]);
        // An older script without the fallback switch never gets it.
        let older = "[ValidateSet('default','1080p-to-1440p','native-1440p','1080p-fsr')][string]$Picture='default'";
        assert!(!picture_args("series-s-fsr", older).iter().any(|a| a == "-FsrFallback"));
        let fallback = script;
        assert_eq!(picture_args("series-s-fsr", fallback).last().map(String::as_str), Some("-FsrFallback"));
        assert!(!picture_args("series-x", fallback).iter().any(|a| a == "-FsrFallback"));
        assert_eq!(picture_args("series-s", script), ["-Console", "series-s"]);
    }

    #[test]
    fn play_choices_reach_the_start_script() {
        // HDR on is sent too (the engine's auto), so it wins over an F10 menu `hdr=off`.
        assert_eq!(launcher_switches(&[], false, "", false), "HDR=1");
        assert_eq!(launcher_switches(&[("BOGDY_XESS_FG", "2")], true, "quality", false), "XESS_FG=2;HDR=0;UPSCALER_SCALE=1");
        assert_eq!(launcher_switches(&[("BOGDY_FRAME_GENERATION", "off")], false, "performance", false), "FRAME_GENERATION=off;HDR=1");
        // V2.2: HDR only when turned off (else the F10 menu decides); quality is the 1/1.5 render scale, not native.
        assert_eq!(launcher_switches(&[], false, "", true), "");
        assert_eq!(launcher_switches(&[], true, "quality", true), "HDR=0");
    }

    #[test]
    fn v20_options_follow_version_and_vendor_without_replacing_experiments() {
        let script = "if ($env:VICTORY_LAUNCHER_SWITCHES) {\n\
            if ($k -in @('HDR', 'FRAME_GENERATOR')) {}\n\
            elseif ($k -eq 'GPU_VENDOR') {}\n\
            elseif ($k -eq 'VEHICLE_AUTO_CENTER') {} }\n";
        let facts = script_facts(true, script);
        assert!(facts.gpu_vendor && facts.vehicle_auto_center);
        let config = Config { vehicle_auto_center: "off".into(), ..Config::default() };
        let mut switches = "HDR=1".to_string();
        v20_play_options(&config, &facts, &mut switches);
        assert_eq!(switches, "HDR=1;VEHICLE_AUTO_CENTER=off");
        // A start that cannot take the vehicle camera is sent nothing.
        let mut switches = "HDR=1".to_string();
        v20_play_options(&config, &script_facts(true, V18_START), &mut switches);
        assert_eq!(switches, "HDR=1");
    }

    #[test]
    fn frame_generator_choice_sets_its_environment() {
        let mut args = vec!["-Console".to_string(), "-FsrFrameGeneration".to_string(), "-FrameGenerationStartOff".to_string()];
        assert!(frame_generator_env("", true, &mut args.clone()).is_empty());
        assert!(frame_generator_env("fsr", true, &mut args.clone()).is_empty());
        assert_eq!(frame_generator_env("off", true, &mut args.clone()), [("BOGDY_FRAME_GENERATION", "off")]);
        // A version without the Play page's switches has no XeSS: FSR's frame generation stays.
        let mut kept = args.clone();
        assert!(frame_generator_env("xess", false, &mut kept).is_empty());
        assert_eq!(kept, args);
        assert_eq!(frame_generator_env("xess", true, &mut args), [("BOGDY_XESS_FG", "2")]);
        assert_eq!(args, ["-Console"]);
    }

    /// The start scripts of V1.7 (no Play page switches, F10 menu only) and V1.8, in short.
    const V17_START: &str = "param([switch]$SkipPreparation,\n    [ValidateRange(50,97)][Nullable[int]]$TextureRoomPercent,\n    [ValidateRange(0,8192)][Nullable[int]]$TextureTargetReserveMB)\n$env:BOGDY_DATA_DIR = $data\n";
    const V18_START: &str = "param([switch]$SkipPreparation,\n    [ValidateRange(50,97)][Nullable[int]]$TextureRoomPercent,\n    [ValidateRange(0,8192)][Nullable[int]]$TextureTargetReserveMB)\nif ($env:VICTORY_LAUNCHER_SWITCHES) { }\n$env:BOGDY_DATA_DIR = $data\n";

    #[test]
    fn should_tell_what_a_start_script_takes_when_it_is_v17_v18_or_older() {
        let v17 = script_facts(true, V17_START);
        assert!(!v17.launcher_switches && v17.settings_in_game && v17.texture_room_unused);
        let v18 = script_facts(true, V18_START);
        assert!(v18.launcher_switches && v18.settings_in_game && v18.texture_room_unused);
        // Profiles: nothing they hold reaches V1.7; V1.8 takes the Play page's switches.
        assert!(!v17.profiles_useful() && v18.profiles_useful());
        // A version that reads the settings file (its own table) and uses the texture arguments.
        let older = include_str!("testdata/play_amd_legacy.ps1");
        let f = script_facts(false, older);
        assert!(!f.settings_in_game && !f.texture_room_unused && !f.launcher_switches);
        assert!(f.profiles_useful() && ScriptFacts::default().profiles_useful());
        // Self-contained with its own table: the settings page still offers that table.
        assert!(!script_facts(true, "$menuAllowed = [ordered]@{\n}\n").settings_in_game);
        assert!(!script_facts(true, "param($TextureRoomPercent)\n$x = $TextureRoomPercent\n").texture_room_unused);
    }

    /// V2.0's start: its switch list with GPU_VENDOR.
    const V20_START: &str = "if ($env:VICTORY_LAUNCHER_SWITCHES) {\n    foreach ($kv in $env:VICTORY_LAUNCHER_SWITCHES.Split(';')) {\n        $k, $v = $kv.Split('=', 2)\n        if ($k -in @('XESS_FG', 'FRAME_GENERATION', 'HDR', 'UPSCALER_SCALE', 'GPU_VENDOR') -and $v -match '^[A-Za-z0-9.]{1,8}$') { }\n    }\n}\n";

    #[test]
    fn should_read_the_keys_a_start_script_lets_through() {
        assert_eq!(switch_keys(V20_START), ["XESS_FG", "FRAME_GENERATION", "HDR", "UPSCALER_SCALE", "GPU_VENDOR"]);
        assert!(switch_keys(V17_START).is_empty());
        let v20 = script_facts(true, V20_START);
        assert!(v20.gpu_vendor);
        let v18 = script_facts(true, V18_START);
        assert!(!v18.gpu_vendor);
        // The real V1.8 start (this repository's script is the pre-beta.23 one): no GPU_VENDOR.
        assert!(!script_facts(false, include_str!("testdata/play_amd_legacy.ps1")).gpu_vendor);
    }

    #[test]
    fn should_send_the_vendor_only_to_an_engine_that_takes_it() {
        let v18 = script_facts(true, V18_START);
        let v20 = script_facts(true, V20_START);
        // V1.8: exactly launcher 1.3.0's switches.
        assert!(vendor_switches(&v18).is_empty());
        // Whatever card the PC has, the engine is told AMD and nothing else.
        assert_eq!(vendor_switches(&v20), ["GPU_VENDOR=AMD"]);
        assert_eq!(VENDOR, "AMD");
    }

    #[test]
    fn should_set_the_play_choices_of_a_profile_when_the_version_takes_them() {
        let builtin = |id: &str| builtin_profiles().into_iter().find(|(b, _)| *b == id).unwrap().1;
        assert_eq!(builtin("quality").quality, "quality");
        assert_eq!(builtin("performance").quality, "performance");
        assert_eq!(builtin("rt-pretty").quality, "", "leaves the choice as it is");
        let start = Config { quality: "quality".into(), frame_generator: "xess".into(), hdr_off: true, ..Default::default() };
        // V1.7 and earlier: the Play page's choices are left as they are.
        let mut c = start.clone();
        apply_play_choices(&mut c, &builtin("performance"), false);
        assert_eq!((c.quality.as_str(), c.frame_generator.as_str(), c.hdr_off), ("quality", "xess", true));
        // V1.8: the profile's.
        apply_play_choices(&mut c, &builtin("performance"), true);
        assert_eq!((c.quality.as_str(), c.frame_generator.as_str(), c.hdr_off), ("performance", "fsr", false));
        // A profile saved by launcher 1.2 has none of them: the current choices stay.
        let old: Profile = serde_json::from_str(r#"{"settings":{},"texture_room":80,"ray_tracing":false}"#).unwrap();
        assert_eq!((old.quality.as_str(), old.frame_generator.as_str(), old.hdr_off), ("", "", None));
        let mut c = start.clone();
        apply_play_choices(&mut c, &old, true);
        assert_eq!((c.quality.as_str(), c.frame_generator.as_str(), c.hdr_off), ("quality", "xess", true));
        // A hand-edited value is not taken.
        let odd = Profile { quality: "ultra".into(), frame_generator: "bogus".into(), ..Default::default() };
        let mut c = start;
        apply_play_choices(&mut c, &odd, true);
        assert_eq!((c.quality.as_str(), c.frame_generator.as_str()), ("quality", "xess"));
    }

    #[test]
    fn should_take_a_game_folder_only_when_empty_unchanged_or_existing() {
        let here = std::env::temp_dir();
        assert!(game_dir_acceptable("", "C:\\old"));
        assert!(game_dir_acceptable("C:\\gone-away-folder-xyz", "C:\\gone-away-folder-xyz"));
        assert!(game_dir_acceptable(&here.display().to_string(), ""));
        assert!(!game_dir_acceptable("C:\\no-such-folder-victory-xyz", ""));
    }

    #[test]
    fn should_remove_a_partial_install_when_it_returns() {
        let root = std::env::temp_dir().join(format!("victory-partial-{}", std::process::id()));
        std::fs::create_dir_all(root.join("v9.9.9.staging").join("scripts")).unwrap();
        std::fs::write(root.join("v9.9.9.zip.part"), b"x").unwrap();
        drop(PartialInstall { zip: root.join("v9.9.9.zip.part"), staging: root.join("v9.9.9.staging") });
        assert!(!root.join("v9.9.9.zip.part").exists() && !root.join("v9.9.9.staging").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Each `STRINGS` table literal holds a key once: a second one silently wins over the first.
    #[test]
    fn should_have_each_i18n_key_once_per_table() {
        let script = include_str!("../../ui/app.js");
        let mut blocks: Vec<&str> = Vec::new();
        let head = script.split("const STRINGS = {").nth(1).expect("STRINGS");
        blocks.push(head.split("  en: {").next().unwrap());
        blocks.push(head.split("  en: {").nth(1).unwrap().split("\n};").next().unwrap());
        for part in script.split("Object.assign(STRINGS.").skip(1) {
            blocks.push(part.split("});").next().unwrap());
        }
        for block in blocks {
            let mut seen = std::collections::BTreeSet::new();
            for key in block.split('\'').collect::<Vec<_>>().windows(2).filter(|w| w[1].trim_start().starts_with(':')).map(|w| w[0]) {
                // A key is a whole quoted token directly before `:` that is not text itself.
                if key.contains(' ') || key.is_empty() {
                    continue;
                }
                assert!(seen.insert(key), "i18n key {key} twice in one table");
            }
        }
    }

    #[test]
    fn ray_tracing_wins_and_prepares_its_first_starts() {
        let script = include_str!("testdata/play_amd_legacy.ps1");
        assert!(experiments_of(script).contains(&RT_SET.to_string()));
        let tag = "v0.2.0-beta.12";
        let mut c = Config { skip_preparation: true, experiment: "cap-20".into(), ..Default::default() };
        // Off: the test mode and the saved preparation choice, as before.
        assert_eq!(mode_args(&c, tag, script), (vec!["-SkipPreparation".to_string(), "-Experiment".into(), "cap-20".into()], false));
        // On: rt-lite over the test mode, prepared on its first two starts of a version.
        c.ray_tracing = true;
        assert_eq!(mode_args(&c, tag, script), (vec!["-Experiment".to_string(), RT_SET.into()], true));
        c.rt_prepared.insert(tag.into(), 1);
        assert!(mode_args(&c, tag, script).1);
        c.rt_prepared.insert(tag.into(), RT_PREPARED_STARTS);
        assert_eq!(mode_args(&c, tag, script), (vec!["-SkipPreparation".to_string(), "-Experiment".into(), RT_SET.into()], false));
        // Another version prepares again.
        assert!(mode_args(&c, "v0.2.0-beta.13", script).1);
        // Without "skip preparation" every start prepares anyway.
        c.skip_preparation = false;
        assert_eq!(mode_args(&c, tag, script).0, ["-Experiment", RT_SET]);
        // A version without the set: no ray tracing, the test mode instead.
        let old = "[ValidateSet('none','cap-20')][string]$Experiment='none'";
        assert_eq!(mode_args(&c, "v0.2.0-beta.11", old), (vec!["-Experiment".to_string(), "cap-20".into()], false));
    }

    #[test]
    fn menu_values_match_the_legacy_launcher_script() {
        let script = include_str!("testdata/play_amd_legacy.ps1");
        for (key, values) in MENU_ALLOWED {
            assert!(script.contains(key), "{key} missing from PLAY_AMD.ps1");
            for v in values.iter().filter(|v| !v.is_empty()) {
                assert!(script.contains(&format!("'{v}'")), "{key}={v} not accepted by PLAY_AMD.ps1");
            }
        }
    }

    /// The launcher's fallback table matches the legacy fixture's `$menuAllowed`, key for key and value for value:
    /// what the page saves is what a start applies (the runtime's F10 menu is tied to the same
    /// block by `every_value_the_menu_saves_is_one_the_launcher_takes`).
    #[test]
    fn should_hold_the_scripts_table_when_the_launcher_is_built() {
        use std::collections::BTreeSet;
        let sets = |t: settings::Table| t.into_iter().map(|(k, v)| (k, v.into_iter().collect::<BTreeSet<_>>())).collect::<BTreeMap<_, _>>();
        let script = settings::table_of_script(include_str!("testdata/play_amd_legacy.ps1"));
        assert!(script.len() >= 20, "{script:?}");
        assert_eq!(sets(settings::table_of(MENU_ALLOWED)), sets(script));
    }

    /// The settings page has a control for every key of the table (the picture is on the Play
    /// page), and offers no value the table does not take.
    #[test]
    fn should_offer_every_setting_of_the_table_when_the_page_is_drawn() {
        let page = include_str!("../../ui/index.html");
        // Keys the page already has a control for, shown once the chosen version's script names them.
        let later = ["VICTORY_FPS_CAP"];
        let mut seen = Vec::new();
        for part in page.split("data-key=\"").skip(1) {
            let key = &part[..part.find('"').expect("a closed attribute")];
            seen.push(key.to_string());
            let Some((_, allowed)) = MENU_ALLOWED.iter().find(|(k, _)| *k == key) else {
                assert!(later.contains(&key), "{key} is not a setting");
                continue;
            };
            let control = &part[..part.find("</div>").or_else(|| part.find("</label>")).unwrap_or(part.len())];
            let values: Vec<&str> = if control.contains("data-on=\"") {
                let attr = |name: &str| control.split(&format!("{name}=\"")).nth(1).and_then(|r| r.split('"').next()).unwrap_or_default();
                // An "off" of several: the first one the version takes (`|` between them).
                std::iter::once(attr("data-on")).chain(attr("data-off").split('|')).collect()
            } else {
                control.split("<option value=\"").skip(1).filter_map(|r| r.split('"').next()).collect()
            };
            assert!(values.len() >= 2, "{key}: {values:?}");
            for v in values {
                assert!(allowed.contains(&v) || (key == "VICTORY_MOUSE_CAPTURE" && v == "0"), "{key}={v} is not in the table");
            }
        }
        assert!(page.contains("id=\"play-picture\""));
        for (key, _) in MENU_ALLOWED.iter().filter(|(k, _)| *k != "VICTORY_MENU_PICTURE") {
            assert!(seen.iter().any(|s| s == key), "{key} has no control on the settings page");
        }
        for key in later {
            assert!(seen.iter().any(|s| s == key), "{key} has no control on the settings page");
        }
    }

    #[test]
    fn a_start_after_the_launchers_preparation_does_not_prepare_again() {
        let rt = (vec!["-Experiment".to_string(), RT_SET.into()], true);
        assert_eq!(prepared_by_launcher(rt.clone(), false), rt);
        assert_eq!(prepared_by_launcher(rt, true), (vec!["-SkipPreparation".to_string(), "-Experiment".into(), RT_SET.into()], false));
        let skip = (vec!["-SkipPreparation".to_string()], false);
        assert_eq!(prepared_by_launcher(skip.clone(), true), skip);
    }

    #[test]
    fn the_start_mode_names_its_set() {
        let script = include_str!("testdata/play_amd_legacy.ps1");
        let mut c = Config::default();
        assert_eq!(start_mode(&c, script), "normal");
        c.experiment = "cap-20".into();
        assert_eq!(start_mode(&c, script), "cap-20");
        c.ray_tracing = true;
        assert_eq!(start_mode(&c, script), RT_SET);
        c.experiment = "no-such".into();
        c.ray_tracing = false;
        assert_eq!(start_mode(&c, script), "normal");
    }

    #[test]
    fn profiles_hold_values_the_settings_accept() {
        let ids: Vec<&str> = builtin_profiles().iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, ["quality", "performance", "rt-pretty"]);
        for (_, p) in builtin_profiles() {
            for (k, v) in &p.settings {
                assert!(PROFILE_KEYS.contains(&k.as_str()));
                assert!(MENU_ALLOWED.iter().any(|(key, vs)| key == k && vs.contains(&v.as_str())), "{k}={v}");
            }
            assert!((50..=97).contains(&p.texture_room));
        }
        assert!(builtin_profiles()[2].1.ray_tracing);
        let current = BTreeMap::from([("VICTORY_FPS_LINE".to_string(), "1".to_string()), ("VICTORY_MENU_PICTURE".to_string(), "series-x".to_string())]);
        let merged = merged_with(&current, &builtin_profiles()[1].1);
        assert_eq!(merged.get("VICTORY_FPS_LINE").map(String::as_str), Some("1"));
        assert_eq!(merged.get("VICTORY_MENU_PICTURE").map(String::as_str), Some("series-s-fsr"));
        assert!(valid_profile_name("Mi perfil"));
        for bad in ["", " x", "quality", "a\nb", &"x".repeat(33)] {
            assert!(!valid_profile_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn only_unfinished_downloads_are_partial() {
        assert!(partial_name("v0.2.0-beta.9.zip.part"));
        assert!(partial_name("v0.2.0-beta.9.staging"));
        assert!(!partial_name("v0.2.0-beta.9"));
        assert!(!partial_name("cache.staging"));
        assert!(!partial_name("..\\x.zip.part"));
    }

    #[test]
    fn old_logs_are_files_past_thirty_days() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-logs-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub.log")).unwrap();
        std::fs::write(dir.join("a-runtime.log"), b"abc").unwrap();
        std::fs::write(dir.join("shader.bin"), b"abc").unwrap();
        let now = std::time::SystemTime::now();
        assert!(old_logs(&dir, now).is_empty());
        let later = now + std::time::Duration::from_secs((OLD_LOG_DAYS + 1) * 86_400);
        let old = old_logs(&dir, later);
        assert_eq!(old.len(), 1);
        assert!(old[0].0.ends_with("a-runtime.log"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The clean-up never takes a log of the last week, whatever its limit becomes.
    #[test]
    fn should_keep_the_logs_of_the_last_seven_days_when_cleaning() {
        const _: () = assert!(OLD_LOG_DAYS >= 7);
        let dir = std::env::temp_dir().join(format!("victory-launcher-week-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a-runtime.log"), b"abc").unwrap();
        let in_a_week = std::time::SystemTime::now() + std::time::Duration::from_secs(7 * 86_400);
        assert!(old_logs(&dir, in_a_week).is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A runtime log of `windows` world windows at `ms` a frame, last written `age` seconds ago.
    fn put_run(dir: &Path, name: &str, windows: u32, ms: f64, age: u64, launch: Option<&str>) {
        let mut text = String::from("\x1b[2m2026-12-05T10:00:00.000000Z\x1b[0m \x1b[32m INFO\x1b[0m x: started\n");
        for i in 0..windows {
            let (m, s) = (i * 5 / 60, i * 5 % 60);
            text += &format!("\x1b[2m2026-12-05T10:{m:02}:{s:02}.000000Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mvictory_gpu::host\x1b[0m: frame times: 100 frames, median {ms:.1} ms, p95 1, p99 1, longest 1; 0 over 100 ms,\n");
            text += &format!("\x1b[2m2026-12-05T10:{m:02}:{s:02}.000100Z\x1b[0m \x1b[32m INFO\x1b[0m x: 20.0 fps, 4000 draws/frame, dropped 0\n");
        }
        text += "\x1b[2m2026-12-05T10:59:00.000000Z\x1b[0m \x1b[31mERROR\x1b[0m x: failed\n";
        let path = dir.join(format!("{name}-runtime.log"));
        std::fs::write(&path, text).unwrap();
        let when = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(when).unwrap();
        if let Some(launch) = launch {
            std::fs::write(dir.join(format!("{name}-runtime.log.launch.json")), launch).unwrap();
        }
    }

    #[test]
    fn should_compare_the_newest_run_with_the_played_one_before_when_the_logs_are_read() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(last_runs(&dir), LastRun::default());
        let launch = r#"{"Picture":"series-s-fsr","Experiment":"b22h","Executable":"C:\\somewhere\\victory-amd.exe"}"#;
        put_run(&dir, "20261203-a", 12, 50.0, 3000, Some(launch));
        // A start that never drew the game: passed over as "the run before".
        put_run(&dir, "20261204-b", 0, 50.0, 2000, None);
        put_run(&dir, "20261205-c", 12, 40.0, 1000, Some(launch));
        // Not a runtime log.
        std::fs::write(dir.join("20261205-d-prepare.log"), "x").unwrap();
        let r = last_runs(&dir);
        let (last, previous, delta) = (r.last.unwrap(), r.previous.unwrap(), r.delta.unwrap());
        assert_eq!((last.summary.all_fps, last.summary.world_windows, last.summary.errors), (Some(25.0), 12, 1));
        assert_eq!((last.picture.as_str(), last.mode.as_str()), ("series-s-fsr", "b22h"));
        assert_eq!(last.summary.minutes, 0.9);
        assert_eq!(previous.summary.all_fps, Some(20.0));
        assert!(last.when > previous.when);
        assert_eq!((delta.all_fps, delta.errors, delta.verdict), (Some(5.0), 0, "better"));
        assert!(r.same_settings);
        // Only a run that was not played: shown as such, with nothing to compare.
        put_run(&dir, "20261205-e", 0, 50.0, 10, None);
        let r = last_runs(&dir);
        assert_eq!((r.last.as_ref().map(|l| l.summary.windows), r.delta.is_none(), r.same_settings), (Some(0), true, false));
        assert_eq!(r.previous.map(|p| p.summary.all_fps), Some(Some(25.0)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// This PC's own logs and checks (run with --ignored): they are read without failing.
    #[test]
    #[ignore]
    fn reads_this_pcs_last_run_and_checks() {
        let started = std::time::Instant::now();
        let r = last_runs(&runtime_logs_dir().unwrap());
        println!("last run in {:?}: {r:?}", started.elapsed());
        assert!(r.last.is_some());
        let private = local_app_data().unwrap().join("VIctoryBogdy");
        println!("free: {:?} GiB, memory: {:?} MiB, driver: {:?}", pcinfo::free_gb(&private), pcinfo::memory_now(), pcinfo::driver_present());
        println!("orphan marks: {}", prepare::orphan_marks(&versions_dir().unwrap()));
        println!("clean items: {:?}", clean_items(&read_config().selected));
    }

    /// The F10 menu of this tree's runtime (`ITEMS` of `host/menu.rs`): every setting and value it
    /// saves is one the launcher's table takes and the page offers, and the launcher has no key
    /// the menu does not have.
    #[test]
    fn should_offer_every_value_the_f1_menu_saves_when_the_runtime_is_this_trees() {
        let menu = include_str!("../../../runtime/crates/victory-gpu/src/host/menu.rs");
        let page = include_str!("../../ui/index.html");
        let quoted = |text: &str| text.split('"').nth(1).map(str::to_string);
        let constant = |name: &str| menu.lines().find(|l| l.starts_with(&format!("const {name}: "))).and_then(|l| quoted(l.split_once('=')?.1));
        let unset_on = menu.lines().find(|l| l.starts_with("const UNSET_ON")).expect("UNSET_ON");
        let pairs = |list: &str| list.split("(\"").skip(1).filter_map(|p| p.split('"').next().map(str::to_string)).collect::<Vec<_>>();
        let mut keys = Vec::new();
        for line in menu.lines().filter(|l| l.trim_start().starts_with("Item { var: ")) {
            let var = line.split("var: ").nth(1).unwrap().split(',').next().unwrap().trim();
            let key = if var.starts_with('"') { var.trim_matches('"').to_string() } else { constant(var).unwrap_or_else(|| panic!("{var} is not a constant")) };
            let list = line.split("values: ").nth(1).unwrap().split(", live:").next().unwrap();
            let values = if list.trim() == "UNSET_ON" { pairs(unset_on.split_once('=').unwrap().1) } else { pairs(list) };
            assert!(values.len() >= 2, "{key}: {values:?}");
            let (_, allowed) = MENU_ALLOWED.iter().find(|(k, _)| *k == key).unwrap_or_else(|| panic!("{key} of the F10 menu is not in the table"));
            // The page's control for the key: the picture's select, or the `data-key` one.
            let control = if key == "VICTORY_MENU_PICTURE" {
                page.split("id=\"play-picture\"").nth(1).and_then(|r| r.split("</select>").next())
            } else {
                page.split(&format!("data-key=\"{key}\"")).nth(1).map(|r| &r[..r.find("</div>").or_else(|| r.find("</label>")).unwrap_or(r.len())])
            }
            .unwrap_or_else(|| panic!("{key} has no control"));
            for v in &values {
                assert!(allowed.contains(&v.as_str()), "{key}={v} of the F10 menu is not in the table");
                let offered = if control.contains("data-on=\"") {
                    let attr = |name: &str| control.split(&format!("{name}=\"")).nth(1).and_then(|r| r.split('"').next()).unwrap_or_default();
                    attr("data-on") == v || attr("data-off").split('|').any(|o| o == v)
                } else {
                    control.contains(&format!("<option value=\"{v}\""))
                };
                assert!(offered, "{key}={v} of the F10 menu cannot be chosen on the page");
            }
            keys.push(key);
        }
        assert!(keys.len() >= 23, "{keys:?}");
        for (key, _) in MENU_ALLOWED {
            assert!(keys.iter().any(|k| k == key), "{key} is not a setting of the F10 menu");
        }
    }

    /// "Recommended" on the settings page and the 16 GB preset are the same picture.
    #[test]
    fn should_reset_to_the_presets_defaults_when_recommended_is_pressed() {
        let script = include_str!("../../ui/app.js");
        let block = script.split("const RECOMMENDED = {").nth(1).and_then(|r| r.split("};").next()).expect("RECOMMENDED");
        for (key, value) in advice::DEFAULT_SETTINGS {
            assert!(block.contains(&format!("{key}: '{value}'")), "{key} is not '{value}' in the page's defaults");
        }
        assert_eq!(advice::DEFAULT_SETTINGS.iter().find(|(k, _)| *k == "VICTORY_MENU_PICTURE").map(|(_, v)| *v), Some(DEFAULT_PICTURE));
        assert_eq!(advice::DEFAULT_SETTINGS.iter().find(|(k, _)| *k == "VICTORY_MENU_FRAMEGEN").map(|(_, v)| *v), Some(DEFAULT_FRAMEGEN));
        assert!(script.contains(&format!("texture_room: {}, skip_preparation: false", advice::DEFAULT_TEXTURE_ROOM)));
    }

    #[test]
    fn the_issue_link_is_the_repositorys_with_the_template() {
        let url = issue_url("## Version / Versión\n- v0.2.0-beta.15 (launcher 0.1.5)\n").unwrap();
        assert!(url.starts_with("https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues/new?title="), "{url}");
        assert!(url.contains("title=%5Bperf%5D+v0.2.0-beta.15"), "{url}");
        assert!(issue_url(&"x".repeat(9000)).is_err());
    }

    /// Only preparations the script noted as completed count (a start closed while preparing does not).
    #[test]
    fn rt_preparations_count_when_completed() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-marker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("prepared-sets.txt");
        assert_eq!(completed_preparations(&marker, RT_SET), 0);
        std::fs::write(&marker, "\u{feff}rt-lite\r\nrt\r\nrt-lite\r\n").unwrap();
        assert_eq!(completed_preparations(&marker, RT_SET), 2);
        assert_eq!(completed_preparations(&marker, "rt"), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    const BETA23_SCRIPT: &str = include_str!("testdata/play_amd_beta23.ps1");
    /// The first beta.23 packages' script, before the engine's rename (LARP_ switches, larp-cache).
    const BETA23_EARLY_SCRIPT: &str = include_str!("testdata/play_amd_beta23_early.ps1");

    #[test]
    fn should_tell_a_beta23_package_by_its_number_or_its_folder_when_it_is_installed() {
        let old = include_str!("testdata/play_amd_legacy.ps1");
        // By number: beta.23 and every later version.
        for tag in ["v0.2.0-beta.23", "v0.2.0-beta.24", "v0.2.0-beta.23.1", "v0.2.0", "v0.3.0-beta.1"] {
            assert!(self_contained_by(tag, false, old), "{tag}");
        }
        // Earlier ones keep the tables and the launcher's preparation.
        for tag in ["v0.2.0-beta.22", "v0.2.0-beta.9", "v0.2.0-beta.22.9", "v0.1.0-alpha.1"] {
            assert!(!self_contained_by(tag, false, old), "{tag}");
        }
        // By the folder, whatever its name says: the replacement shaders beside the program, or its start script.
        assert!(self_contained_by("v0.2.0-beta.22", true, old));
        assert!(self_contained_by("v0.2.0-beta.22", false, BETA23_SCRIPT));
        assert!(self_contained_by("v0.2.0-beta.22", false, BETA23_EARLY_SCRIPT), "the engine's earlier switches");
        assert!(BETA23_SCRIPT.contains("BOGDY_DATA_DIR") && !BETA23_SCRIPT.contains("LARP_DATA_DIR"));
    }

    #[test]
    fn should_never_hold_a_start_when_a_background_preparation_runs() {
        let t = std::time::Instant::now();
        stop_background();
        assert!(t.elapsed().as_millis() < 100, "nothing running: no wait");
    }

    const V1_PLAY: &str = include_str!("testdata/play_amd_v1.ps1");
    const V1_PREPARE: &str = include_str!("testdata/prepare_amd_v1.ps1");

    #[test]
    fn should_treat_v1_releases_as_newer_and_self_contained_when_numbered_v1() {
        let old = include_str!("testdata/play_amd_legacy.ps1");
        for tag in ["v1.0.0", "v1.0.0-rc1", "v1.0.0-rc.1", "v1.0.1", "v1.1.0", "v2.0.0"] {
            assert!(valid_tag(tag), "{tag}");
            assert!(self_contained_by(tag, false, old), "{tag}");
            assert!(version_key(tag) > version_key("v0.2.0-beta.23"), "{tag}");
        }
        assert!(version_key("v1.0.0-rc1") < version_key("v1.0.0"));
        assert!(version_key("v1.0.0") < version_key("v1.0.1"));
        let mut tags = vec!["v1.0.1", "v0.2.0-beta.23", "v1.0.0", "v1.0.0-rc1", "v0.2.0-beta.9"];
        tags.sort_by_key(|t| version_key(t));
        assert_eq!(tags, ["v0.2.0-beta.9", "v0.2.0-beta.23", "v1.0.0-rc1", "v1.0.0", "v1.0.1"]);
    }

    #[test]
    fn should_play_and_prepare_the_v1_package_with_its_own_scripts() {
        assert!(self_contained_by("v1.0.0", false, V1_PLAY));
        assert!(V1_PLAY.contains("BOGDY_DATA_DIR") && V1_PLAY.contains("'bogdy-cache'"));
        assert!(V1_PLAY.contains("[string]$Console='series-x'"));
        assert_eq!(experiments_of(V1_PLAY), ["wave64", "threads-default"]);
        assert_eq!(picture_args("1080p-fsr", V1_PLAY)[..4], ["-Console", "series-x", "-Picture", "1080p-fsr"]);
        // V1's program prepares with `prepare` (not the old `preload`), through its script.
        assert!(V1_PREPARE.contains("-ArgumentList @('prepare')") && !V1_PREPARE.contains("'preload'"));
        assert!(V1_PREPARE.contains("Write-Host \"Preparing shaders and pipelines into $CacheDirectory (log: $log)\""));
        assert!(V1_PREPARE.contains("-RedirectStandardOutput ($log + '.stdout.log')"));
        assert!(V1_PREPARE.contains(r"'pipelines\created-pipelines.bin'"));
        let (script, exe, logs) = (Path::new(r"D:\v\scripts\PREPARE_AMD.ps1"), Path::new(r"D:\v\victory-amd.exe"), Path::new(r"D:\l"));
        assert_eq!(engineprep::script_args(script, exe, logs, "wave64", V1_PREPARE)[9..], ["-Experiment", "wave64"]);
        assert_eq!(engineprep::script_args(script, exe, logs, "normal", V1_PREPARE).len(), 9);
    }

    #[test]
    fn should_tell_a_package_apart_by_the_files_of_its_folder() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-b23-layout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let old = include_str!("testdata/play_amd_legacy.ps1");
        assert!(!self_contained("v0.2.0-beta.22", &dir, old));
        std::fs::create_dir_all(dir.join("shader-replace")).unwrap();
        assert!(self_contained("v0.2.0-beta.22", &dir, old));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn should_hand_on_the_beta23_switches_and_skip_the_intro_only_when_asked() {
        let parent = |k: &str| match k {
            "VICTORY_MIMALLOC" => Some("1".to_string()),
            "VICTORY_ANTILAG2" => Some("0".to_string()),
            "VICTORY_SKIP_INTRO" => Some("0".to_string()),
            "VICTORY_TITLE_USED_MB" => Some(String::new()),
            "VICTORY_SOMETHING_ELSE" => Some("1".to_string()),
            _ => None,
        };
        let get = |env: &[(String, String)], k: &str| env.iter().find(|(e, _)| e == k).map(|(_, v)| v.clone());
        // Off by default: the switches as the launcher's environment has them, nothing added.
        let off = own_start_env(false, parent);
        assert_eq!(off.len(), 3, "{off:?}");
        assert_eq!((get(&off, "VICTORY_MIMALLOC"), get(&off, "VICTORY_ANTILAG2"), get(&off, "VICTORY_SKIP_INTRO")), (Some("1".into()), Some("0".into()), Some("0".into())));
        assert_eq!(get(&off, "VICTORY_SOMETHING_ELSE"), None);
        // The player's choice wins.
        let on = own_start_env(true, parent);
        assert_eq!(on.iter().filter(|(k, _)| k == "VICTORY_SKIP_INTRO").count(), 1);
        assert_eq!(get(&on, "VICTORY_SKIP_INTRO"), Some("1".into()));
        assert_eq!(own_start_env(true, |_| None), [("VICTORY_SKIP_INTRO".to_string(), "1".to_string())]);
        assert!(!Config::default().skip_intro);
        // The beta23 script clears only its engine's own switches, never these.
        assert!(BETA23_SCRIPT.contains("Get-ChildItem env:BOGDY_*"));
        assert!(BETA23_EARLY_SCRIPT.contains("Get-ChildItem env:LARP_*"));
        assert!(!BETA23_SCRIPT.contains("env:VICTORY_*") && !BETA23_SCRIPT.contains("'VICTORY_*'"));
        for k in PASSED_THROUGH {
            assert!(!BETA23_SCRIPT.contains(&format!("Remove-Item env:{k}")), "{k} cleared by the beta23 script");
        }
    }

    #[test]
    fn should_not_hand_on_the_table_file_when_the_version_carries_its_own() {
        let found = Some(PathBuf::from(r"C:\x\bcpack-tables.bin"));
        assert_eq!(tables_for_start(true, found.clone()), None);
        assert_eq!(tables_for_start(false, found.clone()), found);
        assert_eq!(tables_for_start(false, None), None);
    }

    /// The V2.2 engine's own scripts (copied from the V2.2 engine source at 8e97f79, 2026-12-12).
    const V22_SCRIPT: &str = include_str!("testdata/play_amd_v22.ps1");
    const V22_PREPARE: &str = include_str!("testdata/prepare_amd_v22.ps1");
    const V22_ENV: &str = include_str!("testdata/env_amd_v22.ps1");

    #[test]
    fn shared_environment_enables_gpu_selection_and_prepare_matches_play() {
        let root = std::env::temp_dir().join(format!("launcher-env-{}", std::process::id())).join("v2.2.0-carreteras");
        let scripts = root.join("scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(scripts.join("PLAY_AMD.ps1"), V22_SCRIPT).unwrap();
        std::fs::write(scripts.join("ENV_AMD.ps1"), V22_ENV).unwrap();
        let text = start_source(&root).unwrap();
        let f = script_facts(true, &text);
        assert!(f.gpu_vendor && f.launcher_switches && f.vehicle_auto_center);
        // A configuration saved by an older launcher that chose NVIDIA starts exactly as an AMD one.
        let legacy: Config = serde_json::from_str(r#"{"gpu_vendor":"NVIDIA","nv_frame_generation":"dlss","mfg_unlocker":true,"ray_tracing":true,"rt_chosen":true}"#).unwrap();
        for config in [Config { ray_tracing: true, rt_chosen: true, ..Default::default() }, legacy] {
            let play = engine_env(&config, "v2.2.0-carreteras", &text, true, &mut Vec::new());
            assert_eq!(play, prepare_env(&config, "v2.2.0-carreteras", &root));
            assert!(play[0].1.contains("GPU_VENDOR=AMD"));
            let everything = play.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n").to_ascii_lowercase();
            for word in ["nvidia", "dlss", "streamline", "mfg", "reflex", "rtx"] {
                assert!(!everything.contains(word), "{word} in the start's environment: {everything}");
            }
            assert!(play[0].1.contains("RT=hardware"));
            // Automatic VRAM: the old slider's value is not sent, to PLAY or to PREPARE.
            let old = Config { texture_room: 65, ..config.clone() };
            let env = prepare_env(&old, "v2.2.0-carreteras", &root);
            assert!(env.contains(&("VICTORY_TEXTURE_ROOM_PERCENT".to_string(), "80".to_string())), "{env:?}");
        }
        std::fs::remove_file(scripts.join("PLAY_AMD.ps1")).unwrap();
        std::fs::remove_file(scripts.join("ENV_AMD.ps1")).unwrap();
        let _ = std::fs::remove_dir(&scripts);
        let _ = std::fs::remove_dir(&root);
        let _ = std::fs::remove_dir(root.parent().unwrap());
    }

    #[test]
    fn should_turn_ray_tracing_off_only_when_the_player_chose_it() {
        let switches = |c: &Config| engine_env(c, "v2.2.0", V22_SCRIPT, true, &mut Vec::new())[0].1.clone();
        assert!(!switches(&Config::default()).contains("RT="), "an upgrader's saved default");
        assert!(switches(&Config { rt_chosen: true, ..Default::default() }).contains("RT=off"));
        for (id, profile) in builtin_profiles() {
            assert_eq!(profile.rt_chosen, profile.ray_tracing, "{id}");
        }
    }

    #[test]
    fn should_not_lock_the_frame_generation_rows_from_v25() {
        let script = format!("{V22_SCRIPT}\n{V22_ENV}");
        let env = |tag: &str, g: &str| {
            engine_env(&Config { frame_generator: g.into(), ..Default::default() }, tag, &script, true, &mut Vec::new())
        };
        let has = |e: &[(String, String)], k: &str| e.iter().any(|(n, _)| n == k);
        for g in ["fsr", "xess"] {
            // 2.5 on: the choices are switches (the script makes them start values); no fixing variable.
            let v25 = env("v2.5.0-test3", g);
            assert!(!has(&v25, "BOGDY_FRAME_GENERATION") && !has(&v25, "BOGDY_FRAME_GENERATOR"), "{v25:?}");
            let switches = &v25[0].1;
            assert!(switches.contains(&format!("FRAME_GENERATOR={g}")) && switches.contains("FRAME_GENERATION=2x"), "{switches}");
            // 2.4: as before.
            let v24 = env("v2.4.0", g);
            assert!(v24.contains(&("BOGDY_FRAME_GENERATION".to_string(), "2x".to_string())), "{v24:?}");
        }
        // "Off" stays a fixed choice.
        let off = env("v2.5.0-test3", "off");
        assert!(off.contains(&("BOGDY_FRAME_GENERATION".to_string(), "off".to_string())), "{off:?}");
        assert!(providers::is_v25_or_later("v2.5.0") && providers::is_v25_or_later("v2.5.0-test3") && !providers::is_v25_or_later("v2.4.0"));
    }

    #[test]
    fn should_fix_the_engine_value_of_each_play_page_choice() {
        let script = format!("{V22_SCRIPT}\n{V22_ENV}");
        let env = |c: &Config| engine_env(c, "v2.2.0", &script, true, &mut Vec::new());
        let has = |e: &[(String, String)], k: &str, v: &str| e.contains(&(k.to_string(), v.to_string()));
        let amd = |frame_generator: &str, quality: &str| {
            env(&Config { frame_generator: frame_generator.into(), quality: quality.into(), ..Default::default() })
        };
        let unset = amd("", "");
        assert_eq!(unset.iter().filter(|(k, _)| k.starts_with("BOGDY_")).count(), 0, "{unset:?}");
        assert!(!unset[0].1.contains("FRAME_GENERATOR"));
        assert!(amd("fsr", "")[0].1.contains("FRAME_GENERATOR=fsr"));
        assert!(amd("xess", "")[0].1.contains("FRAME_GENERATOR=xess"));
        assert!(has(&amd("off", ""), "BOGDY_FRAME_GENERATION", "off"));
        assert!(has(&amd("", "performance"), "BOGDY_UPSCALER_SCALE", "0.5"));
        // A configuration of an earlier launcher with NVIDIA's choices loads and changes nothing.
        let legacy: Config = serde_json::from_str(r#"{"gpu_vendor":"NVIDIA","nv_frame_generation":"off","mfg_unlocker":true}"#).unwrap();
        assert_eq!(env(&legacy), env(&Config::default()));
        assert!(!has(&env(&legacy), "BOGDY_FRAME_GENERATION", "off"));
    }

    /// Audit A #2 of V3.0: every start says the launcher's version, so the engine's scripts tell this launcher
    /// (2.2.0 for the V3.0 engine, choices in settings.ini) from the published 2.0.0/2.1.0, which never send it
    /// (choices forced from the environment); it never asks for a new preparation.
    #[test]
    fn should_tell_the_engine_the_launcher_version_without_changing_the_preparation_mark() {
        let config = Config::default();
        let env = engine_env(&config, "v2.2.0", V22_SCRIPT, true, &mut Vec::new());
        assert!(env.contains(&("VICTORY_LAUNCHER_VERSION".to_string(), env!("CARGO_PKG_VERSION").to_string())), "{env:?}");
        // The engine (ENV_AMD.ps1, Test-BogdyLegacyLauncher) reads any value as a launcher that writes settings.ini.
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
        let without: Vec<_> = env.iter().filter(|(k, _)| k != "VICTORY_LAUNCHER_VERSION").cloned().collect();
        assert_eq!(engine_mark(&config, "normal", &env, "d"), engine_mark(&config, "normal", &without, "d"));
    }

    #[test]
    fn should_give_prepare_the_same_engine_environment_as_play() {
        // Both V2.2 scripts take the engine environment from the one shared file, which reads the launcher's switches.
        assert!(V22_SCRIPT.contains("ENV_AMD.ps1") && V22_PREPARE.contains("ENV_AMD.ps1"));
        assert!(V22_ENV.contains("VICTORY_LAUNCHER_SWITCHES"));
        // The launcher builds that environment once ([`engine_env`]) for PLAY and PREPARE alike.
        let config = Config { hdr_off: true, quality: "quality".into(), ..Default::default() };
        let play = engine_env(&config, "v2.2.0", V22_SCRIPT, true, &mut Vec::new());
        let prepare = engine_env(&config, "v2.2.0", V22_SCRIPT, true, &mut Vec::new());
        assert_eq!(play, prepare);
        let switches = &play.iter().find(|(k, _)| k == "VICTORY_LAUNCHER_SWITCHES").unwrap().1;
        assert!(switches.contains("HDR=0") && !switches.contains("UPSCALER_SCALE"), "{switches}");
        assert!(play.contains(&("BOGDY_UPSCALER_SCALE".to_string(), "0.667".to_string())), "{play:?}");
        // PREPARE takes only its own arguments: the shared environment carries the choices.
        for p in ["$Executable", "$LogDirectory", "$Experiment"] {
            assert!(V22_PREPARE.contains(p), "{p}");
        }
    }

    #[test]
    fn should_start_v22_with_arguments_and_switches_its_script_takes() {
        // Every argument the launcher passes to a V2.2 start is a parameter of its script.
        for p in ["$GameDirectory", "$Executable", "$PerformanceProfile", "$TextureRoomPercent", "$TextureTargetReserveMB", "$NoConsole", "$SkipPreparation", "$Experiment"] {
            assert!(V22_SCRIPT.contains(p), "{p} missing from the V2.2 script");
        }
        // Every switch the launcher sends is one the script hands on, in a form it accepts.
        for key in ["XESS_FG", "FRAME_GENERATION", "HDR", "UPSCALER_SCALE", "VEHICLE_AUTO_CENTER", "REVERB_BYPASS", "GPU_VENDOR"] {
            assert!(V22_ENV.contains(&format!("'{key}'")), "{key} not taken by the V2.2 scripts (ENV_AMD.ps1)");
        }
        let switches = launcher_switches(&[("BOGDY_XESS_FG", "2")], true, "quality", true);
        for kv in switches.split(';') {
            let (_, v) = kv.split_once('=').unwrap();
            assert!(v.len() <= 8 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'), "{kv}");
        }
        assert!(V22_ENV.contains("VICTORY_LAUNCHER_SWITCHES"));
        assert!(V22_SCRIPT.contains("(V2.2)"), "this is the V2.2 script");
    }

    #[test]
    fn should_start_beta23_with_arguments_its_script_takes() {
        // Every argument the launcher passes must be a parameter of the beta23 script.
        for p in ["$GameDirectory", "$Executable", "$PerformanceProfile", "$TextureRoomPercent", "$TextureTargetReserveMB", "$NoConsole", "$SkipPreparation", "$Console", "$Picture", "$FsrFrameGeneration", "$FrameGenerationStartOff", "$FsrFallback", "$Experiment"] {
            assert!(BETA23_SCRIPT.contains(p), "{p} missing from the beta23 script");
        }
        assert_eq!(picture_args("series-s-fsr", BETA23_SCRIPT), ["-Console", "series-s", "-FsrFrameGeneration", "-FrameGenerationStartOff", "-FsrFallback"]);
        assert_eq!(picture_args("1080p-fsr", BETA23_SCRIPT)[..4], ["-Console", "series-x", "-Picture", "1080p-fsr"]);
        assert_eq!(experiments_of(BETA23_SCRIPT), ["wave64", "threads-default"]);
        // Its logs go where the launcher reads them, with the start's note beside each.
        assert!(BETA23_SCRIPT.contains(r"amd-preload-v1\logs") && BETA23_SCRIPT.contains("-runtime.log") && BETA23_SCRIPT.contains(".launch.json") && BETA23_SCRIPT.contains(".stdout.log"));
        assert!(BETA23_SCRIPT.contains("'bogdy-cache'"), "the pipeline cache the launcher reads");
        // It renames the cache of the engine's earlier name in place; the launcher falls back to that one until then.
        assert!(BETA23_SCRIPT.contains("('la' + 'rp-cache')") && BETA23_SCRIPT.contains("Rename-Item -LiteralPath $oldCache"));
        assert!(BETA23_EARLY_SCRIPT.contains("'larp-cache'"));
        // The earlier script took the same arguments.
        assert_eq!(experiments_of(BETA23_EARLY_SCRIPT), experiments_of(BETA23_SCRIPT));
    }

    #[test]
    fn should_start_beta23_in_series_x_without_fsr_when_no_picture_was_chosen_for_it() {
        // Whatever the F10 menu of the earlier betas holds, beta23 starts in the engine's Series X.
        for menu in [None, Some(""), Some("series-s-fsr"), Some("1080p-fsr")] {
            assert_eq!(start_picture(true, "", menu), "series-x", "{menu:?}");
        }
        let args = picture_args(&start_picture(true, "", Some("series-s-fsr")), BETA23_SCRIPT);
        assert_eq!(args, ["-Console", "series-x"]);
        assert!(!args.iter().any(|a| a.starts_with("-Fsr") || a == "-FrameGenerationStartOff" || a == "-Picture"));
        // The script's own default is the same console.
        assert!(BETA23_SCRIPT.contains("[string]$Console='series-x'"));
    }

    #[test]
    fn should_start_beta23_with_the_picture_chosen_for_it() {
        assert_eq!(start_picture(true, "series-s", Some("series-x")), "series-s");
        assert_eq!(picture_args(&start_picture(true, "series-s-fsr", None), BETA23_SCRIPT)[..3], ["-Console", "series-s", "-FsrFrameGeneration"]);
    }

    #[test]
    fn should_keep_the_old_default_picture_for_beta22_and_earlier() {
        assert_eq!(start_picture(false, "series-x", None), DEFAULT_PICTURE);
        assert_eq!(start_picture(false, "series-x", Some("")), DEFAULT_PICTURE);
        assert_eq!(start_picture(false, "", Some("native-1440p")), "native-1440p");
        assert_eq!(DEFAULT_PICTURE, "series-s-fsr");
    }

    #[test]
    fn should_accept_only_known_pictures_for_beta23() {
        for p in ["series-x", "series-s", "series-s-fsr", "1080p-fsr", "native-1440p", "1080p-to-1440p"] {
            assert!(known_picture(p), "{p}");
        }
        for p in ["", "8k", "Series-X", "series-x "] {
            assert!(!known_picture(p), "{p:?}");
        }
    }

    #[test]
    fn should_read_an_old_config_without_a_beta23_picture_as_not_chosen() {
        let c: Config = serde_json::from_str(r#"{"selected":"v0.2.0-beta.22","defaults_round":1}"#).unwrap();
        assert!(c.own_picture.is_empty());
    }

    #[test]
    fn should_update_the_launcher_by_itself_unless_the_config_says_not() {
        for old in [r#"{"selected":"v2.5.0"}"#, "{}"] {
            assert!(!serde_json::from_str::<Config>(old).unwrap().auto_update_off, "{old}");
        }
        let off: Config = serde_json::from_str(r#"{"auto_update_off":true}"#).unwrap();
        assert!(off.auto_update_off && !Config::default().auto_update_off);
    }

    #[test]
    fn should_keep_the_rx_9000_clean_shadows_on_for_a_config_without_the_key() {
        // A config written by launcher 1.8.0 (no such key) and an empty one: the switch is on.
        for old in [r#"{"selected":"v2.5.0","defaults_round":1}"#, "{}"] {
            let c: Config = serde_json::from_str(old).unwrap();
            assert!(!c.clean_local_shadows_off, "{old}");
        }
        // Off is kept across a save and a read; the default config still has it on.
        let off = Config { clean_local_shadows_off: true, ..Default::default() };
        let back: Config = serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert!(back.clean_local_shadows_off);
        assert!(!Config::default().clean_local_shadows_off);
    }

    #[test]
    fn should_keep_the_ps5_preset_off_for_old_configs_and_keep_the_choice_across_a_save() {
        // Configs of launcher 1.8.0 / 2.1.0 (no such key) and an empty one: off, the rest unchanged.
        for old in [r#"{"selected":"v2.7.0","defaults_round":1,"auto_update_off":true}"#, "{}"] {
            let c: Config = serde_json::from_str(old).unwrap();
            assert!(!c.preset_ps5, "{old}");
        }
        let old: Config = serde_json::from_str(r#"{"selected":"v2.7.0","auto_update_off":true,"f10":{"motion_blur":"off"}}"#).unwrap();
        assert_eq!((old.selected.as_str(), old.auto_update_off, old.f10.get("motion_blur").map(String::as_str)), ("v2.7.0", true, Some("off")));
        let on = Config { preset_ps5: true, selected: "v2.8.0".into(), ..Default::default() };
        let text = serde_json::to_string(&on).unwrap();
        assert!(text.contains("\"preset_ps5\":true"), "{text}");
        let back: Config = serde_json::from_str(&text).unwrap();
        assert!(back.preset_ps5 && back.selected == "v2.8.0");
        assert!(!Config::default().preset_ps5);
    }

    #[test]
    fn should_read_a_beta23_sessions_fps_from_its_log() {
        let dir = std::env::temp_dir().join(format!("victory-launcher-b23-logs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // The engine's log target since its rename (bogdy_gpu), and before it (larp_gpu) in the same log.
        let line = |s: u32| format!("2026-12-05T21:00:{s:02}.000000Z  INFO {}_gpu::host: frame times: 300 frames, median 33.3 ms, p95 40.0, p99 45.0, longest 60.0; 2 over 50 ms, 0 over 100 ms,\n", if s % 10 == 0 { "bogdy" } else { "larp" });
        let log = dir.join("20261205-210000-000-abcdef12-runtime.log");
        std::fs::write(&log, "2026-12-05T21:00:00.000000Z  INFO bogdy: started\n").unwrap();
        std::fs::write(dir.join("20261205-210000-000-abcdef12-runtime.log.stdout.log"), (0..12).map(|i| line(i * 5)).collect::<String>()).unwrap();
        std::fs::write(dir.join("20261205-210000-000-abcdef12-runtime.log.launch.json"), "\u{feff}{\"Engine\":\"bogdy\",\"Console\":\"series-s\",\"Picture\":\"series-s\",\"Experiment\":\"none\"}").unwrap();
        let run = last_runs(&dir);
        let last = run.last.expect("the run");
        assert_eq!(last.summary.windows, 12);
        assert_eq!((last.picture.as_str(), last.mode.as_str()), ("series-s", "normal"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn should_show_a_start_as_failed_only_when_it_ended_with_an_error_before_it_played() {
        let s = std::time::Duration::from_secs;
        assert!(failed_early(Some(1), s(3), false));
        assert!(failed_early(Some(-1_073_741_515), s(600), false), "a missing DLL during the first start's pipelines");
        assert!(failed_early(Some(1), s(20), true), "a few frames, then the error");
        assert!(!failed_early(Some(0), s(3), false));
        assert!(!failed_early(Some(1), s(1800), true), "closed after a session");
        assert_eq!(exit_why(Some(0xC000_0135_u32 as i32)), "dll");
        assert_eq!(exit_why(Some(0xC000_0005_u32 as i32)), "crash");
        assert_eq!(exit_why(Some(1)), "error");
        assert_eq!(exit_why(None), "other");
    }

    #[test]
    fn should_keep_the_last_plain_lines_of_what_a_failed_start_wrote() {
        let text = "\x1b[2m2026\x1b[0m \x1b[31mERROR\x1b[0m one\r\n\r\n   \ntwo\nthree\n";
        assert_eq!(tail_lines(text, 2), ["two", "three"]);
        assert_eq!(tail_lines(text, 10), ["2026 ERROR one", "two", "three"]);
        assert_eq!(tail_lines(&"y".repeat(1000), 1)[0].len(), 400);
        let dir = std::env::temp_dir().join(format!("victory-launcher-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let since = std::time::SystemTime::now() - std::time::Duration::from_secs(5);
        let err = dir.join("errors.txt");
        std::fs::write(&err, "game_scarlett_master.exe is not in C:\\nowhere\n").unwrap();
        // No log yet: the script's own words only.
        let parts = failure_parts(Some(&err), &dir, since);
        assert_eq!(parts.len(), 1);
        assert_eq!((parts[0].source, parts[0].lines[0].as_str()), ("script", "game_scarlett_master.exe is not in C:\\nowhere"));
        std::fs::write(dir.join("a-runtime.log"), "x\n".repeat(100) + "the end\n").unwrap();
        std::fs::write(dir.join("a-runtime.log.stdout.log"), "").unwrap();
        let parts = failure_parts(None, &dir, since);
        assert_eq!(parts.iter().map(|p| p.source).collect::<Vec<_>>(), ["log"]);
        assert_eq!(parts[0].lines.len(), TAIL_LINES);
        assert_eq!(parts[0].lines.last().map(String::as_str), Some("the end"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod local_release_tests {
    #[test]
    fn lists_local_test_zips_with_their_sha256() {
        let dir = std::env::temp_dir().join(format!("vbl-local-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("v2.4.0-test4.zip"), b"zip").unwrap();
        assert!(local_release_infos_in(&dir, &[]).is_empty(), "a zip without .sha256 is not listed");
        std::fs::write(dir.join("v2.4.0-test4.zip.sha256"), format!("{}  v2.4.0-test4.zip", "a".repeat(64))).unwrap();
        let found = local_release_infos_in(&dir, &["v2.4.0-test4".to_string()]);
        assert_eq!(found.len(), 1);
        assert!(found[0].installable && found[0].prerelease && found[0].installed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;

    #[test]
    fn should_know_the_v24_tags_with_test_and_rc_suffixes() {
        for tag in ["v2.4.0", "v2.4.0-test3", "v2.4.0-rc.1", "v2.4.1"] {
            assert!(valid_tag(tag) && providers::is_v22_or_later(tag) && providers::is_v24_or_later(tag), "{tag}");
        }
        assert!(!providers::is_v24_or_later("v2.3.0") && !providers::is_v24_or_later("v2.2.0-test1"));
        // A test comes before its release and after the version before; a release candidate after
        // every test of its version (whatever the numbers), still before the release.
        let mut tags = vec!["v2.4.0", "v2.4.0-rc.1", "v2.3.0", "v2.4.0-test3", "v2.4.0-test10"];
        tags.sort_by_key(|t| version_key(t));
        assert_eq!(tags, ["v2.3.0", "v2.4.0-test3", "v2.4.0-test10", "v2.4.0-rc.1", "v2.4.0"]);
    }

    #[test]
    fn should_take_a_local_test_zip_only_with_its_sha256() {
        let dir = std::env::temp_dir().join(format!("victory-localrel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(local_release_in(&dir, "v2.2.0"), Ok(None), "no zip: the normal download");
        std::fs::write(dir.join("v2.2.0.zip"), b"zip").unwrap();
        assert!(local_release_in(&dir, "v2.2.0").is_err(), "a zip without .sha256 is refused");
        std::fs::write(dir.join("v2.2.0.zip.sha256"), "nothex  v2.2.0.zip").unwrap();
        assert!(local_release_in(&dir, "v2.2.0").is_err());
        let sha = "AB".repeat(32);
        std::fs::write(dir.join("v2.2.0.zip.sha256"), format!("{sha}  v2.2.0.zip\n")).unwrap();
        assert_eq!(local_release_in(&dir, "v2.2.0"), Ok(Some((dir.join("v2.2.0.zip"), sha.to_ascii_lowercase()))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod picture_mode_tests {
    use super::*;

    const V23: &str = "# VICTORY_LAUNCHER_SWITCHES BOGDY-PICTURE-MODES BOGDY_DATA_DIR";

    fn start(script: &str, picture: &str) -> (Vec<(String, String)>, Vec<String>) {
        let config = Config { own_picture: picture.into(), ..Config::default() };
        let mut args = Vec::new();
        let env = engine_env(&config, "v2.3.0", script, true, &mut args);
        (env, args)
    }

    fn mode_of(env: &[(String, String)]) -> Option<&str> {
        env.iter().find(|(k, _)| k == "VICTORY_PICTURE_MODE").map(|(_, v)| v.as_str())
    }

    #[test]
    fn should_send_each_mode_with_its_console_to_play_and_prepare() {
        let (_, modes) = MENU_ALLOWED.iter().find(|(k, _)| *k == "VICTORY_MENU_PICTURE").unwrap();
        for picture in *modes {
            let (env, args) = start(V23, picture);
            assert_eq!(mode_of(&env), Some(*picture));
            let console = if picture.starts_with("series-s") { "series-s" } else { "series-x" };
            assert_eq!(args, ["-Console", console], "{picture}");
        }
    }

    #[test]
    fn should_leave_the_picture_to_the_game_when_none_is_chosen_or_the_version_has_no_modes() {
        for (script, picture) in [(V23, ""), ("# VICTORY_LAUNCHER_SWITCHES", "series-s")] {
            let (env, args) = start(script, picture);
            assert_eq!(mode_of(&env), None);
            assert!(!args.iter().any(|a| a == "-Console"));
        }
    }

    #[test]
    fn should_ask_a_new_preparation_when_the_picture_mode_changes() {
        let c = Config::default();
        let mark = |picture| engine_mark(&c, "normal", &start(V23, picture).0, "d");
        assert_ne!(mark("series-s"), mark("native-1440p"));
    }
}

#[cfg(test)]
mod ultrawide_tests {
    use super::*;

    const V24_START: &str = "$x = $env:VICTORY_LAUNCHER_SWITCHES\nif ($k -in @('HDR')) {}\nelseif ($k -eq 'ULTRAWIDE' -and $v -cmatch '^(on|off)$') {}\n";

    fn sent(ultrawide: &str, script: &str) -> String {
        let config = Config { ultrawide: ultrawide.into(), ..Config::default() };
        let mut switches = String::from("HDR=1");
        v20_play_options(&config, &script_facts(true, script), &mut switches);
        switches
    }

    #[test]
    fn should_send_ultrawide_only_on_or_off_to_a_start_that_takes_it() {
        assert_eq!(sent("on", V24_START), "HDR=1;ULTRAWIDE=on");
        assert_eq!(sent("off", V24_START), "HDR=1;ULTRAWIDE=off");
        assert_eq!(sent("", V24_START), "HDR=1", "Auto leaves it to the F10 menu");
        assert_eq!(sent("on", "$x = $env:VICTORY_LAUNCHER_SWITCHES"), "HDR=1", "an older version");
    }

    #[test]
    fn should_not_ask_a_new_preparation_for_ultrawide() {
        let mark = |switches: &str| {
            let env = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), switches.to_string())];
            engine_mark(&Config::default(), "normal", &env, "driver")
        };
        assert_eq!(mark("HDR=1"), mark("HDR=1;ULTRAWIDE=on"));
        assert_ne!(mark("HDR=1"), mark("HDR=0"));
    }
}

#[cfg(test)]
mod f10_start_tests {
    use super::*;

    const V24_START: &str = "# BOGDY_DATA_DIR VICTORY_F10_START BOGDY-PICTURE-MODES\nif ($env:VICTORY_LAUNCHER_SWITCHES) {}\n";
    const V23_START: &str = "# BOGDY_DATA_DIR BOGDY-PICTURE-MODES\nif ($env:VICTORY_LAUNCHER_SWITCHES) {}\n";

    fn env(config: &Config, script: &str) -> Vec<(String, String)> {
        engine_env(config, "v2.4.0", script, true, &mut Vec::new())
    }

    fn value<'a>(env: &'a [(String, String)], key: &str) -> Option<&'a str> {
        env.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    fn config(f10: &[(&str, &str)]) -> Config {
        Config { f10: f10.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())).collect(), ..Config::default() }
    }

    #[test]
    fn should_send_the_ps5_preset_only_when_chosen_and_only_to_v2_8_on() {
        let start = |preset_ps5: bool, tag: &str| engine_env(&Config { preset_ps5, ..Config::default() }, tag, V24_START, true, &mut Vec::new());
        assert_eq!(value(&start(true, "v2.8.0"), "BOGDY_PRESET_PS5"), Some("1"));
        assert_eq!(value(&start(true, "v2.8.0-test1"), "BOGDY_PRESET_PS5"), Some("1"));
        assert_eq!(value(&start(false, "v2.8.0"), "BOGDY_PRESET_PS5"), None);
        assert_eq!(value(&start(true, "v2.7.0"), "BOGDY_PRESET_PS5"), None);
        // Off, or an older engine: the environment is exactly the one launcher 2.1.0 sent.
        assert_eq!(start(true, "v2.7.0"), start(false, "v2.7.0"));
        let (on, off) = (start(true, "v2.8.0"), start(false, "v2.8.0"));
        assert_eq!(on.iter().filter(|e| !off.contains(e)).collect::<Vec<_>>(), [&("BOGDY_PRESET_PS5".to_string(), "1".to_string())]);
        // No other BOGDY_ name comes from it (the allow-list stays closed).
        assert!(on.iter().filter(|(k, _)| k.starts_with("BOGDY_PRESET")).count() == 1);
    }

    #[test]
    fn should_send_nothing_new_while_every_option_is_as_in_the_game_menu() {
        assert_eq!(env(&Config::default(), V24_START), env(&Config::default(), V23_START));
    }

    #[test]
    fn should_send_the_chosen_options_only_to_a_version_that_takes_them() {
        let c = config(&[("resolution", "3440x1440"), ("motion_blur", "off"), ("upscaler", "xess")]);
        let start = env(&c, V24_START);
        assert_eq!(value(&start, "VICTORY_F10_START"), Some("upscaler=xess;motion_blur=off"));
        assert!(value(&start, "VICTORY_LAUNCHER_SWITCHES").unwrap().contains("RESOLUTION=3440x1440"));
        assert_eq!(env(&c, V23_START), env(&Config::default(), V23_START));
    }

    #[test]
    fn should_ask_a_new_preparation_only_for_options_it_is_made_of() {
        let mark = |f10: &[(&str, &str)]| engine_mark(&config(f10), "normal", &env(&config(f10), V24_START), "d");
        assert_eq!(mark(&[]), mark(&[("motion_blur", "off"), ("gamma", "17")]));
        assert_ne!(mark(&[]), mark(&[("vignette", "off")]));
        assert_ne!(mark(&[]), mark(&[("resolution", "1920x1080")]));
    }

    #[test]
    fn should_let_a_chosen_upscaler_mode_win_over_the_image_quality() {
        let mut c = config(&[]);
        c.quality = "performance".into();
        assert_eq!(value(&env(&c, V24_START), "BOGDY_UPSCALER_SCALE"), Some("0.5"));
        c.f10.insert("upscaler_mode".into(), "native".into());
        assert_eq!(value(&env(&c, V24_START), "BOGDY_UPSCALER_SCALE"), None);
    }

    #[test]
    fn should_give_frame_generation_as_a_start_value_the_game_menu_can_change() {
        // Issue #222: the engine's own variable fixed the F10 row ("Fixed by the launcher").
        let amd = |fg: &str, f10: &[(&str, &str)]| {
            let mut c = config(f10);
            c.frame_generator = fg.into();
            env(&c, V24_START)
        };
        for (fg, start) in [("fsr", "frame_generation=2x"), ("xess", "frame_generation=2x"), ("off", "frame_generation=off")] {
            let e = amd(fg, &[]);
            assert_eq!(value(&e, "BOGDY_FRAME_GENERATION"), None, "{fg}: {e:?}");
            assert_eq!(value(&e, "VICTORY_F10_START"), Some(start), "{fg}");
        }
        // Next to the player's other game menu options.
        let e = amd("fsr", &[("motion_blur", "off")]);
        assert_eq!(value(&e, "VICTORY_F10_START"), Some("motion_blur=off;frame_generation=2x"));
        // Nothing chosen on the Play page: nothing sent.
        assert_eq!(value(&amd("", &[]), "VICTORY_F10_START"), None);
        // A version without the game menu options keeps the engine's variable.
        let mut c = config(&[]);
        c.frame_generator = "off".into();
        assert_eq!(value(&env(&c, V23_START), "BOGDY_FRAME_GENERATION"), Some("off"));
    }

    #[test]
    fn with_start_choice_keeps_the_players_own_row() {
        assert_eq!(with_start_choice(None, "frame_generation", "2x"), "frame_generation=2x");
        assert_eq!(with_start_choice(Some("gamma=17".into()), "frame_generation", "off"), "gamma=17;frame_generation=off");
        assert_eq!(with_start_choice(Some("frame_generation=off".into()), "frame_generation", "2x"), "frame_generation=off");
    }

    #[test]
    fn should_send_hdr_always_on_by_name() {
        let c = Config { hdr_on: true, ..Config::default() };
        assert!(value(&env(&c, V24_START), "VICTORY_LAUNCHER_SWITCHES").unwrap().split(';').any(|s| s == "HDR=1"));
        let off = Config { hdr_on: true, hdr_off: true, ..Config::default() };
        let switches = env(&off, V24_START);
        let switches = value(&switches, "VICTORY_LAUNCHER_SWITCHES").unwrap();
        assert!(switches.contains("HDR=0") && !switches.contains("HDR=1"), "{switches}");
    }
}

/// Launcher 1.8.0: engine versions come from the catalog, local test tags are never blocked, the
/// tag order is right, and going back / changing the folder behave.
#[cfg(test)]
mod engine_catalog_tests {
    use super::*;

    fn engine(tag: &str) -> catalog::Engine {
        let zip_name = format!("victory-bogdy-{tag}-windows-x64-x86-64-v3.zip");
        let h = "ab".repeat(32);
        catalog::Engine {
            tag: tag.into(),
            name: format!("VIctory Bogdy {tag}"),
            published: "2026-12-16".into(),
            parts: vec![catalog::Part { name: format!("{zip_name}.001"), size: 8, sha256: h.clone() }],
            zip_name,
            zip_sha256: h,
            zip_size: 8,
            notes: catalog::Notes { es: "es".into(), en: "en".into() },
            reprepare: true,
            min_launcher: String::new(),
            runtime_files: Vec::new(),
            channel: None,
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vbl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_local_test_tag_is_not_blocked_by_the_catalog() {
        let dir = temp("v25test");
        std::fs::write(dir.join("v2.5.0-test1.zip"), b"zip").unwrap();
        std::fs::write(dir.join("v2.5.0-test1.zip.sha256"), format!("{}  v2.5.0-test1.zip\n", "ab".repeat(32))).unwrap();
        // The catalog of the program lists only V2.4.0: the old "only V2.4.0" rule is gone.
        let engines = vec![engine("v2.4.0")];
        let local = || local_release_in(&dir, "v2.5.0-test1");
        match install_source("v2.5.0-test1", local(), &engines, "1.8.0").unwrap() {
            InstallSource::Local(zip, sha) => assert_eq!((zip, sha), (dir.join("v2.5.0-test1.zip"), "ab".repeat(32))),
            InstallSource::Catalog(_) => panic!("a local test zip is installed as such"),
        }
        // Listed too (with the catalog's versions), the local one replacing a catalog entry of its tag.
        let list = release_list(&[engine("v2.4.0"), engine("v2.5.0-test1")], &[], local_release_infos_in(&dir, &[]), "es");
        assert_eq!(list.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v2.5.0-test1", "v2.4.0"]);
        assert!(list[0].name.contains("local test") && list[0].prerelease && list[0].installable);
        // A tag nobody has (no local zip, not in the catalog) is refused, never guessed at.
        assert!(install_source("v2.5.0-test2", local_release_in(&dir, "v2.5.0-test2"), &engines, "1.8.0").unwrap_err().contains("not in the engine catalog"));
        // A local zip without its .sha256 is refused as before.
        std::fs::write(dir.join("v2.5.0-test3.zip"), b"zip").unwrap();
        assert!(install_source("v2.5.0-test3", local_release_in(&dir, "v2.5.0-test3"), &engines, "1.8.0").is_err());
        // Anything that is not a tag never reaches a path.
        for bad in ["latest", "v2.5", "v2.5.0/../x", "..", "v2.5.0-"] {
            assert!(install_source(bad, Ok(None), &engines, "1.8.0").is_err(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_catalog_version_installs_from_the_catalog_unless_it_asks_for_a_newer_launcher() {
        let mut new = engine("v2.5.0");
        new.min_launcher = "1.9.0".into();
        let engines = vec![engine("v2.4.0"), new];
        assert!(matches!(install_source("v2.4.0", Ok(None), &engines, "1.8.0"), Ok(InstallSource::Catalog(e)) if e.tag == "v2.4.0"));
        assert!(install_source("v2.5.0", Ok(None), &engines, "1.8.0").unwrap_err().contains("update the launcher"));
        assert!(install_source("v2.5.0", Ok(None), &engines, "1.9.0").is_ok());
    }

    #[test]
    fn the_versions_page_lists_the_catalog_newest_first_with_what_is_installed() {
        let engines = vec![engine("v2.4.0"), engine("v2.5.0-rc1"), engine("v2.5.0-test1"), engine("v2.5.0")];
        let list = release_list(&engines, &["v2.4.0".to_string()], Vec::new(), "en");
        assert_eq!(list.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v2.5.0", "v2.5.0-rc1", "v2.5.0-test1", "v2.4.0"]);
        assert_eq!(list.iter().map(|r| r.prerelease).collect::<Vec<_>>(), [false, true, true, false]);
        assert_eq!(list.iter().map(|r| r.installed).collect::<Vec<_>>(), [false, false, false, true]);
        assert!(list[0].notes.starts_with("en") && list[0].reprepare);
        assert_eq!(release_list(&engines, &[], Vec::new(), "es")[0].notes.split("\n\n").next(), Some("es"));
    }

    #[test]
    fn going_back_returns_to_the_version_left_and_forgets_nothing_else() {
        let inst: Vec<String> = ["v2.4.0", "v2.5.0"].iter().map(|s| s.to_string()).collect();
        // Updating: 2.4.0 -> 2.5.0 keeps 2.4.0 to go back to.
        assert_eq!(next_previous("v2.4.0", "v2.5.0", "", &inst), "v2.4.0");
        // Going back: 2.5.0 -> 2.4.0 keeps 2.5.0 (forward again).
        assert_eq!(next_previous("v2.5.0", "v2.4.0", "v2.4.0", &inst), "v2.5.0");
        // No change, nothing before, a version that is gone, or not a tag: what was kept stays.
        assert_eq!(next_previous("v2.5.0", "v2.5.0", "v2.4.0", &inst), "v2.4.0");
        assert_eq!(next_previous("", "v2.4.0", "v2.3.0", &inst), "v2.3.0");
        assert_eq!(next_previous("v2.2.0", "v2.5.0", "v2.4.0", &inst), "v2.4.0");
        assert_eq!(next_previous("../x", "v2.5.0", "", &inst), "");
    }

    #[test]
    fn going_back_goes_to_an_installed_version_that_is_not_the_current_one() {
        let inst: Vec<String> = ["v2.4.0", "v2.5.0"].iter().map(|s| s.to_string()).collect();
        // The page asks for one: it goes there if it is installed and not the current one.
        assert_eq!(rollback_target(Some("v2.4.0"), "", "v2.5.0", &inst).unwrap(), "v2.4.0");
        // Nothing asked: the kept previous one.
        assert_eq!(rollback_target(None, "v2.4.0", "v2.5.0", &inst).unwrap(), "v2.4.0");
        assert_eq!(rollback_target(Some(" "), "v2.4.0", "v2.5.0", &inst).unwrap(), "v2.4.0");
        // A version that is gone, the current one or not a tag is not a target.
        assert_eq!(rollback_target(Some("v2.3.0"), "v2.4.0", "v2.5.0", &inst).unwrap(), "v2.4.0");
        assert!(rollback_target(Some("v2.5.0"), "", "v2.5.0", &inst).is_err());
        assert!(rollback_target(Some("../x"), "", "v2.5.0", &inst).is_err());
        assert!(rollback_target(None, "", "v2.5.0", &inst).is_err());
    }

    #[test]
    fn the_install_folder_is_a_local_drive_folder_inside_victorybogdy() {
        let ok = install_dir_for(if cfg!(windows) { r"D:\Games" } else { "/mnt/games" }).unwrap();
        assert!(ok.ends_with("VIctoryBogdy") && ok.is_absolute());
        // The folder already named so is taken as it is.
        let named = install_dir_for(if cfg!(windows) { r"D:\Games\victorybogdy" } else { "/mnt/games/victorybogdy" }).unwrap();
        assert_eq!(named.file_name().unwrap().to_string_lossy().to_ascii_lowercase(), "victorybogdy");
        assert_eq!(named.components().count(), ok.components().count());
        for bad in ["", "relative\\folder", r"\\server\share", "//server/share", r"D:\Games\..\Windows", "..", "~"] {
            assert!(install_dir_for(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn versions_are_found_in_every_folder_ever_used() {
        let a = temp("rootA");
        let b = temp("rootB");
        for (root, tag) in [(&a, "v2.4.0"), (&b, "v2.5.0"), (&b, "v2.4.0")] {
            std::fs::create_dir_all(root.join(tag)).unwrap();
            std::fs::write(root.join(tag).join("victory-amd.exe"), b"x").unwrap();
        }
        // A folder without a program is no version.
        std::fs::create_dir_all(a.join("v2.3.0")).unwrap();
        assert_eq!(installed_tags_in(&[a.clone(), b.clone()]), ["v2.4.0", "v2.5.0"]);
        assert_eq!(installed_tags_in(&[a.clone()]), ["v2.4.0"]);
        for d in [a, b] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn the_memory_stretch_repeats_the_script_thresholds() {
        assert_eq!(memory::vram_tier(0), "unknown");
        assert_eq!(memory::vram_tier(4096), "low");
        assert_eq!(memory::vram_tier(8192), "low");
        assert_eq!(memory::vram_tier(8704), "low");
        assert_eq!(memory::vram_tier(8705), "mid");
        assert_eq!(memory::vram_tier(12288), "mid");
        assert_eq!(memory::vram_tier(15359), "mid");
        assert_eq!(memory::vram_tier(15360), "high");
        assert_eq!(memory::vram_tier(24576), "high");
    }
}

/// Simulation: a launcher's own code installing a V2.6 that only the published catalog lists.
/// Local only (no network): a fake package split into `.001`/`.002`, a catalog like `catalog.json`,
/// then the same checks the download and the install make.
#[cfg(test)]
mod v26_catalog_simulation {
    use super::*;
    use std::io::Write;

    fn sha(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

    #[test]
    fn should_install_a_v26_listed_only_by_the_remote_catalog_without_a_new_launcher() {
        let root = std::env::temp_dir().join(format!("victory-v26-sim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // The package: victory-amd.exe and build-info.json at the ZIP's root, scripts/PLAY_AMD.ps1.
        let exe = b"fake engine v2.6.0".to_vec();
        let mut zip_bytes = Vec::new();
        {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_bytes));
            let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            w.start_file("victory-amd.exe", o).unwrap(); w.write_all(&exe).unwrap();
            w.start_file("build-info.json", o).unwrap(); w.write_all(format!("{{\"sha256\":\"{}\"}}", sha(&exe)).as_bytes()).unwrap();
            w.start_file("scripts/PLAY_AMD.ps1", o).unwrap(); w.write_all(b"# start").unwrap();
            w.finish().unwrap();
        }
        let zip_name = "victory-bogdy-v2.6.0-windows-x64-x86-64-v3.zip";
        let cut = zip_bytes.len() / 2;
        let (p1, p2) = zip_bytes.split_at(cut);
        let catalog_json = format!(r#"{{"schema":1,"generated":"2026-12-20","engines":[{{"tag":"v2.6.0","name":"VIctory Bogdy V2.6.0","published":"2026-12-20",
            "zip_name":"{zip_name}","zip_sha256":"{}","zip_size":{},
            "parts":[{{"name":"{zip_name}.001","size":{},"sha256":"{}"}},{{"name":"{zip_name}.002","size":{},"sha256":"{}"}}],
            "notes":{{"es":"V2.6","en":"V2.6"}},"reprepare":true,"min_launcher":"1.8.0","runtime_files":[]}}]}}"#,
            sha(&zip_bytes), zip_bytes.len(), p1.len(), sha(p1), p2.len(), sha(p2));
        // 1. The catalog parses in the launcher's format.
        let parsed = catalog::Catalog::parse(catalog_json.as_bytes()).expect("V2.6 catalog entry");
        let engines = catalog::merge(&[], &parsed.engines);
        let e = &engines[0];
        assert!(e.launcher_ok("1.8.0"), "min_launcher must be 1.8.0 or empty");
        assert_eq!(e.part_url(&e.parts[0]), project::asset_url("v2.6.0", &format!("{zip_name}.001")));
        // 2. Offered as the update over V2.5.0, with the shaders note.
        let u = catalog::update_for(&engines, &["v2.5.0".into()], "v2.5.0", "1.8.0", "es").expect("update offered");
        assert!(u.tag == "v2.6.0" && u.reprepare && !u.launcher_too_old);
        // 3. Installable (not a local zip): its catalog entry.
        assert!(matches!(install_source("v2.6.0", Ok(None), &engines, "1.8.0"), Ok(InstallSource::Catalog(_))));
        // 4. The parts, checked as download_engine checks them.
        let mut v = catalog::PartVerifier::new(e);
        v.feed(p1).unwrap(); v.end_part().unwrap(); v.feed(p2).unwrap(); v.end_part().unwrap(); v.finish().unwrap();
        // 5. Extracted and the program checked against build-info.json, as install_checked_zip does.
        let zip_path = root.join("v2.6.0.zip.part");
        std::fs::write(&zip_path, &zip_bytes).unwrap();
        let stage = root.join("stage");
        extract(&zip_path, &stage).unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(stage.join("build-info.json")).unwrap()).unwrap();
        assert_eq!(manifest["sha256"].as_str().unwrap(), sha256_file(&stage.join("victory-amd.exe")).unwrap());
        assert!(stage.join("scripts").join("PLAY_AMD.ps1").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }
}

/// Launcher 2.1.0 against the project web, with no network: the web's answers are built the way its
/// API gives them (no `digest`, assets at `/releases/download/<tag>/<file>`), and the launcher's own
/// code reads the catalog, offers and installs versions and finds its own updates from them.
#[cfg(test)]
mod launcher_2_1_0_project_web {
    use super::*;

    const CANDIDATE: &str = include_str!("../catalog/candidate.json");

    fn sha(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

    fn asset(tag: &str, name: &str, bytes: &[u8]) -> GhAsset {
        GhAsset { name: name.into(), size: bytes.len() as u64, digest: None, browser_download_url: project::asset_url(tag, name) }
    }

    fn release(tag: &str, assets: Vec<GhAsset>) -> GhRelease {
        GhRelease { tag_name: tag.into(), name: None, prerelease: false, draft: false, published_at: None, body: None, html_url: String::new(), assets }
    }

    /// The `engine-catalog` release as the web would list it for `catalog_json`.
    fn catalog_release(catalog_json: &str) -> GhRelease {
        let side = format!("{}  catalog.json\n", sha(catalog_json.as_bytes()));
        release(catalog::RELEASE_TAG, vec![
            asset(catalog::RELEASE_TAG, catalog::FILE, catalog_json.as_bytes()),
            asset(catalog::RELEASE_TAG, catalog::SIDECAR, side.as_bytes()),
        ])
    }

    #[test]
    fn should_be_launcher_2_2_0() {
        assert_eq!(LAUNCHER_VERSION, "2.2.0");
        // The 2.0.0 and 2.1.0 launchers see this one as an update: the comparison is by number, not by text.
        let new = selfupdate::version_of("launcher-v2.2.0").unwrap();
        for old in ["launcher-v2.0.0", "launcher-v2.0.1", "launcher-v2.1.0", "launcher-v2.1.9", "launcher-v1.8.0"] {
            assert!(new > selfupdate::version_of(old).unwrap(), "{old}");
        }
        assert!(selfupdate::version_of("launcher-v2.10.0").unwrap() > new, "2.10 is newer than 2.2");
    }

    #[test]
    fn should_read_a_catalog_with_v2_4_v2_5_and_v2_6_from_the_project_web_and_install_any_of_them() {
        // 1. What the web gives: the release, no digest, the sidecar file.
        let listing = catalog_release(CANDIDATE);
        let (file, expected) = catalog::plan(&listing).expect("the catalog release is accepted");
        let catalog::Expected::Sidecar(side) = expected else { panic!("the web gives no digest: the sidecar is the source") };
        assert_eq!(file.browser_download_url, "https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/engine-catalog/catalog.json");
        let side_text = format!("{}  catalog.json\n", sha(CANDIDATE.as_bytes()));
        assert_eq!(side.size, side_text.len() as u64);
        let want = catalog::sidecar_hash(side_text.as_bytes()).unwrap();
        // 2. Verified and parsed: the three versions.
        let remote = catalog::verify(CANDIDATE.as_bytes(), &want, file.size).expect("verified").engines;
        let tags: Vec<&str> = remote.iter().map(|e| e.tag.as_str()).collect();
        assert_eq!(tags, ["v2.4.0", "v2.5.0", "v2.6.0"]);
        // 3. The program's own entries win; the listed V2.6.0 is the only extra one.
        let embedded: catalog::Catalog = catalog::Catalog::parse(include_str!("../catalog/embedded.json").as_bytes()).unwrap();
        for e in &embedded.engines {
            assert_eq!(remote.iter().find(|r| r.tag == e.tag), Some(e), "{} is the same in the embedded and in the published catalog", e.tag);
        }
        let engines = catalog::merge(&embedded.engines, &remote);
        assert_eq!(engines.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), ["v2.6.0", "v2.5.0", "v2.4.0"]);
        // 4. V2.6.0 asks for this launcher or newer, and every version installs with it.
        assert_eq!(engines[0].min_launcher, "2.0.0");
        assert!(!engines[0].launcher_ok("1.8.0") && engines[0].launcher_ok(LAUNCHER_VERSION));
        for e in &engines {
            assert!(e.launcher_ok(LAUNCHER_VERSION), "{}", e.tag);
            match install_source(&e.tag, Ok(None), &engines, LAUNCHER_VERSION).unwrap() {
                InstallSource::Catalog(c) => {
                    assert_eq!(c.tag, e.tag);
                    for p in &c.parts {
                        assert_eq!(c.part_url(p), format!("https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/{}/{}", e.tag, p.name));
                    }
                }
                other => panic!("{other:?}"),
            }
        }
        // 5. The update offered over each older version, with the shader note on V2.5.0 and V2.6.0.
        let over_24 = catalog::update_for(&engines, &["v2.4.0".into()], "v2.4.0", LAUNCHER_VERSION, "es").unwrap();
        assert_eq!(over_24.tag, "v2.6.0");
        assert!(!over_24.launcher_too_old && over_24.reprepare);
        assert_eq!(catalog::update_for(&engines, &["v2.5.0".into()], "v2.5.0", LAUNCHER_VERSION, "en").unwrap().tag, "v2.6.0");
        assert!(catalog::update_for(&engines, &["v2.6.0".into()], "v2.6.0", LAUNCHER_VERSION, "en").is_none());
        // The same catalog under launcher 1.8.0 says the launcher is too old for V2.6.0 (never installs it).
        assert!(catalog::update_for(&engines, &["v2.5.0".into()], "v2.5.0", "1.8.0", "es").unwrap().launcher_too_old);
        assert!(install_source("v2.6.0", Ok(None), &engines, "1.8.0").unwrap_err().contains("update the launcher"));
    }

    #[test]
    fn should_refuse_a_catalog_that_the_web_lists_from_another_place_or_without_its_hash() {
        let mut moved = catalog_release(CANDIDATE);
        moved.assets[0].browser_download_url = format!("https://{}/victory-bogdy/victory-bogdy/releases/download/engine-catalog/catalog.json", ["git.gta", "hub.st"].concat());
        assert!(catalog::plan(&moved).is_err());
        let mut no_side = catalog_release(CANDIDATE);
        no_side.assets.pop();
        assert!(catalog::plan(&no_side).is_err(), "no digest and no sidecar: nothing to trust");
        let listing = catalog_release(CANDIDATE);
        let (file, _) = catalog::plan(&listing).unwrap();
        assert!(catalog::verify(CANDIDATE.replace("V2.6.0", "V2.6.1").as_bytes(), &sha(CANDIDATE.as_bytes()), file.size).is_err());
    }

    #[test]
    fn should_update_itself_from_a_launcher_release_of_the_project_web() {
        let exe = b"MZ new launcher";
        let side = format!("{}  {}\n", sha(exe), selfupdate::current().asset);
        let launcher_release = |tag: &str| release(tag, vec![
            asset(tag, selfupdate::current().asset, exe),
            asset(tag, selfupdate::current().checksum, side.as_bytes()),
        ]);
        // Nothing newer than 2.2.0: the same version, the old ones and the engine's releases are not updates.
        let list = vec![launcher_release("launcher-v2.2.0"), launcher_release("launcher-v2.1.0"), launcher_release("launcher-v2.0.0"), launcher_release("launcher-v1.8.0"), launcher_release("launcher-v1.7.3"), release("v2.8.0", vec![])];
        assert!(newest_launcher(&list).is_none());
        // 2.2.1 and 2.3.0 are listed: the newest one is taken, hashed by its sidecar.
        let list = vec![launcher_release("launcher-v2.2.1"), launcher_release("launcher-v2.3.0"), launcher_release("launcher-v2.2.0")];
        let update = newest_launcher(&list).expect("an update is offered");
        assert_eq!(update.version, "2.3.0");
        assert_eq!(update.asset.browser_download_url, format!("https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/launcher-v2.3.0/{}", selfupdate::current().asset));
        assert!(matches!(update.checksum, LauncherChecksum::Sidecar(s) if selfupdate::checksum_record_for(side.as_bytes(), selfupdate::current().asset).is_some() && s.size == side.len() as u64));
        // A release whose files are somewhere else (the old host or any other) is not an update.
        let mut elsewhere = launcher_release("launcher-v2.3.0");
        elsewhere.assets[0].browser_download_url = format!("https://{}/victory-bogdy/victory-bogdy/releases/download/launcher-v2.3.0/{}", ["git.gta", "hub.st"].concat(), selfupdate::current().asset);
        assert!(newest_launcher(&[elsewhere]).is_none());
        // The check reads the web's releases API and follows redirects only inside the repository.
        assert_eq!(project::releases_api(), "https://git.victorybogdy.com/api/v1/repos/victory-bogdy/victory-bogdy/releases");
    }

    /// Run by hand with the package folder of a V2.6.0 build: its parts must be what the candidate
    /// catalog says (size, SHA-256 of each part and of the whole ZIP).
    /// `VICTORY_V26_PARTS=<folder with the .001...>`
    #[test]
    #[ignore = "Needs the V2.6.0 parts on disk (VICTORY_V26_PARTS)"]
    fn the_candidate_catalog_matches_the_v2_6_0_parts_on_disk() {
        let dir = PathBuf::from(std::env::var_os("VICTORY_V26_PARTS").expect("VICTORY_V26_PARTS"));
        let catalog = catalog::Catalog::parse(CANDIDATE.as_bytes()).unwrap();
        let e = catalog.engines.iter().find(|e| e.tag == "v2.6.0").unwrap();
        let mut v = catalog::PartVerifier::new(e);
        for p in &e.parts {
            v.feed(&std::fs::read(dir.join(&p.name)).unwrap()).unwrap();
            v.end_part().unwrap();
        }
        v.finish().unwrap();
    }
}

/// The launcher's self-update end to end, with no network but a server of the test's own that
/// answers the way the project web's API does (no `digest`, files at /releases/download-like paths).
#[cfg(test)]
mod launcher_self_update {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    const NEW_EXE: &[u8] = b"MZ the new launcher, pretend";

    fn sha(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    fn web(port: u16) -> Web {
        Web {
            releases_api: format!("http://127.0.0.1:{port}/api/releases"),
            asset_url: Box::new(move |tag, name| format!("http://127.0.0.1:{port}/dl/{tag}/{name}")),
            https_only: false,
        }
    }

    /// A release as the web lists it: files at the addresses `web(port)` expects.
    fn listed(port: u16, tag: &str, draft: bool, prerelease: bool, names: &[(&str, usize)]) -> serde_json::Value {
        let assets: Vec<_> = names
            .iter()
            .map(|(name, size)| serde_json::json!({"name": name, "size": size, "browser_download_url": format!("http://127.0.0.1:{port}/dl/{tag}/{name}")}))
            .collect();
        serde_json::json!({"tag_name": tag, "name": null, "prerelease": prerelease, "draft": draft, "published_at": null, "body": null, "html_url": "", "assets": assets})
    }

    /// The web with one release `tag`: its exe, and its SHA256.txt for `sum_of` (or none).
    fn web_with(tag: &str, draft: bool, prerelease: bool, sum_of: Option<&[u8]>, exe: &[u8]) -> (Web, Arc<AtomicBool>) {
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let side = sum_of.map(|b| format!("{}  {}\n", sha(b), selfupdate::current().asset));
        let mut names = vec![(selfupdate::current().asset, exe.len())];
        if let Some(s) = &side {
            names.push((selfupdate::current().checksum, s.len()));
        }
        let listing = serde_json::to_vec(&[listed(port, tag, draft, prerelease, &names)]).unwrap();
        let mut routes = vec![("/api/releases".to_string(), 200, listing), (format!("/dl/{tag}/{}", selfupdate::current().asset), 200, exe.to_vec())];
        if let Some(s) = side {
            routes.push((format!("/dl/{tag}/{}", selfupdate::current().checksum), 200, s.into_bytes()));
        }
        let (_, stop) = serve_on(port, routes);
        (web(port), stop)
    }

    fn serve_on(port: u16, routes: Vec<(String, u16, Vec<u8>)>) -> (u16, Arc<AtomicBool>) {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                let Ok((mut conn, _)) = listener.accept() else {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    continue;
                };
                conn.set_nonblocking(false).unwrap();
                let mut buf = [0u8; 2048];
                let n = conn.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
                let (status, body) = routes.iter().find(|(p, _, _)| *p == path).map_or((404, Vec::new()), |(_, s, b)| (*s, b.clone()));
                let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = conn.write_all(head.as_bytes());
                let _ = conn.write_all(&body);
            }
        });
        (port, stop)
    }

    fn program(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("victory-selfupdate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("launcher.exe");
        std::fs::write(&exe, b"the old launcher").unwrap();
        (dir, exe)
    }

    fn stage(web: &Web, exe: &Path, skip: Option<&str>) -> Result<String, String> {
        tauri::async_runtime::block_on(stage_launcher_update(web, exe, skip, |_, _, _| {}))
    }

    #[test]
    fn should_download_check_and_swap_a_newer_stable_launcher() {
        let (dir, exe) = program("happy");
        let (web, stop) = web_with("launcher-v1000.0.0", false, false, Some(NEW_EXE), NEW_EXE);
        assert_eq!(stage(&web, &exe, None).unwrap(), "1000.0.0");
        assert_eq!(std::fs::read(selfupdate::new_of(&exe)).unwrap(), NEW_EXE);
        assert_eq!(std::fs::read(&exe).unwrap(), b"the old launcher", "nothing is replaced before the check");
        selfupdate::swap(&exe, &selfupdate::new_of(&exe)).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), NEW_EXE);
        assert_eq!(std::fs::read(selfupdate::old_of(&exe)).unwrap(), b"the old launcher");
        stop.store(true, Ordering::Relaxed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_install_nothing_when_the_hash_is_wrong_or_missing() {
        let (dir, exe) = program("hash");
        // The SHA256.txt is of another file.
        let (web1, stop1) = web_with("launcher-v1000.0.0", false, false, Some(b"another file"), NEW_EXE);
        let err = stage(&web1, &exe, None).unwrap_err();
        assert!(err.contains("SHA-256"), "{err}");
        assert!(!selfupdate::new_of(&exe).exists(), "the unchecked download is removed");
        // No SHA256.txt in the release at all: not even downloaded.
        let (web2, stop2) = web_with("launcher-v1000.0.0", false, false, None, NEW_EXE);
        assert_eq!(stage(&web2, &exe, None).unwrap_err(), "no newer launcher");
        assert!(!selfupdate::new_of(&exe).exists());
        assert_eq!(std::fs::read(&exe).unwrap(), b"the old launcher");
        stop1.store(true, Ordering::Relaxed);
        stop2.store(true, Ordering::Relaxed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_not_update_to_the_same_an_older_a_draft_or_a_prerelease_version() {
        let (dir, exe) = program("versions");
        for (tag, draft, pre) in [
            (format!("launcher-v{LAUNCHER_VERSION}"), false, false),
            ("launcher-v1.8.0".to_string(), false, false),
            ("launcher-v1000.0.0".to_string(), true, false),
            ("launcher-v1000.0.0".to_string(), false, true),
            ("launcher-v1000.0.0-rc1".to_string(), false, false),
            ("v2.6.0".to_string(), false, false),
        ] {
            let (web, stop) = web_with(&tag, draft, pre, Some(NEW_EXE), NEW_EXE);
            assert_eq!(stage(&web, &exe, None).unwrap_err(), "no newer launcher", "{tag} draft={draft} pre={pre}");
            assert!(!selfupdate::new_of(&exe).exists());
            stop.store(true, Ordering::Relaxed);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_refuse_files_listed_at_another_host_and_tolerate_no_network() {
        let (dir, exe) = program("host");
        // The release lists its files on another address than the web's: refused.
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let side = format!("{}  {}\n", sha(NEW_EXE), selfupdate::current().asset);
        let elsewhere = |name: &str, size: usize| serde_json::json!({"name": name, "size": size, "browser_download_url": format!("http://127.0.0.2:{port}/dl/launcher-v1000.0.0/{name}")});
        let listing = serde_json::to_vec(&[serde_json::json!({"tag_name": "launcher-v1000.0.0", "name": null, "prerelease": false, "draft": false,
            "published_at": null, "body": null, "html_url": "", "assets": [elsewhere(selfupdate::current().asset, NEW_EXE.len()), elsewhere(selfupdate::current().checksum, side.len())]})]).unwrap();
        let (_, stop) = serve_on(port, vec![("/api/releases".into(), 200, listing)]);
        assert_eq!(stage(&web(port), &exe, None).unwrap_err(), "no newer launcher");
        stop.store(true, Ordering::Relaxed);
        // The web itself is only the project's: its addresses are the project's host, over https.
        let project = Web::project();
        assert!(project.https_only && project.releases_api.starts_with("https://git.victorybogdy.com/"));
        assert!((project.asset_url)("launcher-v2.0.1", "x").starts_with("https://git.victorybogdy.com/"));
        // Nobody answers: an error, nothing blocked, nothing left behind.
        let down = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let dead = down.local_addr().unwrap().port();
        drop(down);
        assert!(stage(&web(dead), &exe, None).is_err());
        assert!(!selfupdate::new_of(&exe).exists());
        assert!(tauri::async_runtime::block_on(web(dead).releases()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn should_not_take_again_a_version_that_did_not_start() {
        let (dir, exe) = program("failed");
        let (web, stop) = web_with("launcher-v1000.0.0", false, false, Some(NEW_EXE), NEW_EXE);
        selfupdate::start_and_watch(&exe, &dir, "1000.0.0", std::time::Duration::from_millis(300), || Err(std::io::Error::other("no")))
            .unwrap_err();
        assert_eq!(selfupdate::failed_version(&dir).as_deref(), Some("1000.0.0"));
        let err = stage(&web, &exe, selfupdate::failed_version(&dir).as_deref()).unwrap_err();
        assert!(err.contains("did not start here before"), "{err}");
        assert!(!selfupdate::new_of(&exe).exists());
        stop.store(true, Ordering::Relaxed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A real process to stand for the new launcher: it lives a few seconds.
    #[cfg(windows)]
    fn sleeper(seconds: u32) -> std::io::Result<std::process::Child> {
        std::process::Command::new("cmd").args(["/c", &format!("ping -n {seconds} 127.0.0.1 >nul")]).spawn()
    }

    #[cfg(windows)]
    #[test]
    fn should_keep_the_new_launcher_once_it_says_it_runs() {
        let (dir, exe) = program("keeps");
        std::fs::write(selfupdate::new_of(&exe), NEW_EXE).unwrap();
        selfupdate::swap(&exe, &selfupdate::new_of(&exe)).unwrap();
        let d = dir.clone();
        let child_slot = std::sync::Mutex::new(None);
        let slot = &child_slot;
        let result = std::thread::scope(|s| {
            let writer = s.spawn(|| {
                // The new process, once it runs, writes its marker (version and its own id).
                loop {
                    if let Some(pid) = *slot.lock().unwrap() {
                        std::fs::write(d.join(selfupdate::STARTED), format!("1000.0.0 {pid}")).unwrap();
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            });
            let r = selfupdate::start_and_watch(&exe, &dir, "1000.0.0", std::time::Duration::from_secs(10), || {
                let child = sleeper(6)?;
                *slot.lock().unwrap() = Some(child.id());
                Ok(child)
            });
            writer.join().unwrap();
            r
        });
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(std::fs::read(&exe).unwrap(), NEW_EXE, "the new one stays");
        assert!(selfupdate::failed_version(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn should_go_back_to_the_previous_launcher_when_the_new_one_ends_or_stays_silent() {
        for (name, seconds, wait_ms) in [("ends", 1u32, 5000u64), ("silent", 8, 600)] {
            let (dir, exe) = program(name);
            std::fs::write(selfupdate::new_of(&exe), NEW_EXE).unwrap();
            selfupdate::swap(&exe, &selfupdate::new_of(&exe)).unwrap();
            assert_eq!(std::fs::read(&exe).unwrap(), NEW_EXE);
            let err = selfupdate::start_and_watch(&exe, &dir, "1000.0.0", std::time::Duration::from_millis(wait_ms), || sleeper(seconds)).unwrap_err();
            assert!(err.contains("the previous one was put back"), "{name}: {err}");
            assert_eq!(std::fs::read(&exe).unwrap(), b"the old launcher", "{name}");
            assert_eq!(selfupdate::failed_version(&dir).as_deref(), Some("1000.0.0"), "{name}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// V3.0 (topic T5): a version with a settings schema takes no game setting by the environment.
#[cfg(test)]
mod single_source_tests {
    use super::*;

    const SCHEMA: &str = include_str!("testdata/settings.schema.json");
    /// A start script that takes the vendor, the vehicle camera and ultrawide switches.
    const START: &str = "if ($env:VICTORY_LAUNCHER_SWITCHES) {\n if ($k -in @('HDR', 'GPU_VENDOR', 'VEHICLE_AUTO_CENTER')) {}\n elseif ($k -eq 'ULTRAWIDE') {} }\n";

    fn old_choices() -> Config {
        Config {
            preset_ps5: true,
            ray_tracing: true,
            rt_chosen: true,
            frame_generator: "fsr".into(),
            hdr_off: true,
            quality: "quality".into(),
            own_picture: "series-s-fsr".into(),
            ultrawide: "on".into(),
            vehicle_auto_center: "off".into(),
            f10: BTreeMap::from([("upscaler".to_string(), "xess".to_string()), ("resolution".to_string(), "3440x1440".to_string())]),
            ..Config::default()
        }
    }

    fn text(env: &[(String, String)]) -> String {
        env.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn should_send_none_of_the_old_game_setting_variables() {
        let schema = gamesettings::Schema::parse(SCHEMA).unwrap();
        let mut args = Vec::new();
        let env = engine_env_single(&old_choices(), "v3.0.0", START, true, &mut args, &schema, "series-s-fsr");
        let all = text(&env);
        for banned in ["VICTORY_F10_START", "BOGDY_PRESET_PS5", "RT=", "FRAME_GENERATION", "FRAME_GENERATOR", "BOGDY_UPSCALER_SCALE", "UPSCALER_SCALE", "VICTORY_PICTURE_MODE", "HDR=", "RESOLUTION=", "XESS_FG"] {
            assert!(!all.contains(banned), "{banned} is sent: {all}");
        }
        assert_eq!(args, ["-Console", "series-s"], "the console still comes from the picture mode in the file");
        // What is not a game setting stays.
        let switches = &env.iter().find(|(k, _)| k == "VICTORY_LAUNCHER_SWITCHES").unwrap().1;
        assert!(switches.contains("GPU_VENDOR=AMD") && switches.contains("VEHICLE_AUTO_CENTER=off"), "{switches}");
        assert!(env.iter().any(|(k, _)| k == "VICTORY_TEXTURE_ROOM_PERCENT"), "the memory plan is kept");
    }

    #[test]
    fn should_always_send_the_ps5_switch_as_the_file_says() {
        let pair = |v: &str| (ps5::ENV_KEY.to_string(), v.to_string());
        assert_eq!(ps5_env_of(Some("ps5")), pair("1"));
        assert_eq!(ps5_env_of(Some(" PS5 ")), pair("1"));
        assert_eq!(ps5_env_of(Some("off")), pair("0"));
        assert_eq!(ps5_env_of(Some("default")), pair("0"));
        assert_eq!(ps5_env_of(None), pair("0"));
    }

    #[test]
    fn should_start_a_console_from_the_picture_mode_of_the_file() {
        let schema = gamesettings::Schema::parse(SCHEMA).unwrap();
        for (mode, console) in [("series-s", "series-s"), ("series-s-fsr", "series-s"), ("series-x", "series-x"), ("1080p-fsr", "series-x"), ("default", "series-x"), ("", "series-x")] {
            let mut args = Vec::new();
            engine_env_single(&Config::default(), "v3.0.0", START, true, &mut args, &schema, mode);
            assert_eq!(args, ["-Console", console], "{mode}");
        }
    }

    #[test]
    fn should_leave_ultrawide_to_the_file_only_when_the_schema_has_the_row() {
        let mut schema = gamesettings::Schema::parse(SCHEMA).unwrap();
        let config = Config { ultrawide: "on".into(), ..Config::default() };
        let sent = |schema: &gamesettings::Schema| {
            let env = engine_env_single(&config, "v3.0.0", START, true, &mut Vec::new(), schema, "");
            text(&env).contains("ULTRAWIDE=on")
        };
        assert!(sent(&schema), "no row: the old switch still carries it");
        schema.settings.push(gamesettings::Setting { key: "ultrawide".into(), values: vec!["off".into(), "on".into()], ..Default::default() });
        assert!(!sent(&schema), "a row: it goes into settings.ini once");
    }

    #[test]
    fn should_not_use_the_old_path_where_the_version_has_no_schema() {
        // An installed engine without a schema keeps VICTORY_F10_START and the PS5 switch.
        let config = Config { preset_ps5: true, f10: BTreeMap::from([("motion_blur".to_string(), "off".to_string())]), ..Config::default() };
        let script = "if ($env:VICTORY_LAUNCHER_SWITCHES) { VICTORY_F10_START }";
        let env = engine_env(&config, "v2.8.0", script, true, &mut Vec::new());
        let all = text(&env);
        assert!(all.contains("VICTORY_F10_START=motion_blur=off") && all.contains("BOGDY_PRESET_PS5=1"), "{all}");
    }

    #[test]
    fn should_hide_profiles_and_the_old_rows_for_a_single_source_version() {
        let single = ScriptFacts { single_source: true, launcher_switches: true, ..ScriptFacts::default() };
        assert!(!single.profiles_useful());
        assert!(ScriptFacts { launcher_switches: true, ..ScriptFacts::default() }.profiles_useful());
    }

    /// Every `gs.*` text of the page exists in Spanish and in English, once each (the pattern of the
    /// game menu rows' own label test), and every one the page asks for is defined.
    #[test]
    fn should_have_every_settings_text_in_both_languages() {
        let ui = include_str!("../../ui/app.js");
        let html = include_str!("../../ui/index.html");
        let mut defined = BTreeMap::<String, usize>::new();
        for part in ui.split("'gs.").skip(1) {
            if let Some((name, rest)) = part.split_once('\'') {
                if rest.starts_with(':') {
                    *defined.entry(format!("gs.{name}")).or_default() += 1;
                }
            }
        }
        assert!(defined.len() >= 20, "{defined:?}");
        for (key, n) in &defined {
            assert_eq!(*n, 2, "{key} must be in both languages");
        }
        // Asked for by the page: t('gs.x'), data-i18n="gs.x" and the origin names the engine can say.
        let mut asked: Vec<String> = ["file", "default", "forced", "suggested", "preset"].iter().map(|o| format!("gs.origin.{o}")).collect();
        for src in [ui, html] {
            for marker in ["t('gs.", "data-i18n=\"gs."] {
                for part in src.split(marker).skip(1) {
                    let name: String = part.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
                    asked.push(format!("gs.{name}"));
                }
            }
        }
        for key in asked {
            assert!(defined.contains_key(&key), "{key} is asked for but not defined");
        }
        // The PS5 preset is a visible switch of its own on the Play page.
        assert!(html.contains("id=\"gs-ps5\"") && ui.contains("bogdy_preset: on ? 'ps5' : 'off'"), "explicit off, never omitted");
    }
    #[test]
    fn should_have_no_dead_launcher_option_left() {
        let ui = include_str!("../../ui/app.js");
        let html = include_str!("../../ui/index.html");
        for dead in ["texture-reserve", "texture_reserve", "play-amd-profile", "amd_profile"] {
            assert!(!ui.contains(dead) && !html.contains(dead), "{dead} is still in the page");
        }
        assert!(!include_str!("lib.rs").contains(concat!("-TextureTarget", "ReserveMB\".into()")), "the engine ignores it: not sent");
    }

    #[test]
    fn should_name_the_engine_menu_f10_and_bogdy_menu_f2_everywhere() {
        // The engine menu is F10 and Bogdy Menu is F2: the old name of the key is stale.
        let stale_key = concat!("F", "1");
        let stale = |text: &str| text.lines().filter(|l| l.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == stale_key)).map(str::to_string).collect::<Vec<_>>();
        for (name, text) in [
            ("app.js", include_str!("../../ui/app.js")),
            ("index.html", include_str!("../../ui/index.html")),
            ("lib.rs", include_str!("lib.rs")),
            ("f10.rs", include_str!("f10.rs")),
            ("settings.rs", include_str!("settings.rs")),
            ("storage.rs", include_str!("storage.rs")),
            ("advice.rs", include_str!("advice.rs")),
            ("providers.rs", include_str!("providers.rs")),
            ("DISCORD_RICH_PRESENCE.md", include_str!("../../../docs/DISCORD_RICH_PRESENCE.md")),
        ] {
            let lines = stale(text);
            // lib.rs holds this very test, which only builds the word from two parts.
            assert!(lines.is_empty(), "{name} still has the old key name: {lines:?}");
        }
    }
}
