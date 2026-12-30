use std::path::{Component, Path, PathBuf};

/// Valida um caminho relativo ou absoluto evitando sequências de path traversal (`..`).
pub fn reject_path_traversal(raw: &str) -> Result<PathBuf, &'static str> {
    if raw.trim().is_empty() || raw.contains('\0') {
        return Err("Caminho inválido ou vazio.");
    }
    let path = Path::new(raw);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("Caminho contém navegação não permitida (..).");
        }
    }
    Ok(path.to_path_buf())
}

/// Remove possíveis valores sensíveis antes de gravar texto em logs de auditoria.
pub fn redact_sensitive(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    if lower.contains("password")
        || lower.contains("senha")
        || lower.contains("token")
        || lower.contains("secret")
        || lower.contains("api_key")
    {
        return "[CONTEÚDO REDIGIDO POR SEGURANÇA]".to_string();
    }
    input.chars().take(500).collect()
}

/// Valida se a chave de configuração pertence à lista permitida.
pub fn is_allowed_setting_key(key: &str) -> bool {
    matches!(
        key,
        "active_profile"
            | "notifications_enabled"
            | "external_reputation_consent"
            | "monitoring_intensity"
            | "language"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_traversal() {
        assert!(reject_path_traversal("..\\Windows\\System32").is_err());
        assert!(reject_path_traversal("pasta/../../segredo").is_err());
        assert!(reject_path_traversal("downloads/arquivo.pdf").is_ok());
    }

    #[test]
    fn redacts_tokens_and_passwords() {
        assert_eq!(
            redact_sensitive("api_key=123456"),
            "[CONTEÚDO REDIGIDO POR SEGURANÇA]"
        );
        assert_eq!(redact_sensitive("Módulo ativado"), "Módulo ativado");
    }
}
