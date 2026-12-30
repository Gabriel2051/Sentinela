import { Activity, ShieldAlert, Terminal } from 'lucide-react';
import type { AuditLogEntry, CorrelatedAlert, SecurityEvent } from '@/types/sentinela';
import { formatDateTime } from '@/utils/labels';
import { EmptyState } from '@/components/EmptyState';
import { SeverityBadge } from '@/components/StatusBadge';

interface ActivitiesPageProps {
  events: SecurityEvent[];
  alerts: CorrelatedAlert[];
  auditLogs: AuditLogEntry[];
}

export function ActivitiesPage({ events, alerts, auditLogs }: ActivitiesPageProps) {
  return (
    <div className="space-y-6">
      <section>
        <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
          Alertas correlacionados (Sentinela Intelligence)
        </h2>
        {alerts.length === 0 ? (
          <EmptyState
            icon={ShieldAlert}
            title="Nenhum alerta correlacionado"
            description="Quando dois ou mais módulos reportarem evidências confiáveis sobre o mesmo arquivo, processo ou domínio na mesma janela de tempo, a análise conjunta aparecerá aqui."
          />
        ) : (
          <div className="space-y-3">
            {alerts.map((alert) => (
              <article key={alert.id} className="sentinela-card p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <SeverityBadge severity={alert.severity} />
                    <h3 className="text-sm font-semibold text-sentinela-text">
                      {alert.title}
                    </h3>
                  </div>
                  <span className="text-[11px] text-sentinela-textMuted">
                    {formatDateTime(alert.timestamp)} • Confiança{' '}
                    {Math.round(alert.confidence * 100)}%
                  </span>
                </div>
                <p className="mt-2 text-xs text-sentinela-text">{alert.summary}</p>
                <p className="mt-1 text-xs text-sentinela-textMuted">{alert.reason}</p>
                <p className="mt-2 rounded-lg bg-sentinela-bgSecondary px-3 py-2 text-xs text-sentinela-blueLight">
                  Recomendação: {alert.recommendation}
                </p>
              </article>
            ))}
          </div>
        )}
      </section>

      <section>
        <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
          Eventos de segurança recentes
        </h2>
        {events.length === 0 ? (
          <EmptyState
            icon={Activity}
            title="Sem eventos registrados"
            description="Eventos reais dos monitores aparecerão aqui à medida que os módulos forem ativados."
          />
        ) : (
          <div className="sentinela-card overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead className="border-b border-sentinela-border text-[11px] uppercase text-sentinela-textMuted">
                <tr>
                  <th className="px-4 py-3">Data/Hora</th>
                  <th className="px-4 py-3">Módulo</th>
                  <th className="px-4 py-3">Gravidade</th>
                  <th className="px-4 py-3">Evento</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-sentinela-border/60">
                {events.map((ev) => (
                  <tr key={ev.id}>
                    <td className="whitespace-nowrap px-4 py-3 text-sentinela-textMuted">
                      {formatDateTime(ev.timestamp)}
                    </td>
                    <td className="px-4 py-3 text-sentinela-text">{ev.module_id}</td>
                    <td className="px-4 py-3">
                      <SeverityBadge severity={ev.severity} />
                    </td>
                    <td className="px-4 py-3">
                      <p className="font-medium text-sentinela-text">{ev.title}</p>
                      <p className="text-sentinela-textMuted">{ev.description}</p>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      <section>
        <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
          Registros de auditoria local
        </h2>
        {auditLogs.length === 0 ? (
          <EmptyState
            icon={Terminal}
            title="Nenhum registro de auditoria disponível"
            description="Ações do núcleo e alterações de configuração ficam gravadas localmente no SQLite."
          />
        ) : (
          <div className="sentinela-card overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead className="border-b border-sentinela-border text-[11px] uppercase text-sentinela-textMuted">
                <tr>
                  <th className="px-4 py-3">Data/Hora</th>
                  <th className="px-4 py-3">Ação</th>
                  <th className="px-4 py-3">Origem</th>
                  <th className="px-4 py-3">Detalhes</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-sentinela-border/60">
                {auditLogs.map((log) => (
                  <tr key={log.id}>
                    <td className="whitespace-nowrap px-4 py-3 text-sentinela-textMuted">
                      {formatDateTime(log.timestamp)}
                    </td>
                    <td className="px-4 py-3 font-mono text-[11px] text-sentinela-blueLight">
                      {log.action}
                    </td>
                    <td className="px-4 py-3 text-sentinela-textMuted">{log.actor}</td>
                    <td className="px-4 py-3 text-sentinela-text">{log.details}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
