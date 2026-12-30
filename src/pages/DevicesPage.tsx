import { Cpu } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';

export function DevicesPage() {
  return (
    <EmptyState
      icon={Cpu}
      title="Controle de Dispositivos — Marco 3"
      description="Os módulos Vigília de Webcam e Microfone e Trava de USB serão implementados no Marco 3, utilizando APIs nativas do Windows 11, lista de dispositivos confiáveis e mecanismos seguros de recuperação para evitar bloqueio acidental de teclados ou mouses."
    />
  );
}
