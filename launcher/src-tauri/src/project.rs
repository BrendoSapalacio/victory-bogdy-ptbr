// SPDX-License-Identifier: GPL-3.0-or-later
//! The project's web: the one place the launcher's downloads, API calls and visible links point to.
//!
//! Everything the launcher fetches from the project (engine parts, the engine catalog, the launcher's
//! own updates, PowerShell 7) is a release file of [`WEB`], and every project link it
//! opens (releases, new issue, news) is a page of it. Nothing else in the program names the project's
//! host, so moving the project again is a change of this file (and `tests` below fail if another
//! address of an older host is left anywhere in the sources or the page).
//!
//! The Bogdy Menu's own repository is the one other place the launcher reads: see `menuremote.rs`.

/// The project web's host.
pub const HOST: &str = "git.victorybogdy.com";
/// `<owner>/<repository>` on [`HOST`].
pub const REPO: &str = "victory-bogdy/victory-bogdy";
/// The project web's address without a path: every repository of the web (the launcher's own and Bogdy
/// Menu's) is under it.
pub const ORIGIN: &str = "https://git.victorybogdy.com";
/// The repository's page: code, issues, pull requests and releases.
pub const WEB: &str = "https://git.victorybogdy.com/victory-bogdy/victory-bogdy";
/// The repository's API (Gitea / Forgejo, v1).
pub const API: &str = "https://git.victorybogdy.com/api/v1/repos/victory-bogdy/victory-bogdy";

/// A file attached to the release `tag`: the only form of download address the launcher uses.
pub fn asset_url(tag: &str, name: &str) -> String {
    format!("{WEB}/releases/download/{tag}/{name}")
}

/// The list of releases.
pub fn releases_api() -> String {
    format!("{API}/releases")
}

/// One release, by tag.
pub fn release_api(tag: &str) -> String {
    format!("{API}/releases/tags/{tag}")
}

/// Whether a redirect of a project download may be followed: https, the project's own host and the
/// repository's own paths, nowhere else (a file is checked against its SHA-256 after this anyway).
pub fn redirect_allowed(host: Option<&str>, path: &str) -> bool {
    host == Some(HOST) && path.starts_with(&format!("/{REPO}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_build_every_address_from_the_one_repository() {
        assert_eq!(ORIGIN, format!("https://{HOST}"));
        assert_eq!(WEB, format!("{ORIGIN}/{REPO}"));
        assert_eq!(API, format!("https://{HOST}/api/v1/repos/{REPO}"));
        assert_eq!(
            asset_url("v2.5.0", "victory-amd.exe"),
            "https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/v2.5.0/victory-amd.exe"
        );
        assert_eq!(
            release_api("engine-catalog"),
            "https://git.victorybogdy.com/api/v1/repos/victory-bogdy/victory-bogdy/releases/tags/engine-catalog"
        );
        assert_eq!(releases_api(), format!("{API}/releases"));
    }

    #[test]
    fn should_follow_a_redirect_only_inside_the_project_repository() {
        assert!(redirect_allowed(Some(HOST), "/victory-bogdy/victory-bogdy/releases/download/v2.5.0/x"));
        for (host, path) in [
            (Some("git.victorybogdy.com"), "/other/repo/releases/download/v1/x"),
            (Some("git.victorybogdy.com"), "/victory-bogdy/victory-bogdy-fake/x"),
            (Some("evil.example"), "/victory-bogdy/victory-bogdy/x"),
            (Some("git.victorybogdy.com.evil.example"), "/victory-bogdy/victory-bogdy/x"),
            (None, "/victory-bogdy/victory-bogdy/x"),
        ] {
            assert!(!redirect_allowed(host, path), "{host:?} {path}");
        }
    }

    /// An address of the old host is built here from pieces, so this file never holds one itself.
    fn old_host() -> String {
        ["git.gta", "hub.st"].concat()
    }

    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if matches!(path.extension().and_then(|e| e.to_str()), Some("rs" | "js" | "html" | "json" | "ps1" | "md")) {
                out.push(path);
            }
        }
    }

    /// The launcher's own files: its Rust sources (and their catalog), its page and its scripts.
    fn launcher_files() -> Vec<std::path::PathBuf> {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        for sub in ["src", "catalog", "../ui", "../scripts"] {
            walk(&src.join(sub), &mut files);
        }
        files.push(src.join("../NOTICE.md"));
        files
    }

    #[test]
    fn should_leave_no_address_of_the_old_host_in_the_launcher() {
        let host = old_host();
        let files = launcher_files();
        assert!(files.len() > 30, "the launcher's files were not found ({} read)", files.len());
        let found: Vec<String> = files
            .iter()
            .filter(|p| std::fs::read_to_string(p).unwrap().to_ascii_lowercase().contains(&host))
            .map(|p| p.display().to_string())
            .collect();
        assert!(found.is_empty(), "the old host is still named in: {found:?}");
    }

    /// The Bogdy Menu used to be read from another site (the project's one exception): it is on the
    /// project web now, so the launcher names no other site at all, in code, page, scripts or notices.
    #[test]
    fn should_name_no_other_code_site_than_the_project_web() {
        let site = ["git", "hub"].concat();
        let found: Vec<String> = launcher_files()
            .iter()
            .filter(|p| std::fs::read_to_string(p).unwrap().to_ascii_lowercase().contains(&site))
            .map(|p| p.display().to_string())
            .collect();
        assert!(found.is_empty(), "another code site is named in: {found:?}");
    }

    #[test]
    fn should_not_name_the_old_site_in_the_page() {
        // The page's visible words speak of "the project web", never of the old site by name.
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui");
        let word = ["GTA", "Hub"].concat().to_ascii_lowercase();
        for name in ["app.js", "index.html"] {
            let text = std::fs::read_to_string(ui.join(name)).unwrap().to_ascii_lowercase();
            assert!(!text.contains(&word), "{name} still names the old site");
        }
    }

    #[test]
    fn should_derive_every_download_from_the_project_web() {
        // The constants and builders that make a download address.
        let engine = crate::catalog::entry("v2.5.0").expect("V2.5.0 is embedded");
        assert_eq!(
            engine.part_url(&engine.parts[0]),
            asset_url("v2.5.0", &engine.parts[0].name)
        );
        #[cfg_attr(not(launcher_windows), allow(unused_mut))]
        let mut urls = vec![engine.part_url(&engine.parts[0]), asset_url(crate::catalog::RELEASE_TAG, crate::catalog::FILE)];
        // PowerShell 7 is a Windows piece (the Linux build has no `pwsh` module).
        #[cfg(launcher_windows)]
        urls.push(crate::pwsh::download_url(1));
        for url in urls {
            assert!(url.starts_with("https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/"), "{url}");
            assert!(!url.to_ascii_lowercase().contains(&old_host()), "{url}");
        }
        for url in [releases_api(), release_api(crate::catalog::RELEASE_TAG)] {
            assert!(url.starts_with("https://git.victorybogdy.com/api/v1/repos/victory-bogdy/victory-bogdy/releases"), "{url}");
        }
    }
}
