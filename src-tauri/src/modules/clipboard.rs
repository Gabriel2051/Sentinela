use crate::core::types::{ModuleId, SecurityEvent, Severity};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitiveKind {
    PixPayload,
    BitcoinAddress,
    EthereumAddress,
    ApiTokenLike,
    CreditCardLike,
}

impl SensitiveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::PixPayload => "Chave/payload Pix",
            Self::BitcoinAddress => "Endereço Bitcoin",
            Self::EthereumAddress => "Endereço Ethereum",
            Self::ApiTokenLike => "Possível token ou chave de API",
            Self::CreditCardLike => "Possível número de cartão",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardFinding {
    pub kind: SensitiveKind,
    pub label: String,
    /// Prefixo do hash SHA-256 (nunca expõe o dado sensível em texto puro).
    pub fingerprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardInspectionResult {
    pub inspected_at: String,
    pub has_text: bool,
    pub findings: Vec<ClipboardFinding>,
    pub possible_hijack_warning: Option<String>,
    pub os_limitation_note: String,
}

/// Analisa texto do clipboard sem armazenar o conteúdo original em texto puro.
pub fn inspect_clipboard_text(
    text: &str,
    previous_fingerprint: Option<(SensitiveKind, &str)>,
) -> ClipboardInspectionResult {
    let findings = detect_sensitive_patterns(text);

    let mut possible_hijack_warning = None;
    if let (Some((prev_kind, prev_fp)), Some(curr)) = (previous_fingerprint, findings.first()) {
        if prev_kind == curr.kind && prev_fp != curr.fingerprint {
            possible_hijack_warning = Some(format!(
                "O conteúdo anterior ({}) foi substituído por outro valor diferente do mesmo tipo. Confira cuidadosamente antes de colar.",
                curr.label
            ));
        }
    }

    ClipboardInspectionResult {
        inspected_at: chrono::Utc::now().to_rfc3339(),
        has_text: !text.is_empty(),
        findings,
        possible_hijack_warning,
        os_limitation_note: "Limitação do Windows: o sistema não identifica qual aplicativo alterou a área de transferência nem garante acesso ao valor original antes de uma troca instantânea.".to_string(),
    }
}

pub fn read_and_inspect_os_clipboard(
    previous_fingerprint: Option<(SensitiveKind, &str)>,
) -> Result<ClipboardInspectionResult, String> {
    let mut cb = arboard::Clipboard::new()
        .map_err(|e| format!("Não foi possível acessar a área de transferência: {e}"))?;
    match cb.get_text() {
        Ok(text) => Ok(inspect_clipboard_text(&text, previous_fingerprint)),
        Err(_) => Ok(ClipboardInspectionResult {
            inspected_at: chrono::Utc::now().to_rfc3339(),
            has_text: false,
            findings: Vec::new(),
            possible_hijack_warning: None,
            os_limitation_note: "A área de transferência está vazia ou contém apenas dados não textuais (ex.: imagem).".to_string(),
        }),
    }
}

pub fn clear_os_clipboard() -> Result<(), String> {
    let mut cb = arboard::Clipboard::new()
        .map_err(|e| format!("Não foi possível acessar a área de transferência: {e}"))?;
    cb.clear()
        .map_err(|e| format!("Falha ao limpar a área de transferência: {e}"))
}

pub fn detect_sensitive_patterns(text: &str) -> Vec<ClipboardFinding> {
    static BTC_RE: OnceLock<Regex> = OnceLock::new();
    static ETH_RE: OnceLock<Regex> = OnceLock::new();
    static TOKEN_RE: OnceLock<Regex> = OnceLock::new();
    static CARD_RE: OnceLock<Regex> = OnceLock::new();

    let mut findings = Vec::new();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return findings;
    }

    if trimmed.starts_with("000201") && trimmed.to_ascii_uppercase().contains("BR.GOV.BCB.PIX") {
        findings.push(make_finding(SensitiveKind::PixPayload, trimmed));
    }

    let btc_re = BTC_RE.get_or_init(|| {
        Regex::new(r"\b(bc1[a-zA-HJ-NP-Z0-9]{25,39}|[13][a-km-zA-HJ-NP-Z1-9]{25,34})\b").expect("btc regex")
    });
    if let Some(m) = btc_re.find(trimmed) {
        findings.push(make_finding(SensitiveKind::BitcoinAddress, m.as_str()));
    }

    let eth_re = ETH_RE.get_or_init(|| {
        Regex::new(r"\b0x[a-fA-F0-9]{40}\b").expect("eth regex")
    });
    if let Some(m) = eth_re.find(trimmed) {
        findings.push(make_finding(SensitiveKind::EthereumAddress, m.as_str()));
    }

    let token_re = TOKEN_RE.get_or_init(|| {
        Regex::new(r"\b(sk-[A-Za-z0-9_-]{20,}|ghp_[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{30,})\b").expect("token regex")
    });
    if let Some(m) = token_re.find(trimmed) {
        findings.push(make_finding(SensitiveKind::ApiTokenLike, m.as_str()));
    }

    let card_re = CARD_RE.get_or_init(|| {
        Regex::new(r"\b(?:\d[ -]*?){13,19}\b").expect("card regex")
    });
    if let Some(m) = card_re.find(trimmed) {
        let digits: String = m.as_str().chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() >= 13 && digits.len() <= 19 && passes_luhn(&digits) {
            findings.push(make_finding(SensitiveKind::CreditCardLike, &digits));
        }
    }

    findings
}

pub fn clipboard_result_to_event(result: &ClipboardInspectionResult) -> Option<SecurityEvent> {
    if result.findings.is_empty() && result.possible_hijack_warning.is_none() {
        return None;
    }

    let severity = if result.possible_hijack_warning.is_some() {
        Severity::High
    } else {
        Severity::Low
    };

    let labels: Vec<&str> = result.findings.iter().map(|f| f.label.as_str()).collect();
    let description = result
        .possible_hijack_warning
        .clone()
        .unwrap_or_else(|| format!("Dado sensível detectado na área de transferência: {}.", labels.join(", ")));

    let mut metadata = HashMap::new();
    if let Some(first) = result.findings.first() {
        metadata.insert("fingerprint".to_string(), first.fingerprint.clone());
    }

    Some(SecurityEvent {
        id: uuid::Uuid::new_v4().to_string(),
        module_id: ModuleId::ClipboardGuardian,
        timestamp: result.inspected_at.clone(),
        severity,
        title: if result.possible_hijack_warning.is_some() {
            "Possível alteração suspeita no clipboard".to_string()
        } else {
            "Informação sensível detectada no clipboard".to_string()
        },
        description,
        subject: Some("clipboard".to_string()),
        reliability: if result.possible_hijack_warning.is_some() { 0.72 } else { 0.55 },
        metadata,
    })
}

fn make_finding(kind: SensitiveKind, value: &str) -> ClipboardFinding {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    let fp = hex::encode(hasher.finalize());
    ClipboardFinding {
        kind,
        label: kind.label().to_string(),
        fingerprint: fp.chars().take(12).collect(),
    }
}

fn passes_luhn(digits: &str) -> bool {
    let mut sum = 0_u32;
    let mut double = false;
    for ch in digits.chars().rev() {
        let Some(mut d) = ch.to_digit(10) else {
            return false;
        };
        if double {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
        double = !double;
    }
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_pix_payload_and_warns_on_replacement() {
        let pix1 = "00020126360014BR.GOV.BCB.PIX0114+55119999999995204000053039865802BR";
        let pix2 = "00020126360014BR.GOV.BCB.PIX0114+55118888888885204000053039865802BR";

        let first = inspect_clipboard_text(pix1, None);
        assert_eq!(first.findings.len(), 1);
        assert_eq!(first.findings[0].kind, SensitiveKind::PixPayload);
        assert!(first.possible_hijack_warning.is_none());

        let second = inspect_clipboard_text(
            pix2,
            Some((SensitiveKind::PixPayload, &first.findings[0].fingerprint)),
        );
        assert!(second.possible_hijack_warning.is_some());
    }

    #[test]
    fn detects_ethereum_address_without_exposing_raw_value() {
        let eth = "0x71C7656EC7ab88b098defB751B7401B5f6d8976F";
        let res = inspect_clipboard_text(eth, None);
        assert_eq!(res.findings.len(), 1);
        assert_eq!(res.findings[0].kind, SensitiveKind::EthereumAddress);
        assert!(!res.findings[0].fingerprint.contains("71C765"));
    }
}
