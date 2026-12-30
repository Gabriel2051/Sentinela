use crate::core::types::{AuditLogEntry, CorrelatedAlert, ModuleId, SecurityEvent, SecurityProfile, Severity};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("Erro SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Erro de serialização: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Erro ao preparar diretório de dados: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, DatabaseError> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), DatabaseError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS modules_state (
                module_id TEXT PRIMARY KEY,
                enabled INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY,
                module_id TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                severity TEXT NOT NULL,
                title TEXT NOT NULL,
                description TEXT NOT NULL,
                subject TEXT,
                reliability REAL NOT NULL,
                metadata_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_events_timestamp ON events(timestamp DESC);
            CREATE INDEX IF NOT EXISTS idx_events_module ON events(module_id);

            CREATE TABLE IF NOT EXISTS correlated_alerts (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                severity TEXT NOT NULL,
                title TEXT NOT NULL,
                summary TEXT NOT NULL,
                reason TEXT NOT NULL,
                recommendation TEXT NOT NULL,
                subject TEXT NOT NULL,
                confidence REAL NOT NULL,
                source_modules_json TEXT NOT NULL,
                event_ids_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_alerts_timestamp ON correlated_alerts(timestamp DESC);

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audit_logs (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                action TEXT NOT NULL,
                actor TEXT NOT NULL,
                details TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_audit_timestamp ON audit_logs(timestamp DESC);

            CREATE TABLE IF NOT EXISTS fim_baseline (
                path TEXT PRIMARY KEY,
                sha256 TEXT NOT NULL,
                size_bytes INTEGER NOT NULL,
                captured_at TEXT NOT NULL
            );",
        )?;

        let applied: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = 1",
            [],
            |row| row.get(0),
        )?;
        if applied == 0 {
            self.conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?)",
                params![chrono::Utc::now().to_rfc3339()],
            )?;
        }

        Ok(())
    }

    pub fn save_module_state(&self, id: ModuleId, enabled: bool) -> Result<(), DatabaseError> {
        self.conn.execute(
            "INSERT INTO modules_state (module_id, enabled, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(module_id) DO UPDATE SET
               enabled = excluded.enabled,
               updated_at = excluded.updated_at",
            params![
                id.as_str(),
                if enabled { 1_i64 } else { 0_i64 },
                chrono::Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    pub fn load_modules_state(&self) -> Result<HashMap<ModuleId, bool>, DatabaseError> {
        let mut stmt = self
            .conn
            .prepare("SELECT module_id, enabled FROM modules_state")?;
        let rows = stmt.query_map([], |row| {
            let id_raw: String = row.get(0)?;
            let enabled: i64 = row.get(1)?;
            Ok((id_raw, enabled != 0))
        })?;

        let mut map = HashMap::new();
        for row in rows {
            let (id_raw, enabled) = row?;
            if let Some(id) = ModuleId::parse(&id_raw) {
                map.insert(id, enabled);
            }
        }
        Ok(map)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), DatabaseError> {
        self.conn.execute(
            "INSERT INTO settings (key, value, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET
               value = excluded.value,
               updated_at = excluded.updated_at",
            params![key, value, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, DatabaseError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn get_active_profile(&self) -> Result<SecurityProfile, DatabaseError> {
        match self.get_setting("active_profile")? {
            Some(raw) => Ok(SecurityProfile::parse(&raw).unwrap_or(SecurityProfile::Balanced)),
            None => Ok(SecurityProfile::Balanced),
        }
    }

    pub fn insert_event(&self, event: &SecurityEvent) -> Result<(), DatabaseError> {
        let metadata_json = serde_json::to_string(&event.metadata)?;
        let severity_str = serde_json::to_string(&event.severity)?;
        self.conn.execute(
            "INSERT INTO events (id, module_id, timestamp, severity, title, description, subject, reliability, metadata_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                event.id,
                event.module_id.as_str(),
                event.timestamp,
                severity_str.trim_matches('"'),
                event.title,
                event.description,
                event.subject,
                event.reliability as f64,
                metadata_json
            ],
        )?;
        Ok(())
    }

    pub fn list_events(&self, limit: usize) -> Result<Vec<SecurityEvent>, DatabaseError> {
        let safe_limit = limit.clamp(1, 500) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT id, module_id, timestamp, severity, title, description, subject, reliability, metadata_json
             FROM events ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![safe_limit], |row| {
            let id: String = row.get(0)?;
            let module_raw: String = row.get(1)?;
            let timestamp: String = row.get(2)?;
            let severity_raw: String = row.get(3)?;
            let title: String = row.get(4)?;
            let description: String = row.get(5)?;
            let subject: Option<String> = row.get(6)?;
            let reliability: f64 = row.get(7)?;
            let metadata_json: String = row.get(8)?;
            Ok((
                id,
                module_raw,
                timestamp,
                severity_raw,
                title,
                description,
                subject,
                reliability,
                metadata_json,
            ))
        })?;

        let mut events = Vec::new();
        for row in rows {
            let (id, module_raw, timestamp, severity_raw, title, description, subject, reliability, metadata_json) = row?;
            let Some(module_id) = ModuleId::parse(&module_raw) else {
                continue;
            };
            let severity: Severity = serde_json::from_str(&format!("\"{}\"", severity_raw))
                .unwrap_or(Severity::Info);
            let metadata: HashMap<String, String> =
                serde_json::from_str(&metadata_json).unwrap_or_default();
            events.push(SecurityEvent {
                id,
                module_id,
                timestamp,
                severity,
                title,
                description,
                subject,
                reliability: reliability as f32,
                metadata,
            });
        }
        Ok(events)
    }

    pub fn insert_alert(&self, alert: &CorrelatedAlert) -> Result<(), DatabaseError> {
        let severity_str = serde_json::to_string(&alert.severity)?;
        let source_modules_json = serde_json::to_string(&alert.source_modules)?;
        let event_ids_json = serde_json::to_string(&alert.event_ids)?;
        self.conn.execute(
            "INSERT INTO correlated_alerts (id, timestamp, severity, title, summary, reason, recommendation, subject, confidence, source_modules_json, event_ids_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                alert.id,
                alert.timestamp,
                severity_str.trim_matches('"'),
                alert.title,
                alert.summary,
                alert.reason,
                alert.recommendation,
                alert.subject,
                alert.confidence as f64,
                source_modules_json,
                event_ids_json
            ],
        )?;
        Ok(())
    }

    pub fn list_alerts(&self, limit: usize) -> Result<Vec<CorrelatedAlert>, DatabaseError> {
        let safe_limit = limit.clamp(1, 200) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, severity, title, summary, reason, recommendation, subject, confidence, source_modules_json, event_ids_json
             FROM correlated_alerts ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![safe_limit], |row| {
            let id: String = row.get(0)?;
            let timestamp: String = row.get(1)?;
            let severity_raw: String = row.get(2)?;
            let title: String = row.get(3)?;
            let summary: String = row.get(4)?;
            let reason: String = row.get(5)?;
            let recommendation: String = row.get(6)?;
            let subject: String = row.get(7)?;
            let confidence: f64 = row.get(8)?;
            let source_modules_json: String = row.get(9)?;
            let event_ids_json: String = row.get(10)?;
            Ok((
                id,
                timestamp,
                severity_raw,
                title,
                summary,
                reason,
                recommendation,
                subject,
                confidence,
                source_modules_json,
                event_ids_json,
            ))
        })?;

        let mut alerts = Vec::new();
        for row in rows {
            let (id, timestamp, severity_raw, title, summary, reason, recommendation, subject, confidence, source_modules_json, event_ids_json) = row?;
            let severity: Severity = serde_json::from_str(&format!("\"{}\"", severity_raw))
                .unwrap_or(Severity::Medium);
            let source_modules: Vec<ModuleId> =
                serde_json::from_str(&source_modules_json).unwrap_or_default();
            let event_ids: Vec<String> = serde_json::from_str(&event_ids_json).unwrap_or_default();
            alerts.push(CorrelatedAlert {
                id,
                timestamp,
                severity,
                title,
                summary,
                reason,
                recommendation,
                subject,
                confidence: confidence as f32,
                source_modules,
                event_ids,
            });
        }
        Ok(alerts)
    }

    pub fn insert_audit(&self, entry: &AuditLogEntry) -> Result<(), DatabaseError> {
        self.conn.execute(
            "INSERT INTO audit_logs (id, timestamp, action, actor, details)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![entry.id, entry.timestamp, entry.action, entry.actor, entry.details],
        )?;
        Ok(())
    }

    pub fn list_audit_logs(&self, limit: usize) -> Result<Vec<AuditLogEntry>, DatabaseError> {
        let safe_limit = limit.clamp(1, 500) as i64;
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, action, actor, details
             FROM audit_logs ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![safe_limit], |row| {
            Ok(AuditLogEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                action: row.get(2)?,
                actor: row.get(3)?,
                details: row.get(4)?,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn count_events(&self) -> Result<usize, DatabaseError> {
        let c: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))?;
        Ok(c.max(0) as usize)
    }

    pub fn count_alerts(&self) -> Result<usize, DatabaseError> {
        let c: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM correlated_alerts", [], |row| row.get(0))?;
        Ok(c.max(0) as usize)
    }

    pub fn replace_fim_baseline(
        &self,
        entries: &[crate::modules::fim::FimBaselineEntry],
    ) -> Result<(), DatabaseError> {
        self.conn.execute("DELETE FROM fim_baseline", [])?;
        for e in entries {
            self.conn.execute(
                "INSERT INTO fim_baseline (path, sha256, size_bytes, captured_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![e.path, e.sha256, e.size_bytes as i64, e.captured_at],
            )?;
        }
        Ok(())
    }

    pub fn load_fim_baseline(
        &self,
    ) -> Result<Vec<crate::modules::fim::FimBaselineEntry>, DatabaseError> {
        let mut stmt = self
            .conn
            .prepare("SELECT path, sha256, size_bytes, captured_at FROM fim_baseline ORDER BY path")?;
        let rows = stmt.query_map([], |row| {
            Ok(crate::modules::fim::FimBaselineEntry {
                path: row.get(0)?,
                sha256: row.get(1)?,
                size_bytes: row.get::<_, i64>(2)?.max(0) as u64,
                captured_at: row.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_migrates_and_persists_module_state_and_audit() {
        let db = Database::open_in_memory().expect("open in memory");
        db.save_module_state(ModuleId::ProtectionManager, true)
            .expect("save state");
        let states = db.load_modules_state().expect("load states");
        assert_eq!(states.get(&ModuleId::ProtectionManager), Some(&true));

        let audit = AuditLogEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            action: "app_started".to_string(),
            actor: "system".to_string(),
            details: "Inicialização concluída".to_string(),
        };
        db.insert_audit(&audit).expect("insert audit");
        let logs = db.list_audit_logs(10).expect("list audit");
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].action, "app_started");
    }
}
