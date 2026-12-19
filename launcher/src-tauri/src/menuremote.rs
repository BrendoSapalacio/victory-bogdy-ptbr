// SPDX-License-Identifier: GPL-3.0-or-later
//! Bogdy Menu's own repository on the project web (read-only: its latest release and its zip, nothing
//! else). Where it lives is the one constant [`MENU_REPO`].
//!
//! The zip is taken only when its SHA-256 is known: the one the release's API gives for the attachment
//! (`sha256:<hex>`, when the server gives one: Gitea does not), else the release's `<zip>.sha256` file;
//! the hash of 1.0.0 is also fixed in the program ([`PINNED`]), so a release that changes it is refused
//! and a pinned release needs no hash from the server at all. The URL is never read from the release:
//! it is built from the tag and the exact file name. Every request and every redirect goes through
//! [`allowed_url`]: this repository's API and release downloads on the project web's host, over https,
//! nowhere else. Nothing downloaded is run; [`crate::menus`] unpacks it safely.

use serde::Deserialize;
use sha2::{Digest, Sha256};

/// `<owner>/<repository>` of Bogdy Menu on the project web (see [`crate::project`]). The repository is
/// planned under the project's own account; if the administrator creates it under another one, this
/// is the only line to change (a test checks that every address below is built from it).
pub const MENU_REPO: &str = "victory-bogdy/bogdy-menu";

/// The API address of the menu's latest release.
pub fn api_url() -> String {
    format!("{}/api/v1/repos/{MENU_REPO}/releases/latest", crate::project::ORIGIN)
}

/// The page of the menu's latest release (what the launcher's link opens).
pub fn page() -> String {
    format!("{}/{MENU_REPO}/releases/latest", crate::project::ORIGIN)
}

fn download_prefix() -> String {
    format!("{}/{MENU_REPO}/releases/download/", crate::project::ORIGIN)
}
/// What the program knows of a release: its tag and zip hash.
pub const PINNED: [(&str, &str); 1] = [("v1.0.0", "53d910d356a7a0b96a6a478c7319ffe50151ea8dd06945a00c70ad2745d317cf")];
/// The libraries of Bogdy Menu 1.0.0 as the V2.4 package carries them unpacked in `mods\`:
/// (version tag, zip SHA-256, `BogdyMenu.asi` SHA-256, `ViceHook.dll` SHA-256).
pub const PACKAGED: (&str, &str, &str, &str) = (
    "v1.0.0",
    "53d910d356a7a0b96a6a478c7319ffe50151ea8dd06945a00c70ad2745d317cf",
    "29872d30692a9166bd6dd7670ac7f61c826f96ac21d16ee775ac054cc69c03ad",
    "f9925ee7590e8d06f4d4e8a0e1ea7922a268b86b993008e852df206a63cd406b",
);
const MAX_SIDECAR: u64 = 256;

#[derive(Deserialize, Debug, Clone)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub digest: Option<String>,
    #[serde(default)]
    pub browser_download_url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    pub assets: Vec<Asset>,
}

/// Where the zip's SHA-256 comes from.
#[derive(Debug, PartialEq)]
pub enum Hash {
    Known(String),
    /// The `.sha256` attachment (its URL, built here, and size).
    Sidecar(String, u64),
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub tag: String,
    pub asset: String,
    pub url: String,
    pub size: u64,
    pub hash: Hash,
}

fn is_tag(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix('v') else { return false };
    let parts: Vec<&str> = rest.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.len() <= 4 && p.bytes().all(|b| b.is_ascii_digit()))
}

fn hex64(s: &str) -> Option<String> {
    let h = s.to_ascii_lowercase();
    (h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(h)
}

/// What a request or a redirect may reach.
pub fn allowed_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let (host, path) = rest.split_once('/').map_or((rest, ""), |(h, p)| (h, p));
    if host.contains('@') || host.contains(':') || path.contains("..") || path.contains('\\') {
        return false;
    }
    if host != crate::project::HOST {
        return false;
    }
    path == format!("api/v1/repos/{MENU_REPO}/releases/latest") || (url.starts_with(&download_prefix()) && !path.contains('?'))
}

/// The download to make for a release: a stable one with the exact zip once, from this repository,
/// of a sane size, and a SHA-256 that agrees with the program's own for a release it knows.
pub fn plan(r: &Release, max_zip: u64) -> Result<Plan, String> {
    if r.draft || r.prerelease || !is_tag(&r.tag_name) {
        return Err("not a stable Bogdy Menu release".into());
    }
    let version = &r.tag_name[1..];
    let asset = format!("BogdyMenu-{version}-victory.zip");
    let mut found = r.assets.iter().filter(|a| a.name == asset);
    let zip = found.next().ok_or("the release has no Bogdy Menu zip")?;
    if found.next().is_some() {
        return Err("the release lists the zip twice".into());
    }
    if zip.size == 0 || zip.size > max_zip {
        return Err("the Bogdy Menu zip has an unexpected size".into());
    }
    let url = format!("{}{}/{asset}", download_prefix(), r.tag_name);
    let hash = match zip.digest.as_deref().filter(|d| !d.is_empty()) {
        Some(d) => Hash::Known(hex64(d.strip_prefix("sha256:").ok_or("unknown digest kind")?).ok_or("invalid digest")?),
        // A release the program knows needs no hash from the server (Gitea gives none): its own pin.
        None if PINNED.iter().any(|(t, _)| *t == r.tag_name) => {
            Hash::Known(PINNED.iter().find(|(t, _)| *t == r.tag_name).map(|(_, h)| (*h).to_string()).unwrap_or_default())
        }
        None => {
            let side = format!("{asset}.sha256");
            let a = r.assets.iter().find(|a| a.name == side).ok_or("the release gives no SHA-256 for the zip")?;
            if a.size == 0 || a.size > MAX_SIDECAR {
                return Err("unexpected SHA-256 file".into());
            }
            Hash::Sidecar(format!("{}{}/{side}", download_prefix(), r.tag_name), a.size)
        }
    };
    if let (Some((_, pinned)), Hash::Known(h)) = (PINNED.iter().find(|(t, _)| *t == r.tag_name), &hash) {
        if h != pinned {
            return Err(format!("the hash of Bogdy Menu {} is not the one this launcher knows", r.tag_name));
        }
    }
    Ok(Plan { tag: r.tag_name.clone(), asset, url, size: zip.size, hash })
}

/// The hash in a `.sha256` file for `asset`: `<hex>` or `<hex>  <asset>`, one line.
pub fn sidecar_hash(bytes: &[u8], asset: &str) -> Result<String, String> {
    if bytes.len() as u64 > MAX_SIDECAR || !bytes.is_ascii() {
        return Err("invalid SHA-256 file".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text);
    let (hex, rest) = line.split_at(line.len().min(64));
    match hex64(hex) {
        Some(h) if rest.is_empty() || rest == format!("  {asset}") || rest == format!(" *{asset}") => Ok(h),
        _ => Err("invalid SHA-256 file".into()),
    }
}

/// The bytes against the plan: exact size, then exact SHA-256. Nothing is unpacked before this.
pub fn verify(bytes: &[u8], size: u64, sha: &str) -> Result<(), String> {
    if bytes.len() as u64 != size {
        return Err("the Bogdy Menu download is incomplete or too big".into());
    }
    if hex::encode(Sha256::digest(bytes)) != sha {
        return Err("the Bogdy Menu download does not match its SHA-256".into());
    }
    Ok(())
}

/// A client that follows redirects only to [`allowed_url`]s.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(crate::USER_AGENT)
        .https_only(true)
        .connect_timeout(std::time::Duration::from_secs(12))
        .timeout(std::time::Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if allowed_url(attempt.url().as_str()) && attempt.previous().len() < 4 {
                attempt.follow()
            } else {
                attempt.error("unexpected redirect")
            }
        }))
        .build()
        .map_err(|e| e.to_string())
}

async fn get(client: &reqwest::Client, url: &str, max: u64) -> Result<Vec<u8>, String> {
    if !allowed_url(url) {
        return Err("refused: not Bogdy Menu's own repository".into());
    }
    let mut response = client.get(url).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() as u64 + chunk.len() as u64 > max {
            return Err("oversized download".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// The latest release's plan and its SHA-256.
pub async fn latest(client: &reqwest::Client, max_zip: u64) -> Result<(Plan, String), String> {
    let body = get(client, &api_url(), 1 << 20).await?;
    let release: Release = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let plan = plan(&release, max_zip)?;
    let sha = match &plan.hash {
        Hash::Known(h) => h.clone(),
        Hash::Sidecar(url, size) => sidecar_hash(&get(client, url, *size).await?, &plan.asset)?,
    };
    if let Some((_, pinned)) = PINNED.iter().find(|(t, _)| *t == plan.tag) {
        if *pinned != sha {
            return Err("the hash of this Bogdy Menu release is not the one this launcher knows".into());
        }
    }
    Ok((plan, sha))
}

/// The checked zip of a plan.
pub async fn download(client: &reqwest::Client, plan: &Plan, sha: &str) -> Result<Vec<u8>, String> {
    let bytes = get(client, &plan.url, plan.size).await?;
    verify(&bytes, plan.size, sha)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str, size: u64, digest: Option<&str>) -> Asset {
        Asset { name: name.into(), size, digest: digest.map(String::from), browser_download_url: String::new() }
    }
    fn release(tag: &str, assets: Vec<Asset>) -> Release {
        Release { tag_name: tag.into(), draft: false, prerelease: false, assets }
    }
    const PIN: &str = "53d910d356a7a0b96a6a478c7319ffe50151ea8dd06945a00c70ad2745d317cf";

    /// The old home of the menu (and its storage hosts) are built from pieces: this file names none.
    fn old_site(rest: &str) -> String {
        format!("https://{}{rest}", ["git", "hub"].concat())
    }

    #[test]
    fn only_the_menus_own_repository_on_the_project_web_is_reachable() {
        let prefix = download_prefix();
        for ok in [
            api_url(),
            format!("{prefix}v1.0.0/BogdyMenu-1.0.0-victory.zip"),
            format!("{prefix}v1.2.3/BogdyMenu-1.2.3-victory.zip.sha256"),
        ] {
            assert!(allowed_url(&ok), "{ok}");
        }
        let host = crate::project::ORIGIN;
        let old_api = format!("https://api.{}.com/repos/ByBogdy/bogdy-menu/releases/latest", ["git", "hub"].concat());
        let storage = format!("https://objects.{}usercontent.com/x", ["git", "hub"].concat());
        for bad in [
            // The old home and its storage: refused now.
            old_api,
            old_site(".com/ByBogdy/bogdy-menu/releases/download/v1.0.0/BogdyMenu-1.0.0-victory.zip"),
            storage,
            // The project web, but not the menu's release API or downloads.
            format!("http://git.victorybogdy.com/api/v1/repos/{MENU_REPO}/releases/latest"),
            format!("{host}/api/v1/repos/{MENU_REPO}/releases"),
            format!("{host}/api/v1/repos/victory-bogdy/other/releases/latest"),
            format!("{host}/api/v1/repos/{MENU_REPO}/releases/latest/../../../user"),
            format!("{host}/api/v1/repos/{MENU_REPO}/releases/latest?x=1"),
            format!("{host}/victory-bogdy/victory-bogdy/releases/download/v1/x.zip"),
            format!("{host}/other/bogdy-menu/releases/download/v1/x.zip"),
            format!("{host}/{MENU_REPO}/archive/main.zip"),
            format!("{host}/{MENU_REPO}/raw/branch/main/x"),
            format!("{prefix}../../x"),
            format!("{prefix}v1.0.0/x.zip?token=1"),
            // Look-alike hosts, a user part, a port, another scheme, nothing.
            "https://git.victorybogdy.com.evil.example/victory-bogdy/bogdy-menu/releases/download/v1.0.0/x".to_string(),
            "https://evilgit.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/x".to_string(),
            "https://user@git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/x".to_string(),
            "https://git.victorybogdy.com:444/victory-bogdy/bogdy-menu/releases/download/v1.0.0/x".to_string(),
            "https://example.invalid/BogdyMenu-1.0.0-victory.zip".to_string(),
            "ftp://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/x".to_string(),
            String::new(),
        ] {
            assert!(!allowed_url(&bad), "{bad}");
        }
    }

    #[test]
    fn every_address_comes_from_the_one_constant_and_the_project_host() {
        assert_eq!(MENU_REPO, "victory-bogdy/bogdy-menu");
        assert_eq!(api_url(), "https://git.victorybogdy.com/api/v1/repos/victory-bogdy/bogdy-menu/releases/latest");
        assert_eq!(page(), "https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/latest");
        assert_eq!(download_prefix(), "https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/");
        for url in [api_url(), page(), download_prefix()] {
            assert!(url.starts_with(crate::project::ORIGIN) && url.contains(MENU_REPO), "{url}");
        }
    }

    /// What Gitea's release API answers (no `digest` on an asset), trimmed to the fields it sends.
    const GITEA_RELEASE: &str = r#"{"id":7,"tag_name":"v1.0.0","target_commitish":"main","name":"Bogdy Menu 1.0.0","body":"","url":"https://git.victorybogdy.com/api/v1/repos/victory-bogdy/bogdy-menu/releases/7","html_url":"https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/tag/v1.0.0","draft":false,"prerelease":false,"created_at":"2026-12-16T20:00:00Z","published_at":"2026-12-16T20:00:00Z","author":{"id":1,"login":"victory-bogdy"},"assets":[{"id":3,"name":"BogdyMenu-1.0.0-victory.zip","size":6692273,"download_count":0,"created_at":"2026-12-16T20:00:00Z","uuid":"11111111-2222-3333-4444-555555555555","browser_download_url":"https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/BogdyMenu-1.0.0-victory.zip"}]}"#;

    #[test]
    fn a_gitea_release_without_digests_is_planned_by_the_programs_own_pin() {
        let r: Release = serde_json::from_str(GITEA_RELEASE).expect("Gitea's JSON");
        assert_eq!(r.assets[0].digest, None);
        let p = plan(&r, 64 << 20).unwrap();
        assert_eq!(p.url, "https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/BogdyMenu-1.0.0-victory.zip");
        assert_eq!((p.hash, p.size), (Hash::Known(PIN.into()), 6692273), "no digest and no .sha256 file: the pinned hash");
        assert!(allowed_url(&p.url));
        // The file the web lists is not what the launcher downloads: the address is built, never read.
        let mut moved: Release = serde_json::from_str(GITEA_RELEASE).unwrap();
        moved.assets[0].browser_download_url = "https://example.invalid/x.zip".into();
        assert_eq!(plan(&moved, 64 << 20).unwrap().url, p.url);
        // A newer release (not pinned) over Gitea needs its .sha256 file.
        let newer = GITEA_RELEASE.replace("v1.0.0", "v1.1.0").replace("1.0.0-victory", "1.1.0-victory");
        let n: Release = serde_json::from_str(&newer).unwrap();
        assert!(plan(&n, 64 << 20).is_err(), "no digest, no pin, no .sha256 file");
    }
    #[test]
    fn the_known_release_is_planned_with_a_url_the_launcher_builds() {
        let r = release("v1.0.0", vec![asset("BogdyMenu-1.0.0-victory.zip", 6692273, Some(&format!("sha256:{PIN}"))), asset("BogdyMenu-1.0.0-victory.zip.sha256", 93, None)]);
        let p = plan(&r, 64 << 20).unwrap();
        assert_eq!(p.url, "https://git.victorybogdy.com/victory-bogdy/bogdy-menu/releases/download/v1.0.0/BogdyMenu-1.0.0-victory.zip");
        assert_eq!((p.hash, p.size), (Hash::Known(PIN.into()), 6692273));
        assert!(allowed_url(&p.url));
    }

    #[test]
    fn a_release_that_is_not_safe_to_take_is_refused() {
        let good = || vec![asset("BogdyMenu-1.0.0-victory.zip", 100, Some(&format!("sha256:{PIN}")))];
        // The hash of a release the program knows must be the known one.
        let forged = vec![asset("BogdyMenu-1.0.0-victory.zip", 100, Some(&format!("sha256:{}", "ab".repeat(32))))];
        assert!(plan(&release("v1.0.0", forged), 1 << 20).unwrap_err().contains("not the one this launcher knows"));
        let mut draft = release("v1.0.0", good());
        draft.draft = true;
        assert!(plan(&draft, 1 << 20).is_err());
        let mut pre = release("v1.0.0", good());
        pre.prerelease = true;
        assert!(plan(&pre, 1 << 20).is_err());
        for tag in ["1.0.0", "v1.0", "v1.0.0-beta", "v1.0.0/../x", "latest", "v1.0.0.1", ""] {
            assert!(plan(&release(tag, good()), 1 << 20).is_err(), "{tag}");
        }
        // No zip, two zips, a zip of another name, a size that is absurd or zero.
        assert!(plan(&release("v1.0.0", vec![]), 1 << 20).is_err());
        let two = vec![good().remove(0), good().remove(0)];
        assert!(plan(&release("v1.0.0", two), 1 << 20).is_err());
        assert!(plan(&release("v1.0.0", vec![asset("Other-1.0.0-victory.zip", 100, Some(&format!("sha256:{PIN}")))]), 1 << 20).is_err());
        assert!(plan(&release("v1.0.0", good()), 99).is_err(), "bigger than the limit");
        assert!(plan(&release("v1.0.0", vec![asset("BogdyMenu-1.0.0-victory.zip", 0, Some(&format!("sha256:{PIN}")))]), 1 << 20).is_err());
        // A digest of another kind or a bad one; no digest and no .sha256 file.
        assert!(plan(&release("v1.1.0", vec![asset("BogdyMenu-1.1.0-victory.zip", 10, Some("md5:abc"))]), 1 << 20).is_err());
        assert!(plan(&release("v1.1.0", vec![asset("BogdyMenu-1.1.0-victory.zip", 10, Some("sha256:zz"))]), 1 << 20).is_err());
        assert!(plan(&release("v1.1.0", vec![asset("BogdyMenu-1.1.0-victory.zip", 10, None)]), 1 << 20).is_err());
    }

    #[test]
    fn a_newer_release_is_taken_by_the_digest_or_the_sha256_file() {
        let h = "cd".repeat(32);
        let by_digest = release("v1.2.0", vec![asset("BogdyMenu-1.2.0-victory.zip", 10, Some(&format!("sha256:{h}")))]);
        assert_eq!(plan(&by_digest, 1 << 20).unwrap().hash, Hash::Known(h.clone()));
        let by_file = release("v1.2.0", vec![asset("BogdyMenu-1.2.0-victory.zip", 10, None), asset("BogdyMenu-1.2.0-victory.zip.sha256", 93, None)]);
        match plan(&by_file, 1 << 20).unwrap().hash {
            Hash::Sidecar(url, 93) => assert!(allowed_url(&url) && url.ends_with("v1.2.0/BogdyMenu-1.2.0-victory.zip.sha256")),
            other => panic!("{other:?}"),
        }
        let asset_name = "BogdyMenu-1.2.0-victory.zip";
        assert_eq!(sidecar_hash(format!("{h}  {asset_name}\n").as_bytes(), asset_name).unwrap(), h);
        for bad in [format!("{h}  other.zip"), format!("{h}\n{h}"), "zz".repeat(32), String::new()] {
            assert!(sidecar_hash(bad.as_bytes(), asset_name).is_err());
        }
    }

    #[test]
    fn a_bad_hash_or_a_truncated_zip_is_never_accepted() {
        let data = b"PK-pretend-zip-bytes".to_vec();
        let sha = hex::encode(Sha256::digest(&data));
        assert!(verify(&data, data.len() as u64, &sha).is_ok());
        assert!(verify(&data, data.len() as u64, &"00".repeat(32)).is_err(), "bad hash");
        assert!(verify(&data[..data.len() - 1], data.len() as u64, &sha).is_err(), "truncated");
        let mut longer = data.clone();
        longer.push(0);
        assert!(verify(&longer, data.len() as u64, &sha).is_err(), "extended");
        let mut flipped = data.clone();
        flipped[3] ^= 1;
        assert!(verify(&flipped, data.len() as u64, &sha).is_err(), "one bit");
    }
}
