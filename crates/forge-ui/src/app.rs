slint::include_modules!();

use crate::bridge::UiBridge;
use crate::model::UiRail;
use slint::{ModelRc, SharedString, VecModel};

fn card_to_slint(c: crate::model::UiCard) -> CardData {
    CardData {
        id: c.id.into(),
        item_type: c.r#type.into(),
        title: c.title.into(),
        subtitle: c.subtitle.into(),
        image: c.image.into(),
        badge: c.badge.into(),
    }
}

fn rails_to_slint(rails: Vec<UiRail>) -> ModelRc<RailData> {
    let mut out = Vec::new();
    for rail in rails {
        let items: Vec<CardData> = rail.items.into_iter().map(card_to_slint).collect();
        out.push(RailData {
            title: rail.title.into(),
            items: ModelRc::new(VecModel::from(items)),
        });
    }
    ModelRc::new(VecModel::from(out))
}

pub async fn run_app() -> anyhow::Result<()> {
    let base = directories::ProjectDirs::from("com", "ForgeMedia", "ForgeStream")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| std::env::current_dir().unwrap().join(".forgestream"));
    let bridge = UiBridge::new(forge_core::AppPaths::from_base(base)).await?;

    let ui = AppWindow::new()?;
    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_nav_changed(move |screen| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        if screen == 0 || screen == 1 || screen == 2 || screen == 3 || screen == 4 || screen == 6 {
            let weak2 = weak.clone();
            tokio::spawn(async move {
                let _ = weak2.upgrade_in_event_loop(move |ui| {
                    ui.set_status_text("Loading catalogs...".into());
                });
                match bridge.load_home_rails().await {
                    Ok(rails) => {
                        let _ = weak2.upgrade_in_event_loop(move |ui| {
                            ui.set_rails(rails_to_slint(rails));
                            ui.set_status_text("Ready".into());
                        });
                    }
                    Err(e) => {
                        let msg = format!("Catalog load failed: {}", e);
                        let _ = weak2.upgrade_in_event_loop(move |ui| {
                            ui.set_status_text(msg.into());
                        });
                    }
                }
            });
        } else if screen == 8 {
            let weak2 = weak.clone();
            let bridge2 = bridge.clone();
            tokio::spawn(async move {
                if let Ok(addons) = bridge2.list_addons().await {
                    let names: Vec<SharedString> = addons.iter().map(|(n, _, _)| SharedString::from(n.clone())).collect();
                    let urls: Vec<SharedString> = addons.iter().map(|(_, u, _)| SharedString::from(u.clone())).collect();
                    let _ = weak2.upgrade_in_event_loop(move |ui| {
                        ui.set_addon_names(ModelRc::new(VecModel::from(names)));
                        ui.set_addon_urls(ModelRc::new(VecModel::from(urls)));
                    });
                }
            });
        }
    });

    {
        let weak = ui.as_weak();
        let bridge = bridge.clone();
        tokio::spawn(async move {
            if let Ok(rails) = bridge.load_home_rails().await {
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_rails(rails_to_slint(rails));
                });
            }
            if let Ok(addons) = bridge.list_addons().await {
                let names: Vec<SharedString> = addons.iter().map(|(n, _, _)| SharedString::from(n.clone())).collect();
                let urls: Vec<SharedString> = addons.iter().map(|(_, u, _)| SharedString::from(u.clone())).collect();
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_addon_names(ModelRc::new(VecModel::from(names)));
                    ui.set_addon_urls(ModelRc::new(VecModel::from(urls)));
                });
            }
        });
    }

    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_search_changed(move |q| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        let query = q.to_string();
        tokio::spawn(async move {
            if query.trim().len() < 2 {
                return;
            }
            if let Ok(items) = bridge.search(&query).await {
                let cards: Vec<CardData> = items.into_iter().map(card_to_slint).collect();
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_search_results(ModelRc::new(VecModel::from(cards)));
                });
            }
        });
    });

    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_card_activated(move |item_type, id| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        let item_type = item_type.to_string();
        let id = id.to_string();
        tokio::spawn(async move {
            match bridge.load_details(&item_type, &id).await {
                Ok(Some(detail)) => {
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        ui.set_detail(DetailData {
                            id: detail.id.into(),
                            item_type: detail.r#type.into(),
                            title: detail.title.into(),
                            overview: detail.overview.into(),
                            year: detail.year.into(),
                            rating: detail.rating.into(),
                            runtime: detail.runtime.into(),
                            background: detail.background.into(),
                            poster: detail.poster.into(),
                            genres: detail.genres.into(),
                        });
                        ui.set_active_screen(11);
                    });
                }
                Ok(None) => {
                    let _ = weak.upgrade_in_event_loop(|ui| {
                        ui.set_status_text("No details found for this item.".into());
                    });
                }
                Err(e) => {
                    let msg = format!("Details error: {e}");
                    let _ = weak.upgrade_in_event_loop(move |ui| ui.set_status_text(msg.into()));
                }
            }
        });
    });

    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_play_activated(move |item_type, id| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        let item_type = item_type.to_string();
        let id = id.to_string();
        tokio::spawn(async move {
            match bridge.load_streams(&item_type, &id).await {
                Ok(streams) => {
                    let first = streams.iter().find(|s| !s.url.is_empty()).cloned();
                    let sl: Vec<StreamData> = streams
                        .into_iter()
                        .map(|s| StreamData {
                            title: s.title.into(),
                            url: s.url.into(),
                            addon_name: s.addon_name.into(),
                            quality: s.quality.into(),
                        })
                        .collect();
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        ui.set_streams(ModelRc::new(VecModel::from(sl)));
                        if let Some(s) = first {
                            ui.set_status_text(format!("Selected stream: {}", s.title).into());
                        } else {
                            ui.set_status_text("Streams loaded (no direct URL found).".into());
                        }
                    });
                }
                Err(e) => {
                    let msg = format!("Stream load failed: {e}");
                    let _ = weak.upgrade_in_event_loop(move |ui| ui.set_status_text(msg.into()));
                }
            }
        });
    });

    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_install_addon(move |url| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        let url = url.to_string();
        tokio::spawn(async move {
            let _ = weak.upgrade_in_event_loop(|ui| ui.set_status_text("Installing addon...".into()));
            match bridge.install_addon(&url).await {
                Ok(name) => {
                    if let Ok(addons) = bridge.list_addons().await {
                        let names: Vec<SharedString> = addons.iter().map(|(n, _, _)| SharedString::from(n.clone())).collect();
                        let urls: Vec<SharedString> = addons.iter().map(|(_, u, _)| SharedString::from(u.clone())).collect();
                        let msg = format!("Installed {}", name);
                        let _ = weak.upgrade_in_event_loop(move |ui| {
                            ui.set_addon_names(ModelRc::new(VecModel::from(names)));
                            ui.set_addon_urls(ModelRc::new(VecModel::from(urls)));
                            ui.set_addon_url_input("".into());
                            ui.set_status_text(msg.into());
                        });
                    }
                }
                Err(e) => {
                    let msg = format!("Addon install failed: {e}");
                    let _ = weak.upgrade_in_event_loop(move |ui| ui.set_status_text(msg.into()));
                }
            }
        });
    });

    let weak = ui.as_weak();
    let bridge_clone = bridge.clone();
    ui.on_remove_addon(move |url| {
        let weak = weak.clone();
        let bridge = bridge_clone.clone();
        let url = url.to_string();
        tokio::spawn(async move {
            if bridge.remove_addon(&url).await.is_ok() {
                if let Ok(addons) = bridge.list_addons().await {
                    let names: Vec<SharedString> = addons.iter().map(|(n, _, _)| SharedString::from(n.clone())).collect();
                    let urls: Vec<SharedString> = addons.iter().map(|(_, u, _)| SharedString::from(u.clone())).collect();
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        ui.set_addon_names(ModelRc::new(VecModel::from(names)));
                        ui.set_addon_urls(ModelRc::new(VecModel::from(urls)));
                        ui.set_status_text("Addon removed.".into());
                    });
                }
            }
        });
    });

    let weak = ui.as_weak();
    ui.on_back_pressed(move || {
        let _ = weak.upgrade_in_event_loop(|ui| ui.set_active_screen(0));
    });

    ui.run()?;
    Ok(())
}

#[cfg(target_os = "android")]
pub fn run_android(app: slint::android::AndroidApp) -> anyhow::Result<()> {
    slint::android::init(app).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(run_app())
}
