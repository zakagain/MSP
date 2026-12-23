use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Settings, SettingsError};

/// Errors from loading or saving settings.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Invalid(#[from] SettingsError),
    #[error("settings file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings format error: {0}")]
    Format(#[from] serde_json::Error),
}

/// Durable settings file. Loading never fails; saving is atomic.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    settings: Settings,
}

impl SettingsStore {
    /// Load settings from `path`. Missing, corrupt, or out-of-range files give
    /// defaults, and no file is created.
    pub fn load(path: PathBuf) -> Self {
        let settings = read_settings(&path).unwrap_or_default();
        Self { path, settings }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get(&self) -> Settings {
        self.settings
    }

    /// Save and apply a new `enabled` value.
    pub fn set_enabled(&mut self, enabled: bool) -> Result<Settings, StoreError> {
        self.save(Settings::new(enabled, self.settings.threshold_ms)?)
    }

    /// Validate, save, and apply a new threshold in milliseconds.
    pub fn set_threshold_ms(&mut self, ms: u16) -> Result<Settings, StoreError> {
        self.save(Settings::new(self.settings.enabled, ms)?)
    }

    fn save(&mut self, next: Settings) -> Result<Settings, StoreError> {
        write_atomic(&self.path, next)?;
        self.settings = next;
        Ok(next)
    }
}

fn read_settings(path: &Path) -> Option<Settings> {
    let raw = fs::read_to_string(path).ok()?;
    let parsed: Settings = serde_json::from_str(&raw).ok()?;
    Settings::new(parsed.enabled, parsed.threshold_ms).ok()
}

fn write_atomic(path: &Path, settings: Settings) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut json = serde_json::to_string_pretty(&settings)?;
    json.push('\n');

    let tmp = tmp_path(path);
    let result = write_and_replace(&tmp, path, &json);
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn write_and_replace(tmp: &Path, path: &Path, json: &str) -> Result<(), StoreError> {
    let mut file = fs::File::create(tmp)?;
    file.write_all(json.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)?;
    Ok(())
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    PathBuf::from(name)
}
