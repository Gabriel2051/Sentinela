use crate::core::types::{ModuleId, SecurityEvent, Severity};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use url::{Host, Url};

const SUSPICIOUS_TLDS: &[&str] = &["zip", "mov", "xyz", "top", "click", "tk", "ml", "gq", "cf"];
const PHISHING_KEYWORDS: &[&str] = &[
    "login", "signin", "verify", "verificar", "atualizar", "senha", "banco", "pix", "premio",
    "urgente", "suspended", "bloqueado", "conta", "secure-update",
];
const EXEC_DOWNLOAD_EXTS: &[&str] = &[".exe", ".scr", ".bat", ".ps1", ".vbs", ".msi", ".hta"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkAnalysisResult {
    pub raw_url: String,
    pub normalized_host: String,
    pub scheme: String,
    pub classification: String,
    pub risk_level: Severity,
    pub findings: Vec<String>,
    pub recommendation: String,
    pub analyzed_at: String,
}

/// Análise heurística local de URLs.
/// Nunca promete segurança absoluta quando nenhum sinal suspeito é encontrado.
pub fn analyze_url(raw_url: &str) -> Result<LinkAnalysisResult, String> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err("Informe uma URL para análise.".to_string());
    }
    if trimmed.len() > 2048 {
        return Err("A URL excede o tamanho máximo suportado (2048 caracteres).".to_string());
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let parsed = Url::parse(&candidate)
        .map_err(|e| format!("URL inválida ou malformada: {e}"))?;

    let scheme = parsed.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("Esquema '{scheme}' não suportado para navegação segura."));
    }

    let host_str = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    let mut findings = Vec::new();
    let mut risk_score: u32 = 0;

    // 1. Truque de credencial (@) na URL
    if !parsed.username().is_empty() || parsed.password().is_some() {
        findings.push(
            "A URL usa '@' antes do domínio real — técnica comum para esconder o destino verdadeiro.".to_string(),
        );
        risk_score += 55;
    }

    // 2. Host usando endereço IP direto
    if matches!(parsed.host(), Some(Host::Ipv4(_)) | Some(Host::Ipv6(_))) {
        findings.push(
            "O link aponta diretamente para um endereço IP em vez de um domínio reconhecível.".to_string(),
        );
        risk_score += 35;
    }

    // 3. Punycode / possível ataque homográfico (IDN)
    if host_str.contains("xn--") {
        findings.push(
            "O domínio usa caracteres especiais (punycode/xn--), que podem imitar sites conhecidos.".to_string(),
        );
        risk_score += 35;
    }

    // 4. Sem criptografia HTTPS
    if scheme == "http" {
        findings.push(
            "Conexão sem HTTPS: os dados enviados podem ser interceptados na rede.".to_string(),
        );
        risk_score += 15;
    }

    // 5. Subdomínios excessivos
    let dot_count = host_str.matches('.').count();
    if dot_count >= 4 {
        findings.push(
            "O domínio possui muitos subdomínios, padrão frequentemente usado em links de phishing.".to_string(),
        );
        risk_score += 20;
    }

    // 6. TLD com alta incidência de abuso
    let tld = host_str.rsplit('.').next().unwrap_or("");
    if SUSPICIOUS_TLDS.contains(&tld) {
        findings.push(format!(
            "O final do domínio (.{tld}) é frequentemente utilizado em campanhas temporárias ou suspeitas."
        ));
        risk_score += 20;
    }

    // 7. Palavras-chave típicas de phishing no host/caminho
    let full_lower = format!("{host_str}{}", parsed.path().to_ascii_lowercase());
    let matched_keywords: Vec<&str> = PHISHING_KEYWORDS
        .iter()
        .copied()
        .filter(|kw| full_lower.contains(kw))
        .collect();
    if matched_keywords.len() >= 2 {
        findings.push(format!(
            "O endereço contém termos típicos de urgência ou captura de dados ({}).",
            matched_keywords.join(", ")
        ));
        risk_score += 25;
    }

    // 8. Download direto de executável/script
    let path_lower = parsed.path().to_ascii_lowercase();
    if EXEC_DOWNLOAD_EXTS.iter().any(|ext| path_lower.ends_with(ext)) {
        findings.push(
            "O link aponta diretamente para um arquivo executável ou script.".to_string(),
        );
        risk_score += 30;
    }

    // 9. Parâmetro de redirecionamento suspeito
    if let Some(query) = parsed.query() {
        let ql = query.to_ascii_lowercase();
        if ql.contains("redirect=") || ql.contains("url=http") || ql.contains("next=http") {
            findings.push(
                "A URL contém um redirecionamento embutido para outro endereço.".to_string(),
            );
            risk_score += 15;
        }
    }

    let (risk_level, classification, recommendation) = if risk_score >= 70 {
        (
            Severity::Critical,
            "Malicioso / Risco muito elevado segundo heurísticas locais",
            "Evite acessar este link. Caso tenha recebido por mensagem, confirme diretamente com o remetente oficial.",
        )
    } else if risk_score >= 30 {
        (
            Severity::Medium,
            "Suspeito",
            "Não informe senhas, dados bancários ou códigos nesta página sem validar o domínio oficial.",
        )
    } else if risk_score > 0 {
        (
            Severity::Low,
            "Desconhecido com pequenas ressalvas",
            "Use cautela e verifique se o endereço corresponde exatamente ao serviço esperado.",
        )
    } else {
        (
            Severity::Info,
            "Sem sinais suspeitos nas heurísticas locais",
            "Esta verificação local não substitui serviços de reputação nem garante ausência total de ameaças.",
        )
    };

    Ok(LinkAnalysisResult {
        raw_url: trimmed.to_string(),
        normalized_host: host_str,
        scheme,
        classification: classification.to_string(),
        risk_level,
        findings,
        recommendation: recommendation.to_string(),
        analyzed_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn link_result_to_event(result: &LinkAnalysisResult) -> SecurityEvent {
    let mut metadata = HashMap::new();
    metadata.insert("scheme".to_string(), result.scheme.clone());
    metadata.insert("host".to_string(), result.normalized_host.clone());

    let reliability = match result.risk_level {
        Severity::Critical => 0.85,
        Severity::Medium => 0.70,
        _ => 0.45,
    };

    SecurityEvent {
        id: uuid::Uuid::new_v4().to_string(),
        module_id: ModuleId::LinkShield,
        timestamp: result.analyzed_at.clone(),
        severity: result.risk_level,
        title: format!("Verificação de link: {}", result.normalized_host),
        description: if result.findings.is_empty() {
            result.classification.clone()
        } else {
            result.findings.join(" | ")
        },
        subject: Some(result.normalized_host.clone()),
        reliability,
        metadata,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_credential_trick_and_ip_host() {
        let res = analyze_url("http://banco.com@192.168.10.20/login/verify").expect("analyze");
        assert!(res.risk_level >= Severity::Critical);
        assert!(res.findings.iter().any(|f| f.contains('@')));
    }

    #[test]
    fn flags_punycode_and_executable_download() {
        let res = analyze_url("https://xn--bnco-goa.xyz/fatura.exe").expect("analyze");
        assert!(res.risk_level >= Severity::Critical);
    }

    #[test]
    fn normal_https_site_has_no_false_positive_alarm() {
        let res = analyze_url("https://www.rust-lang.org/learn").expect("analyze");
        assert_eq!(res.risk_level, Severity::Info);
    }
}
