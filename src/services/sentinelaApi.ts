import { invoke } from '@tauri-apps/api/core';
import type {
  ApiResponse,
  AuditLogEntry,
  ClipboardInspectionResult,
  CorrelatedAlert,
  DownloadScanResult,
  FimBaselineEntry,
  FimReport,
  LinkAnalysisResult,
  ModuleDescriptor,
  QuarantineRecord,
  SecurityEvent,
  SecurityProfile,
  SystemOverview,
} from '@/types/sentinela';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function runtimeUnavailableResponse<T>(): ApiResponse<T> {
  return {
    ok: false,
    request_id: 'no-tauri-runtime',
    data: null,
    error:
      'O núcleo Rust do Sentinela não está conectado neste ambiente. Execute o aplicativo desktop via Tauri para usar o banco local e o controle de módulos.',
  };
}

async function callCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<ApiResponse<T>> {
  if (!isTauriRuntime()) {
    return runtimeUnavailableResponse<T>();
  }
  try {
    return await invoke<ApiResponse<T>>(command, args);
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    return {
      ok: false,
      request_id: 'ipc-error',
      data: null,
      error: `Falha de comunicação com o núcleo: ${message}`,
    };
  }
}

export const sentinelaApi = {
  getOverview: () => callCommand<SystemOverview>('get_overview'),
  listModules: () => callCommand<ModuleDescriptor[]>('list_modules'),
  setModuleEnabled: (moduleId: string, enabled: boolean) =>
    callCommand<ModuleDescriptor>('set_module_enabled', {
      moduleId,
      enabled,
    }),
  setSecurityProfile: (profile: SecurityProfile) =>
    callCommand<SecurityProfile>('set_security_profile', { profile }),
  listEvents: (limit = 50) => callCommand<SecurityEvent[]>('list_events', { limit }),
  listCorrelatedAlerts: (limit = 50) =>
    callCommand<CorrelatedAlert[]>('list_correlated_alerts', { limit }),
  listAuditLogs: (limit = 100) =>
    callCommand<AuditLogEntry[]>('list_audit_logs', { limit }),
  getSetting: (key: string) => callCommand<string | null>('get_setting', { key }),
  setSetting: (key: string, value: string) =>
    callCommand<boolean>('set_setting', { key, value }),
  scanDownloadFile: (filePath: string) =>
    callCommand<DownloadScanResult>('scan_download_file', { filePath }),
  quarantineDownloadFile: (filePath: string) =>
    callCommand<QuarantineRecord>('quarantine_download_file', { filePath }),
  captureFimBaseline: () =>
    callCommand<FimBaselineEntry[]>('capture_fim_baseline'),
  checkFimIntegrity: () => callCommand<FimReport>('check_fim_integrity'),
  analyzeLinkUrl: (rawUrl: string) =>
    callCommand<LinkAnalysisResult>('analyze_link_url', { rawUrl }),
  inspectClipboard: () =>
    callCommand<ClipboardInspectionResult>('inspect_clipboard'),
  clearClipboard: () => callCommand<boolean>('clear_clipboard'),
};
