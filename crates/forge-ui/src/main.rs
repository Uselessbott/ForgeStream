#[cfg(not(target_os = "android"))]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    forge_ui::app::run_app().await
}

#[cfg(target_os = "android")]
fn main() {}
