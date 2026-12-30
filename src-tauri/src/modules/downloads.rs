use crate::core::types::{ModuleId, SecurityEvent, Severity};
use crate::security::reject_path_traversal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

const DANGEROUS_EXTENSIONS: &[&str] = &[
    "exe", "scr", "bat", "cmd", "ps1", "vbs", "js", "jse", "hta", "msi", "pif", "com", "reg",
];
const DECOY_EXTENSIONS: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "jpg", "jpeg", "png", "gif", "txt", "mp3", "mp4", "zip",
];
const EICAR_SIGNATURE: &[u8] =
    b"X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadScanResult {
    pub file_path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub detected_format: String,
    pub risk_level: Severity,
    pub classification: String,
    pub findings: Vec<String>,
    pub recommendation: String,
    pub scanned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineRecord {
    pub original_path: String,
    pub quarantine_path: String,
    pub sha256: String,
    pub quarantined_at: String,
}

/// Analisa um arquivo de forma puramente estática (nunca executa o arquivo).
pub fn scan_file_static(raw_path: &str) -> Result<DownloadScanResult, String> {
    let path = reject_path_traversal(raw_path).map_err(|e| e.to_string())?;
    let meta = fs::metadata(&path).map_err(|e| format!("Não foi possível ler o arquivo: {e}"))?;
    if !meta.is_file() {
        return Err("O caminho informado não é um arquivo regular.".to_string());
    }

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("arquivo_desconhecido")
        .to_string();

    let (sha256, header_bytes, has_eicar) = inspect_file_contents(&path)?;
    let detected_format = detect_magic_format(&header_bytes).to_string();

    let mut findings: Vec<String> = Vec::new();
    let mut risk = Severity::Info;

    // 1. Caractere Unicode RTLO usado para disfarçar extensões
    if file_name.contains('\u{202E}') {
        findings.push(
            "Nome do arquivo contém caractere Unicode oculto (RTLO) usado para disfarçar a extensão real.".to_string(),
        );
        risk = risk.max(Severity::Critical);
    }

    // 2. Extensão dupla enganosa (ex.: documento.pdf.exe)
    let lower_name = file_name.to_ascii_lowercase();
    let parts: Vec<&str> = lower_name.split('.').collect();
    let final_ext = parts.last().copied().unwrap_or("");
    if parts.len() >= 3 {
        let prev_ext = parts[parts.len() - 2];
        if DECOY_EXTENSIONS.contains(&prev_ext) && DANGEROUS_EXTENSIONS.contains(&final_ext) {
            findings.push(format!(
                "Extensão dupla suspeita detectada (.{prev_ext}.{final_ext}): tenta parecer um documento, mas é um arquivo executável/script."
            ));
            risk = risk.max(Severity::High);
        }
    }

    // 3. Discrepância entre extensão declarada e formato real (magic bytes)
    let is_exec_magic = detected_format == "Windows PE (executável)"
        || detected_format == "ELF (executável Linux)";
    if is_exec_magic && DECOY_EXTENSIONS.contains(&final_ext) {
        findings.push(format!(
            "Discrepância crítica: a extensão é .{final_ext}, mas o conteúdo real é {detected_format}."
        ));
        risk = risk.max(Severity::Critical);
    } else if DANGEROUS_EXTENSIONS.contains(&final_ext) {
        findings.push(format!(
            "Arquivo executável ou script (.{final_ext}). Não é automaticamente malicioso, mas exige atenção antes de abrir."
        ));
        risk = risk.max(Severity::Low);
    }

    // 4. Assinatura de teste EICAR
    if has_eicar {
        findings.push(
            "Arquivo corresponde à assinatura padrão de teste EICAR (inofensivo, usado para validar detecção).".to_string(),
        );
        risk = risk.max(Severity::High);
    }

    let classification = match risk {
        Severity::Critical => "Alto risco — indicadores críticos encontrados",
        Severity::High => "Suspeito — revisão recomendada antes de executar",
        Severity::Medium => "Atenção — características incomuns identificadas",
        Severity::Low => "Executável comum — sem sinais fortes de disfarce",
        Severity::Info => "Sem indicadores suspeitos na análise local",
    }
    .to_string();

    let recommendation = match risk {
        Severity::Critical | Severity::High => {
            "Não abra ou execute este arquivo. Coloque-o em quarentena ou remova-o se não reconhecer a origem."
        }
        Severity::Low => {
            "Execute apenas se você confia na fonte de onde baixou este arquivo."
        }
        _ => {
            "A análise local não garante ausência total de ameaças. Mantenha o Microsoft Defender ativo."
        }
    }
    .to_string();

    Ok(DownloadScanResult {
        file_path: path.to_string_lossy().to_string(),
        file_name,
        size_bytes: meta.len(),
        sha256,
        detected_format,
        risk_level: risk,
        classification,
        findings,
        recommendation,
        scanned_at: chrono::Utc::now().to_rfc3339(),
    })
}

/// Move o arquivo para uma pasta de quarentena isolada sem removê-lo permanentemente.
pub fn quarantine_file(raw_path: &str, quarantine_dir: &Path) -> Result<QuarantineRecord, String> {
    let source = reject_path_traversal(raw_path).map_err(|e| e.to_string())?;
    if !source.is_file() {
        return Err("Arquivo de origem não encontrado para quarentena.".to_string());
    }
    fs::create_dir_all(quarantine_dir)
        .map_err(|e| format!("Falha ao criar diretório de quarentena: {e}"))?;

    let (sha256, _, _) = inspect_file_contents(&source)?;
    let target_name = format!("{}.quar", uuid::Uuid::new_v4());
    let target: PathBuf = quarantine_dir.join(target_name);

    // Tenta rename direto; se cruzar volumes, copia e remove apenas após sucesso.
    if fs::rename(&source, &target).is_err() {
        fs::copy(&source, &target)
            .map_err(|e| format!("Falha ao copiar arquivo para quarentena: {e}"))?;
        fs::remove_file(&source)
            .map_err(|e| format!("Arquivo copiado para quarentena, mas não foi possível mover o original: {e}"))?;
    }

    Ok(QuarantineRecord {
        original_path: source.to_string_lossy().to_string(),
        quarantine_path: target.to_string_lossy().to_string(),
        sha256,
        quarantined_at: chrono::Utc::now().to_rfc3339(),
    })
}

/// Converte um resultado de varredura em evento estruturado para o Sentinela Intelligence.
pub fn scan_result_to_event(result: &DownloadScanResult) -> SecurityEvent {
    let mut metadata = HashMap::new();
    metadata.insert("sha256".to_string(), result.sha256.clone());
    metadata.insert("format".to_string(), result.detected_format.clone());
    metadata.insert("size_bytes".to_string(), result.size_bytes.to_string());

    let reliability = match result.risk_level {
        Severity::Critical => 0.90,
        Severity::High => 0.80,
        Severity::Medium => 0.65,
        _ => 0.40,
    };

    SecurityEvent {
        id: uuid::Uuid::new_v4().to_string(),
        module_id: ModuleId::DownloadsInspector,
        timestamp: result.scanned_at.clone(),
        severity: result.risk_level,
        title: format!("Análise de arquivo: {}", result.file_name),
        description: if result.findings.is_empty() {
            result.classification.clone()
        } else {
            result.findings.join(" | ")
        },
        subject: Some(result.file_name.clone()),
        reliability,
        metadata,
    }
}

fn inspect_file_contents(path: &Path) -> Result<(String, Vec<u8>, bool), String> {
    let mut file = File::open(path).map_err(|e| format!("Falha ao abrir arquivo: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 8192];
    let mut header = Vec::with_capacity(16);
    let mut has_eicar = false;
    let mut eicar_window = Vec::new();

    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| format!("Falha ao ler bytes do arquivo: {e}"))?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        hasher.update(chunk);

        if header.len() < 16 {
            let take = (16 - header.len()).min(read);
            header.extend_from_slice(&chunk[..take]);
        }

        if !has_eicar && eicar_window.len() < 256 {
            let take = (256 - eicar_window.len()).min(read);
            eicar_window.extend_from_slice(&chunk[..take]);
            if eicar_window
                .windows(EICAR_SIGNATURE.len())
                .any(|w| w == EICAR_SIGNATURE)
            {
                has_eicar = true;
            }
        }
    }

    Ok((hex::encode(hasher.finalize()), header, has_eicar))
}

fn detect_magic_format(header: &[u8]) -> &'static str {
    if header.starts_with(b"MZ") {
        "Windows PE (executável)"
    } else if header.starts_with(b"\x7FELF") {
        "ELF (executável Linux)"
    } else if header.starts_with(b"%PDF") {
        "Documento PDF"
    } else if header.starts_with(b"PK\x03\x04") {
        "Arquivo ZIP / Office"
    } else if header.starts_with(b"\x89PNG\r\n\x1A\n") {
        "Imagem PNG"
    } else if header.starts_with(b"\xFF\xD8\xFF") {
        "Imagem JPEG"
    } else if header.is_empty() {
        "Arquivo vazio"
    } else {
        "Texto ou formato binário genérico"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn detects_disguised_double_extension_and_pe_magic_mismatch() {
        let dir = TempDir::new().expect("tempdir");
        let file_path = dir.path().join("fatura.pdf.exe");
        let mut f = File::create(&file_path).expect("create");
        f.write_all(b"MZ\x90\x00test").expect("write");

        let res = scan_file_static(file_path.to_str().unwrap()).expect("scan");
        assert_eq!(res.detected_format, "Windows PE (executável)");
        assert!(res.risk_level >= Severity::High);
        assert!(res.findings.iter().any(|s| s.contains("Extensão dupla")));
    }

    #[test]
    fn detects_pdf_extension_spoofing_pe_binary() {
        let dir = TempDir::new().expect("tempdir");
        let file_path = dir.path().join("documento.pdf");
        let mut f = File::create(&file_path).expect("create");
        f.write_all(b"MZ\x90\x00fake").expect("write");

        let res = scan_file_static(file_path.to_str().unwrap()).expect("scan");
        assert_eq!(res.risk_level, Severity::Critical);
    }

    #[test]
    fn detects_eicar_test_file_safely() {
        let dir = TempDir::new().expect("tempdir");
        let file_path = dir.path().join("eicar_test.txt");
        let mut f = File::create(&file_path).expect("create");
        f.write_all(EICAR_SIGNATURE).expect("write");

        let res = scan_file_static(file_path.to_str().unwrap()).expect("scan");
        assert!(res.risk_level >= Severity::High);
        assert!(res.findings.iter().any(|s| s.contains("EICAR")));
    }

    #[test]
    fn quarantines_file_without_deleting_data() {
        let dir = TempDir::new().expect("tempdir");
        let q_dir = dir.path().join("quarantine");
        let file_path = dir.path().join("amostra.txt");
        fs::write(&file_path, b"conteudo").expect("write");

        let rec = quarantine_file(file_path.to_str().unwrap(), &q_dir).expect("quarantine");
        assert!(!file_path.exists());
        assert!(Path::new(&rec.quarantine_path).exists());
    }
}
