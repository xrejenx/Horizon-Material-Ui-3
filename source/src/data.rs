//! Launcher data folder — mirrors Horizon's layout.
//!
//! Linux:   ~/.local/share/horizon-launcher
//! macOS:   ~/Library/Application Support/horizon-launcher
//! Windows: %APPDATA%\horizon-launcher
//!
//! Override with `HORIZON_LAUNCHER_HOME=/custom/path`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Returns the launcher's data folder, creating it if missing.
pub fn data_dir() -> Result<PathBuf> {
    if let Ok(custom) = std::env::var("HORIZON_LAUNCHER_HOME") {
        let p = PathBuf::from(custom);
        std::fs::create_dir_all(&p)?;
        return Ok(p);
    }
    let mut p = dirs::data_dir().context("Could not resolve platform data directory")?;
    p.push("horizon-launcher");
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

/// Launcher settings persisted to `settings.json`.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherSettings {
    pub engine: Option<String>,
    pub version: Option<String>,
    pub game_args: String,
    pub auto_update: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            engine: None,
            version: None,
            game_args: String::new(),
            auto_update: true,
        }
    }
}

/// Load `settings.json` or create defaults on first run.
pub fn load_settings() -> Result<LauncherSettings> {
    let path = data_dir()?.join("settings.json");
    if !path.exists() {
        let def = LauncherSettings::default();
        save_settings(&def)?;
        return Ok(def);
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&raw)?)
}

/// Persist settings atomically.
pub fn save_settings(settings: &LauncherSettings) -> Result<()> {
    let path = data_dir()?.join("settings.json");
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}
