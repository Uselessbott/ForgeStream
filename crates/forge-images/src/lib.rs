use anyhow::Result;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::fs;

#[derive(Clone)]
pub struct ImageCache {
    dir: PathBuf,
    client: reqwest::Client,
    max_bytes: u64,
}

impl ImageCache {
    pub fn new(dir: PathBuf, client: reqwest::Client, max_bytes: u64) -> Self {
        Self { dir, client, max_bytes }
    }

    pub async fn ensure_dir(&self) -> Result<()> {
        fs::create_dir_all(&self.dir).await?;
        Ok(())
    }

    fn key_for(url: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(url.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn path_for(&self, url: &str) -> PathBuf {
        self.dir.join(format!("{}.img", Self::key_for(url)))
    }

    pub async fn get_or_fetch(&self, url: &str) -> Result<PathBuf> {
        self.ensure_dir().await?;
        let path = self.path_for(url);
        if path.exists() {
            return Ok(path);
        }
        let resp = self.client.get(url).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("image fetch failed: {}", resp.status());
        }
        let bytes = resp.bytes().await?;
        if (bytes.len() as u64) > self.max_bytes {
            anyhow::bail!("image too large");
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, &bytes).await?;
        fs::rename(&tmp, &path).await?;
        self.prune_if_needed().await.ok();
        Ok(path)
    }

    async fn prune_if_needed(&self) -> Result<()> {
        let mut entries = fs::read_dir(&self.dir).await?;
        let mut items: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
        let mut total: u64 = 0;
        while let Some(e) = entries.next_entry().await? {
            let meta = e.metadata().await?;
            if meta.is_file() {
                let modified = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                total += meta.len();
                items.push((e.path(), meta.len(), modified));
            }
        }
        if total <= self.max_bytes { return Ok(()); }
        items.sort_by_key(|(_,_,m)| *m);
        for (p, len, _) in items {
            if total <= self.max_bytes { break; }
            let _ = fs::remove_file(&p).await;
            total = total.saturating_sub(len);
        }
        Ok(())
    }

    pub async fn clear(&self) -> Result<()> {
        if self.dir.exists() {
            let mut entries = fs::read_dir(&self.dir).await?;
            while let Some(e) = entries.next_entry().await? {
                if e.path().is_file() { let _ = fs::remove_file(e.path()).await; }
            }
        }
        Ok(())
    }

    pub fn dir(&self) -> &Path { &self.dir }
}
