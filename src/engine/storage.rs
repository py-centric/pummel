use crate::engine::PummelError;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Saved scenario configuration snapshot persisted in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfigSnapshot {
    pub id: String,
    pub name: String,
    pub format: String,
    pub content: String,
    pub created_at: String,
}

/// Completed load test run summary and serialized telemetry stored in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoredSession {
    pub id: String,
    pub scenario_name: String,
    pub started_at: String,
    pub duration_sec: u64,
    pub total_requests: u64,
    pub total_failures: u64,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub telemetry_json: String,
}

/// Persisted latency heatmap bucket snapshot for historical comparisons.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoredHeatmap {
    pub id: String,
    pub label: String,
    pub recorded_at: String,
    pub buckets_json: String,
}

/// Thread-safe SQLite store for Pummel snapshots, sessions, and heatmaps.
pub struct PummelStore {
    conn: Mutex<Connection>,
}

impl PummelStore {
    /// Opens (or creates) a SQLite database at `path` and initializes the schema.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Io` or `PummelError::Internal` if initialization fails.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, PummelError> {
        if let Some(parent) = path.as_ref().parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| PummelError::Io {
                source: e,
                context: format!("Failed to create store directory '{}'", parent.display()),
            })?;
        }
        let conn = Connection::open(path).map_err(|e| PummelError::Internal(e.to_string()))?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    /// Opens an in-memory SQLite store suitable for tests or ephemeral sessions.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` if SQLite initialization fails.
    pub fn open_in_memory() -> Result<Self, PummelError> {
        let conn =
            Connection::open_in_memory().map_err(|e| PummelError::Internal(e.to_string()))?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    /// Default local database path (`~/.local/share/pummel/pummel.db`).
    #[must_use]
    pub fn default_db_path() -> PathBuf {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join("pummel").join("pummel.db");
        }
        if let Ok(home) = std::env::var("HOME")
            && !home.is_empty()
        {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("pummel")
                .join("pummel.db");
        }
        PathBuf::from(".pummel").join("pummel.db")
    }

    fn init_schema(&self) -> Result<(), PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS snapshots (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                format TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS scheduled_tests (
                id TEXT PRIMARY KEY,
                payload_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS webhooks (
                id TEXT PRIMARY KEY,
                payload_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS webhook_deliveries (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                payload_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS recorded_sessions (
                id TEXT PRIMARY KEY,
                scenario_name TEXT NOT NULL,
                started_at TEXT NOT NULL,
                duration_sec INTEGER NOT NULL,
                total_requests INTEGER NOT NULL,
                total_failures INTEGER NOT NULL,
                avg_ms REAL NOT NULL,
                p95_ms REAL NOT NULL,
                p99_ms REAL NOT NULL,
                telemetry_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS run_heatmaps (
                id TEXT PRIMARY KEY,
                label TEXT NOT NULL,
                recorded_at TEXT NOT NULL,
                buckets_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                payload_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS workspace_sessions (
                id TEXT PRIMARY KEY,
                payload_json TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| PummelError::Internal(format!("SQLite schema init failed: {e}")))?;
        Ok(())
    }

    /// Saves or updates a configuration snapshot.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn save_snapshot(&self, snap: &ConfigSnapshot) -> Result<(), PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT OR REPLACE INTO snapshots (id, name, format, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![snap.id, snap.name, snap.format, snap.content, snap.created_at],
        )
        .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Lists all configuration snapshots ordered newest first.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn list_snapshots(&self) -> Result<Vec<ConfigSnapshot>, PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn
            .prepare("SELECT id, name, format, content, created_at FROM snapshots ORDER BY created_at DESC")
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(ConfigSnapshot {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    format: row.get(2)?,
                    content: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| PummelError::Internal(e.to_string()))?);
        }
        Ok(out)
    }

    /// Deletes a snapshot by ID.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn delete_snapshot(&self, id: &str) -> Result<bool, PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let changed = conn
            .execute("DELETE FROM snapshots WHERE id = ?1", params![id])
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(changed > 0)
    }

    /// Saves a JSON-serialized entity into a key-value table (`scheduled_tests` or `webhooks`).
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database or serialization error.
    pub fn upsert_json<T: Serialize>(
        &self,
        table: &str,
        id: &str,
        value: &T,
    ) -> Result<(), PummelError> {
        let sql = match table {
            "scheduled_tests" => {
                "INSERT OR REPLACE INTO scheduled_tests (id, payload_json) VALUES (?1, ?2)"
            }
            "webhooks" => "INSERT OR REPLACE INTO webhooks (id, payload_json) VALUES (?1, ?2)",
            "projects" => "INSERT OR REPLACE INTO projects (id, payload_json) VALUES (?1, ?2)",
            "workspace_sessions" => {
                "INSERT OR REPLACE INTO workspace_sessions (id, payload_json) VALUES (?1, ?2)"
            }
            _ => {
                return Err(PummelError::Validation {
                    field: "table".to_string(),
                    reason: format!("Unsupported storage table '{table}'"),
                });
            }
        };
        let payload = serde_json::to_string(value)?;
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(sql, params![id, payload])
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Loads all JSON entities from `scheduled_tests`, `webhooks`, `projects`, or `workspace_sessions`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` or `PummelError::Serde` on failure.
    pub fn list_json<T: for<'de> Deserialize<'de>>(
        &self,
        table: &str,
    ) -> Result<Vec<T>, PummelError> {
        let sql = match table {
            "scheduled_tests" => "SELECT payload_json FROM scheduled_tests",
            "webhooks" => "SELECT payload_json FROM webhooks",
            "projects" => "SELECT payload_json FROM projects",
            "workspace_sessions" => "SELECT payload_json FROM workspace_sessions",
            _ => {
                return Err(PummelError::Validation {
                    field: "table".to_string(),
                    reason: format!("Unsupported storage table '{table}'"),
                });
            }
        };
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let mut items = Vec::new();
        for row in rows {
            let raw = row.map_err(|e| PummelError::Internal(e.to_string()))?;
            items.push(serde_json::from_str(&raw)?);
        }
        Ok(items)
    }

    /// Deletes a record by ID from `scheduled_tests`, `webhooks`, `projects`, or `workspace_sessions`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on failure.
    pub fn delete_json(&self, table: &str, id: &str) -> Result<bool, PummelError> {
        let sql = match table {
            "scheduled_tests" => "DELETE FROM scheduled_tests WHERE id = ?1",
            "webhooks" => "DELETE FROM webhooks WHERE id = ?1",
            "projects" => "DELETE FROM projects WHERE id = ?1",
            "workspace_sessions" => "DELETE FROM workspace_sessions WHERE id = ?1",
            _ => {
                return Err(PummelError::Validation {
                    field: "table".to_string(),
                    reason: format!("Unsupported storage table '{table}'"),
                });
            }
        };
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let changed = conn
            .execute(sql, params![id])
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(changed > 0)
    }

    /// Records a webhook delivery audit entry.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn save_webhook_delivery<T: Serialize>(
        &self,
        id: &str,
        created_at: &str,
        record: &T,
    ) -> Result<(), PummelError> {
        let payload = serde_json::to_string(record)?;
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT OR REPLACE INTO webhook_deliveries (id, created_at, payload_json) VALUES (?1, ?2, ?3)",
            params![id, created_at, payload],
        )
        .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Lists recent webhook deliveries (capped at `limit`).
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` or `PummelError::Serde` on failure.
    pub fn list_webhook_deliveries<T: for<'de> Deserialize<'de>>(
        &self,
        limit: usize,
    ) -> Result<Vec<T>, PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn
            .prepare(
                "SELECT payload_json FROM webhook_deliveries ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |row| row.get::<_, String>(0))
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let raw = row.map_err(|e| PummelError::Internal(e.to_string()))?;
            out.push(serde_json::from_str(&raw)?);
        }
        Ok(out)
    }

    /// Saves a completed test session for replay and post-run analysis.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn save_session(&self, session: &StoredSession) -> Result<(), PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT OR REPLACE INTO recorded_sessions
             (id, scenario_name, started_at, duration_sec, total_requests, total_failures, avg_ms, p95_ms, p99_ms, telemetry_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                session.id,
                session.scenario_name,
                session.started_at,
                session.duration_sec as i64,
                session.total_requests as i64,
                session.total_failures as i64,
                session.avg_ms,
                session.p95_ms,
                session.p99_ms,
                session.telemetry_json,
            ],
        )
        .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Lists recorded sessions ordered newest first.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn list_sessions(&self, limit: usize) -> Result<Vec<StoredSession>, PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn
            .prepare(
                "SELECT id, scenario_name, started_at, duration_sec, total_requests, total_failures, avg_ms, p95_ms, p99_ms, telemetry_json
                 FROM recorded_sessions ORDER BY started_at DESC LIMIT ?1",
            )
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |row| {
                Ok(StoredSession {
                    id: row.get(0)?,
                    scenario_name: row.get(1)?,
                    started_at: row.get(2)?,
                    duration_sec: row.get::<_, i64>(3)?.max(0) as u64,
                    total_requests: row.get::<_, i64>(4)?.max(0) as u64,
                    total_failures: row.get::<_, i64>(5)?.max(0) as u64,
                    avg_ms: row.get(6)?,
                    p95_ms: row.get(7)?,
                    p99_ms: row.get(8)?,
                    telemetry_json: row.get(9)?,
                })
            })
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| PummelError::Internal(e.to_string()))?);
        }
        Ok(out)
    }

    /// Saves a latency heatmap snapshot.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn save_heatmap(&self, heatmap: &StoredHeatmap) -> Result<(), PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT OR REPLACE INTO run_heatmaps (id, label, recorded_at, buckets_json) VALUES (?1, ?2, ?3, ?4)",
            params![heatmap.id, heatmap.label, heatmap.recorded_at, heatmap.buckets_json],
        )
        .map_err(|e| PummelError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Lists recorded latency heatmaps ordered newest first.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Internal` on database error.
    pub fn list_heatmaps(&self, limit: usize) -> Result<Vec<StoredHeatmap>, PummelError> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn
            .prepare("SELECT id, label, recorded_at, buckets_json FROM run_heatmaps ORDER BY recorded_at DESC LIMIT ?1")
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |row| {
                Ok(StoredHeatmap {
                    id: row.get(0)?,
                    label: row.get(1)?,
                    recorded_at: row.get(2)?,
                    buckets_json: row.get(3)?,
                })
            })
            .map_err(|e| PummelError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| PummelError::Internal(e.to_string()))?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_crud() {
        let store = PummelStore::open_in_memory().expect("in-memory store");
        let snap = ConfigSnapshot {
            id: "snap-1".to_string(),
            name: "Baseline".to_string(),
            format: "yaml".to_string(),
            content: "execution: []".to_string(),
            created_at: "2026-11-23T00:00:00Z".to_string(),
        };
        store.save_snapshot(&snap).unwrap();
        let list = store.list_snapshots().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], snap);

        assert!(store.delete_snapshot("snap-1").unwrap());
        assert!(store.list_snapshots().unwrap().is_empty());
    }

    #[test]
    fn test_sessions_and_heatmaps() {
        let store = PummelStore::open_in_memory().expect("in-memory store");
        let session = StoredSession {
            id: "sess-1".to_string(),
            scenario_name: "smoke".to_string(),
            started_at: "2026-11-23T01:00:00Z".to_string(),
            duration_sec: 30,
            total_requests: 1500,
            total_failures: 2,
            avg_ms: 14.5,
            p95_ms: 42.0,
            p99_ms: 88.2,
            telemetry_json: "[]".to_string(),
        };
        store.save_session(&session).unwrap();
        assert_eq!(store.list_sessions(10).unwrap().len(), 1);

        let heatmap = StoredHeatmap {
            id: "hm-1".to_string(),
            label: "smoke".to_string(),
            recorded_at: "2026-11-23T01:00:30Z".to_string(),
            buckets_json: "[[1,2,3]]".to_string(),
        };
        store.save_heatmap(&heatmap).unwrap();
        assert_eq!(store.list_heatmaps(10).unwrap().len(), 1);
    }
}
