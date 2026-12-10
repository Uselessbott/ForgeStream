use crate::manifest::{InstalledAddon, Manifest};
use crate::protocol::{normalize_manifest_url, AddonError, CatalogResponse, MetaResponse, ResourceRequest, StreamsResponse, SubtitlesResponse};
use forge_metadata::{Catalog, MetaDetail, Stream, Subtitle};
use std::collections::BTreeMap;
use tracing::warn;

#[derive(Clone)]
pub struct StremioAdapter {
    client: reqwest::Client,
}

impl StremioAdapter {
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }

    pub async fn fetch_manifest(&self, input_url: &str) -> Result<Manifest, AddonError> {
        let url = normalize_manifest_url(input_url);
        let resp = self.client.get(&url).send().await.map_err(|e| AddonError::Network(e.to_string()))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| AddonError::Network(e.to_string()))?;
        if !status.is_success() {
            return Err(AddonError::Network(format!("{}: {}", status, truncate(&text, 120))));
        }
        let manifest: Manifest = serde_json::from_str(&text).map_err(|e| AddonError::InvalidManifest(e.to_string()))?;
        if manifest.id.trim().is_empty() || manifest.name.trim().is_empty() || manifest.version.trim().is_empty() {
            return Err(AddonError::InvalidManifest("manifest missing id/name/version".into()));
        }
        Ok(manifest)
    }

    pub async fn fetch_catalog(&self, addon: &InstalledAddon, r#type: &str, catalog_id: &str, extra: BTreeMap<String, String>) -> Result<Catalog, AddonError> {
        let req = ResourceRequest { base_url: addon.transport_url.clone(), resource: "catalog".into(), r#type: r#type.into(), id: catalog_id.into(), extra };
        let url = req.url();
        let resp = self.client.get(&url).send().await.map_err(|e| AddonError::Network(e.to_string()))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| AddonError::Network(e.to_string()))?;
        if !status.is_success() {
            return Err(AddonError::Network(format!("{}: {}", status, truncate(&text, 120))));
        }
        let parsed: CatalogResponse = serde_json::from_str(&text).map_err(|e| AddonError::InvalidResponse(e.to_string()))?;
        let name = addon.manifest.catalogs.iter().find(|c| c.id == catalog_id && c.r#type == r#type).and_then(|c| c.name.clone()).unwrap_or_else(|| catalog_id.to_string());
        Ok(Catalog {
            addon_id: addon.manifest.id.clone(),
            addon_name: addon.manifest.name.clone(),
            r#type: r#type.to_string(),
            id: catalog_id.to_string(),
            name,
            items: parsed.metas,
        })
    }

    pub async fn fetch_meta(&self, addon: &InstalledAddon, r#type: &str, id: &str) -> Result<Option<MetaDetail>, AddonError> {
        let req = ResourceRequest { base_url: addon.transport_url.clone(), resource: "meta".into(), r#type: r#type.into(), id: id.into(), extra: BTreeMap::new() };
        let url = req.url();
        let resp = self.client.get(&url).send().await.map_err(|e| AddonError::Network(e.to_string()))?;
        if !resp.status().is_success() { return Ok(None); }
        let text = resp.text().await.map_err(|e| AddonError::Network(e.to_string()))?;
        let parsed: MetaResponse = serde_json::from_str(&text).map_err(|e| AddonError::InvalidResponse(e.to_string()))?;
        Ok(parsed.meta)
    }

    pub async fn fetch_streams(&self, addon: &InstalledAddon, r#type: &str, id: &str) -> Result<Vec<Stream>, AddonError> {
        let req = ResourceRequest { base_url: addon.transport_url.clone(), resource: "stream".into(), r#type: r#type.into(), id: id.into(), extra: BTreeMap::new() };
        let url = req.url();
        let resp = self.client.get(&url).send().await.map_err(|e| AddonError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            warn!("stream request failed: {} {}", addon.manifest.name, resp.status());
            return Ok(vec![]);
        }
        let text = resp.text().await.map_err(|e| AddonError::Network(e.to_string()))?;
        let parsed: StreamsResponse = serde_json::from_str(&text).map_err(|e| AddonError::InvalidResponse(e.to_string()))?;
        Ok(parsed.streams)
    }

    pub async fn fetch_subtitles(&self, addon: &InstalledAddon, r#type: &str, id: &str) -> Result<Vec<Subtitle>, AddonError> {
        let req = ResourceRequest { base_url: addon.transport_url.clone(), resource: "subtitles".into(), r#type: r#type.into(), id: id.into(), extra: BTreeMap::new() };
        let url = req.url();
        let resp = self.client.get(&url).send().await.map_err(|e| AddonError::Network(e.to_string()))?;
        if !resp.status().is_success() { return Ok(vec![]); }
        let text = resp.text().await.map_err(|e| AddonError::Network(e.to_string()))?;
        let parsed: SubtitlesResponse = serde_json::from_str(&text).map_err(|e| AddonError::InvalidResponse(e.to_string()))?;
        Ok(parsed.subtitles)
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max { s.to_string() } else { format!("{}...", &s[..max]) }
}
