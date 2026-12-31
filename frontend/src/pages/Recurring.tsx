import { CalendarClock, Pencil, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { Recurring } from '../api';
import { ConfirmDelete, RecurringForm } from '../forms';
import { brl, shortDate } from '../format';
import { useFetch, useStore } from '../store';
import { Empty } from '../ui/fields';
import { CategoryIcon, Dot } from '../ui/icons';

export function RecurringPage() {
  const { source, user, sourceOf, categoryOf } = useStore();
  const { data, error, reload } = useFetch<Recurring[]>('/recurring');
  const [form, setForm] = useState<Recurring | 'new' | null>(null);
  const [deleting, setDeleting] = useState<Recurring | null>(null);
  const items = (data ?? []).filter((item) => source === null || item.source_id === source);
  const total = items.filter((i) => i.active && i.kind === 'out').reduce((sum, i) => sum + i.amount_cents, 0);

  return (
    <div className="stack">
      <section className="card">
        <header className="card-head">
          <h2>Todo mês</h2>
          <span className="muted">Saídas fixas: <b>{brl(total)}</b></span>
          {user.owner && (
            <button type="button" className="button" onClick={() => setForm('new')}><Plus size={16} aria-hidden />Nova</button>
          )}
        </header>
        {error && <Empty icon={null} title={error}><button className="button" onClick={reload}>Tentar de novo</button></Empty>}
        {data && items.length === 0 && (
          <Empty icon={<CalendarClock size={22} />} title="Nenhuma conta fixa">
            Cadastre aluguel, internet ou salário e eles entram sozinhos todo mês.
          </Empty>
        )}
        <ul className="rows">
          {items.map((item) => (
            <li className={`row ${item.active ? '' : 'off'}`} key={item.id}>
              <span className="row-icon"><CategoryIcon name={categoryOf(item.category_id)?.icon} /></span>
              <div className="row-main">
                <span className="row-title">{item.description}</span>
                <span className="row-sub">
                  <Dot color={sourceOf(item.source_id)?.color} />{sourceOf(item.source_id)?.name} ·{' '}
                  {item.active ? `próxima em ${shortDate(item.next_date)}` : 'pausada'}
                </span>
              </div>
              <span className={`amount ${item.kind === 'in' ? 'amount-in' : ''}`}>
                {item.kind === 'in' ? '+' : '−'} {brl(item.amount_cents)}
              </span>
              {user.owner && (
                <span className="row-actions">
                  <button type="button" className="icon-button" onClick={() => setForm(item)}
                    aria-label={`Editar ${item.description}`}><Pencil size={16} /></button>
                  <button type="button" className="icon-button" onClick={() => setDeleting(item)}
                    aria-label={`Excluir ${item.description}`}><Trash2 size={16} /></button>
                </span>
              )}
            </li>
          ))}
        </ul>
      </section>
      {form && <RecurringForm editing={form === 'new' ? undefined : form} onClose={() => setForm(null)} />}
      {deleting && (
        <ConfirmDelete title="Excluir conta fixa" path={`/recurring/${deleting.id}`} done="Conta fixa excluída"
          message={`“${deleting.description}” deixa de ser lançada. O que já entrou no histórico continua lá.`}
          onClose={() => setDeleting(null)} />
      )}
    </div>
  );
}
