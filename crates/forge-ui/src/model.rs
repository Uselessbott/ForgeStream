use forge_metadata::{MetaPreview, Stream};

#[derive(Clone, Debug, Default)]
pub struct UiCard {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub subtitle: String,
    pub image: String,
    pub badge: String,
}

#[derive(Clone, Debug, Default)]
pub struct UiRail {
    pub title: String,
    pub items: Vec<UiCard>,
}

#[derive(Clone, Debug, Default)]
pub struct UiDetail {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub overview: String,
    pub year: String,
    pub rating: String,
    pub runtime: String,
    pub background: String,
    pub poster: String,
    pub genres: String,
}

#[derive(Clone, Debug, Default)]
pub struct UiStreamOption {
    pub title: String,
    pub url: String,
    pub addon_name: String,
    pub quality: String,
}

pub fn preview_to_card(item: &MetaPreview) -> UiCard {
    UiCard {
        id: item.id.clone(),
        r#type: item.r#type.clone(),
        title: item.name.clone(),
        subtitle: item.release_info.clone().unwrap_or_default(),
        image: item.poster.clone().or(item.background.clone()).unwrap_or_default(),
        badge: item.imdb_rating.clone().unwrap_or_default(),
    }
}

pub fn stream_to_option(stream: &Stream) -> UiStreamOption {
    let title = stream.title.clone().or(stream.name.clone()).unwrap_or_else(|| "Stream".into());
    let quality = if title.to_lowercase().contains("2160") || title.to_lowercase().contains("4k") { "4K" }
        else if title.to_lowercase().contains("1080") { "1080p" }
        else if title.to_lowercase().contains("720") { "720p" }
        else { "Auto" };
    UiStreamOption {
        title,
        url: stream.url.clone().or(stream.external_url.clone()).unwrap_or_default(),
        addon_name: stream.name.clone().unwrap_or_default(),
        quality: quality.into(),
    }
}
