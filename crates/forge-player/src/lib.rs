use anyhow::{anyhow, Result};
use forge_metadata::Stream;
use serde::{Deserialize, Serialize};
use std::process::{Child, Command};
use tracing::info;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PlaybackState {
    pub position_seconds: f64,
    pub duration_seconds: f64,
    pub paused: bool,
    pub volume: f32,
    pub speed: f32,
}

pub trait PlayerBackend: Send + Sync {
    fn name(&self) -> &'static str;
    fn play(&mut self, stream: &Stream) -> Result<()>;
    fn stop(&mut self) -> Result<()>;
    fn is_available(&self) -> bool;
}

/// Desktop/dev fallback player using external `mpv` when available.
/// On Android TV this will be replaced by an Android Media3 bridge.
pub struct ExternalMpvPlayer {
    child: Option<Child>,
}

impl ExternalMpvPlayer {
    pub fn new() -> Self { Self { child: None } }
}

impl Default for ExternalMpvPlayer {
    fn default() -> Self { Self::new() }
}

impl PlayerBackend for ExternalMpvPlayer {
    fn name(&self) -> &'static str { "external-mpv" }

    fn play(&mut self, stream: &Stream) -> Result<()> {
        let url = stream.url.clone().or(stream.external_url.clone()).ok_or_else(|| anyhow!("stream has no playable URL"))?;
        self.stop().ok();
        info!("launching mpv for stream");
        let child = Command::new("mpv")
            .arg("--force-window=yes")
            .arg("--hwdec=auto-safe")
            .arg(&url)
            .spawn()
            .map_err(|e| anyhow!("failed to launch mpv: {e}. On Android TV use the Media3 bridge backend."))?;
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        Ok(())
    }

    fn is_available(&self) -> bool {
        Command::new("mpv").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
    }
}

/// Android playback bridge contract. The Kotlin side exposes these intents/actions.
/// Implemented in android/app Media3Bridge.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AndroidPlaybackRequest {
    pub url: String,
    pub title: String,
    pub subtitle_urls: Vec<String>,
    pub start_position_ms: i64,
    pub headers: std::collections::BTreeMap<String, String>,
}

pub fn select_playable_stream(streams: &[Stream]) -> Option<&Stream> {
    streams.iter().find(|s| s.url.is_some() || s.external_url.is_some() || s.yt_id.is_some())
}
