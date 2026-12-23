use std::fs;
use std::path::PathBuf;

use msp_core::{Settings, SettingsStore, StoreError};
use tempfile::tempdir;

fn temp_settings_path() -> (tempfile::TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    (dir, path)
}

#[test]
fn missing_file_loads_defaults_without_creating_it() {
    let (_dir, path) = temp_settings_path();

    let store = SettingsStore::load(path.clone());

    assert_eq!(store.get(), Settings::default());
    assert!(!path.exists());
    assert_eq!(store.path(), path.as_path());
}

#[test]
fn enabled_change_round_trips_as_camel_case_json() {
    let (_dir, path) = temp_settings_path();
    let mut store = SettingsStore::load(path.clone());

    let saved = store.set_enabled(false).unwrap();

    assert!(!saved.enabled);
    assert_eq!(store.get(), saved);
    assert_eq!(SettingsStore::load(path.clone()).get(), saved);

    let raw = fs::read_to_string(&path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(json["thresholdMs"], 300);
    assert_eq!(json["enabled"], false);
}

#[test]
fn threshold_change_persists_and_validates() {
    let (_dir, path) = temp_settings_path();
    let mut store = SettingsStore::load(path.clone());

    let saved = store.set_threshold_ms(450).unwrap();

    assert_eq!(saved.threshold_ms, 450);
    assert_eq!(SettingsStore::load(path.clone()).get().threshold_ms, 450);

    let before = fs::read(&path).unwrap();
    assert!(matches!(
        store.set_threshold_ms(149),
        Err(StoreError::Invalid(_))
    ));
    assert!(matches!(
        store.set_threshold_ms(501),
        Err(StoreError::Invalid(_))
    ));
    assert_eq!(store.get().threshold_ms, 450);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn corrupt_json_falls_back_to_defaults() {
    let (_dir, path) = temp_settings_path();
    fs::write(&path, "{not json").unwrap();

    let mut store = SettingsStore::load(path.clone());
    assert_eq!(store.get(), Settings::default());

    store.set_enabled(false).unwrap();

    let raw = fs::read_to_string(&path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(json["enabled"], false);

    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    assert!(!tmp.exists());
}

#[test]
fn out_of_range_file_falls_back_to_defaults() {
    let (_dir, path) = temp_settings_path();
    fs::write(&path, r#"{"enabled":false,"thresholdMs":999}"#).unwrap();

    let store = SettingsStore::load(path.clone());

    assert_eq!(store.get(), Settings::default());
}

#[test]
fn failed_write_leaves_memory_and_disk_unchanged() {
    let dir = tempdir().unwrap();
    let blocker = dir.path().join("blocker");
    fs::write(&blocker, b"not a directory").unwrap();
    let path = blocker.join("settings.json");

    let mut store = SettingsStore::load(path.clone());
    assert_eq!(store.get(), Settings::default());

    assert!(matches!(store.set_enabled(false), Err(StoreError::Io(_))));
    assert_eq!(store.get(), Settings::default());
    assert!(blocker.is_file());
}
