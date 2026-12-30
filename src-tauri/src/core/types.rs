use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Identificadores únicos dos 11 módulos definidos na especificação do Sentinela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    DownloadsInspector,
    LinkShield,
    Sandbox,
    ClipboardGuardian,
    WebcamMicWatch,
    UsbLock,
    AntiRansomware,
    MiniFim,
    MiniFirewall,
    SecurityDiagnostic,
    ProtectionManager,
}

impl ModuleId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DownloadsInspector => "downloads_inspector",
            Self::LinkShield => "link_shield",
            Self::Sandbox => "sandbox",
            Self::ClipboardGuardian => "clipboard_guardian",
            Self::WebcamMicWatch => "webcam_mic_watch",
            Self::UsbLock => "usb_lock",
            Self::AntiRansomware => "anti_ransomware",
            Self::MiniFim => "mini_fim",
            Self::MiniFirewall => "mini_firewall",
            Self::SecurityDiagnostic => "security_diagnostic",
            Self::ProtectionManager => "protection_manager",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "downloads_inspector" => Some(Self::DownloadsInspector),
            "link_shield" => Some(Self::LinkShield),
            "sandbox" => Some(Self::Sandbox),
            "clipboard_guardian" => Some(Self::ClipboardGuardian),
            "webcam_mic_watch" => Some(Self::WebcamMicWatch),
            "usb_lock" => Some(Self::UsbLock),
            "anti_ransomware" => Some(Self::AntiRansomware),
            "mini_fim" => Some(Self::MiniFim),
            "mini_firewall" => Some(Self::MiniFirewall),
            "security_diagnostic" => Some(Self::SecurityDiagnostic),
            "protection_manager" => Some(Self::ProtectionManager),
            _ => None,
        }
    }
}

/// Camada arquitetural do módulo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectionLayer {
    Entry,
    Peripherals,
    Containment,
    Diagnostic,
}

/// Estado operacional do módulo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleState {
    Active,
    Disabled,
    Initializing,
    Monitoring,
    Protecting,
    AttentionRequired,
    Error,
    Unavailable,
}

/// Estado real de implementação — regra fundamental de transparência do Sentinela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImplementationStatus {
    Implemented,
    Partial,
    Simulated,
    Planned,
    Blocked,
}

/// Nível de privilégio exigido para operação completa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivilegeLevel {
    StandardUser,
    ElevatedOptional,
    ElevatedRequired,
}

/// Perfis de proteção do Gerenciador de Proteções.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityProfile {
    Balanced,
    Reinforced,
    Custom,
}

impl SecurityProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::Reinforced => "reinforced",
            Self::Custom => "custom",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "balanced" => Some(Self::Balanced),
            "reinforced" => Some(Self::Reinforced),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

/// Gravidade de um evento ou alerta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn weight(self) -> u8 {
        match self {
            Self::Info => 5,
            Self::Low => 15,
            Self::Medium => 30,
            Self::High => 55,
            Self::Critical => 80,
        }
    }
}

/// Metadados completos de um módulo enviados à interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDescriptor {
    pub id: ModuleId,
    pub name: String,
    pub description: String,
    pub layer: ProtectionLayer,
    pub state: ModuleState,
    pub implementation_status: ImplementationStatus,
    pub privilege_level: PrivilegeLevel,
    pub milestone: u8,
    pub enabled: bool,
    pub status_note: String,
    pub last_error: Option<String>,
    pub settings: HashMap<String, String>,
}

/// Evento estruturado emitido por um módulo para o Sentinela Intelligence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    pub id: String,
    pub module_id: ModuleId,
    pub timestamp: String,
    pub severity: Severity,
    pub title: String,
    pub description: String,
    /// Entidade principal para correlação (ex.: nome do processo, caminho ou domínio).
    pub subject: Option<String>,
    /// Confiabilidade da evidência entre 0.0 e 1.0.
    pub reliability: f32,
    pub metadata: HashMap<String, String>,
}

/// Alerta consolidado gerado pelo Sentinela Intelligence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelatedAlert {
    pub id: String,
    pub timestamp: String,
    pub severity: Severity,
    pub title: String,
    pub summary: String,
    pub reason: String,
    pub recommendation: String,
    pub subject: String,
    /// Pontuação de confiança agregada (0.0 a 1.0).
    pub confidence: f32,
    pub source_modules: Vec<ModuleId>,
    pub event_ids: Vec<String>,
}

/// Registro de auditoria local (sem dados sensíveis).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: String,
    pub timestamp: String,
    pub action: String,
    pub actor: String,
    pub details: String,
}

/// Visão geral consolidada para o Dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOverview {
    pub app_version: String,
    pub target_platform: String,
    pub active_profile: SecurityProfile,
    pub total_modules: usize,
    pub implemented_modules: usize,
    pub enabled_modules: usize,
    pub recent_events_count: usize,
    pub correlated_alerts_count: usize,
    pub modules_summary: Vec<ModuleDescriptor>,
    pub health_score: Option<u8>,
    pub health_score_note: String,
}

/// Resposta padronizada de IPC com identificador de requisição.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub ok: bool,
    pub request_id: String,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            ok: true,
            request_id: uuid::Uuid::new_v4().to_string(),
            data: Some(data),
            error: None,
        }
    }

    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            request_id: uuid::Uuid::new_v4().to_string(),
            data: None,
            error: Some(message.into()),
        }
    }
}
