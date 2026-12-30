export type ModuleId =
  | 'downloads_inspector'
  | 'link_shield'
  | 'sandbox'
  | 'clipboard_guardian'
  | 'webcam_mic_watch'
  | 'usb_lock'
  | 'anti_ransomware'
  | 'mini_fim'
  | 'mini_firewall'
  | 'security_diagnostic'
  | 'protection_manager';

export type ProtectionLayer = 'entry' | 'peripherals' | 'containment' | 'diagnostic';

export type ModuleState =
  | 'active'
  | 'disabled'
  | 'initializing'
  | 'monitoring'
  | 'protecting'
  | 'attention_required'
  | 'error'
  | 'unavailable';

export type ImplementationStatus =
  | 'implemented'
  | 'partial'
  | 'simulated'
  | 'planned'
  | 'blocked';

export type PrivilegeLevel =
  | 'standard_user'
  | 'elevated_optional'
  | 'elevated_required';

export type SecurityProfile = 'balanced' | 'reinforced' | 'custom';

export type Severity = 'info' | 'low' | 'medium' | 'high' | 'critical';

export interface ModuleDescriptor {
  id: ModuleId;
  name: string;
  description: string;
  layer: ProtectionLayer;
  state: ModuleState;
  implementation_status: ImplementationStatus;
  privilege_level: PrivilegeLevel;
  milestone: number;
  enabled: boolean;
  status_note: string;
  last_error: string | null;
  settings: Record<string, string>;
}

export interface SecurityEvent {
  id: string;
  module_id: ModuleId;
  timestamp: string;
  severity: Severity;
  title: string;
  description: string;
  subject: string | null;
  reliability: number;
  metadata: Record<string, string>;
}

export interface CorrelatedAlert {
  id: string;
  timestamp: string;
  severity: Severity;
  title: string;
  summary: string;
  reason: string;
  recommendation: string;
  subject: string;
  confidence: number;
  source_modules: ModuleId[];
  event_ids: string[];
}

export interface AuditLogEntry {
  id: string;
  timestamp: string;
  action: string;
  actor: string;
  details: string;
}

export interface SystemOverview {
  app_version: string;
  target_platform: string;
  active_profile: SecurityProfile;
  total_modules: number;
  implemented_modules: number;
  enabled_modules: number;
  recent_events_count: number;
  correlated_alerts_count: number;
  modules_summary: ModuleDescriptor[];
  health_score: number | null;
  health_score_note: string;
}

export interface ApiResponse<T> {
  ok: boolean;
  request_id: string;
  data: T | null;
  error: string | null;
}

export type NavSection =
  | 'overview'
  | 'protection'
  | 'activities'
  | 'devices'
  | 'network'
  | 'diagnostic'
  | 'settings';

export interface DownloadScanResult {
  file_path: string;
  file_name: string;
  size_bytes: number;
  sha256: string;
  detected_format: string;
  risk_level: Severity;
  classification: string;
  findings: string[];
  recommendation: string;
  scanned_at: string;
}

export interface QuarantineRecord {
  original_path: string;
  quarantine_path: string;
  sha256: string;
  quarantined_at: string;
}

export interface FimBaselineEntry {
  path: string;
  sha256: string;
  size_bytes: number;
  captured_at: string;
}

export type FimStatus = 'unchanged' | 'modified' | 'added' | 'removed' | 'unreadable';

export interface FimCheckItem {
  path: string;
  status: FimStatus;
  baseline_sha256: string | null;
  current_sha256: string | null;
  note: string;
}

export interface FimReport {
  checked_at: string;
  items: FimCheckItem[];
  changed_count: number;
}

export interface LinkAnalysisResult {
  raw_url: string;
  normalized_host: string;
  scheme: string;
  classification: string;
  risk_level: Severity;
  findings: string[];
  recommendation: string;
  analyzed_at: string;
}

export interface ClipboardFinding {
  kind: string;
  label: string;
  fingerprint: string;
}

export interface ClipboardInspectionResult {
  inspected_at: string;
  has_text: boolean;
  findings: ClipboardFinding[];
  possible_hijack_warning: string | null;
  os_limitation_note: string;
}
