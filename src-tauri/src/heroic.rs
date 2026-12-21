// ── Heroic Games Launcher import ──────────────────────────────────────────────
//
// Reads the games Heroic has installed for GOG (gog_store), Epic (legendary)
// and Amazon (nile), with each game's exe and Heroic's own Wine prefix, so
// they can be added to the Mythix library. Read only: nothing in Heroic's
// config is changed. Both the native and the Flatpak config dirs are checked.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HeroicGame {
    /// "gog", "egs" or "amazon" (the launcher's store ids).
    pub store: String,
    pub app_name: String,
    pub title: String,
    pub install_path: PathBuf,
    /// Windows exe to launch, when Heroic's data names one.
    pub exe: Option<PathBuf>,
    /// Heroic's Wine prefix for this game, if it exists.
    pub prefix: Option<PathBuf>,
    /// Set by the scan command: already in the Mythix library.
    #[serde(default)]
    pub in_library: bool,
    /// Set by the scan command: Heroic's prefix will be reused.
    #[serde(default)]
    pub prefix_reusable: bool,
}

impl HeroicGame {
    /// Heroic's prefix, when it's Proton-style (has pfx/) and so can be
    /// reused as-is. A plain Wine prefix can't, so those games get a fresh one.
    pub fn reusable_prefix(&self) -> Option<&PathBuf> {
        self.prefix.as_ref().filter(|p| p.join("pfx").is_dir())
    }
}

/// Heroic config dirs that exist: native first, then Flatpak.
pub fn config_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(cfg) = dirs::config_dir() {
        out.push(cfg.join("heroic"));
    }
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
    }
    out.into_iter().filter(|p| p.is_dir()).collect()
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_string).filter(|x| !x.is_empty())
}

/// Heroic's per-game prefix, from GamesConfig/<appName>.json.
fn heroic_prefix(cfg: &Path, app_name: &str) -> Option<PathBuf> {
    let v = read_json(&cfg.join("GamesConfig").join(format!("{app_name}.json")))?;
    let p = s(v.get(app_name)?, "winePrefix")?;
    let p = PathBuf::from(p);
    p.is_dir().then_some(p)
}

fn is_windows(platform: Option<String>) -> bool {
    platform.map_or(true, |p| p.eq_ignore_ascii_case("windows"))
}

// ── GOG ───────────────────────────────────────────────────────────────────────

/// The primary play task in a GOG install's goggame-<id>.info.
fn gog_exe(install: &Path, app_name: &str) -> Option<PathBuf> {
    let info = read_json(&install.join(format!("goggame-{app_name}.info")))?;
    let tasks = info.get("playTasks")?.as_array()?;
    let task = tasks.iter()
        .find(|t| t.get("isPrimary").and_then(Value::as_bool) == Some(true))
        .or_else(|| tasks.iter().find(|t| s(t, "type").as_deref() == Some("FileTask")))?;
    let rel = s(task, "path")?.replace('\\', "/");
    Some(install.join(rel))
}

fn gog_titles(cfg: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for file in ["gog_store/library.json", "store_cache/gog_library.json"] {
        if let Some(v) = read_json(&cfg.join(file)) {
            let games = v.get("games").and_then(Value::as_array).cloned().unwrap_or_default();
            for g in games {
                if let (Some(id), Some(t)) = (s(&g, "app_name"), s(&g, "title")) {
                    out.entry(id).or_insert(t);
                }
            }
        }
    }
    out
}

pub fn scan_gog(cfg: &Path) -> Vec<HeroicGame> {
    let Some(v) = read_json(&cfg.join("gog_store/installed.json")) else { return vec![] };
    let titles = gog_titles(cfg);
    let list = v.get("installed").and_then(Value::as_array).cloned().unwrap_or_default();
    list.iter().filter_map(|g| {
        if !is_windows(s(g, "platform")) { return None; }
        let app_name = s(g, "appName")?;
        let install = PathBuf::from(s(g, "install_path")?);
        let title = titles.get(&app_name).cloned()
            .or_else(|| install.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| app_name.clone());
        Some(HeroicGame {
            store: "gog".into(),
            exe: gog_exe(&install, &app_name),
            prefix: heroic_prefix(cfg, &app_name),
            app_name, title, install_path: install, in_library: false, prefix_reusable: false,
        })
    }).collect()
}

// ── Epic (legendary) ──────────────────────────────────────────────────────────

pub fn scan_epic(cfg: &Path) -> Vec<HeroicGame> {
    let Some(v) = read_json(&cfg.join("legendaryConfig/legendary/installed.json")) else { return vec![] };
    let Some(map) = v.as_object() else { return vec![] };
    map.iter().filter_map(|(key, g)| {
        if !is_windows(s(g, "platform")) { return None; }
        let app_name = s(g, "app_name").unwrap_or_else(|| key.clone());
        let install = PathBuf::from(s(g, "install_path")?);
        let exe = s(g, "executable").map(|e| install.join(e.replace('\\', "/")));
        Some(HeroicGame {
            store: "egs".into(),
            title: s(g, "title").unwrap_or_else(|| app_name.clone()),
            prefix: heroic_prefix(cfg, &app_name),
            app_name, install_path: install, exe, in_library: false, prefix_reusable: false,
        })
    }).collect()
}

// ── Amazon (nile) ─────────────────────────────────────────────────────────────

/// Main.Command from an Amazon install's fuel.json.
fn amazon_exe(install: &Path) -> Option<PathBuf> {
    let fuel = read_json(&install.join("fuel.json"))?;
    let cmd = s(fuel.get("Main")?, "Command")?.replace('\\', "/");
    Some(install.join(cmd))
}

pub fn scan_amazon(cfg: &Path) -> Vec<HeroicGame> {
    let base = cfg.join("nile_config/nile");
    let Some(v) = read_json(&base.join("installed.json")) else { return vec![] };
    let titles: HashMap<String, String> = read_json(&base.join("library.json"))
        .and_then(|l| l.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|g| Some((s(g, "id")?, s(g.get("product")?, "title")?)))
        .collect();
    v.as_array().cloned().unwrap_or_default().iter().filter_map(|g| {
        let app_name = s(g, "id")?;
        let install = PathBuf::from(s(g, "path")?);
        Some(HeroicGame {
            store: "amazon".into(),
            title: titles.get(&app_name).cloned().unwrap_or_else(|| app_name.clone()),
            exe: amazon_exe(&install),
            prefix: heroic_prefix(cfg, &app_name),
            app_name, install_path: install, in_library: false, prefix_reusable: false,
        })
    }).collect()
}

/// Every installed Windows game Heroic knows about, with existing installs only.
pub fn scan() -> Vec<HeroicGame> {
    let mut out: Vec<HeroicGame> = Vec::new();
    for cfg in config_dirs() {
        for g in scan_gog(&cfg).into_iter().chain(scan_epic(&cfg)).chain(scan_amazon(&cfg)) {
            if g.install_path.is_dir()
                && !out.iter().any(|o| o.store == g.store && o.app_name == g.app_name)
            {
                out.push(g);
            }
        }
    }
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    #[test]
    fn reads_gog_epic_and_amazon_installs() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = tmp.path().join("heroic");
        let games = tmp.path().join("Games");

        // GOG
        let witcher = games.join("Witcher 3");
        write(&witcher.join("goggame-1207664663.info"),
            r#"{"playTasks":[{"type":"FileTask","path":"tools\\launcher.exe"},{"isPrimary":true,"type":"FileTask","path":"bin\\x64\\witcher3.exe"}]}"#);
        write(&cfg.join("gog_store/installed.json"), &format!(
            r#"{{"installed":[{{"platform":"windows","appName":"1207664663","install_path":"{}"}},{{"platform":"linux","appName":"9","install_path":"/x"}}]}}"#,
            witcher.display()));
        write(&cfg.join("gog_store/library.json"),
            r#"{"games":[{"app_name":"1207664663","title":"The Witcher 3"}]}"#);
        let pfx = tmp.path().join("Prefixes/witcher");
        fs::create_dir_all(&pfx).unwrap();
        write(&cfg.join("GamesConfig/1207664663.json"), &format!(
            r#"{{"1207664663":{{"winePrefix":"{}"}}}}"#, pfx.display()));

        // Epic
        let hades = games.join("Hades");
        write(&cfg.join("legendaryConfig/legendary/installed.json"), &format!(
            r#"{{"Min":{{"app_name":"Min","title":"Hades","install_path":"{}","executable":"x64\\Hades.exe","platform":"Windows"}}}}"#,
            hades.display()));

        // Amazon
        let amz = games.join("Amz");
        write(&amz.join("fuel.json"), r#"{"Main":{"Command":"Game\\Game.exe"}}"#);
        write(&cfg.join("nile_config/nile/installed.json"), &format!(
            r#"[{{"id":"amzn1.x","path":"{}"}}]"#, amz.display()));
        write(&cfg.join("nile_config/nile/library.json"),
            r#"[{"id":"amzn1.x","product":{"title":"Amazon Game"}}]"#);

        let gog = scan_gog(&cfg);
        assert_eq!(gog.len(), 1, "linux installs are skipped");
        assert_eq!(gog[0].title, "The Witcher 3");
        assert_eq!(gog[0].exe, Some(witcher.join("bin/x64/witcher3.exe")));
        assert_eq!(gog[0].prefix, Some(pfx));

        let epic = scan_epic(&cfg);
        assert_eq!(epic[0].store, "egs");
        assert_eq!(epic[0].exe, Some(hades.join("x64/Hades.exe")));
        assert_eq!(epic[0].prefix, None);

        let amazon = scan_amazon(&cfg);
        assert_eq!(amazon[0].title, "Amazon Game");
        assert_eq!(amazon[0].exe, Some(amz.join("Game/Game.exe")));
    }

    #[test]
    fn missing_files_mean_no_games() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(scan_gog(tmp.path()).is_empty());
        assert!(scan_epic(tmp.path()).is_empty());
        assert!(scan_amazon(tmp.path()).is_empty());
    }
}
