use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub autoplay_next: bool,
    pub autoplay_trailers: bool,
    pub subtitles_enabled: bool,
    pub subtitle_language: String,
    pub audio_language: String,
    pub preferred_quality: String,
    pub enable_hardware_decoding: bool,
    pub tmdb_api_key: Option<String>,
    pub home_sections: Vec<HomeSectionPref>,
    pub privacy: PrivacySettings,
    pub playback: PlaybackSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeSectionPref {
    pub id: String,
    pub title: String,
    pub enabled: bool,
    pub order: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacySettings {
    pub telemetry_enabled: bool,
    pub watch_history_enabled: bool,
    pub analytics_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackSettings {
    pub resume_enabled: bool,
    pub default_speed: f32,
    pub seek_seconds: u32,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self { telemetry_enabled: false, watch_history_enabled: true, analytics_enabled: false }
    }
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self { resume_enabled: true, default_speed: 1.0, seek_seconds: 10 }
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            autoplay_next: true,
            autoplay_trailers: false,
            subtitles_enabled: true,
            subtitle_language: "en".into(),
            audio_language: "en".into(),
            preferred_quality: "auto".into(),
            enable_hardware_decoding: true,
            tmdb_api_key: None,
            home_sections: default_home_sections(),
            privacy: PrivacySettings::default(),
            playback: PlaybackSettings::default(),
        }
    }
}

pub fn default_home_sections() -> Vec<HomeSectionPref> {
    vec![
        HomeSectionPref { id: "continue_watching".into(), title: "Continue Watching".into(), enabled: true, order: 0 },
        HomeSectionPref { id: "recently_added".into(), title: "Recently Added".into(), enabled: true, order: 1 },
        HomeSectionPref { id: "trending_movies".into(), title: "Trending Movies".into(), enabled: true, order: 2 },
        HomeSectionPref { id: "trending_series".into(), title: "Trending Series".into(), enabled: true, order: 3 },
        HomeSectionPref { id: "popular_anime".into(), title: "Popular Anime".into(), enabled: true, order: 4 },
        HomeSectionPref { id: "recommended".into(), title: "Recommended".into(), enabled: true, order: 5 },
        HomeSectionPref { id: "recently_watched".into(), title: "Recently Watched".into(), enabled: true, order: 6 },
        HomeSectionPref { id: "my_library".into(), title: "My Library".into(), enabled: true, order: 7 },
    ]
}

pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self { Self { path } }

    pub fn load(&self) -> Result<AppSettings> {
        if !self.path.exists() {
            return Ok(AppSettings::default());
        }
        let data = fs::read_to_string(&self.path)?;
        let settings = serde_json::from_str(&data)?;
        Ok(settings)
    }

    pub fn save(&self, settings: &AppSettings) -> Result<()> {
        if let Some(parent) = self.path.parent() { fs::create_dir_all(parent)?; }
        let data = serde_json::to_string_pretty(settings)?;
        fs::write(&self.path, data)?;
        Ok(())
    }
}
