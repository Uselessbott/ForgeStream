use serde::{Deserialize, Serialize};

pub type Id = String;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ContentType {
    Movie,
    Series,
    Channel,
    Tv,
    Anime,
    Other(String),
}

impl ContentType {
    pub fn as_str(&self) -> &str {
        match self {
            ContentType::Movie => "movie",
            ContentType::Series => "series",
            ContentType::Channel => "channel",
            ContentType::Tv => "tv",
            ContentType::Anime => "anime",
            ContentType::Other(s) => s.as_str(),
        }
    }
}

impl From<&str> for ContentType {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "movie" => ContentType::Movie,
            "series" => ContentType::Series,
            "channel" => ContentType::Channel,
            "tv" => ContentType::Tv,
            "anime" => ContentType::Anime,
            other => ContentType::Other(other.to_string()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MetaPreview {
    pub id: Id,
    pub r#type: String,
    pub name: String,
    pub poster: Option<String>,
    pub poster_shape: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub description: Option<String>,
    pub release_info: Option<String>,
    pub imdb_rating: Option<String>,
    pub genres: Option<Vec<String>>,
    pub runtime: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MetaDetail {
    #[serde(flatten)]
    pub preview: MetaPreview,
    pub released: Option<String>,
    pub year: Option<String>,
    pub cast: Option<Vec<String>>,
    pub director: Option<Vec<String>>,
    pub writer: Option<Vec<String>>,
    pub country: Option<String>,
    pub links: Option<Vec<MetaLink>>,
    pub videos: Option<Vec<Video>>,
    pub trailers: Option<Vec<Trailer>>,
    pub behavior_hints: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MetaLink {
    pub name: String,
    pub category: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    pub title: String,
    pub released: Option<String>,
    pub thumbnail: Option<String>,
    pub streams: Option<Vec<Stream>>,
    pub available: Option<bool>,
    pub episode: Option<i32>,
    pub season: Option<i32>,
    pub overview: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Trailer {
    pub source: Option<String>,
    pub r#type: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Stream {
    pub url: Option<String>,
    pub yt_id: Option<String>,
    pub info_hash: Option<String>,
    pub file_idx: Option<u32>,
    pub external_url: Option<String>,
    pub name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub subtitles: Option<Vec<Subtitle>>,
    pub sources: Option<Vec<String>>,
    pub behavior_hints: Option<StreamBehaviorHints>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StreamBehaviorHints {
    pub not_web_ready: Option<bool>,
    pub binge_group: Option<String>,
    pub country_whitelist: Option<Vec<String>>,
    pub filename: Option<String>,
    pub video_hash: Option<String>,
    pub video_size: Option<u64>,
    pub proxy_headers: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Subtitle {
    pub id: String,
    pub url: String,
    pub lang: String,
    pub label: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Catalog {
    pub addon_id: String,
    pub addon_name: String,
    pub r#type: String,
    pub id: String,
    pub name: String,
    pub items: Vec<MetaPreview>,
}
