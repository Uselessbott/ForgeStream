use crate::model::{preview_to_card, stream_to_option, UiRail};
use anyhow::Result;
use forge_core::{AppPaths, ForgeApp};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct UiBridge {
    pub app: Arc<Mutex<ForgeApp>>,
}

impl UiBridge {
    pub async fn new(paths: AppPaths) -> Result<Self> {
        let app = ForgeApp::bootstrap(paths).await?;
        Ok(Self { app: Arc::new(Mutex::new(app)) })
    }

    pub async fn load_home_rails(&self) -> Result<Vec<UiRail>> {
        let mut app = self.app.lock().await;
        app.load_home().await?;
        let rails = app.state.home.sections.iter().map(|c| UiRail {
            title: if c.name.is_empty() { format!("{} - {}", c.addon_name, c.r#type) } else { c.name.clone() },
            items: c.items.iter().map(preview_to_card).collect(),
        }).collect();
        Ok(rails)
    }

    pub async fn search(&self, q: &str) -> Result<Vec<crate::model::UiCard>> {
        let mut app = self.app.lock().await;
        let items = app.search(q).await?;
        Ok(items.iter().map(preview_to_card).collect())
    }

    pub async fn load_details(&self, item_type: &str, id: &str) -> Result<Option<crate::model::UiDetail>> {
        let mut app = self.app.lock().await;
        let Some(meta) = app.load_details(item_type, id).await? else { return Ok(None); };
        Ok(Some(crate::model::UiDetail {
            id: meta.preview.id.clone(),
            r#type: meta.preview.r#type.clone(),
            title: meta.preview.name.clone(),
            overview: meta.preview.description.clone().unwrap_or_default(),
            year: meta.preview.release_info.clone().unwrap_or_default(),
            rating: meta.preview.imdb_rating.clone().unwrap_or_default(),
            runtime: meta.preview.runtime.clone().unwrap_or_default(),
            background: meta.preview.background.clone().or(meta.preview.poster.clone()).unwrap_or_default(),
            poster: meta.preview.poster.clone().unwrap_or_default(),
            genres: meta.preview.genres.clone().unwrap_or_default().join(", "),
        }))
    }

    pub async fn load_streams(&self, item_type: &str, id: &str) -> Result<Vec<crate::model::UiStreamOption>> {
        let app = self.app.lock().await;
        let streams = app.load_streams(item_type, id).await?;
        Ok(streams.iter().map(stream_to_option).filter(|s| !s.url.is_empty() || s.title.contains("YouTube")).collect())
    }

    pub async fn install_addon(&self, url: &str) -> Result<String> {
        let mut app = self.app.lock().await;
        let addon = app.install_addon_from_url(url).await?;
        Ok(addon.manifest.name)
    }

    pub async fn list_addons(&self) -> Result<Vec<(String, String, bool)>> {
        let mut app = self.app.lock().await;
        app.reload_addons()?;
        Ok(app.state.addons.iter().map(|a| (a.manifest.name.clone(), a.transport_url.clone(), a.enabled)).collect())
    }

    pub async fn remove_addon(&self, url: &str) -> Result<()> {
        let mut app = self.app.lock().await;
        app.remove_addon(url)
    }

    pub async fn toggle_addon(&self, url: &str, enabled: bool) -> Result<()> {
        let mut app = self.app.lock().await;
        app.set_addon_enabled(url, enabled)
    }
}
