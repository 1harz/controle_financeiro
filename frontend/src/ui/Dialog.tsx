import { X } from 'lucide-react';
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';

interface Props {
  title: string;
  onClose: () => void;
  onSubmit: () => Promise<void>;
  submitLabel?: string;
  danger?: boolean;
  children: ReactNode;
}

/** Janela de formulário sobre o <dialog> nativo: foco preso, Esc e fundo vêm do navegador. */
export function Dialog({ title, onClose, onSubmit, submitLabel = 'Salvar', danger, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const dialog = ref.current;
    if (dialog && !dialog.open) dialog.showModal();
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      await onSubmit();
      onClose();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Algo deu errado.');
      setBusy(false);
    }
  };

  return (
    <dialog
      ref={ref}
      className="dialog"
      aria-label={title}
      onCancel={(event) => { event.preventDefault(); onClose(); }}
      onPointerDown={(event) => event.target === ref.current && onClose()}
    >
      <form onSubmit={submit} noValidate>
        <header className="dialog-head">
          <h2>{title}</h2>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Fechar"><X size={18} /></button>
        </header>
        <div className="dialog-body">{children}</div>
        {error && <p className="form-error" role="alert">{error}</p>}
        <footer className="dialog-foot">
          <button type="button" className="button ghost" onClick={onClose}>Cancelar</button>
          <button type="submit" className={`button ${danger ? 'danger' : 'primary'}`} disabled={busy}>
            {busy ? 'Aguarde…' : submitLabel}
          </button>
        </footer>
      </form>
    </dialog>
  );
}
