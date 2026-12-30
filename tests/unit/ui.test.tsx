import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { ModuleCard } from '@/components/ModuleCard';
import { EmptyState } from '@/components/EmptyState';
import { Shield } from 'lucide-react';
import type { ModuleDescriptor } from '@/types/sentinela';

describe('Sentinela UI components', () => {
  it('renders honest status and disables toggle for planned modules', () => {
    const plannedModule: ModuleDescriptor = {
      id: 'downloads_inspector',
      name: 'Inspetor de Downloads',
      description: 'Monitora arquivos baixados.',
      layer: 'entry',
      state: 'unavailable',
      implementation_status: 'planned',
      privilege_level: 'standard_user',
      milestone: 2,
      enabled: false,
      status_note: 'Planejado para o Marco 2.',
      last_error: null,
      settings: {},
    };

    const onToggle = vi.fn();
    render(<ModuleCard module={plannedModule} onToggle={onToggle} />);

    expect(screen.getByText('Inspetor de Downloads')).toBeInTheDocument();
    expect(screen.getByText('Planejado')).toBeInTheDocument();
    expect(screen.getByText('Indisponível')).toBeInTheDocument();

    const toggle = screen.getByRole('switch');
    expect(toggle).toBeDisabled();
  });

  it('renders EmptyState with clear title and description', () => {
    render(
      <EmptyState
        icon={Shield}
        title="Sem eventos"
        description="Nenhum evento registrado."
      />,
    );
    expect(screen.getByText('Sem eventos')).toBeInTheDocument();
    expect(screen.getByText('Nenhum evento registrado.')).toBeInTheDocument();
  });
});
