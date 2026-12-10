use crate::manifest::Manifest;
use forge_metadata::{MetaDetail, MetaPreview, Stream, Subtitle};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct ResourceRequest {
    pub base_url: String,
    pub resource: String,
    pub r#type: String,
    pub id: String,
    pub extra: BTreeMap<String, String>,
}

impl ResourceRequest {
    pub fn url(&self) -> String {
        let base = self
            .base_url
            .trim_end_matches('/')
            .trim_end_matches("/manifest.json");
        if !self.extra.is_empty() {
            let extra = self
                .extra
                .iter()
                .map(|(k, v)| format!("{}={}", urlencoding(k), urlencoding(v)))
                .collect::<Vec<_>>()
                .join("&");
            return format!(
                "{}/{}/{}/{}/{}.json",
                base,
                self.resource,
                self.r#type,
                urlencoding(&self.id),
                extra
            );
        }
        format!(
            "{}/{}/{}/{}.json",
            base,
            self.resource,
            self.r#type,
            urlencoding(&self.id)
        )
    }
}

fn urlencoding(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[derive(Debug, Deserialize)]
pub struct CatalogResponse {
    #[serde(default)]
    pub metas: Vec<MetaPreview>,
}

#[derive(Debug, Deserialize)]
pub struct MetaResponse {
    pub meta: Option<MetaDetail>,
}

#[derive(Debug, Deserialize)]
pub struct StreamsResponse {
    #[serde(default)]
    pub streams: Vec<Stream>,
}

#[derive(Debug, Deserialize)]
pub struct SubtitlesResponse {
    #[serde(default)]
    pub subtitles: Vec<Subtitle>,
}

#[derive(Debug, thiserror::Error)]
pub enum AddonError {
    #[error("network error: {0}")]
    Network(String),
    #[error("invalid manifest: {0}")]
    InvalidManifest(String),
    #[error("unsupported resource: {0}")]
    Unsupported(String),
    #[error("invalid response: {0}")]
    InvalidResponse(String),
}

pub fn normalize_manifest_url(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.ends_with("manifest.json") {
        trimmed.to_string()
    } else {
        format!("{}/manifest.json", trimmed.trim_end_matches('/'))
    }
}

pub fn supports_resource(
    manifest: &Manifest,
    resource: &str,
    content_type: Option<&str>,
    id: Option<&str>,
) -> bool {
    let Some(spec) = manifest.resources.iter().find(|r| r.name() == resource) else {
        return false;
    };
    match spec {
        crate::manifest::ResourceSpec::Short(_) => {
            let type_ok = content_type
                .map(|t| manifest.types.iter().any(|mt| mt == t))
                .unwrap_or(true);
            let id_ok = id
                .map(|i| {
                    manifest
                        .id_prefixes
                        .as_ref()
                        .map(|p| p.is_empty() || p.iter().any(|px| i.starts_with(px)))
                        .unwrap_or(true)
                })
                .unwrap_or(true);
            type_ok && id_ok
        }
        crate::manifest::ResourceSpec::Full {
            types, id_prefixes, ..
        } => {
            let type_ok = content_type
                .map(|t| {
                    types
                        .as_ref()
                        .map(|ts| ts.iter().any(|mt| mt == t))
                        .unwrap_or_else(|| manifest.types.iter().any(|mt| mt == t))
                })
                .unwrap_or(true);
            let prefixes = id_prefixes.as_ref().or(manifest.id_prefixes.as_ref());
            let id_ok = id
                .map(|i| {
                    prefixes
                        .map(|p| p.is_empty() || p.iter().any(|px| i.starts_with(px)))
                        .unwrap_or(true)
                })
                .unwrap_or(true);
            type_ok && id_ok
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_manifest_url_adds_manifest() {
        assert_eq!(
            normalize_manifest_url("https://example.com/addon"),
            "https://example.com/addon/manifest.json"
        );
        assert_eq!(
            normalize_manifest_url("https://example.com/addon/manifest.json"),
            "https://example.com/addon/manifest.json"
        );
    }

    #[test]
    fn resource_request_builds_catalog_url() {
        let req = ResourceRequest {
            base_url: "https://example.com/manifest.json".into(),
            resource: "catalog".into(),
            r#type: "movie".into(),
            id: "top".into(),
            extra: BTreeMap::new(),
        };
        assert_eq!(req.url(), "https://example.com/catalog/movie/top.json");
    }

    #[test]
    fn resource_request_builds_search_url() {
        let mut extra = BTreeMap::new();
        extra.insert("search".into(), "star wars".into());
        let req = ResourceRequest {
            base_url: "https://v3-cinemeta.strem.io".into(),
            resource: "catalog".into(),
            r#type: "movie".into(),
            id: "top".into(),
            extra,
        };
        assert!(req
            .url()
            .contains("/catalog/movie/top/search=star%20wars.json"));
    }
}
