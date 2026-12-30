import type { LucideIcon } from 'lucide-react';

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  description: string;
}

export function EmptyState({ icon: Icon, title, description }: EmptyStateProps) {
  return (
    <div className="sentinela-card flex flex-col items-center justify-center px-6 py-10 text-center">
      <div className="mb-3 flex h-11 w-11 items-center justify-center rounded-full bg-sentinela-bgSecondary text-sentinela-textMuted">
        <Icon className="h-5 w-5" aria-hidden="true" />
      </div>
      <h3 className="text-sm font-semibold text-sentinela-text">{title}</h3>
      <p className="mt-1 max-w-md text-xs leading-relaxed text-sentinela-textMuted">
        {description}
      </p>
    </div>
  );
}
