import type { ModuleDescriptor } from '@/types/sentinela';
import { PRIVILEGE_LABELS } from '@/utils/labels';
import { ImplementationBadge, ModuleStateBadge } from './StatusBadge';
import { ToggleSwitch } from './ToggleSwitch';

interface ModuleCardProps {
  module: ModuleDescriptor;
  onToggle?: (module: ModuleDescriptor, next: boolean) => void;
  compact?: boolean;
}

export function ModuleCard({ module, onToggle, compact = false }: ModuleCardProps) {
  const canToggle =
    module.implementation_status === 'implemented' ||
    module.implementation_status === 'partial';

  return (
    <article className="sentinela-card flex flex-col justify-between p-4">
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <h3 className="truncate text-sm font-semibold text-sentinela-text">
              {module.name}
            </h3>
            <div className="mt-1.5 flex flex-wrap items-center gap-1.5">
              <ModuleStateBadge state={module.state} />
              <ImplementationBadge status={module.implementation_status} />
            </div>
          </div>
          {onToggle && (
            <ToggleSwitch
              checked={module.enabled}
              disabled={!canToggle}
              label={`Alternar módulo ${module.name}`}
              onChange={(next) => onToggle(module, next)}
            />
          )}
        </div>

        <p className="mt-3 text-xs leading-relaxed text-sentinela-textMuted">
          {module.description}
        </p>

        {!compact && (
          <p className="mt-2.5 rounded-lg bg-sentinela-bgSecondary px-2.5 py-2 text-[11px] leading-relaxed text-sentinela-textMuted">
            {module.status_note}
          </p>
        )}
      </div>

      <div className="mt-3 flex items-center justify-between border-t border-sentinela-border/70 pt-2.5 text-[11px] text-sentinela-textMuted">
        <span>Marco {module.milestone}</span>
        <span>{PRIVILEGE_LABELS[module.privilege_level]}</span>
      </div>
    </article>
  );
}
