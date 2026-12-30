use crate::core::types::{
    ApiResponse, AuditLogEntry, CorrelatedAlert, ModuleDescriptor, SecurityEvent, SecurityProfile,
    SystemOverview,
};
use crate::security::is_allowed_setting_key;
use crate::services::AppState;
use tauri::State;

#[tauri::command]
pub fn get_overview(state: State<'_, AppState>) -> ApiResponse<SystemOverview> {
    match state.build_overview() {
        Ok(overview) => ApiResponse::success(overview),
        Err(err) => ApiResponse::failure(err),
    }
}

#[tauri::command]
pub fn list_modules(state: State<'_, AppState>) -> ApiResponse<Vec<ModuleDescriptor>> {
    match state.registry.lock() {
        Ok(registry) => ApiResponse::success(registry.list()),
        Err(_) => ApiResponse::failure("Falha ao acessar o registro de módulos."),
    }
}

#[tauri::command]
pub fn set_module_enabled(
    state: State<'_, AppState>,
    module_id: String,
    enabled: bool,
) -> ApiResponse<ModuleDescriptor> {
    match state.toggle_module(&module_id, enabled) {
        Ok(updated) => ApiResponse::success(updated),
        Err(err) => ApiResponse::failure(err),
    }
}

#[tauri::command]
pub fn set_security_profile(
    state: State<'_, AppState>,
    profile: String,
) -> ApiResponse<SecurityProfile> {
    let Some(parsed) = SecurityProfile::parse(&profile) else {
        return ApiResponse::failure("Perfil de proteção inválido.");
    };

    if let Ok(mut registry) = state.registry.lock() {
        registry.set_profile(parsed);
    } else {
        return ApiResponse::failure("Falha ao atualizar perfil no registro.");
    }

    if let Ok(db) = state.db.lock() {
        if let Err(err) = db.set_setting("active_profile", parsed.as_str()) {
            return ApiResponse::failure(format!("Falha ao salvar perfil: {err}"));
        }
    }

    state.log_audit(
        "profile_changed",
        "user",
        &format!("Perfil de proteção alterado para {}", parsed.as_str()),
    );
    ApiResponse::success(parsed)
}

#[tauri::command]
pub fn list_events(state: State<'_, AppState>, limit: Option<usize>) -> ApiResponse<Vec<SecurityEvent>> {
    let safe_limit = limit.unwrap_or(50).clamp(1, 500);
    match state.db.lock() {
        Ok(db) => match db.list_events(safe_limit) {
            Ok(events) => ApiResponse::success(events),
            Err(err) => ApiResponse::failure(format!("Falha ao listar eventos: {err}")),
        },
        Err(_) => ApiResponse::failure("Falha ao acessar banco de dados."),
    }
}

#[tauri::command]
pub fn list_correlated_alerts(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> ApiResponse<Vec<CorrelatedAlert>> {
    let safe_limit = limit.unwrap_or(50).clamp(1, 200);
    match state.db.lock() {
        Ok(db) => match db.list_alerts(safe_limit) {
            Ok(alerts) => ApiResponse::success(alerts),
            Err(err) => ApiResponse::failure(format!("Falha ao listar alertas: {err}")),
        },
        Err(_) => ApiResponse::failure("Falha ao acessar banco de dados."),
    }
}

#[tauri::command]
pub fn list_audit_logs(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> ApiResponse<Vec<AuditLogEntry>> {
    let safe_limit = limit.unwrap_or(100).clamp(1, 500);
    match state.db.lock() {
        Ok(db) => match db.list_audit_logs(safe_limit) {
            Ok(logs) => ApiResponse::success(logs),
            Err(err) => ApiResponse::failure(format!("Falha ao listar auditoria: {err}")),
        },
        Err(_) => ApiResponse::failure("Falha ao acessar banco de dados."),
    }
}

#[tauri::command]
pub fn get_setting(state: State<'_, AppState>, key: String) -> ApiResponse<Option<String>> {
    if !is_allowed_setting_key(&key) {
        return ApiResponse::failure("Chave de configuração não permitida.");
    }
    match state.db.lock() {
        Ok(db) => match db.get_setting(&key) {
            Ok(val) => ApiResponse::success(val),
            Err(err) => ApiResponse::failure(format!("Falha ao ler configuração: {err}")),
        },
        Err(_) => ApiResponse::failure("Falha ao acessar banco de dados."),
    }
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> ApiResponse<bool> {
    if !is_allowed_setting_key(&key) {
        return ApiResponse::failure("Chave de configuração não permitida.");
    }
    if value.len() > 256 {
        return ApiResponse::failure("Valor de configuração excede o tamanho máximo permitido.");
    }
    match state.db.lock() {
        Ok(db) => match db.set_setting(&key, &value) {
            Ok(()) => {
                drop(db);
                state.log_audit("setting_updated", "user", &format!("Configuração '{key}' atualizada."));
                ApiResponse::success(true)
            }
            Err(err) => ApiResponse::failure(format!("Falha ao salvar configuração: {err}")),
        },
        Err(_) => ApiResponse::failure("Falha ao acessar banco de dados."),
    }
}

// === Marco 2: Inspetor de Downloads ===

#[tauri::command]
pub fn scan_download_file(
    state: State<'_, AppState>,
    file_path: String,
) -> ApiResponse<crate::modules::downloads::DownloadScanResult> {
    match crate::modules::downloads::scan_file_static(&file_path) {
        Ok(result) => {
            let ev = crate::modules::downloads::scan_result_to_event(&result);
            let _ = state.record_event(ev);
            state.log_audit(
                "file_scanned",
                "downloads_inspector",
                &format!("Arquivo analisado: {} (sha256={})", result.file_name, &result.sha256[..12.min(result.sha256.len())]),
            );
            ApiResponse::success(result)
        }
        Err(err) => ApiResponse::failure(err),
    }
}

#[tauri::command]
pub fn quarantine_download_file(
    state: State<'_, AppState>,
    file_path: String,
) -> ApiResponse<crate::modules::downloads::QuarantineRecord> {
    match crate::modules::downloads::quarantine_file(&file_path, &state.quarantine_dir) {
        Ok(record) => {
            state.log_audit(
                "file_quarantined",
                "user",
                &format!("Arquivo movido para quarentena (sha256={})", &record.sha256[..12.min(record.sha256.len())]),
            );
            ApiResponse::success(record)
        }
        Err(err) => ApiResponse::failure(err),
    }
}

// === Marco 2: Mini-FIM ===

#[tauri::command]
pub fn capture_fim_baseline(
    state: State<'_, AppState>,
) -> ApiResponse<Vec<crate::modules::fim::FimBaselineEntry>> {
    let targets = crate::modules::fim::default_fim_targets();
    let entries = crate::modules::fim::capture_baseline(&targets);
    if let Ok(db) = state.db.lock() {
        if let Err(err) = db.replace_fim_baseline(&entries) {
            return ApiResponse::failure(format!("Falha ao salvar linha de base: {err}"));
        }
    } else {
        return ApiResponse::failure("Falha ao acessar banco de dados.");
    }
    state.log_audit(
        "fim_baseline_captured",
        "user",
        &format!("Linha de base Mini-FIM capturada com {} arquivo(s).", entries.len()),
    );
    ApiResponse::success(entries)
}

#[tauri::command]
pub fn check_fim_integrity(
    state: State<'_, AppState>,
) -> ApiResponse<crate::modules::fim::FimReport> {
    let baseline = match state.db.lock() {
        Ok(db) => match db.load_fim_baseline() {
            Ok(b) => b,
            Err(err) => return ApiResponse::failure(format!("Falha ao carregar linha de base: {err}")),
        },
        Err(_) => return ApiResponse::failure("Falha ao acessar banco de dados."),
    };

    if baseline.is_empty() {
        return ApiResponse::failure(
            "Nenhuma linha de base foi capturada ainda. Clique em 'Capturar linha de base' primeiro.",
        );
    }

    let report = crate::modules::fim::verify_against_baseline(&baseline);
    for item in &report.items {
        if let Some(ev) = crate::modules::fim::fim_item_to_event(item) {
            let _ = state.record_event(ev);
        }
    }
    state.log_audit(
        "fim_integrity_checked",
        "user",
        &format!("Verificação Mini-FIM concluída: {} alteração(ões).", report.changed_count),
    );
    ApiResponse::success(report)
}

// === Marco 2: Escudo de Links ===

#[tauri::command]
pub fn analyze_link_url(
    state: State<'_, AppState>,
    raw_url: String,
) -> ApiResponse<crate::modules::links::LinkAnalysisResult> {
    match crate::modules::links::analyze_url(&raw_url) {
        Ok(result) => {
            let ev = crate::modules::links::link_result_to_event(&result);
            let _ = state.record_event(ev);
            state.log_audit(
                "link_analyzed",
                "link_shield",
                &format!("URL analisada para domínio: {}", result.normalized_host),
            );
            ApiResponse::success(result)
        }
        Err(err) => ApiResponse::failure(err),
    }
}

// === Marco 2: Guardião de Clipboard ===

#[tauri::command]
pub fn inspect_clipboard(
    state: State<'_, AppState>,
) -> ApiResponse<crate::modules::clipboard::ClipboardInspectionResult> {
    let prev = state
        .last_clipboard_fp
        .lock()
        .ok()
        .and_then(|guard| guard.clone());

    let prev_ref = prev.as_ref().map(|(k, fp)| (*k, fp.as_str()));
    match crate::modules::clipboard::read_and_inspect_os_clipboard(prev_ref) {
        Ok(result) => {
            if let Some(first) = result.findings.first() {
                if let Ok(mut guard) = state.last_clipboard_fp.lock() {
                    *guard = Some((first.kind, first.fingerprint.clone()));
                }
            }
            if let Some(ev) = crate::modules::clipboard::clipboard_result_to_event(&result) {
                let _ = state.record_event(ev);
            }
            ApiResponse::success(result)
        }
        Err(err) => ApiResponse::failure(err),
    }
}

#[tauri::command]
pub fn clear_clipboard(state: State<'_, AppState>) -> ApiResponse<bool> {
    match crate::modules::clipboard::clear_os_clipboard() {
        Ok(()) => {
            if let Ok(mut guard) = state.last_clipboard_fp.lock() {
                *guard = None;
            }
            state.log_audit("clipboard_cleared", "user", "Área de transferência limpa manualmente.");
            ApiResponse::success(true)
        }
        Err(err) => ApiResponse::failure(err),
    }
}
