import type { InputHTMLAttributes, ReactNode } from 'react';
import { brl } from '../format';

interface FieldProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'onChange' | 'value'> {
  label: string;
  hint?: ReactNode;
  value: string | number;
  onChange: (value: string) => void;
}

export function Field({ label, hint, value, onChange, ...input }: FieldProps) {
  return (
    <label className="field">
      <span className="field-label">{label}</span>
      <input className="input" value={value} onChange={(event) => onChange(event.target.value)} {...input} />
      {hint && <span className="field-hint">{hint}</span>}
    </label>
  );
}

/** Digita como em app de banco: os números entram pela direita, já em centavos. */
export function MoneyField({ label, cents, onChange, autoFocus, big, signed }: {
  label: string; cents: number; onChange: (cents: number) => void; autoFocus?: boolean; big?: boolean; signed?: boolean;
}) {
  return (
    <label className="field">
      <span className="field-label">{label}</span>
      <input
        className={`input ${big ? 'input-big' : ''}`}
        inputMode={signed ? 'text' : 'numeric'}
        autoFocus={autoFocus}
        value={brl(cents)}
        onChange={(event) => {
          const text = event.target.value;
          const value = Number(text.replace(/\D/g, '').slice(-12));
          onChange(signed && text.includes('-') ? -value : value);
        }}
      />
    </label>
  );
}

export function Segmented<T extends string>({ label, value, options, onChange }: {
  label: string; value: T; options: { value: T; label: string }[]; onChange: (value: T) => void;
}) {
  return (
    <div className="segmented" role="group" aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

export function Toggle({ label, checked, onChange }: {
  label: string; checked: boolean; onChange: (checked: boolean) => void;
}) {
  return (
    <label className="toggle">
      <input type="checkbox" role="switch" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      <span>{label}</span>
    </label>
  );
}

export function Empty({ icon, title, children }: { icon: ReactNode; title: string; children?: ReactNode }) {
  return (
    <div className="empty">
      {icon}
      <strong>{title}</strong>
      {children && <p>{children}</p>}
    </div>
  );
}
