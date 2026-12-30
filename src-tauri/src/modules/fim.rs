use crate::core::types::{ModuleId, SecurityEvent, Severity};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FimBaselineEntry {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub captured_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FimStatus {
    Unchanged,
    Modified,
    Added,
    Removed,
    Unreadable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FimCheckItem {
    pub path: String,
    pub status: FimStatus,
    pub baseline_sha256: Option<String>,
    pub current_sha256: Option<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FimReport {
    pub checked_at: String,
    pub items: Vec<FimCheckItem>,
    pub changed_count: usize,
}

/// Retorna os alvos padrão seguros para monitoramento de integridade no Windows 11.
pub fn default_fim_targets() -> Vec<PathBuf> {
    let mut targets = Vec::new();

    #[cfg(target_os = "windows")]
    {
        targets.push(PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts"));
        if let Ok(appdata) = std::env::var("APPDATA") {
            let startup_dir = PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Startup");
            if startup_dir.is_dir() {
                if let Ok(entries) = fs::read_dir(startup_dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            targets.push(p);
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let hosts = PathBuf::from("/etc/hosts");
        if hosts.is_file() {
            targets.push(hosts);
        }
    }

    targets
}

pub fn capture_baseline(targets: &[PathBuf]) -> Vec<FimBaselineEntry> {
    let now = chrono::Utc::now().to_rfc3339();
    let mut entries = Vec::new();
    for path in targets {
        if let Ok((sha256, size_bytes)) = hash_file(path) {
            entries.push(FimBaselineEntry {
                path: path.to_string_lossy().to_string(),
                sha256,
                size_bytes,
                captured_at: now.clone(),
            });
        }
    }
    entries
}

pub fn verify_against_baseline(baseline: &[FimBaselineEntry]) -> FimReport {
    let mut items = Vec::new();
    let mut changed_count = 0;

    for entry in baseline {
        let path = Path::new(&entry.path);
        match hash_file(path) {
            Ok((current_hash, _)) => {
                if current_hash == entry.sha256 {
                    items.push(FimCheckItem {
                        path: entry.path.clone(),
                        status: FimStatus::Unchanged,
                        baseline_sha256: Some(entry.sha256.clone()),
                        current_sha256: Some(current_hash),
                        note: "Integridade preservada em relação à linha de base.".to_string(),
                    });
                } else {
                    changed_count += 1;
                    items.push(FimCheckItem {
                        path: entry.path.clone(),
                        status: FimStatus::Modified,
                        baseline_sha256: Some(entry.sha256.clone()),
                        current_sha256: Some(current_hash),
                        note: "Hash SHA-256 diferente da linha de base. Verifique se a alteração foi feita por você ou por atualização legítima.".to_string(),
                    });
                }
            }
            Err(_) if !path.exists() => {
                changed_count += 1;
                items.push(FimCheckItem {
                    path: entry.path.clone(),
                    status: FimStatus::Removed,
                    baseline_sha256: Some(entry.sha256.clone()),
                    current_sha256: None,
                    note: "O arquivo monitorado não está mais presente.".to_string(),
                });
            }
            Err(err) => {
                items.push(FimCheckItem {
                    path: entry.path.clone(),
                    status: FimStatus::Unreadable,
                    baseline_sha256: Some(entry.sha256.clone()),
                    current_sha256: None,
                    note: format!("Sem acesso de leitura no momento: {err}"),
                });
            }
        }
    }

    FimReport {
        checked_at: chrono::Utc::now().to_rfc3339(),
        items,
        changed_count,
    }
}

pub fn fim_item_to_event(item: &FimCheckItem) -> Option<SecurityEvent> {
    if matches!(item.status, FimStatus::Unchanged | FimStatus::Unreadable) {
        return None;
    }

    let (severity, title) = match item.status {
        FimStatus::Modified => (Severity::High, "Alteração detectada em arquivo monitorado"),
        FimStatus::Removed => (Severity::High, "Arquivo monitorado removido"),
        FimStatus::Added => (Severity::Medium, "Novo arquivo detectado na inicialização"),
        _ => return None,
    };

    let file_name = Path::new(&item.path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&item.path)
        .to_string();

    let mut metadata = HashMap::new();
    metadata.insert("path".to_string(), item.path.clone());
    if let Some(h) = &item.current_sha256 {
        metadata.insert("current_sha256".to_string(), h.clone());
    }

    Some(SecurityEvent {
        id: uuid::Uuid::new_v4().to_string(),
        module_id: ModuleId::MiniFim,
        timestamp: chrono::Utc::now().to_rfc3339(),
        severity,
        title: title.to_string(),
        description: item.note.clone(),
        subject: Some(file_name),
        reliability: 0.85,
        metadata,
    })
}

fn hash_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 8192];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok((hex::encode(hasher.finalize()), meta.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn detects_file_modification_and_removal() {
        let dir = TempDir::new().expect("tempdir");
        let hosts = dir.path().join("hosts");
        fs::write(&hosts, b"127.0.0.1 localhost").expect("write");

        let baseline = capture_baseline(&[hosts.clone()]);
        assert_eq!(baseline.len(), 1);

        let clean = verify_against_baseline(&baseline);
        assert_eq!(clean.changed_count, 0);
        assert_eq!(clean.items[0].status, FimStatus::Unchanged);

        fs::write(&hosts, b"127.0.0.1 localhost\n1.2.3.4 banco.exemplo").expect("modify");
        let modified = verify_against_baseline(&baseline);
        assert_eq!(modified.changed_count, 1);
        assert_eq!(modified.items[0].status, FimStatus::Modified);

        fs::remove_file(&hosts).expect("remove");
        let removed = verify_against_baseline(&baseline);
        assert_eq!(removed.items[0].status, FimStatus::Removed);
    }
}
