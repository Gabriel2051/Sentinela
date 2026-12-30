import type {
  ImplementationStatus,
  ModuleState,
  PrivilegeLevel,
  ProtectionLayer,
  SecurityProfile,
  Severity,
} from '@/types/sentinela';

export const LAYER_LABELS: Record<ProtectionLayer, string> = {
  entry: 'Camada de Entrada',
  peripherals: 'Periféricos e Dados em Uso',
  containment: 'Contenção Ativa',
  diagnostic: 'Diagnóstico e Controle',
};

export const IMPLEMENTATION_LABELS: Record<ImplementationStatus, string> = {
  implemented: 'Implementado',
  partial: 'Parcial',
  simulated: 'Simulado',
  planned: 'Planejado',
  blocked: 'Bloqueado',
};

export const STATE_LABELS: Record<ModuleState, string> = {
  active: 'Ativo',
  disabled: 'Desativado',
  initializing: 'Inicializando',
  monitoring: 'Monitorando',
  protecting: 'Protegendo',
  attention_required: 'Atenção necessária',
  error: 'Erro',
  unavailable: 'Indisponível',
};

export const PRIVILEGE_LABELS: Record<PrivilegeLevel, string> = {
  standard_user: 'Usuário comum',
  elevated_optional: 'Elevação opcional',
  elevated_required: 'Requer serviço privilegiado',
};

export const PROFILE_LABELS: Record<SecurityProfile, string> = {
  balanced: 'Proteção equilibrada',
  reinforced: 'Proteção reforçada',
  custom: 'Proteção personalizada',
};

export const SEVERITY_LABELS: Record<Severity, string> = {
  info: 'Informativo',
  low: 'Baixo',
  medium: 'Médio',
  high: 'Elevado',
  critical: 'Crítico',
};

export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'short',
  }).format(date);
}
