use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub device_name: String,
    pub download_dir: String,
    pub is_discoverable: bool,
    pub auto_accept: bool,
    pub theme: String,
    /// Look for new versions automatically (once after startup, then daily).
    pub check_for_updates: bool,
}

pub struct SettingsManager {
    file_path: PathBuf,
    settings: Settings,
}

impl SettingsManager {
    pub fn new(app_data_dir: PathBuf, default_device_name: String, default_download_dir: String) -> Self {
        let file_path = app_data_dir.join(SETTINGS_FILE);
        let defaults = Self::default_settings(default_device_name, default_download_dir);

        let settings = match fs::read_to_string(&file_path) {
            Ok(content) => match parse(&content, &defaults) {
                Ok(settings) => settings,
                Err(e) => {
                    // Keep the damaged file so nothing the user set is lost for good.
                    println!("[Settings] {:?} is unreadable ({}), using defaults", file_path, e);
                    set_aside(&file_path);
                    defaults
                }
            },
            Err(_) => defaults,
        };

        let manager = Self {
            file_path,
            settings,
        };

        // Writes new fields (and the defaults on first launch) back to disk.
        if let Err(e) = manager.save() {
            println!("[Settings] Failed to save settings: {}", e);
        }

        manager
    }

    fn default_settings(device_name: String, download_dir: String) -> Settings {
        Settings {
            device_name,
            download_dir,
            is_discoverable: true,
            auto_accept: false,
            theme: "system".to_string(),
            check_for_updates: true,
        }
    }

    pub fn get_settings(&self) -> Settings {
        self.settings.clone()
    }

    pub fn update_settings(&mut self, new_settings: Settings) -> Result<(), String> {
        self.settings = new_settings;
        self.save()
    }

    /// Writes a temporary file and renames it over the settings, so a crash
    /// mid-save can't leave a truncated file behind.
    fn save(&self) -> Result<(), String> {
        let content = serde_json::to_string_pretty(&self.settings).map_err(|e| e.to_string())?;
        let tmp_path = self.file_path.with_extension("json.tmp");
        fs::write(&tmp_path, content).map_err(|e| e.to_string())?;
        fs::rename(&tmp_path, &self.file_path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Reads saved settings on top of the defaults, so a field the file doesn't
/// have yet (one added in a newer version) takes its default and every
/// saved value is kept. Unknown fields are ignored.
fn parse(content: &str, defaults: &Settings) -> Result<Settings, String> {
    let saved: serde_json::Value = serde_json::from_str(content).map_err(|e| e.to_string())?;
    let serde_json::Value::Object(saved) = saved else {
        return Err("not a JSON object".to_string());
    };
    let mut merged = serde_json::to_value(defaults).map_err(|e| e.to_string())?;
    if let serde_json::Value::Object(fields) = &mut merged {
        fields.extend(saved);
    }
    serde_json::from_value(merged).map_err(|e| e.to_string())
}

fn set_aside(path: &Path) {
    let backup = path.with_file_name(format!(
        "{}.damaged-{}",
        SETTINGS_FILE,
        chrono::Utc::now().timestamp()
    ));
    if let Err(e) = fs::rename(path, &backup) {
        println!("[Settings] Could not set aside {:?}: {}", path, e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("proxishare-settings-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn load(dir: &Path) -> Settings {
        SettingsManager::new(dir.to_path_buf(), "Default".into(), "/default".into()).get_settings()
    }

    /// A settings file as 1.2.1 writes it, before `check_for_updates` existed.
    const V1_2_SETTINGS: &str = r#"{
        "device_name": "Josef's Laptop",
        "download_dir": "/home/me/Incoming",
        "is_discoverable": false,
        "auto_accept": true,
        "theme": "dark"
    }"#;

    #[test]
    fn upgrading_keeps_saved_values_and_adds_new_fields() {
        let dir = temp_dir();
        fs::write(dir.join(SETTINGS_FILE), V1_2_SETTINGS).unwrap();
        let s = load(&dir);
        assert_eq!(s.device_name, "Josef's Laptop");
        assert_eq!(s.download_dir, "/home/me/Incoming");
        assert!(!s.is_discoverable);
        assert!(s.auto_accept);
        assert_eq!(s.theme, "dark");
        assert!(s.check_for_updates, "new setting must default to on");

        // The new field is written back, and nothing else changes.
        let saved: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join(SETTINGS_FILE)).unwrap()).unwrap();
        assert_eq!(saved["check_for_updates"], true);
        assert_eq!(saved["device_name"], "Josef's Laptop");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn turning_updates_off_survives_a_restart() {
        let dir = temp_dir();
        let mut manager = SettingsManager::new(dir.clone(), "Default".into(), "/default".into());
        let mut s = manager.get_settings();
        s.check_for_updates = false;
        manager.update_settings(s).unwrap();
        assert!(!load(&dir).check_for_updates);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn damaged_file_is_set_aside_not_overwritten() {
        let dir = temp_dir();
        fs::write(dir.join(SETTINGS_FILE), r#"{"device_name": "Lap"#).unwrap();
        let s = load(&dir);
        assert_eq!(s.device_name, "Default");

        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().any(|n| n.starts_with("settings.json.damaged-")), "{:?}", names);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_type_counts_as_damaged() {
        let defaults = SettingsManager::default_settings("D".into(), "/d".into());
        assert!(parse(r#"{"auto_accept": "yes"}"#, &defaults).is_err());
        assert!(parse("[]", &defaults).is_err());
        // Unknown fields are ignored.
        assert!(parse(r#"{"some_future_field": 1}"#, &defaults).is_ok());
    }
}
