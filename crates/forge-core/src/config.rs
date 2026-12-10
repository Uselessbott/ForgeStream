use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub db_path: PathBuf,
    pub settings_path: PathBuf,
    pub image_cache_dir: PathBuf,
}

impl AppPaths {
    pub fn from_base(base_dir: PathBuf) -> Self {
        Self {
            db_path: base_dir.join("forgestream.db"),
            settings_path: base_dir.join("settings.json"),
            image_cache_dir: base_dir.join("cache").join("images"),
            base_dir,
        }
    }
}
