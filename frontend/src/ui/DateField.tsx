import { CalendarDays, ChevronLeft, ChevronRight } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react';
import { addDays, addMonths, longDate, monthName, monthWeeks, numericDate } from '../format';
import { useClickAway, useOpensUp } from './popover';

const WEEKDAYS = ['domingo', 'segunda', 'terça', 'quarta', 'quinta', 'sexta', 'sábado'];

export function DateField({ label, value, today, onChange }: {
  label: string; value: string; today: string; onChange: (value: string) => void;
}) {
  const id = useId();
  const [open, setOpen] = useState(false);
  /** Dia com o foco do teclado; o mês visível é o dele. */
  const [cursor, setCursor] = useState(value);
  const root = useRef<HTMLDivElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const moveFocus = useRef(false);
  const month = cursor.slice(0, 7);

  useClickAway(root, open, () => setOpen(false));
  const up = useOpensUp(root, popup, open);

  useEffect(() => {
    if (!open || !moveFocus.current) return;
    moveFocus.current = false;
    popup.current?.querySelector<HTMLElement>(`[data-day="${cursor}"]`)?.focus();
  }, [open, cursor]);

  const show = () => {
    moveFocus.current = true;
    setCursor(value || today);
    setOpen(true);
  };
  const close = () => {
    setOpen(false);
    trigger.current?.focus();
  };
  const pick = (day: string) => {
    onChange(day);
    close();
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      // Fecha só o calendário, não a janela em volta.
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (!(event.target as HTMLElement).dataset.day) return;
    const next = {
      ArrowLeft: () => addDays(cursor, -1),
      ArrowRight: () => addDays(cursor, 1),
      ArrowUp: () => addDays(cursor, -7),
      ArrowDown: () => addDays(cursor, 7),
      PageUp: () => addMonths(cursor, -1),
      PageDown: () => addMonths(cursor, 1),
    }[event.key];
    if (!next) return;
    event.preventDefault();
    moveFocus.current = true;
    setCursor(next());
  };

  return (
    <div className="field date" ref={root}
      onBlur={(event) => {
        if (open && event.relatedTarget && !root.current?.contains(event.relatedTarget)) setOpen(false);
      }}>
      <span id={`${id}-label`} className="field-label">{label}</span>
      <button ref={trigger} type="button" className="select-button" aria-haspopup="dialog" aria-expanded={open}
        aria-labelledby={`${id}-label ${id}-value`} onClick={() => (open ? close() : show())}>
        <CalendarDays size={16} aria-hidden />
        <span id={`${id}-value`} className="select-value">{numericDate(value)}</span>
      </button>
      {open && (
        <div className={`calendar ${up ? 'opens-up' : ''}`} role="dialog" aria-label={label} ref={popup} onKeyDown={onKeyDown}>
          <header>
            <button type="button" className="icon-button" aria-label="Mês anterior"
              onClick={() => setCursor(addMonths(cursor, -1))}><ChevronLeft size={18} /></button>
            <strong aria-live="polite">{monthName(month)}</strong>
            <button type="button" className="icon-button" aria-label="Próximo mês"
              onClick={() => setCursor(addMonths(cursor, 1))}><ChevronRight size={18} /></button>
          </header>
          <div className="calendar-days">
            {WEEKDAYS.map((name) => <abbr key={name} title={name}>{name.slice(0, 3)}</abbr>)}
            {monthWeeks(month).flat().map((day) => (
              <button
                key={day}
                type="button"
                data-day={day}
                tabIndex={day === cursor ? 0 : -1}
                className={day.startsWith(month) ? undefined : 'outside'}
                aria-label={longDate(day)}
                aria-pressed={day === value}
                aria-current={day === today ? 'date' : undefined}
                onClick={() => pick(day)}
              >
                {Number(day.slice(8))}
              </button>
            ))}
          </div>
          <footer>
            <button type="button" className="button ghost" onClick={() => pick(addDays(today, -1))}>Ontem</button>
            <button type="button" className="button ghost" onClick={() => pick(today)}>Hoje</button>
          </footer>
        </div>
      )}
    </div>
  );
}
