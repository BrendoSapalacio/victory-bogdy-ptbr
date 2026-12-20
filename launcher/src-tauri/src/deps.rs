// SPDX-License-Identifier: GPL-3.0-or-later
//! V3.0, "dependencies that install themselves" (topic T6).
//!
//! What the program needs on this PC and what the launcher does about it:
//!
//! | Dependency | Windows | Linux |
//! |---|---|---|
//! | Visual C++ x64 (version, minimum 14.44) | checked by VERSION, installed from Microsoft (`aka.ms/vc14`), signature checked, checked again | Proton carries it; the shader compiler is fetched by `linux/setup.sh` (SHA-256) |
//! | WebView2 (the launcher's own window) | checked BEFORE the window exists, installed from Microsoft's bootstrapper | not used |
//! | PowerShell 7 | portable copy with SHA-256 (launcher), handed to the game's scripts | `bash` + `umu-run` are looked for |
//! | AMD driver | version read and compared, button to AMD's official page (AMD forbids a silent install) | Mesa (RADV) version |
//! | Lossless Scaling, AFMF | detected and said, never installed | not used |
//! | Media Foundation / XAudio2 | detected (Windows N), explained | not used |
//! | D3D12Core, FSR, XeSS, SDL3 | verified by SHA-256 (already in `providers`) | same files under Proton |
//!
//! Everything that decides something is a pure function with a test; the readers of the machine
//! (registry, files, processes) only fill [`Facts`].

use serde::Serialize;
use std::path::{Path, PathBuf};

/// A four-part version (`14.44.35211.0`), compared part by part.
pub type Ver = [u32; 4];

/// The lowest Visual C++ runtime the engine and AMD's/Intel's libraries were built against (read from the
/// engine's own headers by `scripts/CHECK_DEPS_AMD.ps1`).
pub const VC_MIN: Ver = [14, 44, 0, 0];
/// Microsoft's permanent link to the latest supported Visual C++ v14 runtime (VS 2017-2026), documented on
/// learn.microsoft.com ("Latest supported Visual C++ Redistributable", page of 2026-08-04).
pub const VC_URL: &str = "https://aka.ms/vc14/vc_redist.x64.exe";
/// Microsoft's WebView2 Evergreen bootstrapper (about 2 MB). UNCONFIRMED first hand: Microsoft's page hands the
/// link out only through its "Get the link" button; this fwlink id is the one other projects use for it.
pub const WEBVIEW2_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
/// The WebView2 Runtime's product id under `EdgeUpdate\Clients` (Microsoft's distribution guide).
pub const WEBVIEW2_CLIENT: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
/// The first Adrenalin of 2026 that carries the frame pacing the engine's FSR frame generation wants on
/// RX 9000: 26.10.1 = Windows driver store 32.0.32015.7029. UNCONFIRMED: read from a search extract of AMD's
/// notes (the Japanese page; the other language pages list another package of the same release).
pub const DRIVER_FG_PACING: Ver = [32, 0, 32015, 7029];
/// Adrenalin 26.12.1 (2026-12-16), the one the launcher recommends: store version 32.0.32031.5009 (AMD's notes,
/// confirmed by a second source and by the test PC itself: Windows (DXGI) reports exactly 32.0.32031.5009 for its Radeon;
/// amd.com did not answer when read directly).
pub const DRIVER_RECOMMENDED: Ver = [32, 0, 32031, 5009];
/// The same release's package for RX 5000/6000 (AMD's separate maintenance branch): 25.10.45.35 = 32.0.21045.35002.
/// UNCONFIRMED which cards use it (the research reads it as RX 5000/6000).
pub const DRIVER_RECOMMENDED_MAINTENANCE: Ver = [32, 0, 21045, 35002];
/// AMD's official driver page (nothing is installed from it by the launcher).
pub const AMD_DRIVER_PAGE: &str = "https://www.amd.com/en/support/download/drivers.html";

const VC_FILES: [&str; 3] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];
/// Windows' own media pieces the engine loads by name; a Windows N / KN edition lacks the first two until the
/// Media Feature Pack is added.
const MEDIA_FILES: [&str; 3] = ["mfplat.dll", "mfreadwrite.dll", "xaudio2_9.dll"];

// ---------------------------------------------------------------------------------------------
// Versions

/// `14.44.35211.0` or a shorter form (`14.44`) -> four numbers; anything else: `None`.
pub fn parse_ver(text: &str) -> Option<Ver> {
    let parts: Vec<u32> = text.trim().split('.').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let mut out = [0; 4];
    out[..parts.len()].copy_from_slice(&parts);
    Some(out)
}

pub fn ver_text(v: Ver) -> String {
    format!("{}.{}.{}.{}", v[0], v[1], v[2], v[3])
}

/// The FILEVERSION of a PE file (`VS_FIXEDFILEINFO`, signature 0xFEEF04BD), read from the bytes: no Windows API,
/// so it is the same on both platforms and testable.
pub fn pe_file_version(bytes: &[u8]) -> Option<Ver> {
    const SIGNATURE: [u8; 4] = 0xFEEF_04BD_u32.to_le_bytes();
    let mut from = 0;
    while let Some(found) = bytes.get(from..)?.windows(4).position(|w| w == SIGNATURE) {
        let at = from + found;
        if let Some(info) = bytes.get(at..at + 16) {
            let word = |o: usize| u32::from_le_bytes([info[o], info[o + 1], info[o + 2], info[o + 3]]);
            // dwStrucVersion 0x00010000 follows the signature.
            if word(4) == 0x0001_0000 {
                let (ms, ls) = (word(8), word(12));
                return Some([ms >> 16, ms & 0xFFFF, ls >> 16, ls & 0xFFFF]);
            }
        }
        from = at + 1;
    }
    None
}

/// The file version of the file at `path` (files over 32 MB are not read).
pub fn file_version(path: &Path) -> Option<Ver> {
    std::fs::metadata(path).ok().filter(|m| m.is_file() && m.len() > 0 && m.len() <= 32 << 20)?;
    pe_file_version(&std::fs::read(path).ok()?)
}

fn present(path: &Path) -> bool {
    path.metadata().is_ok_and(|m| m.is_file() && m.len() > 0)
}

// ---------------------------------------------------------------------------------------------
// Visual C++

#[derive(Clone, Debug, PartialEq)]
pub enum VcState {
    /// A library is in neither the program's folder nor Windows'.
    Missing,
    /// All there, the oldest readable version is below the minimum.
    Old(Ver),
    /// All there; the oldest readable version (`None`: none could be read, which is not held against it).
    Fine(Option<Ver>),
}

/// The Windows loader takes each library from the program's folder first, then from `system`: so does this.
pub fn vc_state(app: &Path, system: &Path, min: Ver) -> VcState {
    let mut oldest: Option<Ver> = None;
    for name in VC_FILES {
        let (here, there) = (app.join(name), system.join(name));
        let path = if present(&here) {
            here
        } else if present(&there) {
            there
        } else {
            return VcState::Missing;
        };
        if let Some(v) = file_version(&path) {
            oldest = Some(oldest.map_or(v, |o| o.min(v)));
        }
    }
    match oldest {
        Some(v) if v < min => VcState::Old(v),
        other => VcState::Fine(other),
    }
}

/// Whether a downloaded Visual C++ installer is a version the program accepts: not older than `min`
/// (a stale download channel would install the old runtime again). Unreadable: accepted (its signature is still checked).
pub fn redist_acceptable(bytes: &[u8], min: Ver) -> Result<Option<Ver>, String> {
    match pe_file_version(bytes) {
        Some(v) if v < min => Err(format!("the download is version {}, older than the {} the program needs: nothing was run", ver_text(v), ver_text(min))),
        other => Ok(other),
    }
}

// ---------------------------------------------------------------------------------------------
// WebView2

/// Microsoft's rule: the `pv` value must be a version above 0.0.0.0.
pub fn webview2_version(pv: Option<&str>) -> Option<Ver> {
    parse_ver(pv?).filter(|v| *v > [0, 0, 0, 0])
}

/// The first of the registry candidates (per-machine 64-bit view, per-machine 32-bit view, per-user) that holds one.
pub fn webview2_first(candidates: &[Option<String>]) -> Option<Ver> {
    candidates.iter().find_map(|c| webview2_version(c.as_deref()))
}

/// What happened when something was asked to be there.
#[derive(Clone, Debug, PartialEq)]
pub enum Ensured {
    /// Was there already.
    Present(Ver),
    /// Was not; the install ran and it is there now.
    Installed(Ver),
    /// Was not and is not (the reason).
    Failed(String),
}

/// The loop every installer of this module follows: check -> install -> check again.
pub fn ensure_with(detect: impl Fn() -> Option<Ver>, install: impl FnOnce() -> Result<(), String>) -> Ensured {
    if let Some(v) = detect() {
        return Ensured::Present(v);
    }
    if let Err(e) = install() {
        // An installer that reports failure may still have left it there (a restart code, a second session).
        return detect().map_or(Ensured::Failed(e), Ensured::Installed);
    }
    match detect() {
        Some(v) => Ensured::Installed(v),
        None => Ensured::Failed("still missing after its installer ran (a restart may be needed)".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// Downloads from Microsoft

/// Only Microsoft's own addresses (after the redirects) are taken installers from.
pub fn official_host(scheme: &str, host: Option<&str>) -> bool {
    scheme == "https" && host.is_some_and(|h| {
        let h = h.to_ascii_lowercase();
        h == "aka.ms" || h == "microsoft.com" || h.ends_with(".microsoft.com")
    })
}

/// "the program ended with code 3010" -> 3010 (the text `elevate::run_elevated` gives).
pub fn exit_code_of(error: &str) -> Option<u32> {
    error.rsplit(' ').next().and_then(|c| c.parse().ok())
}

/// A failed download that looks like no connection: said as such, with the way out.
pub fn looks_offline(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    ["error sending request", "dns error", "failed to lookup", "connection refused", "timed out", "network is unreachable", "no such host", "connect error", "tcp connect"]
        .iter()
        .any(|k| e.contains(k))
}

/// Visual C++ exit codes that mean "there now": 0, 1638 (a newer one is there), 3010 (restart pending).
pub fn vc_exit_ok(code: u32) -> bool {
    matches!(code, 0 | 1638 | 3010)
}

/// What a run of a Microsoft installer ended with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Installed {
    /// Exit code 3010: it is installed, a restart finishes it.
    pub restart: bool,
}

static RESTART_PENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn restart_pending() -> bool {
    RESTART_PENDING.load(std::sync::atomic::Ordering::Relaxed)
}

/// Downloads `url` (Microsoft's hosts only, at most 64 MB), checks the signature (Microsoft Corporation) and,
/// when `min` is given, that its own version is not older, then runs it as administrator with `args` (Windows
/// asks). These installers change with every Microsoft release, so no SHA-256 can be pinned: the signature is
/// the check, and the result is checked again by the caller.
#[cfg(launcher_windows)]
pub async fn run_microsoft_installer(client: &reqwest::Client, url: &str, file_name: &str, args: &str, min: Option<Ver>, accept: fn(u32) -> bool) -> Result<Installed, String> {
    use std::io::Read;
    let mut response = client.get(url).timeout(std::time::Duration::from_secs(180)).send().await.and_then(reqwest::Response::error_for_status).map_err(|e| e.to_string())?;
    if !official_host(response.url().scheme(), response.url().host_str()) {
        return Err("unexpected download address: nothing was run".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 64 * 1024 * 1024 {
            return Err("the download exceeds the size limit".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    if let Some(min) = min {
        redist_acceptable(&bytes, min)?;
    }
    let dir = std::env::temp_dir().join(format!("victory-deps-{}-{}", std::process::id(), file_name.trim_end_matches(".exe")));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join(file_name);
    std::fs::write(&exe, &bytes).map_err(|e| e.to_string())?;
    // Held open with read-only sharing from the signature check until the run ends: nobody can write,
    // rename or delete the checked file in between (the installer itself only reads it).
    let lock = {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(0x1 /* FILE_SHARE_READ */).open(&exe).map_err(|e| e.to_string())?
    };
    let mut checked = Vec::new();
    (&lock).read_to_end(&mut checked).map_err(|e| e.to_string())?;
    let result = if checked != bytes {
        Err("the downloaded installer changed on disk: nothing was run".to_string())
    } else if !crate::providers::signed_by_microsoft(&exe) {
        Err("the download is not signed by Microsoft: nothing was run".to_string())
    } else {
        let (exe2, args2) = (exe.clone(), args.to_string());
        let run = tauri::async_runtime::spawn_blocking(move || crate::elevate::run_elevated(&exe2, &args2)).await.map_err(|e| e.to_string())?;
        match run {
            Ok(()) => Ok(Installed { restart: false }),
            Err(e) => match exit_code_of(&e) {
                Some(code) if accept(code) => Ok(Installed { restart: code == 3010 }),
                _ => Err(e),
            },
        }
    };
    drop(lock);
    let _ = std::fs::remove_dir_all(&dir);
    if let Ok(done) = &result {
        if done.restart {
            RESTART_PENDING.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    result
}

// ---------------------------------------------------------------------------------------------
// PowerShell 7 for the game's scripts

/// What the game's scripts get so that the engine finds the PowerShell 7 the launcher resolved (its Discord
/// Rich Presence helper looks for `pwsh.exe` on PATH only): `VICTORY_PWSH` with the full path, and the
/// folder in front of PATH unless it is there already.
pub fn pwsh_child_env(pwsh: &Path, path: Option<std::ffi::OsString>) -> Vec<(String, String)> {
    let mut out = vec![("VICTORY_PWSH".to_string(), pwsh.display().to_string())];
    let Some(dir) = pwsh.parent().filter(|d| !d.as_os_str().is_empty()) else { return out };
    let existing: Vec<PathBuf> = path.as_deref().map(|p| std::env::split_paths(p).collect()).unwrap_or_default();
    if !existing.iter().any(|d| d.as_os_str().eq_ignore_ascii_case(dir.as_os_str())) {
        if let Ok(joined) = std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(existing)) {
            out.push(("PATH".to_string(), joined.to_string_lossy().into_owned()));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// The report

/// One line of the dependencies panel. `state`: "ok", "info" (said, nothing wrong), "warn", "missing" (the
/// program cannot run without it) or "unknown".
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Dep {
    pub code: &'static str,
    pub state: &'static str,
    pub version: Option<String>,
    /// Technical detail the text names (file names, the wanted version).
    pub detail: Option<String>,
    /// The launcher can fix it by itself (the page shows an install button).
    pub auto: bool,
    /// A link name for `open_link` (the official page).
    pub link: Option<&'static str>,
}

fn dep(code: &'static str, state: &'static str) -> Dep {
    Dep { code, state, version: None, detail: None, auto: false, link: None }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Report {
    pub platform: &'static str,
    pub deps: Vec<Dep>,
    /// Something installed by the launcher asks for a restart to finish.
    pub restart_pending: bool,
}

/// AFMF (AMD Fluid Motion Frames, the driver's own frame generation) as far as it can be told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Afmf {
    On,
    Off,
    /// Could not be read: AMD gives no documented place for it outside ADLX (UNCONFIRMED where it lives).
    Unknown,
}

/// A registry value (name, number) that names AFMF or Fluid Motion Frames and holds a number: its state.
pub fn afmf_from_values(values: &[(String, u32)]) -> Afmf {
    let hit = values.iter().find(|(name, _)| {
        let n = name.to_ascii_lowercase();
        n.contains("afmf") || n.contains("fluidmotion")
    });
    match hit {
        Some((_, v)) if *v != 0 => Afmf::On,
        Some(_) => Afmf::Off,
        None => Afmf::Unknown,
    }
}

/// Steam's libraries from `libraryfolders.vdf`: every `"path"  "D:\\Games\\Steam"` line.
pub fn steam_libraries(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let mut quoted = line.split('"').skip(1).step_by(2);
            (quoted.next()? == "path").then(|| quoted.next().map(|p| PathBuf::from(p.replace("\\\\", "\\")))).flatten()
        })
        .collect()
}

/// Lossless Scaling is Steam app 993090: its manifest or its folder in any library.
pub fn lossless_in(libraries: &[PathBuf]) -> bool {
    libraries.iter().any(|lib| {
        let apps = lib.join("steamapps");
        apps.join("appmanifest_993090.acf").is_file() || apps.join("common").join("Lossless Scaling").join("LosslessScaling.exe").is_file()
    })
}

/// The Windows media files missing from `system` (a Windows N edition without the Media Feature Pack).
pub fn media_missing(system: &Path) -> Vec<&'static str> {
    MEDIA_FILES.iter().copied().filter(|f| !present(&system.join(f))).collect()
}

/// vkd3d-proton inside a Proton folder: the places GE-Proton and Valve's Proton keep it (UNCONFIRMED layouts: a
/// build that keeps it elsewhere reads as not found).
pub fn vkd3d_in(proton: &Path) -> bool {
    ["files/lib/vkd3d-proton", "files/lib64/vkd3d-proton", "files/lib/wine/vkd3d-proton", "files/lib64/wine/vkd3d-proton", "dist/lib/wine/vkd3d-proton", "dist/lib64/wine/vkd3d-proton"]
        .iter()
        .any(|rel| proton.join(rel).is_dir())
}

/// What was read from this PC; the report is a pure function of it.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub linux: bool,
    pub vc: Option<VcState>,
    /// Windows: `None` = no WebView2 found. (Linux: not asked.)
    pub webview2: Option<Ver>,
    /// The PowerShell 7 found, and whether it is the launcher's own portable copy.
    pub pwsh: Option<(PathBuf, bool)>,
    pub media_missing: Vec<&'static str>,
    pub lossless_installed: bool,
    pub lossless_running: bool,
    pub afmf: Option<Afmf>,
    pub adlx: bool,
    /// The libraries of the chosen version whose SHA-256 does not match; `None`: no version chosen.
    pub bundled_bad: Option<Vec<String>>,
    pub gpu: String,
    pub gpu_vendor: u32,
    pub driver: String,
    pub restart_pending: bool,
    /// Linux only.
    pub tools: Vec<(&'static str, bool)>,
    pub proton: Option<bool>,
    /// vkd3d-proton (Direct3D 12 on Vulkan) found inside the chosen Proton; `None`: no Proton. Its folder layout is
    /// UNCONFIRMED across builds, so "not found" is said as unknown, never as a failure.
    pub vkd3d: Option<bool>,
    pub avx2: Option<bool>,
    pub compiler_missing: Option<bool>,
}

/// The driver line (Windows: Adrenalin's store version against the tiers above; Linux: Mesa).
pub fn driver_dep(f: &Facts) -> Dep {
    let mut d = dep("driver", "unknown");
    d.version = (!f.driver.is_empty()).then(|| f.driver.clone());
    d.link = (!f.linux).then_some("amd-drivers");
    if f.linux {
        d.state = match crate::platform::linux_driver_ok(&f.driver) {
            Some(true) => "ok",
            Some(false) => "warn",
            None => "unknown",
        };
        return d;
    }
    if f.gpu_vendor != crate::platform::VENDOR_AMD {
        return d;
    }
    let Some(v) = parse_ver(&f.driver).filter(|_| f.driver.split('.').count() == 4) else { return d };
    let family = crate::advice::driver_family(&f.gpu);
    use crate::advice::DriverFamily::{Rdna12, Rdna3, Rdna4};
    let (state, wanted): (&'static str, Option<Ver>) = if v[0] < 32 {
        ("warn", Some(if family == Rdna12 { DRIVER_RECOMMENDED_MAINTENANCE } else { DRIVER_RECOMMENDED }))
    } else if family == Rdna4 && v < DRIVER_FG_PACING {
        ("warn", Some(DRIVER_RECOMMENDED))
    } else if matches!(family, Rdna4 | Rdna3) && v < DRIVER_RECOMMENDED {
        ("info", Some(DRIVER_RECOMMENDED))
    } else if family == Rdna12 && v < DRIVER_RECOMMENDED_MAINTENANCE {
        ("info", Some(DRIVER_RECOMMENDED_MAINTENANCE))
    } else {
        ("ok", None)
    };
    d.state = state;
    d.detail = wanted.filter(|_| state != "ok").map(ver_text);
    d
}

/// The whole panel for a PC.
pub fn build_report(f: &Facts) -> Report {
    let mut deps = Vec::new();
    if f.linux {
        for (name, ok) in &f.tools {
            let mut d = dep("tool", if *ok { "ok" } else { "missing" });
            d.detail = Some((*name).to_string());
            deps.push(d);
        }
        let mut proton = dep("proton", match f.proton { Some(true) => "ok", Some(false) => "missing", None => "unknown" });
        proton.detail = Some(format!("GE-Proton {}.{} / Proton Experimental", crate::platform::GE_MINIMUM.0, crate::platform::GE_MINIMUM.1));
        deps.push(proton);
        if f.proton == Some(true) {
            deps.push(dep("vkd3d", if f.vkd3d == Some(true) { "ok" } else { "unknown" }));
        }
        deps.push(dep("avx2", match f.avx2 { Some(true) => "ok", Some(false) => "missing", None => "unknown" }));
        if let Some(missing) = f.compiler_missing {
            let mut d = dep("compiler", if missing { "missing" } else { "ok" });
            d.auto = missing;
            deps.push(d);
        }
        deps.push(driver_dep(f));
    } else {
        let mut vc = dep("vc", "unknown");
        vc.auto = true;
        vc.link = Some("vcredist");
        vc.detail = Some(ver_text(VC_MIN));
        match &f.vc {
            Some(VcState::Missing) => vc.state = "missing",
            Some(VcState::Old(v)) => {
                vc.state = "warn";
                vc.version = Some(ver_text(*v));
            }
            Some(VcState::Fine(v)) => {
                vc.state = "ok";
                vc.version = v.map(ver_text);
                vc.auto = false;
            }
            None => {}
        }
        deps.push(vc);
        let mut wv = dep("webview2", if f.webview2.is_some() { "ok" } else { "missing" });
        wv.version = f.webview2.map(ver_text);
        wv.auto = f.webview2.is_none();
        wv.link = Some("webview2");
        deps.push(wv);
        let mut ps = dep("pwsh", if f.pwsh.is_some() { "ok" } else { "missing" });
        ps.auto = f.pwsh.is_none();
        ps.detail = f.pwsh.as_ref().map(|(_, portable)| if *portable { "portable".to_string() } else { "installed".to_string() });
        deps.push(ps);
        deps.push(driver_dep(f));
        let mut mf = dep("mf", if f.media_missing.is_empty() { "ok" } else { "warn" });
        mf.detail = (!f.media_missing.is_empty()).then(|| f.media_missing.join(", "));
        mf.link = (!f.media_missing.is_empty()).then_some("mediafeature");
        deps.push(mf);
        if let Some(bad) = &f.bundled_bad {
            let mut b = dep("bundled", if bad.is_empty() { "ok" } else { "missing" });
            b.auto = !bad.is_empty();
            b.detail = (!bad.is_empty()).then(|| bad.join(", "));
            deps.push(b);
        }
        // Driver-side and third-party frame generation: said, never installed or changed.
        let mut ls = dep("lossless", if f.lossless_running { "warn" } else if f.lossless_installed { "info" } else { "ok" });
        ls.link = f.lossless_installed.then_some("lossless");
        deps.push(ls);
        let mut af = dep("afmf", match f.afmf { Some(Afmf::On) => "warn", Some(Afmf::Off) => "ok", _ => "info" });
        af.detail = Some(if f.adlx { "adlx".to_string() } else { "no-adlx".to_string() });
        deps.push(af);
        if f.restart_pending {
            deps.push(dep("restart", "warn"));
        }
    }
    Report { platform: if f.linux { "linux" } else { "windows" }, deps, restart_pending: f.restart_pending }
}

// ---------------------------------------------------------------------------------------------
// Readers of this PC

fn log_file() -> Option<PathBuf> {
    crate::launcher_dir().ok().map(|d| d.join("deps.log"))
}

/// One line in `deps.log` of the launcher's folder (the file is cut when it passes 256 KB). Never fails.
pub fn log(line: &str) {
    use std::io::Write;
    let Some(path) = log_file() else { return };
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
        let _ = std::fs::remove_file(&path);
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(file, "{secs} {line}");
    }
}

#[cfg(launcher_windows)]
mod windows_read {
    use super::*;
    use windows::core::{HSTRING, PWSTR};
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD};

    pub fn webview2_installed() -> Option<Ver> {
        let key = |base: &str| format!(r"{base}\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_CLIENT}");
        let candidates = [
            crate::pcinfo::reg_string(HKEY_LOCAL_MACHINE, &key(r"SOFTWARE\WOW6432Node"), "pv"),
            crate::pcinfo::reg_string(HKEY_LOCAL_MACHINE, &key("SOFTWARE"), "pv"),
            crate::pcinfo::reg_string(HKEY_CURRENT_USER, &key("Software"), "pv"),
        ];
        webview2_first(&candidates)
    }

    /// Every numeric value (name, number) of a registry key; empty when the key is not there.
    pub fn dword_values(root: HKEY, sub: &str) -> Vec<(String, u32)> {
        let mut key = HKEY::default();
        let sub = HSTRING::from(sub);
        // SAFETY: `sub` and the handle destination live through the call.
        if unsafe { RegOpenKeyExW(root, &sub, None, KEY_READ, &mut key) } != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut out = Vec::new();
        for index in 0..512u32 {
            let mut name = [0u16; 256];
            let mut name_len = name.len() as u32;
            let mut kind = 0u32;
            let mut data = [0u8; 4];
            let mut data_len = 4u32;
            // SAFETY: the buffers and their sizes are ours and live through the call; the key is open.
            let r = unsafe { RegEnumValueW(key, index, Some(PWSTR(name.as_mut_ptr())), &mut name_len, None, Some(&mut kind), Some(data.as_mut_ptr()), Some(&mut data_len)) };
            if r == ERROR_SUCCESS && kind == REG_DWORD.0 && data_len == 4 {
                out.push((String::from_utf16_lossy(&name[..name_len as usize]), u32::from_le_bytes(data)));
            } else if r != ERROR_SUCCESS && r.0 != 234 /* ERROR_MORE_DATA: a value that is not a number */ {
                break;
            }
        }
        // SAFETY: the handle opened above, closed once.
        let _ = unsafe { RegCloseKey(key) };
        out
    }

    pub fn steam_roots() -> Vec<PathBuf> {
        let mut roots = Vec::new();
        if let Some(path) = crate::pcinfo::reg_string(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath") {
            roots.push(PathBuf::from(path.replace('/', "\\")));
        }
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(dir) = std::env::var_os(var) {
                roots.push(PathBuf::from(dir).join("Steam"));
            }
        }
        roots
    }
}

/// The libraries of every Steam found: the roots themselves plus each `path` of their `libraryfolders.vdf`.
#[cfg(launcher_windows)]
fn steam_all_libraries() -> Vec<PathBuf> {
    let mut all = Vec::new();
    for root in windows_read::steam_roots() {
        if let Ok(text) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
            all.extend(steam_libraries(&text));
        }
        all.push(root);
    }
    all
}

/// Whether WebView2 is installed (Windows).
#[cfg(launcher_windows)]
pub fn webview2_installed() -> Option<Ver> {
    windows_read::webview2_installed()
}

/// Windows: reads this PC. `version` is the chosen version's folder (its libraries are checked by SHA-256).
#[cfg(launcher_windows)]
pub fn read_facts(tag: &str, version: Option<&Path>, pc: &crate::advice::PcInfo) -> Facts {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join("System32");
    let app = version.map_or_else(PathBuf::new, Path::to_path_buf);
    let pwsh = crate::pwsh().map(|p| {
        let portable = crate::launcher_dir().is_ok_and(|d| p.starts_with(d));
        (p, portable)
    });
    // Lossless Scaling sits beside the game; AFMF is the driver's: neither is touched.
    let afmf = afmf_from_values(&windows_read::dword_values(HKEY_CURRENT_USER, r"Software\AMD\CN"));
    Facts {
        linux: false,
        vc: Some(vc_state(&app, &system, VC_MIN)),
        webview2: windows_read::webview2_installed(),
        pwsh,
        media_missing: media_missing(&system),
        lossless_installed: lossless_in(&steam_all_libraries()),
        lossless_running: crate::process_running("LosslessScaling.exe"),
        afmf: Some(afmf),
        adlx: present(&system.join("amdadlx64.dll")),
        bundled_bad: version.map(|dir| crate::providers::bundled_bad(tag, dir)),
        gpu: pc.gpu.clone(),
        gpu_vendor: pc.gpu_vendor,
        driver: pc.driver.clone(),
        restart_pending: restart_pending(),
        ..Facts::default()
    }
}

/// Linux: the same questions `linux/setup.sh --check` asks, answered without starting it.
#[cfg(not(launcher_windows))]
pub fn read_facts(_tag: &str, version: Option<&Path>, pc: &crate::advice::PcInfo) -> Facts {
    let on_path = |name: &str| {
        std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).filter(|d| d.is_absolute()).any(|d| d.join(name).is_file()))
    };
    let config = crate::read_config();
    let proton_dir = crate::proton_pick(&config);
    let tools = ["bash", "umu-run", "curl", "cabextract", "sha256sum"].into_iter().map(|t| (t, on_path(t))).collect();
    Facts {
        linux: true,
        tools,
        proton: Some(proton_dir.is_some()),
        vkd3d: proton_dir.as_ref().map(|p| vkd3d_in(&p.path)),
        avx2: std::fs::read_to_string("/proc/cpuinfo").ok().map(|t| t.split_whitespace().any(|w| w == "avx2")),
        compiler_missing: version.map(crate::providers::vc_runtime_missing),
        gpu: pc.gpu.clone(),
        gpu_vendor: pc.gpu_vendor,
        driver: pc.driver.clone(),
        ..Facts::default()
    }
}

// ---------------------------------------------------------------------------------------------
// Before the window (Windows)

#[cfg(launcher_windows)]
fn dialog_text(es: &str, en: &str) -> String {
    format!("{es}\n\n{en}")
}

/// A message box of the system (the window of the launcher does not exist yet at this point).
#[cfg(launcher_windows)]
fn message_box(title: &str, text: &str) {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
    let (title, text) = (HSTRING::from(title), HSTRING::from(text));
    // SAFETY: both strings live through the call; no parent window.
    unsafe { MessageBoxW(None, &text, &title, MB_OK | MB_ICONWARNING) };
}

/// The launcher itself needs WebView2 to draw its window. Checked before `tauri::Builder` runs: when it is
/// missing, Microsoft's Evergreen bootstrapper is downloaded (over https, from Microsoft, signed), run silently
/// (`/silent /install`, Windows asks for permission) and the registry is read again. Only if that fails does a
/// message box say what to do (the launcher goes on to try anyway: a wrong reading must not lock a working PC out).
/// `VICTORY_SKIP_DEPS_CHECK=1` skips it.
#[cfg(launcher_windows)]
pub fn webview2_before_window() {
    if std::env::var_os("VICTORY_SKIP_DEPS_CHECK").is_some() {
        return;
    }
    let outcome = ensure_with(webview2_installed, || {
        log("WebView2 not found: fetching Microsoft's Evergreen bootstrapper");
        let client = crate::client()?;
        tauri::async_runtime::block_on(run_microsoft_installer(&client, WEBVIEW2_URL, "MicrosoftEdgeWebview2Setup.exe", "/silent /install", None, |c| c == 0)).map(|_| ())
    });
    match outcome {
        Ensured::Present(v) => log(&format!("WebView2 {}", ver_text(v))),
        Ensured::Installed(v) => log(&format!("WebView2 installed: {}", ver_text(v))),
        Ensured::Failed(why) => {
            log(&format!("WebView2 could not be installed: {why}"));
            let hint = if looks_offline(&why) {
                dialog_text("No hay conexión a internet y el launcher necesita WebView2 (de Microsoft) para abrir su ventana. Conéctate una vez, o instálalo desde https://developer.microsoft.com/microsoft-edge/webview2/ (Evergreen).", "There is no internet connection and the launcher needs WebView2 (from Microsoft) to draw its window. Connect once, or install it from https://developer.microsoft.com/microsoft-edge/webview2/ (Evergreen).")
            } else {
                dialog_text(&format!("No se pudo instalar WebView2 (de Microsoft), que el launcher necesita para abrir su ventana: {why}\nInstálalo desde https://developer.microsoft.com/microsoft-edge/webview2/ (Evergreen) y vuelve a abrir el launcher."), &format!("WebView2 (from Microsoft), which the launcher needs to draw its window, could not be installed: {why}\nInstall it from https://developer.microsoft.com/microsoft-edge/webview2/ (Evergreen) and open the launcher again."))
            };
            message_box("VIctory Bogdy Launcher", &hint);
        }
    }
}

#[cfg(not(launcher_windows))]
pub fn webview2_before_window() {}

/// The same install, for the button of the dependencies panel (WebView2 is there when this runs, as the window
/// is drawn by it; this is for a repair or a runtime that went away since).
#[cfg(launcher_windows)]
pub async fn install_webview2(client: &reqwest::Client) -> Result<(), String> {
    let done = run_microsoft_installer(client, WEBVIEW2_URL, "MicrosoftEdgeWebview2Setup.exe", "/silent /install", None, |c| c == 0).await;
    log(&format!("WebView2 install from the panel: {done:?}"));
    done.map(|_| ())
}

#[cfg(not(launcher_windows))]
pub async fn install_webview2(_client: &reqwest::Client) -> Result<(), String> {
    Err("WebView2 is a Windows component".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PE-less blob that carries a VS_FIXEDFILEINFO of `v`.
    fn with_version(v: Ver) -> Vec<u8> {
        let mut b = vec![b'M', b'Z', 0, 0, 7, 7, 7];
        b.extend_from_slice(&0xFEEF_04BD_u32.to_le_bytes());
        b.extend_from_slice(&0x0001_0000_u32.to_le_bytes());
        b.extend_from_slice(&((v[0] << 16) | v[1]).to_le_bytes());
        b.extend_from_slice(&((v[2] << 16) | v[3]).to_le_bytes());
        b.extend_from_slice(&[0; 32]);
        b
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("victory-deps-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn should_parse_versions_and_compare_them_part_by_part() {
        assert_eq!(parse_ver("14.44.35211.0"), Some([14, 44, 35211, 0]));
        assert_eq!(parse_ver(" 14.44 "), Some([14, 44, 0, 0]));
        assert_eq!(parse_ver("1.2.3.4.5"), None);
        assert_eq!(parse_ver(""), None);
        assert_eq!(parse_ver("14.x"), None);
        assert!(parse_ver("14.50.35719").unwrap() > VC_MIN);
        assert!(parse_ver("14.43.34808.0").unwrap() < VC_MIN, "14.43 is under 14.44");
        assert!(parse_ver("14.44.0.0").unwrap() >= VC_MIN);
        assert!(parse_ver("14.9").unwrap() < parse_ver("14.10").unwrap(), "numbers, not text");
        assert_eq!(ver_text([14, 44, 1, 0]), "14.44.1.0");
    }

    #[test]
    fn should_read_the_file_version_out_of_the_bytes() {
        assert_eq!(pe_file_version(&with_version([14, 44, 35211, 0])), Some([14, 44, 35211, 0]));
        assert_eq!(pe_file_version(b"MZ nothing here"), None);
        assert_eq!(pe_file_version(&[]), None);
        // A signature without the structure version after it is not the structure.
        let mut fake = 0xFEEF_04BD_u32.to_le_bytes().to_vec();
        fake.extend_from_slice(&[9; 16]);
        assert_eq!(pe_file_version(&fake), None);
        // The real one after a fake one.
        let mut both = fake.clone();
        both.extend(with_version([14, 50, 1, 2]));
        assert_eq!(pe_file_version(&both), Some([14, 50, 1, 2]));
        // Cut short: no panic.
        assert_eq!(pe_file_version(&with_version([1, 2, 3, 4])[..12]), None);
    }

    #[test]
    fn should_judge_the_visual_cpp_runtime_by_version_not_by_presence() {
        let (app, sys) = (temp("vc-app"), temp("vc-sys"));
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Missing);
        for name in VC_FILES {
            std::fs::write(sys.join(name), with_version([14, 40, 33807, 0])).unwrap();
        }
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Old([14, 40, 33807, 0]));
        // One library at 14.50 does not hide the others at 14.40: the oldest counts.
        std::fs::write(sys.join("msvcp140.dll"), with_version([14, 50, 35719, 0])).unwrap();
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Old([14, 40, 33807, 0]));
        for name in VC_FILES {
            std::fs::write(sys.join(name), with_version([14, 50, 35719, 0])).unwrap();
        }
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Fine(Some([14, 50, 35719, 0])));
        // The program's own copy is the one Windows loads: an old one there counts even beside a new one in Windows.
        std::fs::write(app.join("vcruntime140.dll"), with_version([14, 20, 27508, 0])).unwrap();
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Old([14, 20, 27508, 0]));
        // A library gone from both: missing.
        std::fs::remove_file(app.join("vcruntime140.dll")).unwrap();
        std::fs::remove_file(sys.join("vcruntime140_1.dll")).unwrap();
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Missing);
        // Files with no readable version are present, not old (no install loop on a PC that cannot be read).
        for name in VC_FILES {
            std::fs::write(sys.join(name), b"x").unwrap();
        }
        assert_eq!(vc_state(&app, &sys, VC_MIN), VcState::Fine(None));
        let _ = std::fs::remove_dir_all(&app);
        let _ = std::fs::remove_dir_all(&sys);
    }

    #[test]
    fn should_refuse_an_installer_older_than_the_minimum_and_accept_one_it_cannot_read() {
        assert!(redist_acceptable(&with_version([14, 50, 35719, 0]), VC_MIN).is_ok());
        assert!(redist_acceptable(&with_version([14, 44, 0, 0]), VC_MIN).is_ok());
        let old = redist_acceptable(&with_version([14, 38, 33135, 0]), VC_MIN).unwrap_err();
        assert!(old.contains("14.38.33135.0") && old.contains("14.44.0.0"), "{old}");
        assert_eq!(redist_acceptable(b"MZ", VC_MIN), Ok(None));
    }

    #[test]
    fn should_take_webview2_from_the_first_registry_value_above_zero() {
        assert_eq!(webview2_version(Some("131.0.2903.112")), Some([131, 0, 2903, 112]));
        for none in [None, Some(""), Some("0.0.0.0"), Some("abc")] {
            assert_eq!(webview2_version(none), None, "{none:?}");
        }
        let c = [None, Some("0.0.0.0".to_string()), Some("120.0.1.1".to_string()), Some("130.0.0.0".to_string())];
        assert_eq!(webview2_first(&c), Some([120, 0, 1, 1]));
        assert_eq!(webview2_first(&[None, None]), None);
        assert_eq!(webview2_first(&[]), None);
    }

    #[test]
    fn should_check_install_and_check_again_with_a_mock_installer() {
        use std::cell::Cell;
        let there = Cell::new(false);
        let runs = Cell::new(0);
        // Present already: the installer is never run.
        assert_eq!(ensure_with(|| Some([1, 0, 0, 0]), || panic!("not needed")), Ensured::Present([1, 0, 0, 0]));
        // Missing, the install works.
        let out = ensure_with(|| there.get().then_some([2, 0, 0, 0]), || { runs.set(runs.get() + 1); there.set(true); Ok(()) });
        assert_eq!((out, runs.get()), (Ensured::Installed([2, 0, 0, 0]), 1));
        // The installer says it failed but the file is there (a restart code): counted as installed.
        there.set(false);
        let out = ensure_with(|| there.get().then_some([3, 0, 0, 0]), || { there.set(true); Err("code 3010".into()) });
        assert_eq!(out, Ensured::Installed([3, 0, 0, 0]));
        // Failure.
        let out = ensure_with(|| None, || Err("cancelled".into()));
        assert_eq!(out, Ensured::Failed("cancelled".into()));
        // The installer says fine, the check still finds nothing.
        assert!(matches!(ensure_with(|| None, || Ok(())), Ensured::Failed(_)));
    }

    #[test]
    fn should_take_installers_only_from_microsofts_hosts_over_https() {
        assert!(official_host("https", Some("aka.ms")));
        assert!(official_host("https", Some("go.microsoft.com")));
        assert!(official_host("https", Some("msedge.sf.dl.delivery.mp.microsoft.com")));
        assert!(official_host("https", Some("download.visualstudio.microsoft.com")));
        assert!(official_host("https", Some("AKA.MS")));
        assert!(!official_host("http", Some("aka.ms")));
        assert!(!official_host("https", Some("evil.example")));
        assert!(!official_host("https", Some("microsoft.com.evil.example")));
        assert!(!official_host("https", Some("notmicrosoft.com")));
        assert!(!official_host("https", None));
    }

    #[test]
    fn should_read_the_exit_code_and_tell_offline_errors() {
        assert_eq!(exit_code_of("the program ended with code 3010"), Some(3010));
        assert_eq!(exit_code_of("cancelled"), None);
        assert!(vc_exit_ok(0) && vc_exit_ok(1638) && vc_exit_ok(3010));
        assert!(!vc_exit_ok(1603) && !vc_exit_ok(5100));
        assert!(looks_offline("error sending request for url (https://aka.ms/vc14/vc_redist.x64.exe)"));
        assert!(looks_offline("dns error: No such host is known"));
        assert!(!looks_offline("the download is not signed by Microsoft"));
        assert!(!looks_offline("cancelled"));
    }

    #[test]
    fn should_hand_the_pwsh_to_the_game_without_repeating_path() {
        let dir = temp("pwsh").join("PowerShell-7.7.1-win-x64");
        let exe = dir.join("pwsh.exe");
        let other = temp("other");
        let path = std::env::join_paths([other.clone()]).unwrap();
        let env = pwsh_child_env(&exe, Some(path.clone()));
        assert_eq!(env[0], ("VICTORY_PWSH".to_string(), exe.display().to_string()));
        let joined = std::ffi::OsString::from(&env.iter().find(|(k, _)| k == "PATH").unwrap().1);
        let parts: Vec<PathBuf> = std::env::split_paths(&joined).collect();
        assert_eq!(parts, vec![dir.clone(), other.clone()], "its folder first, the rest as it was");
        // Already on PATH (any case): PATH is left alone.
        let there = std::env::join_paths([other.clone(), dir.clone()]).unwrap();
        assert!(pwsh_child_env(&exe, Some(there)).iter().all(|(k, _)| k != "PATH"));
        // No PATH at all: just its folder.
        let none = pwsh_child_env(&exe, None);
        assert_eq!(std::env::split_paths(&none[1].1).collect::<Vec<_>>(), vec![dir]);
    }

    #[test]
    fn should_tell_the_driver_state_by_family_and_mark_old_ones() {
        let f = |gpu: &str, driver: &str| Facts { gpu: gpu.into(), gpu_vendor: 0x1002, driver: driver.into(), ..Facts::default() };
        let state = |gpu: &str, driver: &str| driver_dep(&f(gpu, driver)).state;
        // RX 9000: under 26.10.1 warns (frame pacing), under 26.12.1 only says, at or above is fine.
        assert_eq!(state("AMD Radeon RX 9060 XT", "32.0.21025.10016"), "warn");
        assert_eq!(state("AMD Radeon RX 9060 XT", "32.0.32015.7029"), "info");
        assert_eq!(state("AMD Radeon RX 9060 XT", "32.0.32031.5009"), "ok");
        assert_eq!(state("AMD Radeon RX 9070 XT", "32.0.40000.1"), "ok");
        // RX 7000: only the recommendation.
        assert_eq!(state("AMD Radeon RX 7900 XTX", "32.0.21025.10016"), "info");
        assert_eq!(state("AMD Radeon RX 7900 XTX", "32.0.32031.5009"), "ok");
        // RX 5000/6000: the maintenance branch's number is the bar.
        assert_eq!(state("AMD Radeon RX 6600", "32.0.21025.10016"), "info");
        assert_eq!(state("AMD Radeon RX 6600", "32.0.21045.35002"), "ok");
        assert_eq!(state("AMD Radeon RX 6600", "32.0.32031.5009"), "ok");
        // Before 2025 (first number 31): warned for every family.
        for gpu in ["AMD Radeon RX 9060 XT", "AMD Radeon RX 7800 XT", "AMD Radeon RX 6700 XT", "Radeon RX 580 Series"] {
            assert_eq!(state(gpu, "31.0.24033.1003"), "warn", "{gpu}");
        }
        // Another maker, unreadable or short driver text: unknown, never a warning.
        assert_eq!(driver_dep(&Facts { gpu_vendor: 0x8086, driver: "32.0.101.6000".into(), ..Facts::default() }).state, "unknown");
        assert_eq!(state("AMD Radeon RX 9060 XT", "garbage"), "unknown");
        assert_eq!(state("AMD Radeon RX 9060 XT", "32.0.21025"), "unknown");
        // The wanted version and the official page come with it.
        let d = driver_dep(&f("AMD Radeon RX 9060 XT", "32.0.21025.10016"));
        assert_eq!((d.detail.as_deref(), d.link, d.auto), (Some("32.0.32031.5009"), Some("amd-drivers"), false));
        // The numbers of the research: 26.12.1 = 32.0.32031.5009, its maintenance package 32.0.21045.35002.
        assert_eq!((DRIVER_RECOMMENDED, DRIVER_RECOMMENDED_MAINTENANCE), ([32, 0, 32031, 5009], [32, 0, 21045, 35002]));
    }

    #[test]
    fn should_read_afmf_and_lossless_from_what_is_there() {
        let v = |n: &str, x: u32| (n.to_string(), x);
        assert_eq!(afmf_from_values(&[v("FRTEnabled", 1), v("AFMF_Enabled", 1)]), Afmf::On);
        assert_eq!(afmf_from_values(&[v("AFMF_Enabled", 0)]), Afmf::Off);
        assert_eq!(afmf_from_values(&[v("FluidMotionFrames", 1)]), Afmf::On);
        assert_eq!(afmf_from_values(&[v("FRTEnabled", 1)]), Afmf::Unknown);
        assert_eq!(afmf_from_values(&[]), Afmf::Unknown);
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\\\\SteamLibrary\"\n\t}\n}\n";
        assert_eq!(steam_libraries(vdf), vec![PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"D:\Games\SteamLibrary")]);
        assert!(steam_libraries("nothing").is_empty());
        let lib = temp("steam");
        assert!(!lossless_in(&[lib.clone()]));
        std::fs::create_dir_all(lib.join("steamapps")).unwrap();
        std::fs::write(lib.join("steamapps").join("appmanifest_993090.acf"), b"x").unwrap();
        assert!(lossless_in(&[PathBuf::from("nowhere"), lib.clone()]));
        let _ = std::fs::remove_dir_all(&lib);
    }

    #[test]
    fn should_find_vkd3d_proton_inside_a_proton_folder() {
        let pr = temp("proton");
        assert!(!vkd3d_in(&pr));
        std::fs::create_dir_all(pr.join("files").join("lib64").join("vkd3d-proton")).unwrap();
        assert!(vkd3d_in(&pr));
        let _ = std::fs::remove_dir_all(&pr);
    }

    #[test]
    fn should_name_the_media_files_a_windows_n_lacks() {
        let sys = temp("media");
        assert_eq!(media_missing(&sys), ["mfplat.dll", "mfreadwrite.dll", "xaudio2_9.dll"]);
        for f in MEDIA_FILES {
            std::fs::write(sys.join(f), b"x").unwrap();
        }
        assert!(media_missing(&sys).is_empty());
        let _ = std::fs::remove_dir_all(&sys);
    }

    fn windows_facts() -> Facts {
        Facts {
            vc: Some(VcState::Fine(Some([14, 50, 35719, 0]))),
            webview2: Some([131, 0, 1, 1]),
            pwsh: Some((PathBuf::from(r"C:\x\pwsh.exe"), true)),
            bundled_bad: Some(Vec::new()),
            gpu: "AMD Radeon RX 9060 XT".into(),
            gpu_vendor: 0x1002,
            driver: "32.0.32031.5009".into(),
            afmf: Some(Afmf::Off),
            ..Facts::default()
        }
    }

    fn state_of(r: &Report, code: &str) -> &'static str {
        r.deps.iter().find(|d| d.code == code).map(|d| d.state).unwrap_or("absent")
    }

    #[test]
    fn should_say_everything_is_fine_on_a_ready_windows_pc_and_offer_fixes_when_not() {
        let ok = build_report(&windows_facts());
        assert_eq!(ok.platform, "windows");
        for d in &ok.deps {
            assert!(matches!(d.state, "ok" | "info"), "{d:?}");
            assert!(!d.auto, "{d:?}");
        }
        assert_eq!(state_of(&ok, "lossless"), "ok");
        // Everything wrong at once: what the launcher can install is marked as such, the rest links to the official page.
        let bad = build_report(&Facts {
            vc: Some(VcState::Old([14, 30, 1, 0])),
            webview2: None,
            pwsh: None,
            media_missing: vec!["mfplat.dll"],
            lossless_installed: true,
            lossless_running: true,
            afmf: Some(Afmf::On),
            bundled_bad: Some(vec!["SDL3.dll".into()]),
            restart_pending: true,
            ..windows_facts()
        });
        for code in ["vc", "webview2", "pwsh", "bundled"] {
            let d = bad.deps.iter().find(|d| d.code == code).unwrap();
            assert!(d.auto && d.state != "ok", "{d:?}");
        }
        assert_eq!(state_of(&bad, "vc"), "warn");
        assert_eq!(state_of(&bad, "webview2"), "missing");
        assert_eq!(state_of(&bad, "mf"), "warn");
        assert_eq!(state_of(&bad, "lossless"), "warn");
        assert_eq!(state_of(&bad, "afmf"), "warn");
        assert_eq!(state_of(&bad, "restart"), "warn");
        assert!(bad.restart_pending);
        // Lossless Scaling and AFMF are only ever said: no install button on them.
        assert!(bad.deps.iter().filter(|d| matches!(d.code, "lossless" | "afmf" | "driver" | "mf")).all(|d| !d.auto));
        // A missing Visual C++ is "missing", not "warn".
        assert_eq!(state_of(&build_report(&Facts { vc: Some(VcState::Missing), ..windows_facts() }), "vc"), "missing");
        // No version chosen: no line for its libraries.
        assert_eq!(state_of(&build_report(&Facts { bundled_bad: None, ..windows_facts() }), "bundled"), "absent");
    }

    #[test]
    fn should_report_the_linux_tools_proton_and_the_compiler() {
        let linux = Facts {
            linux: true,
            tools: vec![("bash", true), ("umu-run", false), ("cabextract", true)],
            proton: Some(true),
            vkd3d: Some(true),
            avx2: Some(true),
            compiler_missing: Some(true),
            gpu: "AMD Radeon RX 9060 XT (RADV GFX1200)".into(),
            gpu_vendor: 0x1002,
            driver: "radv (Mesa 25.1.0)".into(),
            ..Facts::default()
        };
        let r = build_report(&linux);
        assert_eq!(r.platform, "linux");
        let tools: Vec<_> = r.deps.iter().filter(|d| d.code == "tool").map(|d| (d.detail.clone().unwrap(), d.state)).collect();
        assert_eq!(tools, vec![("bash".into(), "ok"), ("umu-run".into(), "missing"), ("cabextract".into(), "ok")]);
        assert_eq!(state_of(&r, "proton"), "ok");
        assert_eq!(state_of(&r, "vkd3d"), "ok");
        assert_eq!(state_of(&build_report(&Facts { vkd3d: Some(false), ..linux.clone() }), "vkd3d"), "unknown");
        assert_eq!(state_of(&r, "compiler"), "missing");
        assert!(r.deps.iter().find(|d| d.code == "compiler").unwrap().auto, "setup.sh --install-compiler fetches it");
        assert_eq!(state_of(&r, "driver"), "ok");
        assert!(r.deps.iter().all(|d| d.code != "vc" && d.code != "webview2" && d.code != "pwsh"), "Windows' lines are not on Linux");
        let old = build_report(&Facts { driver: "radv (Mesa 24.2.8)".into(), proton: Some(false), avx2: Some(false), ..linux });
        assert_eq!((state_of(&old, "driver"), state_of(&old, "proton"), state_of(&old, "avx2")), ("warn", "missing", "missing"));
    }

    /// Reads THIS PC (registry, files, processes; nothing is installed or changed) and prints the panel.
    #[test]
    #[ignore = "Reads the real machine: run with --ignored --nocapture to see the panel for this PC"]
    #[cfg(launcher_windows)]
    fn reads_this_pc() {
        let pc = crate::pcinfo::read();
        let facts = read_facts("", None, &pc);
        let report = build_report(&facts);
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
        assert!(report.deps.iter().any(|d| d.code == "vc"));
        assert!(facts.webview2.is_some(), "this PC has WebView2 or the launcher would not open");
    }

    #[test]
    fn should_give_every_state_the_page_knows() {
        let r = build_report(&windows_facts());
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("\"code\":\"vc\"") && json.contains("\"restart_pending\":false"));
    }
}
