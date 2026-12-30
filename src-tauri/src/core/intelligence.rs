use crate::core::types::{CorrelatedAlert, ModuleId, SecurityEvent, Severity};
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, HashSet};

/// Janela temporal padrão para correlação de eventos do mesmo sujeito.
const CORRELATION_WINDOW_MINUTES: i64 = 15;

/// Motor central **Sentinela Intelligence**.
/// Correlaciona eventos de diferentes módulos considerando confiabilidade das
/// evidências e janela temporal, evitando tratar coincidências como certezas.
pub struct SentinelaIntelligence {
    recent_events: Vec<SecurityEvent>,
    max_recent_events: usize,
}

impl SentinelaIntelligence {
    pub fn new(max_recent_events: usize) -> Self {
        Self {
            recent_events: Vec::new(),
            max_recent_events: max_recent_events.max(50),
        }
    }

    /// Ingestão de evento e tentativa de correlação com eventos recentes.
    pub fn ingest(&mut self, event: SecurityEvent) -> Option<CorrelatedAlert> {
        let alert = self.correlate(&event);

        self.recent_events.push(event);
        if self.recent_events.len() > self.max_recent_events {
            let drain_count = self.recent_events.len() - self.max_recent_events;
            self.recent_events.drain(0..drain_count);
        }

        alert
    }

    pub fn recent_events(&self) -> &[SecurityEvent] {
        &self.recent_events
    }

    fn correlate(&self, incoming: &SecurityEvent) -> Option<CorrelatedAlert> {
        let subject = incoming.subject.as_deref()?.trim();
        if subject.is_empty() {
            return None;
        }

        let incoming_ts = parse_timestamp(&incoming.timestamp)?;
        let window_start = incoming_ts - Duration::minutes(CORRELATION_WINDOW_MINUTES);

        let mut matched: Vec<&SecurityEvent> = Vec::new();
        let mut distinct_modules: HashSet<ModuleId> = HashSet::new();
        distinct_modules.insert(incoming.module_id);

        for ev in &self.recent_events {
            let Some(ev_subject) = ev.subject.as_deref() else {
                continue;
            };
            if !ev_subject.eq_ignore_ascii_case(subject) {
                continue;
            }
            let Some(ev_ts) = parse_timestamp(&ev.timestamp) else {
                continue;
            };
            if ev_ts < window_start || ev_ts > incoming_ts + Duration::minutes(1) {
                continue;
            }
            distinct_modules.insert(ev.module_id);
            matched.push(ev);
        }

        // Exige evidência de pelo menos 2 módulos distintos para correlação cruzada.
        if distinct_modules.len() < 2 {
            return None;
        }

        let mut all_events: Vec<&SecurityEvent> = matched;
        all_events.push(incoming);

        let (confidence, combined_severity) = compute_confidence(&all_events, distinct_modules.len());

        // Limiar mínimo para evitar transformar ruído/coincidências em alerta.
        if confidence < 0.45 {
            return None;
        }

        let mut source_modules: Vec<ModuleId> = distinct_modules.into_iter().collect();
        source_modules.sort_by_key(|m| m.as_str());

        let event_ids: Vec<String> = all_events.iter().map(|e| e.id.clone()).collect();
        let module_names: Vec<&str> = source_modules.iter().map(|m| m.as_str()).collect();

        let title = if source_modules.len() >= 3 {
            "Atividade correlacionada entre múltiplos módulos".to_string()
        } else {
            "Possível relação entre eventos de segurança".to_string()
        };

        let summary = format!(
            "{} eventos relacionados a \"{}\" foram observados em {} módulos em uma janela de {} minutos.",
            all_events.len(),
            subject,
            source_modules.len(),
            CORRELATION_WINDOW_MINUTES
        );

        let reason = format!(
            "O Sentinela Intelligence agrupou evidências dos módulos ({}) considerando confiabilidade individual de cada sinal.",
            module_names.join(", ")
        );

        let recommendation = if combined_severity >= Severity::High {
            "Analise o programa ou arquivo relacionado imediatamente antes de continuar utilizando-o. Esta análise indica risco elevado, mas não substitui verificação adicional."
        } else {
            "Revise os detalhes na aba Atividades. Caso reconheça a ação como legítima, ela pode ser ignorada."
        }
        .to_string();

        Some(CorrelatedAlert {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            severity: combined_severity,
            title,
            summary,
            reason,
            recommendation,
            subject: subject.to_string(),
            confidence,
            source_modules,
            event_ids,
        })
    }
}

fn compute_confidence(events: &[&SecurityEvent], distinct_module_count: usize) -> (f32, Severity) {
    let mut best_severity = Severity::Info;
    let mut weighted_sum = 0.0_f32;
    let mut reliability_sum = 0.0_f32;
    let mut by_module_max: HashMap<ModuleId, f32> = HashMap::new();

    for ev in events {
        if ev.severity > best_severity {
            best_severity = ev.severity;
        }
        let rel = ev.reliability.clamp(0.0, 1.0);
        let sev_norm = (ev.severity.weight() as f32) / 80.0;
        weighted_sum += rel * sev_norm;
        reliability_sum += rel;

        let entry = by_module_max.entry(ev.module_id).or_insert(0.0);
        if rel > *entry {
            *entry = rel;
        }
    }

    let avg_weighted = if reliability_sum > 0.0 {
        weighted_sum / (events.len() as f32)
    } else {
        0.0
    };

    // Bônus controlado por diversidade de fontes confiáveis.
    let diversity_bonus = ((distinct_module_count.saturating_sub(1)) as f32 * 0.18).min(0.40);
    let confidence = (avg_weighted + diversity_bonus).clamp(0.0, 0.95);

    let elevated_severity = if confidence >= 0.78 && distinct_module_count >= 3 {
        Severity::Critical
    } else if confidence >= 0.62 && best_severity >= Severity::Medium {
        Severity::High
    } else {
        best_severity
    };

    ((confidence * 100.0).round() / 100.0, elevated_severity)
}

fn parse_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_event(module_id: ModuleId, subject: &str, severity: Severity, reliability: f32) -> SecurityEvent {
        SecurityEvent {
            id: uuid::Uuid::new_v4().to_string(),
            module_id,
            timestamp: Utc::now().to_rfc3339(),
            severity,
            title: "Evento de teste".to_string(),
            description: "Descrição de teste".to_string(),
            subject: Some(subject.to_string()),
            reliability,
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn single_module_event_does_not_correlate() {
        let mut engine = SentinelaIntelligence::new(100);
        let ev1 = make_event(ModuleId::DownloadsInspector, "suspeito.exe", Severity::High, 0.9);
        assert!(engine.ingest(ev1).is_none());
    }

    #[test]
    fn cross_module_events_with_high_reliability_correlate() {
        let mut engine = SentinelaIntelligence::new(100);
        let ev1 = make_event(ModuleId::DownloadsInspector, "suspeito.exe", Severity::High, 0.85);
        let ev2 = make_event(ModuleId::MiniFim, "suspeito.exe", Severity::Medium, 0.8);
        let ev3 = make_event(ModuleId::MiniFirewall, "suspeito.exe", Severity::High, 0.9);

        assert!(engine.ingest(ev1).is_none());
        let first_alert = engine.ingest(ev2);
        assert!(first_alert.is_some());
        let second_alert = engine.ingest(ev3).expect("should correlate 3 modules");
        assert_eq!(second_alert.source_modules.len(), 3);
        assert!(second_alert.confidence >= 0.78);
        assert_eq!(second_alert.severity, Severity::Critical);
    }

    #[test]
    fn low_reliability_noise_does_not_trigger_alert() {
        let mut engine = SentinelaIntelligence::new(100);
        let ev1 = make_event(ModuleId::DownloadsInspector, "app.exe", Severity::Info, 0.2);
        let ev2 = make_event(ModuleId::MiniFim, "app.exe", Severity::Info, 0.2);
        assert!(engine.ingest(ev1).is_none());
        assert!(engine.ingest(ev2).is_none());
    }
}
