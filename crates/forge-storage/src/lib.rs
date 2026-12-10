use anyhow::{Context, Result};
use forge_addon::manifest::{InstalledAddon, Manifest};
use forge_metadata::MetaPreview;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path.as_ref())?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS addons (
                transport_url TEXT PRIMARY KEY,
                manifest_json TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                sort_order INTEGER NOT NULL DEFAULT 0,
                installed_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS library (
                item_id TEXT NOT NULL,
                item_type TEXT NOT NULL,
                name TEXT NOT NULL,
                poster TEXT,
                background TEXT,
                data_json TEXT NOT NULL,
                added_at TEXT NOT NULL,
                PRIMARY KEY(item_id, item_type)
            );
            CREATE TABLE IF NOT EXISTS watch_history (
                item_id TEXT NOT NULL,
                item_type TEXT NOT NULL,
                video_id TEXT,
                position_seconds INTEGER NOT NULL DEFAULT 0,
                duration_seconds INTEGER NOT NULL DEFAULT 0,
                watched INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL,
                PRIMARY KEY(item_id, item_type, video_id)
            );
            CREATE TABLE IF NOT EXISTS settings_kv (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_history_updated ON watch_history(updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_library_added ON library(added_at DESC);
            "#,
        )?;
        Ok(())
    }

    pub fn list_addons(&self) -> Result<Vec<InstalledAddon>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT transport_url, manifest_json, enabled, sort_order, installed_at FROM addons ORDER BY sort_order ASC, installed_at ASC")?;
        let rows = stmt.query_map([], |row| {
            let manifest_json: String = row.get(1)?;
            let manifest: Manifest = serde_json::from_str(&manifest_json).unwrap_or_default();
            Ok(InstalledAddon {
                transport_url: row.get(0)?,
                manifest,
                enabled: row.get::<_, i64>(2)? != 0,
                order: row.get(3)?,
                installed_at: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn upsert_addon(&self, addon: &InstalledAddon) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let manifest_json = serde_json::to_string(&addon.manifest)?;
        conn.execute(
            "INSERT INTO addons(transport_url, manifest_json, enabled, sort_order, installed_at)
             VALUES(?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(transport_url) DO UPDATE SET manifest_json=excluded.manifest_json, enabled=excluded.enabled, sort_order=excluded.sort_order",
            params![addon.transport_url, manifest_json, if addon.enabled {1} else {0}, addon.order, addon.installed_at],
        )?;
        Ok(())
    }

    pub fn remove_addon(&self, transport_url: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM addons WHERE transport_url = ?1", params![transport_url])?;
        Ok(())
    }

    pub fn set_addon_enabled(&self, transport_url: &str, enabled: bool) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE addons SET enabled=?2 WHERE transport_url=?1", params![transport_url, if enabled {1} else {0}])?;
        Ok(())
    }

    pub fn save_library_item(&self, item: &MetaPreview) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let data_json = serde_json::to_string(item)?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO library(item_id,item_type,name,poster,background,data_json,added_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(item_id,item_type) DO UPDATE SET name=excluded.name, poster=excluded.poster, background=excluded.background, data_json=excluded.data_json",
            params![item.id, item.r#type, item.name, item.poster, item.background, data_json, now],
        )?;
        Ok(())
    }

    pub fn remove_library_item(&self, item_id: &str, item_type: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM library WHERE item_id=?1 AND item_type=?2", params![item_id, item_type])?;
        Ok(())
    }

    pub fn list_library(&self) -> Result<Vec<MetaPreview>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT data_json FROM library ORDER BY added_at DESC LIMIT 200")?;
        let rows = stmt.query_map([], |row| {
            let data_json: String = row.get(0)?;
            let item: MetaPreview = serde_json::from_str(&data_json).unwrap_or_default();
            Ok(item)
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn set_progress(&self, item_id: &str, item_type: &str, video_id: Option<&str>, position: i64, duration: i64, watched: bool) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO watch_history(item_id,item_type,video_id,position_seconds,duration_seconds,watched,updated_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(item_id,item_type,video_id) DO UPDATE SET position_seconds=excluded.position_seconds, duration_seconds=excluded.duration_seconds, watched=excluded.watched, updated_at=excluded.updated_at",
            params![item_id, item_type, video_id.unwrap_or(""), position, duration, if watched {1} else {0}, now],
        )?;
        Ok(())
    }

    pub fn get_progress(&self, item_id: &str, item_type: &str, video_id: Option<&str>) -> Result<Option<(i64,i64,bool)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT position_seconds,duration_seconds,watched FROM watch_history WHERE item_id=?1 AND item_type=?2 AND video_id=?3")?;
        let row = stmt.query_row(params![item_id, item_type, video_id.unwrap_or("")], |row| {
            Ok((row.get::<_,i64>(0)?, row.get::<_,i64>(1)?, row.get::<_,i64>(2)? != 0))
        }).optional()?;
        Ok(row)
    }

    pub fn list_continue_watching(&self) -> Result<Vec<(String,String,String,i64,i64)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT item_id,item_type,video_id,position_seconds,duration_seconds FROM watch_history WHERE watched=0 AND position_seconds > 30 ORDER BY updated_at DESC LIMIT 30")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn clear_history(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM watch_history", [])?;
        Ok(())
    }

    pub fn clear_cache_tables(&self) -> Result<()> {
        // image cache is file-based; DB cache placeholder for future.
        Ok(())
    }
}
