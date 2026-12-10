use forge_addon::manifest::InstalledAddon;
use forge_metadata::{Catalog, MetaDetail, MetaPreview};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HomeState {
    pub sections: Vec<Catalog>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibraryState {
    pub items: Vec<MetaPreview>,
}

#[derive(Clone, Debug, Default)]
pub struct AppState {
    pub addons: Vec<InstalledAddon>,
    pub home: HomeState,
    pub library: LibraryState,
    pub selected_detail: Option<MetaDetail>,
    pub search_results: Vec<MetaPreview>,
    pub status_message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Screen {
    Home,
    Discover,
    Movies,
    Series,
    Anime,
    LiveTv,
    Library,
    Search,
    Addons,
    Downloads,
    Settings,
    Details,
    Player,
}
