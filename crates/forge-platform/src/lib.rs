use anyhow::Result;

pub fn init_logging() {
    #[cfg(target_os = "android")]
    {
        android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = tracing_subscriber::fmt().with_env_filter("info").try_init();
    }
}

pub fn android_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    {
        std::path::PathBuf::from("/data/data/com.forgemedia.forgestream/files")
    }
    #[cfg(not(target_os = "android"))]
    {
        directories::ProjectDirs::from("com", "ForgeMedia", "ForgeStream")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| std::env::current_dir().unwrap().join(".forgestream"))
    }
}

pub fn run() -> Result<()> {
    init_logging();
    Ok(())
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    init_logging();
    log::info!("ForgeStream NativeActivity starting");
    if let Err(e) = forge_ui::app::run_android(app) {
        log::error!("ForgeStream UI failed: {e:?}");
    }
    log::info!("ForgeStream NativeActivity exiting");
}
