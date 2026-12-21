// ── Neutron build downloads ───────────────────────────────────────────────────
//
// Lists the Mythix Neutron builds published as GitHub releases (by default on
// mythic244442/mythix-build) and installs one into a compatibilitytools.d dir.
//
// Release convention: each build is one archive asset (.zip, .tar.xz, .tar.gz
// or .tar.zst) holding a single top-level tool folder. A checksum is optional but
// verified when present, either as `<asset>.sha256` or as a line in a
// `SHA256SUMS` / `sha256sums.txt` asset.

use crate::error::LauncherError;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const DEFAULT_REPO: &str = "mythic244442/mythix-build";
const ARCHIVE_EXTS: [&str; 4] = [".zip", ".tar.xz", ".tar.gz", ".tar.zst"];

// ── GitHub API shapes ─────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    assets: Vec<GhAsset>,
}

// ── What the frontend sees ────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NeutronBuild {
    /// Release tag, e.g. "mythix-11.19-4".
    pub tag: String,
    /// Release title, falling back to the tag.
    pub title: String,
    pub notes: String,
    pub prerelease: bool,
    pub published_at: String,
    /// Archive asset name, e.g. "Mythix-Neutron-11.19-4.tar.xz".
    pub asset: String,
    /// Archive name without its extension, which is normally the tool's folder name.
    pub build_name: String,
    pub size: u64,
    pub url: String,
    /// Checksum asset URL, if the release has one for this archive.
    pub checksum_url: Option<String>,
    /// Where it's installed, if it is.
    pub installed_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub asset: String,
    pub stage: String,
    /// 0–100, or -1 for indeterminate.
    pub percent: i32,
    pub detail: String,
}

fn emit(app: &AppHandle, asset: &str, stage: &str, percent: i32, detail: &str) {
    let _ = app.emit("neutron:progress", DownloadProgress {
        asset: asset.into(),
        stage: stage.into(),
        percent,
        detail: detail.into(),
    });
}

fn io<E: std::fmt::Display>(e: E) -> LauncherError {
    LauncherError::Io(e.to_string())
}

fn client() -> Result<Client, LauncherError> {
    Client::builder()
        .user_agent(concat!("mythix-launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(io)
}

/// "owner/name" from settings, or the default repo.
pub fn source_repo() -> String {
    let s = crate::settings::load_settings();
    let repo = s.neutron_repo.trim();
    if valid_repo(repo) { repo.to_string() } else { DEFAULT_REPO.to_string() }
}

fn valid_repo(repo: &str) -> bool {
    let mut parts = repo.split('/');
    let ok = |p: Option<&str>| p.map_or(false, |p| !p.is_empty() && p != "." && p != ".."
        && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
    ok(parts.next()) && ok(parts.next()) && parts.next().is_none()
}

pub fn archive_stem(asset: &str) -> Option<&str> {
    ARCHIVE_EXTS.iter().find_map(|ext| asset.strip_suffix(ext))
}

// ── Install records ───────────────────────────────────────────────────────────
// asset name → installed folder, so the list can show what's installed even
// when the folder inside the archive isn't named like the asset.

fn records_path() -> Option<PathBuf> {
    crate::paths::data_dir().map(|d| d.join("neutron-installs.json"))
}

fn load_records() -> HashMap<String, PathBuf> {
    records_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_records(records: &HashMap<String, PathBuf>) -> Result<(), LauncherError> {
    let path = records_path().ok_or_else(|| io("Cannot resolve data dir"))?;
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, serde_json::to_string_pretty(records).map_err(io)?)?;
    Ok(())
}

/// Where downloaded builds go: the custom tools dir if set, else Steam's.
pub fn install_dir() -> PathBuf {
    let s = crate::settings::load_settings();
    if !s.custom_tools_dir.trim().is_empty() {
        return PathBuf::from(s.custom_tools_dir.trim());
    }
    dirs::home_dir()
        .map(|h| h.join(".steam").join("root").join("compatibilitytools.d"))
        .unwrap_or_else(|| PathBuf::from("compatibilitytools.d"))
}

// ── Listing ───────────────────────────────────────────────────────────────────

fn builds_from_releases(
    releases: Vec<GhRelease>,
    records: &HashMap<String, PathBuf>,
    installed_names: &HashMap<String, PathBuf>,
) -> Vec<NeutronBuild> {
    let mut out = Vec::new();
    for rel in releases.into_iter().filter(|r| !r.draft) {
        let sums = rel.assets.iter().find(|a| {
            let n = a.name.to_ascii_lowercase();
            n == "sha256sums" || n == "sha256sums.txt"
        });
        for a in &rel.assets {
            let Some(stem) = archive_stem(&a.name) else { continue };
            let checksum_url = rel.assets.iter()
                .find(|c| c.name == format!("{}.sha256", a.name))
                .or(sums)
                .map(|c| c.browser_download_url.clone());
            let installed_path = records.get(&a.name)
                .filter(|p| p.is_dir())
                .cloned()
                .or_else(|| installed_names.get(stem).cloned());
            out.push(NeutronBuild {
                tag: rel.tag_name.clone(),
                title: rel.name.clone().filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| rel.tag_name.clone()),
                notes: rel.body.clone().unwrap_or_default(),
                prerelease: rel.prerelease,
                published_at: rel.published_at.clone().unwrap_or_default(),
                asset: a.name.clone(),
                build_name: stem.to_string(),
                size: a.size,
                url: a.browser_download_url.clone(),
                checksum_url,
                installed_path,
            });
        }
    }
    out
}

pub async fn list_builds() -> Result<Vec<NeutronBuild>, LauncherError> {
    let repo = source_repo();
    let resp = client()?
        .get(format!("https://api.github.com/repos/{repo}/releases?per_page=30"))
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(io)?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(io(format!("{repo} wasn't found on GitHub")));
    }
    if !status.is_success() {
        return Err(io(format!("GitHub returned {status} for {repo}")));
    }
    let releases: Vec<GhRelease> = resp.json().await.map_err(io)?;
    let installed_names: HashMap<String, PathBuf> = crate::game_library::scan_compat_tools()
        .into_iter().map(|t| (t.name, t.path)).collect();
    Ok(builds_from_releases(releases, &load_records(), &installed_names))
}

// ── Installing ────────────────────────────────────────────────────────────────

/// Pick the expected digest for `asset` out of a checksum file's text.
/// Accepts a bare digest or `sha256sum` output lines.
fn expected_digest(text: &str, asset: &str) -> Option<String> {
    let is_hex = |s: &str| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit());
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(digest) = parts.next() else { continue };
        match parts.next() {
            None if is_hex(digest) => return Some(digest.to_ascii_lowercase()),
            Some(name) if is_hex(digest) && name.trim_start_matches('*') == asset =>
                return Some(digest.to_ascii_lowercase()),
            _ => {}
        }
    }
    None
}

/// The single top-level folder an archive unpacked into.
fn single_top_dir(staging: &Path) -> Result<PathBuf, LauncherError> {
    let entries: Vec<PathBuf> = fs::read_dir(staging)?.flatten().map(|e| e.path()).collect();
    match entries.as_slice() {
        [only] if only.is_dir() => Ok(only.clone()),
        _ => Err(io("The archive doesn't hold one tool folder at its top level")),
    }
}

/// Unpack a build archive into `staging`. Zips keep their Unix permissions and
/// can't write outside `staging`; tarballs go through the system tar, which
/// strips absolute paths and refuses `..` members.
fn unpack(archive: &Path, staging: &Path, asset: &str) -> Result<(), LauncherError> {
    if asset.ends_with(".zip") {
        let file = fs::File::open(archive)?;
        let mut zip = zip::ZipArchive::new(file).map_err(io)?;
        zip.extract(staging).map_err(io)?;
        return Ok(());
    }
    let status = std::process::Command::new("tar")
        .arg("--no-same-owner")
        .arg("-xf").arg(archive)
        .arg("-C").arg(staging)
        .status()?;
    if !status.success() {
        return Err(io(format!("tar couldn't unpack {asset}")));
    }
    Ok(())
}

pub async fn install_build(
    build: NeutronBuild,
    app: AppHandle,
) -> Result<PathBuf, LauncherError> {
    // Only download from the configured repo's GitHub release assets.
    let repo = source_repo();
    let prefix = format!("https://github.com/{repo}/releases/download/");
    if !build.url.starts_with(&prefix)
        || build.checksum_url.as_deref().map_or(false, |u| !u.starts_with(&prefix))
    {
        return Err(io("That download isn't from the Neutron releases repo"));
    }
    if archive_stem(&build.asset).is_none() || build.asset.contains('/') {
        return Err(io("Unsupported archive"));
    }

    let client = client()?;
    let asset = build.asset.clone();

    let expected = match &build.checksum_url {
        Some(url) => {
            emit(&app, &asset, "verify", -1, "Fetching checksum…");
            let text = client.get(url).send().await.map_err(io)?
                .error_for_status().map_err(io)?
                .text().await.map_err(io)?;
            Some(expected_digest(&text, &asset)
                .ok_or_else(|| io(format!("No checksum for {asset} in the release")))?)
        }
        None => None,
    };

    let cache = crate::runtime::cache_dir().join("neutron");
    fs::create_dir_all(&cache)?;
    let archive_path = cache.join(&asset);

    emit(&app, &asset, "download", 0, &format!("Downloading {}", build.build_name));
    let mut resp = client.get(&build.url).send().await.map_err(io)?
        .error_for_status().map_err(io)?;
    let total = resp.content_length().unwrap_or(build.size);
    let mut file = fs::File::create(&archive_path)?;
    let mut hasher = Sha256::new();
    let mut done: u64 = 0;
    let mut last_pct = -1;
    while let Some(chunk) = resp.chunk().await.map_err(io)? {
        file.write_all(&chunk)?;
        hasher.update(&chunk);
        done += chunk.len() as u64;
        if total > 0 {
            let pct = ((done * 100) / total).min(100) as i32;
            if pct != last_pct {
                last_pct = pct;
                emit(&app, &asset, "download", pct,
                     &format!("{} / {} MB", done / 1_048_576, total / 1_048_576));
            }
        }
    }
    file.flush()?;
    drop(file);

    let digest = format!("{:x}", hasher.finalize());
    if let Some(want) = expected {
        if digest != want {
            let _ = fs::remove_file(&archive_path);
            return Err(io("The download didn't match its checksum, so it wasn't installed"));
        }
    }

    emit(&app, &asset, "extract", -1, "Unpacking…");
    let dest_root = install_dir();
    fs::create_dir_all(&dest_root)?;
    let staging = dest_root.join(format!(".mythix-unpack-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging)?;

    let result = {
        let (archive_path, staging, dest_root, asset) =
            (archive_path.clone(), staging.clone(), dest_root.clone(), asset.clone());
        tokio::task::spawn_blocking(move || {
            unpack(&archive_path, &staging, &asset)?;
            let top = single_top_dir(&staging)?;
            let name = top.file_name().ok_or_else(|| io("Bad folder name"))?;
            let dest = dest_root.join(name);
            if dest.exists() {
                return Err(io(format!("{} is already installed", dest.display())));
            }
            fs::rename(&top, &dest)?;
            Ok(dest)
        }).await.map_err(io)?
    };
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_file(&archive_path);
    let dest = result?;

    let mut records = load_records();
    records.insert(asset.clone(), dest.clone());
    save_records(&records)?;

    emit(&app, &asset, "done", 100, &format!("Installed to {}", dest.display()));
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> GhAsset {
        GhAsset {
            name: name.into(),
            size: 10,
            browser_download_url: format!("https://github.com/o/r/releases/download/t/{name}"),
        }
    }

    fn release(tag: &str, draft: bool, assets: Vec<GhAsset>) -> GhRelease {
        GhRelease {
            tag_name: tag.into(), name: None, body: None, draft,
            prerelease: false, published_at: None, assets,
        }
    }

    #[test]
    fn lists_archives_and_pairs_checksums() {
        let rels = vec![
            release("mythix-11.19-4", false, vec![
                asset("Mythix-Neutron-11.19-4.tar.xz"),
                asset("Mythix-Neutron-11.19-4.tar.xz.sha256"),
                asset("source-lock.json"),
            ]),
            release("mythix-10.17-1", false, vec![
                asset("Mythix-Neutron-10.17-1.tar.gz"),
                asset("SHA256SUMS"),
            ]),
            release("draft", true, vec![asset("Secret.tar.xz")]),
        ];
        let b = builds_from_releases(rels, &HashMap::new(), &HashMap::new());
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].build_name, "Mythix-Neutron-11.19-4");
        assert!(b[0].checksum_url.as_deref().unwrap().ends_with(".tar.xz.sha256"));
        assert!(b[1].checksum_url.as_deref().unwrap().ends_with("SHA256SUMS"));
        assert_eq!(b[0].title, "mythix-11.19-4");
    }

    #[test]
    fn marks_builds_installed_by_folder_name() {
        let rels = vec![release("t", false, vec![asset("Mythix-Neutron-11.19-4.tar.xz")])];
        let mut names = HashMap::new();
        names.insert("Mythix-Neutron-11.19-4".to_string(), PathBuf::from("/x/Mythix-Neutron-11.19-4"));
        let b = builds_from_releases(rels, &HashMap::new(), &names);
        assert_eq!(b[0].installed_path, Some(PathBuf::from("/x/Mythix-Neutron-11.19-4")));
    }

    #[test]
    fn reads_bare_and_sha256sum_style_digests() {
        let d = "a".repeat(64);
        assert_eq!(expected_digest(&d, "x.tar.xz"), Some(d.clone()));
        let sums = format!("{} *other.tar.xz\n{}  x.tar.xz\n", "b".repeat(64), d);
        assert_eq!(expected_digest(&sums, "x.tar.xz"), Some(d));
        assert_eq!(expected_digest("nope", "x.tar.xz"), None);
    }

    #[test]
    fn validates_repo_names() {
        assert!(valid_repo("mythic244442/mythix-build"));
        assert!(!valid_repo("mythic244442"));
        assert!(!valid_repo("a/b/c"));
        assert!(!valid_repo("a/.."));
        assert!(!valid_repo("a/b?x=1"));
    }

    #[test]
    fn zips_count_as_builds_and_other_files_dont() {
        let rels = vec![release("release-pack-1", false, vec![
            asset("Mythix-Neutron-10.17-4.zip"),
            asset("Mythix-Neutron-11.19-4.zip"),
            asset("README.md"),
        ])];
        let b = builds_from_releases(rels, &HashMap::new(), &HashMap::new());
        assert_eq!(b.iter().map(|b| b.build_name.as_str()).collect::<Vec<_>>(),
                   vec!["Mythix-Neutron-10.17-4", "Mythix-Neutron-11.19-4"]);
        assert!(b[0].checksum_url.is_none());
    }

    #[test]
    fn unpacks_a_zip_with_its_exec_bits() {
        use std::io::Write as _;
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let zpath = tmp.path().join("Mythix-Neutron-1.0-1.zip");
        {
            let mut w = zip::ZipWriter::new(fs::File::create(&zpath).unwrap());
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(0o755);
            w.add_directory("Mythix-Neutron-1.0-1/", opts).unwrap();
            w.start_file("Mythix-Neutron-1.0-1/neutron", opts).unwrap();
            w.write_all(b"#!/bin/sh\n").unwrap();
            w.finish().unwrap();
        }
        let staging = tmp.path().join("staging");
        fs::create_dir(&staging).unwrap();
        unpack(&zpath, &staging, "Mythix-Neutron-1.0-1.zip").unwrap();
        let top = single_top_dir(&staging).unwrap();
        let mode = fs::metadata(top.join("neutron")).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111);
    }

    #[test]
    fn needs_one_top_level_folder() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("Mythix-Neutron")).unwrap();
        assert!(single_top_dir(tmp.path()).is_ok());
        fs::write(tmp.path().join("stray.txt"), "").unwrap();
        assert!(single_top_dir(tmp.path()).is_err());
    }
}
