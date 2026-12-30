import { Shield } from 'lucide-react';
import type { SecurityProfile } from '@/types/sentinela';
import { PROFILE_LABELS } from '@/utils/labels';

interface SettingsPageProps {
  activeProfile: SecurityProfile;
  platform: string;
  version: string;
}

export function SettingsPage({
  activeProfile,
  platform,
  version,
}: SettingsPageProps) {
  return (
    <div className="space-y-4">
      <section className="sentinela-card p-5">
        <div className="flex items-start gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-sentinela-blue/15 text-sentinela-blueLight">
            <Shield className="h-5 w-5" aria-hidden="true" />
          </div>
          <div>
            <h2 className="text-sm font-semibold text-sentinela-text">
              Informações da instalação
            </h2>
            <p className="mt-1 text-xs text-sentinela-textMuted">
              Versão do Sentinela Core: <strong className="text-sentinela-text">{version}</strong>
            </p>
            <p className="mt-0.5 text-xs text-sentinela-textMuted">
              Plataforma-alvo: <strong className="text-sentinela-text">{platform}</strong>
            </p>
            <p className="mt-0.5 text-xs text-sentinela-textMuted">
              Perfil atual:{' '}
              <strong className="text-sentinela-text">{PROFILE_LABELS[activeProfile]}</strong>
            </p>
          </div>
        </div>
      </section>

      <section className="sentinela-card p-5">
        <h2 className="text-sm font-semibold text-sentinela-text">
          Privacidade e processamento local
        </h2>
        <ul className="mt-2 space-y-1.5 text-xs leading-relaxed text-sentinela-textMuted">
          <li>• Nenhuma telemetria oculta é coletada pelo Sentinela.</li>
          <li>• Arquivos pessoais nunca são enviados para serviços externos sem consentimento explícito.</li>
          <li>• Senhas, tokens e conteúdos sensíveis não são gravados em texto puro nem nos logs.</li>
          <li>• O processo principal opera em modo de usuário comum, sem privilégios administrativos permanentes.</li>
        </ul>
      </section>
    </div>
  );
}
