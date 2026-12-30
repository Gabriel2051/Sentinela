import { Stethoscope } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';

export function DiagnosticPage() {
  return (
    <EmptyState
      icon={Stethoscope}
      title="Diagnóstico de Segurança — Marco 3"
      description="A nota de saúde digital (0–100) com critérios transparentes, verificação do estado real das proteções nativas do Windows e consulta opcional de e-mail em vazamentos públicos serão implementados no Marco 3. Nenhuma pontuação fictícia é exibida antes disso."
    />
  );
}
