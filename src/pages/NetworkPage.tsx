import { Network } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';

export function NetworkPage() {
  return (
    <EmptyState
      icon={Network}
      title="Mini-Firewall Visual — Marco 3"
      description="A listagem real de conexões ativas por aplicativo e o controle de regras via Windows Firewall API / serviço privilegiado serão entregues no Marco 3, sempre com confirmação explícita e opção de restauração segura."
    />
  );
}
