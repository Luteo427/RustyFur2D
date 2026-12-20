use crate::project_data::{load_at, save_at, ProjectAsset};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize, Deserialize)]
enum Value {
    Int(i32),
    Float(f32),
    Text(String),
}

#[derive(Default, Debug, Serialize, Deserialize)]
struct Values(BTreeMap<String, Value>);

impl ProjectAsset for Values {
    const FILE_NAME: &'static str = "preferences.ron";
    fn validate(&self) -> Result<()> {
        Ok(())
    }
}

/// Per-game preferences. Open a file in the game's writable user-data directory.
/// Changes are buffered until save. Each instance represents a snapshot of the file.
pub struct PlayerPrefs {
    path: PathBuf,
    values: Values,
}

impl PlayerPrefs {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        Ok(Self {
            path: path.to_owned(),
            values: load_at(path)?,
        })
    }
    pub fn has_key(&self, key: &str) -> bool {
        self.values.0.contains_key(key)
    }
    pub fn delete_key(&mut self, key: &str) -> bool {
        self.values.0.remove(key).is_some()
    }
    pub fn set_int(&mut self, key: impl Into<String>, value: i32) {
        self.values.0.insert(key.into(), Value::Int(value));
    }
    pub fn set_float(&mut self, key: impl Into<String>, value: f32) {
        self.values.0.insert(key.into(), Value::Float(value));
    }
    pub fn set_string(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.0.insert(key.into(), Value::Text(value.into()));
    }
    pub fn get_int(&self, key: &str, default: i32) -> i32 {
        match self.values.0.get(key) {
            Some(Value::Int(v)) => *v,
            _ => default,
        }
    }
    pub fn get_float(&self, key: &str, default: f32) -> f32 {
        match self.values.0.get(key) {
            Some(Value::Float(v)) => *v,
            _ => default,
        }
    }
    pub fn get_string<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        match self.values.0.get(key) {
            Some(Value::Text(v)) => v,
            _ => default,
        }
    }
    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        save_at(&self.path, &self.values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_preferences_survive_restart_and_corruption_is_reported() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("player/settings.ron");
        let mut prefs = PlayerPrefs::open(&path)?;
        prefs.set_float("volume", 0.75);
        prefs.set_int("level", 3);
        prefs.set_string("name", "Игрок");
        prefs.save()?;
        let mut loaded = PlayerPrefs::open(&path)?;
        assert_eq!(loaded.get_int("level", 0), 3);
        assert_eq!(loaded.get_float("volume", 0.0), 0.75);
        assert_eq!(loaded.get_string("name", ""), "Игрок");
        assert_eq!(loaded.get_float("level", -1.0), -1.0);
        loaded.set_string("level", "boss");
        assert_eq!(loaded.get_int("level", -1), -1);
        assert!(loaded.delete_key("name"));
        loaded.save()?;
        assert!(!PlayerPrefs::open(&path)?.has_key("name"));
        std::fs::write(&path, "broken")?;
        assert!(PlayerPrefs::open(&path).is_err());
        Ok(())
    }
}
