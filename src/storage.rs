use crate::ryzenadj::default_preset;
use crate::types::{APP_VERSION_KEY, AppContextData, AppSettings, Language, LightMode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionStorage {
    #[serde(default)]
    pub light_mode: LightMode,
    #[serde(default)]
    pub locale: Language,
    pub app_context: AppContextData,
}

impl Default for VersionStorage {
    fn default() -> Self {
        let def_preset = default_preset();
        Self {
            light_mode: LightMode::Light,
            locale: Language::En,
            app_context: AppContextData {
                latest_settings: def_preset.clone(),
                current_settings: def_preset,
                presets: BTreeMap::new(),
                settings: AppSettings::default(),
            },
        }
    }
}

fn config_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("rustyzen").join("Settings.json")
}

fn legacy_rust_settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let p = base.join("ryzen-controller").join("Settings.json");
    if p.exists() { Some(p) } else { None }
}

fn electron_settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let p = base.join("Ryzen Controller").join("Settings");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn parse_version_storage_from_root(root: &serde_json::Map<String, serde_json::Value>) -> Option<VersionStorage> {
    if let Some(val) = root.get(APP_VERSION_KEY) {
        if let Ok(parsed) = serde_json::from_value::<VersionStorage>(val.clone()) {
            return Some(parsed);
        }
    }
    // Upgrade from highest previous version key matching ^\d+_\d+_\d+$
    let mut keys: Vec<&String> = root
        .keys()
        .filter(|k| {
            let parts: Vec<&str> = k.split('_').collect();
            parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        })
        .collect();
    keys.sort();
    if let Some(latest_key) = keys.last() {
        if let Some(val) = root.get(*latest_key) {
            if let Ok(parsed) = serde_json::from_value::<VersionStorage>(val.clone()) {
                return Some(parsed);
            }
        }
    }
    None
}

pub fn load_storage() -> VersionStorage {
    let path = config_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&raw) {
            if let Some(parsed) = parse_version_storage_from_root(&root) {
                return parsed;
            }
        }
    }
    // Migrate from previous ryzen-controller or Electron settings if present
    if let Some(legacy_path) = legacy_rust_settings_path() {
        if let Ok(raw) = fs::read_to_string(&legacy_path) {
            if let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&raw) {
                if let Some(parsed) = parse_version_storage_from_root(&root) {
                    let _ = save_storage(&parsed);
                    return parsed;
                }
            }
        }
    }
    if let Some(electron_path) = electron_settings_path() {
        if let Ok(raw) = fs::read_to_string(&electron_path) {
            if let Ok(serde_json::Value::Object(root)) = serde_json::from_str(&raw) {
                if let Some(parsed) = parse_version_storage_from_root(&root) {
                    let _ = save_storage(&parsed);
                    return parsed;
                }
            }
        }
    }
    VersionStorage::default()
}

pub fn save_storage(data: &VersionStorage) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut root = if let Ok(raw) = fs::read_to_string(&path) {
        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(serde_json::Value::Object(m)) => m,
            _ => serde_json::Map::new(),
        }
    } else {
        serde_json::Map::new()
    };

    let val = serde_json::to_value(data).map_err(|e| e.to_string())?;
    root.insert(APP_VERSION_KEY.to_string(), val);
    let serialized = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    fs::write(&path, serialized).map_err(|e| e.to_string())
}
