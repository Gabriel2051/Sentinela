interface ToggleSwitchProps {
  checked: boolean;
  disabled?: boolean;
  label: string;
  onChange: (next: boolean) => void;
}

export function ToggleSwitch({
  checked,
  disabled = false,
  label,
  onChange,
}: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full border transition-colors focus:outline-none focus:ring-2 focus:ring-sentinela-blue focus:ring-offset-2 focus:ring-offset-sentinela-bg ${
        disabled
          ? 'cursor-not-allowed border-sentinela-border bg-sentinela-bgSecondary opacity-50'
          : checked
            ? 'cursor-pointer border-sentinela-blue bg-sentinela-blue'
            : 'cursor-pointer border-sentinela-border bg-sentinela-bgSecondary'
      }`}
    >
      <span
        className={`inline-block h-4 w-4 transform rounded-full bg-sentinela-text transition-transform ${
          checked ? 'translate-x-6' : 'translate-x-1'
        }`}
      />
    </button>
  );
}
