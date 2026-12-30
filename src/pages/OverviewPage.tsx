import { Activity, ArrowRight, ShieldCheck, ShieldOff } from 'lucide-react';
import type { ModuleDescriptor, NavSection, SystemOverview } from '@/types/sentinela';
import { PROFILE_LABELS } from '@/utils/labels';
import { EmptyState } from '@/components/EmptyState';
import { ModuleCard } from '@/components/ModuleCard';

interface OverviewPageProps {
  overview: SystemOverview;
  onNavigate: (section: NavSection) => void;
  onToggleModule: (module: ModuleDescriptor, next: boolean) => void;
}

export function OverviewPage({
  overview,
  onNavigate,
  onToggleModule,
}: OverviewPageProps) {
  const priorityModules = overview.modules_summary.slice(0, 6);

  return (
    <div className="space-y-6">
      {/* Indicador central honesto */}
      <section className="grid gap-4 lg:grid-cols-3">
        <div className="sentinela-card flex flex-col justify-between p-5 lg:col-span-2">
          <div className="flex items-start justify-between gap-4">
            <div>
              <p className="text-xs font-medium uppercase tracking-wider text-sentinela-blueLight">
                Sentinela Core — Marco 1
              </p>
              <h2 className="mt-1 text-lg font-semibold text-sentinela-text">
                Plataforma inicializada e pronta para os módulos de proteção
              </h2>
              <p className="mt-1.5 max-w-2xl text-xs leading-relaxed text-sentinela-textMuted">
                {overview.health_score_note}
              </p>
            </div>
            <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-sentinela-blue/15 text-sentinela-blueLight">
              <ShieldCheck className="h-6 w-6" aria-hidden="true" />
            </div>
          </div>

          <div className="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-4">
            <div className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3">
              <p className="text-[11px] text-sentinela-textMuted">Implementados</p>
              <p className="mt-1 text-xl font-semibold text-sentinela-text">
                {overview.implemented_modules}/{overview.total_modules}
              </p>
            </div>
            <div className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3">
              <p className="text-[11px] text-sentinela-textMuted">Ativos agora</p>
              <p className="mt-1 text-xl font-semibold text-sentinela-green">
                {overview.enabled_modules}
              </p>
            </div>
            <div className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3">
              <p className="text-[11px] text-sentinela-textMuted">Eventos</p>
              <p className="mt-1 text-xl font-semibold text-sentinela-text">
                {overview.recent_events_count}
              </p>
            </div>
            <div className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary p-3">
              <p className="text-[11px] text-sentinela-textMuted">Alertas</p>
              <p className="mt-1 text-xl font-semibold text-sentinela-text">
                {overview.correlated_alerts_count}
              </p>
            </div>
          </div>
        </div>

        <div className="sentinela-card flex flex-col justify-between p-5">
          <div>
            <p className="text-xs font-medium text-sentinela-textMuted">
              Nota de saúde digital
            </p>
            <div className="mt-2 flex items-baseline gap-2">
              <span className="text-3xl font-bold text-sentinela-text">
                {overview.health_score !== null ? overview.health_score : '—'}
              </span>
              <span className="text-xs text-sentinela-textMuted">
                {overview.health_score !== null ? '/ 100' : 'Aguardando Marco 3'}
              </span>
            </div>
            <p className="mt-2 text-xs leading-relaxed text-sentinela-textMuted">
              Perfil selecionado:{' '}
              <strong className="font-medium text-sentinela-text">
                {PROFILE_LABELS[overview.active_profile]}
              </strong>
              .
            </p>
          </div>

          <div className="mt-4 flex flex-col gap-2">
            <button
              type="button"
              onClick={() => onNavigate('protection')}
              className="inline-flex w-full items-center justify-between rounded-lg bg-sentinela-blue px-3.5 py-2 text-xs font-medium text-white transition-colors hover:bg-sentinela-blueLight"
            >
              <span>Gerenciar módulos</span>
              <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
            <button
              type="button"
              onClick={() => onNavigate('activities')}
              className="inline-flex w-full items-center justify-between rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3.5 py-2 text-xs font-medium text-sentinela-text transition-colors hover:border-sentinela-blue"
            >
              <span>Abrir histórico e auditoria</span>
              <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
      </section>

      {/* Cards de módulos */}
      <section>
        <div className="mb-3 flex items-center justify-between">
          <div>
            <h2 className="text-sm font-semibold text-sentinela-text">
              Estado dos módulos de proteção
            </h2>
            <p className="text-xs text-sentinela-textMuted">
              Transparência total: apenas módulos realmente implementados podem ser ativados.
            </p>
          </div>
          <button
            type="button"
            onClick={() => onNavigate('protection')}
            className="text-xs font-medium text-sentinela-blueLight hover:underline"
          >
            Ver todos ({overview.total_modules})
          </button>
        </div>

        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          {priorityModules.map((mod) => (
            <ModuleCard
              key={mod.id}
              module={mod}
              compact
              onToggle={onToggleModule}
            />
          ))}
        </div>
      </section>

      {/* Atividade recente */}
      <section>
        <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
          Atividade recente e Sentinela Intelligence
        </h2>
        {overview.recent_events_count === 0 &&
        overview.correlated_alerts_count === 0 ? (
          <EmptyState
            icon={Activity}
            title="Nenhum evento de segurança registrado ainda"
            description="O motor de correlação Sentinela Intelligence está pronto no núcleo. Eventos reais aparecerão aqui assim que os módulos do Marco 2 (Inspetor de Downloads, Mini-FIM, Escudo de Links e Guardião de Clipboard) entrarem em operação."
          />
        ) : (
          <div className="sentinela-card flex items-center justify-between p-4">
            <div className="flex items-center gap-3">
              <ShieldOff className="h-5 w-5 text-sentinela-blueLight" />
              <p className="text-xs text-sentinela-text">
                Existem {overview.recent_events_count} eventos e{' '}
                {overview.correlated_alerts_count} alertas correlacionados salvos localmente.
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigate('activities')}
              className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3 py-1.5 text-xs font-medium text-sentinela-text hover:border-sentinela-blue"
            >
              Visualizar
            </button>
          </div>
        )}
      </section>
    </div>
  );
}
