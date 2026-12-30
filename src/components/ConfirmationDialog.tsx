interface ConfirmationDialogProps {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  cancelLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmationDialog({
  open,
  title,
  description,
  confirmLabel = 'Confirmar',
  cancelLabel = 'Cancelar',
  onConfirm,
  onCancel,
}: ConfirmationDialogProps) {
  if (!open) return null;
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-dialog-title"
    >
      <div className="sentinela-card w-full max-w-md p-5 shadow-2xl">
        <h2
          id="confirm-dialog-title"
          className="text-base font-semibold text-sentinela-text"
        >
          {title}
        </h2>
        <p className="mt-2 text-xs leading-relaxed text-sentinela-textMuted">
          {description}
        </p>
        <div className="mt-5 flex justify-end gap-2">
          <button
            type="button"
            onClick={onCancel}
            className="rounded-lg border border-sentinela-border bg-sentinela-bgSecondary px-3.5 py-2 text-xs font-medium text-sentinela-text hover:border-sentinela-textMuted"
          >
            {cancelLabel}
          </button>
          <button
            type="button"
            onClick={onConfirm}
            className="rounded-lg bg-sentinela-blue px-3.5 py-2 text-xs font-medium text-white hover:bg-sentinela-blueLight"
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
