import {
  Activity,
  Cpu,
  LayoutDashboard,
  Network,
  Settings,
  Shield,
  ShieldCheck,
  Stethoscope,
} from 'lucide-react';
import type { NavSection } from '@/types/sentinela';

interface SidebarProps {
  activeSection: NavSection;
  onSelect: (section: NavSection) => void;
  version: string;
}

const NAV_ITEMS: Array<{
  id: NavSection;
  label: string;
  icon: typeof LayoutDashboard;
}> = [
  { id: 'overview', label: 'Visão Geral', icon: LayoutDashboard },
  { id: 'protection', label: 'Proteção', icon: ShieldCheck },
  { id: 'activities', label: 'Atividades', icon: Activity },
  { id: 'devices', label: 'Dispositivos', icon: Cpu },
  { id: 'network', label: 'Rede', icon: Network },
  { id: 'diagnostic', label: 'Diagnóstico', icon: Stethoscope },
  { id: 'settings', label: 'Configurações', icon: Settings },
];

export function Sidebar({ activeSection, onSelect, version }: SidebarProps) {
  return (
    <aside className="flex w-60 shrink-0 flex-col border-r border-sentinela-border bg-sentinela-bgSecondary">
      <div className="flex items-center gap-2.5 border-b border-sentinela-border px-5 py-4">
        <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-sentinela-blue/15 text-sentinela-blueLight">
          <Shield className="h-5 w-5" aria-hidden="true" />
        </div>
        <div>
          <span className="block text-sm font-semibold tracking-tight text-sentinela-text">
            Sentinela
          </span>
          <span className="block text-[11px] text-sentinela-textMuted">
            Core v{version}
          </span>
        </div>
      </div>

      <nav className="flex-1 space-y-1 p-3" aria-label="Navegação principal">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeSection === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onSelect(item.id)}
              aria-current={active ? 'page' : undefined}
              className={`flex w-full items-center gap-3 rounded-lg px-3 py-2 text-left text-sm font-medium transition-colors ${
                active
                  ? 'bg-sentinela-blue/15 text-sentinela-blueLight'
                  : 'text-sentinela-textMuted hover:bg-sentinela-surface hover:text-sentinela-text'
              }`}
            >
              <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>

      <div className="border-t border-sentinela-border px-4 py-3 text-[11px] text-sentinela-textMuted">
        <p className="font-medium text-sentinela-text">Windows 11</p>
        <p className="mt-0.5">Modo usuário comum</p>
      </div>
    </aside>
  );
}
