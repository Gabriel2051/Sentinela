import { useCallback, useEffect, useState } from 'react';
import type {
  AuditLogEntry,
  CorrelatedAlert,
  ModuleDescriptor,
  NavSection,
  SecurityEvent,
  SecurityProfile,
  SystemOverview,
} from '@/types/sentinela';
import { isTauriRuntime, sentinelaApi } from '@/services/sentinelaApi';
import { Sidebar } from '@/components/Sidebar';
import { Header } from '@/components/Header';
import { ErrorState } from '@/components/ErrorState';
import { ConfirmationDialog } from '@/components/ConfirmationDialog';
import { OverviewPage } from '@/pages/OverviewPage';
import { ProtectionPage } from '@/pages/ProtectionPage';
import { ActivitiesPage } from '@/pages/ActivitiesPage';
import { DevicesPage } from '@/pages/DevicesPage';
import { NetworkPage } from '@/pages/NetworkPage';
import { DiagnosticPage } from '@/pages/DiagnosticPage';
import { SettingsPage } from '@/pages/SettingsPage';

const SECTION_META: Record<NavSection, { title: string; subtitle: string }> = {
  overview: {
    title: 'Visão Geral',
    subtitle: 'Estado real do Sentinela Core e resumo dos módulos de proteção.',
  },
  protection: {
    title: 'Proteção',
    subtitle: 'Gerencie módulos individuais e perfis de segurança.',
  },
  activities: {
    title: 'Atividades',
    subtitle: 'Alertas correlacionados, eventos de segurança e auditoria local.',
  },
  devices: {
    title: 'Dispositivos',
    subtitle: 'Controle de webcam, microfone e dispositivos USB (Marco 3).',
  },
  network: {
    title: 'Rede',
    subtitle: 'Visão simplificada de conexões e regras de firewall (Marco 3).',
  },
  diagnostic: {
    title: 'Diagnóstico',
    subtitle: 'Avaliação transparente da saúde digital do computador (Marco 3).',
  },
  settings: {
    title: 'Configurações',
    subtitle: 'Informações do núcleo, privacidade e processamento local.',
  },
};

export function App() {
  const [section, setSection] = useState<NavSection>('overview');
  const [overview, setOverview] = useState<SystemOverview | null>(null);
  const [events, setEvents] = useState<SecurityEvent[]>([]);
  const [alerts, setAlerts] = useState<CorrelatedAlert[]>([]);
  const [auditLogs, setAuditLogs] = useState<AuditLogEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [feedback, setFeedback] = useState<string | null>(null);
  const [pendingToggle, setPendingToggle] = useState<{
    module: ModuleDescriptor;
    next: boolean;
  } | null>(null);

  const connected = isTauriRuntime() && overview !== null;

  const loadAll = useCallback(async () => {
    setLoading(true);
    setError(null);

    const overviewRes = await sentinelaApi.getOverview();
    if (!overviewRes.ok || !overviewRes.data) {
      setError(overviewRes.error ?? 'Falha ao carregar visão geral do núcleo.');
      setOverview(null);
      setLoading(false);
      return;
    }

    setOverview(overviewRes.data);

    const [evRes, alRes, auRes] = await Promise.all([
      sentinelaApi.listEvents(50),
      sentinelaApi.listCorrelatedAlerts(50),
      sentinelaApi.listAuditLogs(100),
    ]);

    if (evRes.ok && evRes.data) setEvents(evRes.data);
    if (alRes.ok && alRes.data) setAlerts(alRes.data);
    if (auRes.ok && auRes.data) setAuditLogs(auRes.data);
    setLoading(false);
  }, []);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const handleToggleRequest = (module: ModuleDescriptor, next: boolean) => {
    if (!next) {
      setPendingToggle({ module, next });
      return;
    }
    void applyToggle(module, next);
  };

  const applyToggle = async (module: ModuleDescriptor, next: boolean) => {
    setFeedback(null);
    const res = await sentinelaApi.setModuleEnabled(module.id, next);
    if (!res.ok) {
      setFeedback(res.error ?? 'Não foi possível alterar o módulo.');
      return;
    }
    setFeedback(
      `${module.name} foi ${next ? 'ativado' : 'desativado'} com sucesso.`,
    );
    await loadAll();
  };

  const handleSelectProfile = async (profile: SecurityProfile) => {
    setFeedback(null);
    const res = await sentinelaApi.setSecurityProfile(profile);
    if (!res.ok) {
      setFeedback(res.error ?? 'Não foi possível alterar o perfil.');
      return;
    }
    await loadAll();
  };

  const meta = SECTION_META[section];

  return (
    <div className="flex h-full min-h-screen bg-sentinela-bg text-sentinela-text">
      <Sidebar
        activeSection={section}
        onSelect={setSection}
        version={overview?.app_version ?? '0.1.0'}
      />

      <div className="flex min-w-0 flex-1 flex-col">
        <Header
          title={meta.title}
          subtitle={meta.subtitle}
          alertsCount={alerts.length}
          connected={connected}
          onRefresh={() => void loadAll()}
          onNavigate={setSection}
        />

        <main className="flex-1 overflow-y-auto p-6">
          {feedback && (
            <div
              role="status"
              className="mb-4 rounded-lg border border-sentinela-blue/30 bg-sentinela-blue/10 px-4 py-2.5 text-xs text-sentinela-blueLight"
            >
              {feedback}
            </div>
          )}

          {loading ? (
            <div className="sentinela-card p-6 text-xs text-sentinela-textMuted">
              Carregando estado real do núcleo Sentinela…
            </div>
          ) : error && !overview ? (
            <ErrorState
              title="Núcleo desktop não conectado"
              message={error}
              onRetry={() => void loadAll()}
            />
          ) : overview ? (
            <>
              {section === 'overview' && (
                <OverviewPage
                  overview={overview}
                  onNavigate={setSection}
                  onToggleModule={handleToggleRequest}
                />
              )}
              {section === 'protection' && (
                <ProtectionPage
                  modules={overview.modules_summary}
                  activeProfile={overview.active_profile}
                  onSelectProfile={(p) => void handleSelectProfile(p)}
                  onToggleModule={handleToggleRequest}
                  onDataChanged={() => void loadAll()}
                />
              )}
              {section === 'activities' && (
                <ActivitiesPage
                  events={events}
                  alerts={alerts}
                  auditLogs={auditLogs}
                />
              )}
              {section === 'devices' && <DevicesPage />}
              {section === 'network' && <NetworkPage />}
              {section === 'diagnostic' && <DiagnosticPage />}
              {section === 'settings' && (
                <SettingsPage
                  activeProfile={overview.active_profile}
                  platform={overview.target_platform}
                  version={overview.app_version}
                />
              )}
            </>
          ) : null}
        </main>
      </div>

      <ConfirmationDialog
        open={pendingToggle !== null}
        title="Confirmar desativação"
        description={
          pendingToggle
            ? `Tem certeza de que deseja desativar "${pendingToggle.module.name}"? A alteração ficará registrada na auditoria local.`
            : ''
        }
        confirmLabel="Desativar"
        onCancel={() => setPendingToggle(null)}
        onConfirm={() => {
          const target = pendingToggle;
          setPendingToggle(null);
          if (target) void applyToggle(target.module, target.next);
        }}
      />
    </div>
  );
}
