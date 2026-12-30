import { Bell, RefreshCw, Settings } from 'lucide-react';
import type { NavSection } from '@/types/sentinela';

interface HeaderProps {
  title: string;
  subtitle: string;
  alertsCount: number;
  connected: boolean;
  onRefresh: () => void;
  onNavigate: (section: NavSection) => void;
}

export function Header({
  title,
  subtitle,
  alertsCount,
  connected,
  onRefresh,
  onNavigate,
}: HeaderProps) {
  return (
    <header className="flex items-center justify-between border-b border-sentinela-border bg-sentinela-bg/90 px-6 py-4 backdrop-blur">
      <div>
        <h1 className="text-xl font-semibold tracking-tight text-sentinela-text">
          {title}
        </h1>
        <p className="mt-0.5 text-xs text-sentinela-textMuted">{subtitle}</p>
      </div>

      <div className="flex items-center gap-2.5">
        <span
          className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${
            connected
              ? 'border-sentinela-green/30 bg-sentinela-green/10 text-sentinela-green'
              : 'border-sentinela-yellow/30 bg-sentinela-yellow/10 text-sentinela-yellow'
          }`}
        >
          <span
            className={`h-1.5 w-1.5 rounded-full ${
              connected ? 'bg-sentinela-green' : 'bg-sentinela-yellow'
            }`}
            aria-hidden="true"
          />
          {connected ? 'Núcleo conectado' : 'Sem núcleo desktop'}
        </span>

        <button
          type="button"
          onClick={onRefresh}
          aria-label="Atualizar dados"
          className="flex h-9 w-9 items-center justify-center rounded-lg border border-sentinela-border bg-sentinela-surface text-sentinela-textMuted transition-colors hover:border-sentinela-blue hover:text-sentinela-text"
        >
          <RefreshCw className="h-4 w-4" aria-hidden="true" />
        </button>

        <button
          type="button"
          onClick={() => onNavigate('activities')}
          aria-label={`Ver alertas (${alertsCount})`}
          className="relative flex h-9 w-9 items-center justify-center rounded-lg border border-sentinela-border bg-sentinela-surface text-sentinela-textMuted transition-colors hover:border-sentinela-blue hover:text-sentinela-text"
        >
          <Bell className="h-4 w-4" aria-hidden="true" />
          {alertsCount > 0 && (
            <span className="absolute -right-1 -top-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-sentinela-red px-1 text-[10px] font-bold text-white">
              {alertsCount}
            </span>
          )}
        </button>

        <button
          type="button"
          onClick={() => onNavigate('settings')}
          aria-label="Abrir configurações"
          className="flex h-9 w-9 items-center justify-center rounded-lg border border-sentinela-border bg-sentinela-surface text-sentinela-textMuted transition-colors hover:border-sentinela-blue hover:text-sentinela-text"
        >
          <Settings className="h-4 w-4" aria-hidden="true" />
        </button>
      </div>
    </header>
  );
}
