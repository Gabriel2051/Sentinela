import type { ModuleDescriptor, ProtectionLayer, SecurityProfile } from '@/types/sentinela';
import { LAYER_LABELS, PROFILE_LABELS } from '@/utils/labels';
import { ModuleCard } from '@/components/ModuleCard';
import { Marco2ToolsPanel } from '@/components/Marco2ToolsPanel';

interface ProtectionPageProps {
  modules: ModuleDescriptor[];
  activeProfile: SecurityProfile;
  onSelectProfile: (profile: SecurityProfile) => void;
  onToggleModule: (module: ModuleDescriptor, next: boolean) => void;
  onDataChanged: () => void;
}

const LAYER_ORDER: ProtectionLayer[] = ['diagnostic', 'entry', 'peripherals', 'containment'];
const PROFILES: Array<{ id: SecurityProfile; desc: string }> = [
  {
    id: 'balanced',
    desc: 'Prioriza os principais mecanismos preventivos e de monitoramento com baixo impacto.',
  },
  {
    id: 'reinforced',
    desc: 'Inclui camadas adicionais de controle de periféricos e integridade (Marcos 2 e 3).',
  },
  {
    id: 'custom',
    desc: 'Controle individual por módulo sem desativar proteções nativas do Windows.',
  },
];

export function ProtectionPage({
  modules,
  activeProfile,
  onSelectProfile,
  onToggleModule,
  onDataChanged,
}: ProtectionPageProps) {
  return (
    <div className="space-y-6">
      <Marco2ToolsPanel onDataChanged={onDataChanged} />

      <section>
        <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
          Perfis de proteção
        </h2>
        <div className="grid gap-3 md:grid-cols-3">
          {PROFILES.map((profile) => {
            const active = activeProfile === profile.id;
            return (
              <button
                key={profile.id}
                type="button"
                onClick={() => onSelectProfile(profile.id)}
                className={`rounded-xl border p-4 text-left transition-colors ${
                  active
                    ? 'border-sentinela-blue bg-sentinela-blue/10'
                    : 'border-sentinela-border bg-sentinela-surface hover:border-sentinela-blue/60'
                }`}
              >
                <p className="text-sm font-semibold text-sentinela-text">
                  {PROFILE_LABELS[profile.id]}
                </p>
                <p className="mt-1 text-xs leading-relaxed text-sentinela-textMuted">
                  {profile.desc}
                </p>
              </button>
            );
          })}
        </div>
      </section>

      {LAYER_ORDER.map((layer) => {
        const layerModules = modules.filter((m) => m.layer === layer);
        if (layerModules.length === 0) return null;
        return (
          <section key={layer}>
            <h2 className="mb-3 text-sm font-semibold text-sentinela-text">
              {LAYER_LABELS[layer]}
            </h2>
            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
              {layerModules.map((mod) => (
                <ModuleCard key={mod.id} module={mod} onToggle={onToggleModule} />
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}
