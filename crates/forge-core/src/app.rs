use crate::config::AppPaths;
use crate::state::AppState;
use anyhow::Result;
use forge_addon::{normalize_manifest_url, InstalledAddon, StremioAdapter};
use forge_images::ImageCache;
use forge_metadata::{Catalog, MetaDetail, MetaPreview};
use forge_network::build_client;
use forge_settings::{AppSettings, SettingsStore};
use forge_storage::Database;
use std::collections::BTreeMap;
use std::sync::Arc;
use tracing::{info, warn};

#[derive(Clone)]
pub struct ForgeApp {
    pub paths: AppPaths,
    pub settings: AppSettings,
    pub db: Arc<Database>,
    pub addon_adapter: StremioAdapter,
    pub image_cache: ImageCache,
    pub state: AppState,
}

impl ForgeApp {
    pub async fn bootstrap(paths: AppPaths) -> Result<Self> {
        let client = build_client()?;
        let settings_store = SettingsStore::new(paths.settings_path.clone());
        let settings = settings_store.load().unwrap_or_default();
        let db = Arc::new(Database::open(&paths.db_path)?);
        let addons = db.list_addons().unwrap_or_default();
        let image_cache = ImageCache::new(paths.image_cache_dir.clone(), client.clone(), 200 * 1024 * 1024);
        image_cache.ensure_dir().await.ok();
        Ok(Self {
            paths,
            settings,
            db,
            addon_adapter: StremioAdapter::new(client),
            image_cache,
            state: AppState { addons, ..Default::default() },
        })
    }

    pub fn save_settings(&self) -> Result<()> {
        let store = SettingsStore::new(self.paths.settings_path.clone());
        store.save(&self.settings)
    }

    pub fn reload_addons(&mut self) -> Result<()> {
        self.state.addons = self.db.list_addons()?;
        Ok(())
    }

    pub async fn install_addon_from_url(&mut self, input: &str) -> Result<InstalledAddon> {
        let manifest = self.addon_adapter.fetch_manifest(input).await.map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let transport_url = normalize_manifest_url(input).trim_end_matches("/manifest.json").to_string();
        let addon = InstalledAddon {
            transport_url,
            manifest,
            enabled: true,
            order: self.state.addons.len() as i64,
            installed_at: chrono::Utc::now().to_rfc3339(),
        };
        self.db.upsert_addon(&addon)?;
        self.reload_addons()?;
        info!("addon installed: {}", addon.manifest.name);
        Ok(addon)
    }

    pub fn remove_addon(&mut self, transport_url: &str) -> Result<()> {
        self.db.remove_addon(transport_url)?;
        self.reload_addons()?;
        Ok(())
    }

    pub fn set_addon_enabled(&mut self, transport_url: &str, enabled: bool) -> Result<()> {
        self.db.set_addon_enabled(transport_url, enabled)?;
        self.reload_addons()?;
        Ok(())
    }

    pub async fn load_home(&mut self) -> Result<()> {
        let mut sections: Vec<Catalog> = Vec::new();
        let addons = self.state.addons.clone().into_iter().filter(|a| a.enabled).collect::<Vec<_>>();
        for addon in addons {
            for cat in addon.manifest.catalogs.iter().take(2) {
                match self.addon_adapter.fetch_catalog(&addon, &cat.r#type, &cat.id, BTreeMap::new()).await {
                    Ok(mut catalog) => {
                        catalog.items.truncate(20);
                        if !catalog.items.is_empty() {
                            sections.push(catalog);
                        }
                    }
                    Err(e) => warn!("catalog load failed for {}: {}", addon.manifest.name, e),
                }
            }
        }
        // Merge into home section buckets by type/name heuristics; keep addon-driven content.
        self.state.home.sections = sections;
        Ok(())
    }

    pub async fn load_catalog_page(&self, addon: &InstalledAddon, r#type: &str, catalog_id: &str, skip: usize) -> Result<Catalog> {
        let mut extra = BTreeMap::new();
        if skip > 0 { extra.insert("skip".to_string(), skip.to_string()); }
        let mut catalog = self.addon_adapter.fetch_catalog(addon, r#type, catalog_id, extra).await.map_err(|e| anyhow::anyhow!(e.to_string()))?;
        catalog.items.truncate(40);
        Ok(catalog)
    }

    pub async fn search(&mut self, query: &str) -> Result<Vec<MetaPreview>> {
        let q = query.trim();
        if q.is_empty() { self.state.search_results.clear(); return Ok(vec![]); }
        let mut out: Vec<MetaPreview> = Vec::new();
        for addon in self.state.addons.iter().filter(|a| a.enabled).cloned() {
            for cat in addon.manifest.catalogs.iter() {
                let supports_search = cat.extra.iter().any(|e| e.name == "search");
                if !supports_search { continue; }
                let mut extra = BTreeMap::new();
                extra.insert("search".to_string(), q.to_string());
                match self.addon_adapter.fetch_catalog(&addon, &cat.r#type, &cat.id, extra).await {
                    Ok(cat_res) => out.extend(cat_res.items.into_iter().take(10)),
                    Err(e) => warn!("search failed on {}:{}: {}", addon.manifest.name, cat.id, e),
                }
            }
        }
        // dedupe by (type,id)
        let mut seen = std::collections::HashSet::new();
        out.retain(|m| seen.insert((m.r#type.clone(), m.id.clone())));
        out.truncate(60);
        self.state.search_results = out.clone();
        Ok(out)
    }

    pub async fn load_details(&mut self, r#type: &str, id: &str) -> Result<Option<MetaDetail>> {
        for addon in self.state.addons.iter().filter(|a| a.enabled).cloned() {
            match self.addon_adapter.fetch_meta(&addon, r#type, id).await {
                Ok(Some(meta)) => { self.state.selected_detail = Some(meta.clone()); return Ok(Some(meta)); }
                Ok(None) => {}
                Err(e) => warn!("meta fetch failed on {}: {}", addon.manifest.name, e),
            }
        }
        Ok(None)
    }

    pub async fn load_streams(&self, r#type: &str, id: &str) -> Result<Vec<forge_metadata::Stream>> {
        let mut streams = Vec::new();
        for addon in self.state.addons.iter().filter(|a| a.enabled).cloned() {
            match self.addon_adapter.fetch_streams(&addon, r#type, id).await {
                Ok(mut s) => {
                    for st in &mut s {
                        if st.name.is_none() { st.name = Some(addon.manifest.name.clone()); }
                    }
                    streams.extend(s);
                }
                Err(e) => warn!("stream fetch failed on {}: {}", addon.manifest.name, e),
            }
        }
        Ok(streams)
    }

    pub fn add_to_library(&self, item: &MetaPreview) -> Result<()> {
        self.db.save_library_item(item)
    }

    pub fn remove_from_library(&self, id: &str, r#type: &str) -> Result<()> {
        self.db.remove_library_item(id, r#type)
    }

    pub fn list_library(&self) -> Result<Vec<MetaPreview>> {
        self.db.list_library()
    }

    pub fn set_progress(&self, item_id: &str, item_type: &str, video_id: Option<&str>, position: i64, duration: i64) -> Result<()> {
        let watched = duration > 0 && position >= (duration * 90 / 100);
        self.db.set_progress(item_id, item_type, video_id, position, duration, watched)
    }

    pub fn clear_history(&self) -> Result<()> {
        self.db.clear_history()
    }

    pub fn export_settings_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(&self.settings)?)
    }

    pub fn import_settings_json(&mut self, json: &str) -> Result<()> {
        let settings: AppSettings = serde_json::from_str(json)?;
        self.settings = settings;
        self.save_settings()
    }
}
