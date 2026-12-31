import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';

export interface Option<T> { value: T; label: string; icon?: ReactNode }

interface Props<T> {
  label: string;
  value: T;
  options: Option<T>[];
  onChange: (value: T) => void;
  /** Mostra o rótulo só para leitores de tela (usado nas barras de filtro). */
  compact?: boolean;
  placeholder?: string;
}

export function Select<T extends string | number | null>({
  label, value, options, onChange, compact, placeholder = 'Escolha',
}: Props<T>) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const typed = useRef({ text: '', at: 0 });
  const selected = options.find((option) => option.value === value);

  useEffect(() => {
    if (!open) return;
    const close = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('pointerdown', close);
    return () => document.removeEventListener('pointerdown', close);
  }, [open]);

  useEffect(() => {
    if (open) list.current?.children[active]?.scrollIntoView({ block: 'nearest' });
  }, [open, active]);

  const show = () => {
    setActive(Math.max(0, options.findIndex((option) => option.value === value)));
    setOpen(true);
  };
  const pick = (index: number) => {
    const option = options[index];
    if (option) onChange(option.value);
    setOpen(false);
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const { key } = event;
    if (key === 'Escape' && open) {
      // Fecha só a lista, não a janela em volta.
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
    } else if (key === 'Tab') {
      setOpen(false);
    } else if (['ArrowDown', 'ArrowUp', 'Enter', ' ', 'Home', 'End'].includes(key)) {
      event.preventDefault();
      if (!open) return show();
      if (key === 'Enter' || key === ' ') return pick(active);
      const last = options.length - 1;
      setActive((index) =>
        key === 'Home' ? 0 : key === 'End' ? last
          : key === 'ArrowDown' ? Math.min(last, index + 1) : Math.max(0, index - 1));
    } else if (key.length === 1 && !event.ctrlKey && !event.metaKey) {
      const now = Date.now();
      typed.current = { text: (now - typed.current.at < 700 ? typed.current.text : '') + key.toLowerCase(), at: now };
      const found = options.findIndex((option) => option.label.toLowerCase().startsWith(typed.current.text));
      if (found >= 0) {
        setOpen(true);
        setActive(found);
      }
    }
  };

  return (
    <div className={`select ${compact ? 'select-compact' : 'field'}`} ref={root}>
      <span id={`${id}-label`} className={compact ? 'sr-only' : 'field-label'}>{label}</span>
      <button
        type="button"
        className="select-button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={`${id}-list`}
        aria-labelledby={`${id}-label ${id}-value`}
        aria-activedescendant={open ? `${id}-${active}` : undefined}
        onClick={() => (open ? setOpen(false) : show())}
        onKeyDown={onKeyDown}
      >
        {selected?.icon}
        <span id={`${id}-value`} className={selected ? 'select-value' : 'select-value muted'}>
          {selected?.label ?? placeholder}
        </span>
        <ChevronDown size={16} className="select-chevron" aria-hidden />
      </button>
      {open && (
        <ul className="select-list" role="listbox" id={`${id}-list`} aria-labelledby={`${id}-label`} ref={list}>
          {options.map((option, index) => (
            <li
              key={String(option.value)}
              id={`${id}-${index}`}
              role="option"
              aria-selected={option.value === value}
              className={index === active ? 'active' : undefined}
              onPointerMove={() => setActive(index)}
              onClick={() => pick(index)}
            >
              {option.icon}
              <span className="select-value">{option.label}</span>
              {option.value === value && <Check size={16} aria-hidden />}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
