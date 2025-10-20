use std::{fs, path::PathBuf};

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::model::FavoritesStore;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    pub recent_files: Vec<String>,
    pub speed: f32,
}

pub struct Storage {
    base: PathBuf,
}

impl Storage {
    pub fn new() -> Self {
        let proj = ProjectDirs::from("dev", "SubtitleTools", "ass-subtitle-player")
            .expect("Unable to get project dirs");
        let base = proj.data_local_dir().to_path_buf();
        let _ = fs::create_dir_all(&base);
        Self { base }
    }

    pub fn settings_path(&self) -> PathBuf { self.base.join("settings.json") }
    pub fn favorites_path(&self) -> PathBuf { self.base.join("favorites.json") }

    pub fn load_settings(&self) -> Settings {
        match fs::read_to_string(self.settings_path()) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => Settings { speed: 1.0, recent_files: vec![] },
        }
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        let text = serde_json::to_string_pretty(s)?;
        fs::write(self.settings_path(), text)?;
        Ok(())
    }

    pub fn load_favorites(&self) -> FavoritesStore {
        match fs::read_to_string(self.favorites_path()) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => FavoritesStore::default(),
        }
    }

    pub fn save_favorites(&self, fav: &FavoritesStore) -> Result<()> {
        let text = serde_json::to_string_pretty(fav)?;
        fs::write(self.favorites_path(), text)?;
        Ok(())
    }
}
