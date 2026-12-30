use crate::core::intelligence::SentinelaIntelligence;
use crate::core::registry::ModuleRegistry;
use crate::core::types::{
    AuditLogEntry, CorrelatedAlert, ImplementationStatus, ModuleId, SecurityEvent, SecurityProfile,
    SystemOverview,
};
use crate::database::Database;
use crate::integrations::windows::target_platform_label;
use crate::modules::clipboard::SensitiveKind;
use crate::modules::initial_module_catalog;
use crate::security::redact_sensitive;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Database>,
    pub registry: Mutex<ModuleRegistry>,
    pub intelligence: Mutex<SentinelaIntelligence>,
    pub quarantine_dir: PathBuf,
    pub last_clipboard_fp: Mutex<Option<(SensitiveKind, String)>>,
}

impl AppState {
    pub fn initialize(db_path: &Path) -> Result<Self, String> {
        let db = Database::open(db_path).map_err(|e| format!("Falha ao abrir banco de dados: {e}"))?;
        let mut registry = ModuleRegistry::new(initial_module_catalog());

        if let Ok(saved_states) = db.load_modules_state() {
            for (id, enabled) in saved_states {
                registry.restore_state(id, enabled);
            }
        }

        if let Ok(profile) = db.get_active_profile() {
            registry.set_profile(profile);
        }

        let _ = db.insert_audit(&AuditLogEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            action: "app_started".to_string(),
            actor: "system".to_string(),
            details: "Sentinela Core inicializado em modo usuário comum.".to_string(),
        });

        let quarantine_dir = db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join("quarantine"))
            .unwrap_or_else(|| PathBuf::from("quarantine"));

        Ok(Self {
            db: Mutex::new(db),
            registry: Mutex::new(registry),
            intelligence: Mutex::new(SentinelaIntelligence::new(200)),
            quarantine_dir,
            last_clipboard_fp: Mutex::new(None),
        })
    }

    /// Registra um evento no SQLite e submete ao motor Sentinela Intelligence.
    pub fn record_event(&self, event: SecurityEvent) -> Option<CorrelatedAlert> {
        let alert = self
            .intelligence
            .lock()
            .ok()
            .and_then(|mut engine| engine.ingest(event.clone()));

        if let Ok(db) = self.db.lock() {
            let _ = db.insert_event(&event);
            if let Some(ref a) = alert {
                let _ = db.insert_alert(a);
            }
        }
        alert
    }

    pub fn build_overview(&self) -> Result<SystemOverview, String> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| "Falha ao acessar registro de módulos.".to_string())?;
        let db = self
            .db
            .lock()
            .map_err(|_| "Falha ao acessar banco de dados.".to_string())?;

        let modules = registry.list();
        let total_modules = modules.len();
        let implemented_modules = modules
            .iter()
            .filter(|m| m.implementation_status == ImplementationStatus::Implemented)
            .count();
        let enabled_modules = modules.iter().filter(|m| m.enabled).count();
        let recent_events_count = db.count_events().unwrap_or(0);
        let correlated_alerts_count = db.count_alerts().unwrap_or(0);

        Ok(SystemOverview {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            target_platform: target_platform_label().to_string(),
            active_profile: registry.active_profile(),
            total_modules,
            implemented_modules,
            enabled_modules,
            recent_events_count,
            correlated_alerts_count,
            modules_summary: modules,
            // Regra de transparência: não inventar nota de saúde antes do módulo Diagnóstico existir.
            health_score: None,
            health_score_note: "A nota de saúde será calculada quando o módulo Diagnóstico de Segurança (Marco 3) for implementado.".to_string(),
        })
    }

    pub fn log_audit(&self, action: &str, actor: &str, details: &str) {
        if let Ok(db) = self.db.lock() {
            let entry = AuditLogEntry {
                id: uuid::Uuid::new_v4().to_string(),
                timestamp: chrono::Utc::now().to_rfc3339(),
                action: redact_sensitive(action),
                actor: redact_sensitive(actor),
                details: redact_sensitive(details),
            };
            let _ = db.insert_audit(&entry);
        }
    }

    pub fn toggle_module(&self, raw_id: &str, enabled: bool) -> Result<crate::core::types::ModuleDescriptor, String> {
        let id = ModuleId::parse(raw_id)
            .ok_or_else(|| format!("Identificador de módulo inválido: {raw_id}"))?;

        let updated = {
            let mut registry = self
                .registry
                .lock()
                .map_err(|_| "Falha ao acessar registro de módulos.".to_string())?;
            registry.set_enabled(id, enabled).map_err(|e| e.to_string())?
        };

        if let Ok(db) = self.db.lock() {
            let _ = db.save_module_state(id, enabled);
            let _ = db.set_setting("active_profile", SecurityProfile::Custom.as_str());
        }

        self.log_audit(
            if enabled { "module_enabled" } else { "module_disabled" },
            "user",
            &format!("Módulo {} alterado para {}", id.as_str(), if enabled { "ativo" } else { "desativado" }),
        );

        Ok(updated)
    }
}
