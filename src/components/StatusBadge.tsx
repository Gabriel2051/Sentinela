import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  Info,
  ShieldAlert,
  ShieldOff,
  XCircle,
} from 'lucide-react';
import type { ImplementationStatus, ModuleState, Severity } from '@/types/sentinela';
import { IMPLEMENTATION_LABELS, SEVERITY_LABELS, STATE_LABELS } from '@/utils/labels';

export function ModuleStateBadge({ state }: { state: ModuleState }) {
  const config: Record<
    ModuleState,
    { classes: string; icon: typeof CheckCircle2 }
  > = {
    active: {
      classes: 'bg-sentinela-green/15 text-sentinela-green border-sentinela-green/30',
      icon: CheckCircle2,
    },
    monitoring: {
      classes: 'bg-sentinela-green/15 text-sentinela-green border-sentinela-green/30',
      icon: CheckCircle2,
    },
    protecting: {
      classes: 'bg-sentinela-blue/15 text-sentinela-blueLight border-sentinela-blue/30',
      icon: CheckCircle2,
    },
    initializing: {
      classes: 'bg-sentinela-blue/15 text-sentinela-blueLight border-sentinela-blue/30',
      icon: Clock,
    },
    attention_required: {
      classes: 'bg-sentinela-yellow/15 text-sentinela-yellow border-sentinela-yellow/30',
      icon: AlertTriangle,
    },
    error: {
      classes: 'bg-sentinela-red/15 text-sentinela-red border-sentinela-red/30',
      icon: XCircle,
    },
    disabled: {
      classes: 'bg-sentinela-gray/15 text-sentinela-textMuted border-sentinela-gray/30',
      icon: ShieldOff,
    },
    unavailable: {
      classes: 'bg-sentinela-gray/15 text-sentinela-textMuted border-sentinela-gray/30',
      icon: Clock,
    },
  };

  const { classes, icon: Icon } = config[state];
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-medium ${classes}`}
    >
      <Icon className="h-3.5 w-3.5" aria-hidden="true" />
      <span>{STATE_LABELS[state]}</span>
    </span>
  );
}

export function ImplementationBadge({ status }: { status: ImplementationStatus }) {
  const classes: Record<ImplementationStatus, string> = {
    implemented: 'bg-sentinela-green/10 text-sentinela-green border-sentinela-green/25',
    partial: 'bg-sentinela-yellow/10 text-sentinela-yellow border-sentinela-yellow/25',
    simulated: 'bg-sentinela-orange/10 text-sentinela-orange border-sentinela-orange/25',
    planned: 'bg-sentinela-blue/10 text-sentinela-blueLight border-sentinela-blue/25',
    blocked: 'bg-sentinela-red/10 text-sentinela-red border-sentinela-red/25',
  };

  return (
    <span
      className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[11px] font-medium ${classes[status]}`}
    >
      {IMPLEMENTATION_LABELS[status]}
    </span>
  );
}

export function SeverityBadge({ severity }: { severity: Severity }) {
  const config: Record<Severity, { classes: string; icon: typeof Info }> = {
    info: {
      classes: 'bg-sentinela-blue/15 text-sentinela-blueLight border-sentinela-blue/30',
      icon: Info,
    },
    low: {
      classes: 'bg-sentinela-green/15 text-sentinela-green border-sentinela-green/30',
      icon: Info,
    },
    medium: {
      classes: 'bg-sentinela-yellow/15 text-sentinela-yellow border-sentinela-yellow/30',
      icon: AlertTriangle,
    },
    high: {
      classes: 'bg-sentinela-orange/15 text-sentinela-orange border-sentinela-orange/30',
      icon: ShieldAlert,
    },
    critical: {
      classes: 'bg-sentinela-red/15 text-sentinela-red border-sentinela-red/30',
      icon: XCircle,
    },
  };
  const { classes, icon: Icon } = config[severity];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-xs font-medium ${classes}`}
    >
      <Icon className="h-3.5 w-3.5" aria-hidden="true" />
      <span>{SEVERITY_LABELS[severity]}</span>
    </span>
  );
}
