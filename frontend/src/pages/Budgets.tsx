import { Pencil, Plus, Target, Trash2, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { api, type Budget } from '../api';
import { ConfirmDelete } from '../forms';
import { brl } from '../format';
import { useFetch, useStore } from '../store';
import { Dialog } from '../ui/Dialog';
import { Empty, MoneyField } from '../ui/fields';
import { CategoryIcon, Dot } from '../ui/icons';
import { Select } from '../ui/Select';

export function BudgetMeter({ budget, onEdit, onDelete }: {
  budget: Budget; onEdit?: () => void; onDelete?: () => void;
}) {
  const { categoryOf, sourceOf } = useStore();
  const category = categoryOf(budget.category_id);
  const source = sourceOf(budget.source_id);
  const percent = Math.floor((budget.spent_cents / budget.limit_cents) * 100);
  const state = percent > 100 ? 'over' : percent >= 80 ? 'near' : 'ok';
  const left = budget.limit_cents - budget.spent_cents;
  return (
    <li className={`meter meter-${state}`}>
      <div className="meter-head">
        <CategoryIcon name={category?.icon} />
        <span className="row-title">{category?.name}</span>
        <span className="row-sub"><Dot color={source?.color} />{source?.name}</span>
        {onEdit && onDelete && (
          <span className="row-actions">
            <button type="button" className="icon-button" onClick={onEdit}
              aria-label={`Editar limite de ${category?.name}`}><Pencil size={16} /></button>
            <button type="button" className="icon-button" onClick={onDelete}
              aria-label={`Excluir limite de ${category?.name}`}><Trash2 size={16} /></button>
          </span>
        )}
      </div>
      <span className="meter-track" role="meter" aria-valuemin={0} aria-valuemax={100}
        aria-valuenow={Math.min(100, percent)} aria-label={`${category?.name}: ${percent}% do limite`}>
        <span style={{ width: `${Math.min(100, percent)}%` }} />
      </span>
      <div className="meter-foot">
        <span>{brl(budget.spent_cents)} de {brl(budget.limit_cents)}</span>
        <span>
          {state !== 'ok' && <TriangleAlert size={13} aria-hidden />}
          {left >= 0 ? `restam ${brl(left)}` : `passou ${brl(-left)}`}
        </span>
      </div>
    </li>
  );
}

export function Budgets() {
  const { month, source, user, categoryOf } = useStore();
  const { data, error, loading, reload } = useFetch<Budget[]>(`/budgets?month=${month}`);
  const [form, setForm] = useState<Budget | 'new' | null>(null);
  const [deleting, setDeleting] = useState<Budget | null>(null);
  const items = (data ?? []).filter((item) => source === null || item.source_id === source);

  return (
    <div className="stack">
      <section className={`card ${loading && data ? 'loading' : ''}`}>
        <header className="card-head">
          <h2>Limite por categoria</h2>
          {user.owner && (
            <button type="button" className="button" onClick={() => setForm('new')}><Plus size={16} aria-hidden />Novo</button>
          )}
        </header>
        {error && <Empty icon={null} title={error}><button className="button" onClick={reload}>Tentar de novo</button></Empty>}
        {data && items.length === 0 && (
          <Empty icon={<Target size={22} />} title="Nenhum limite definido">
            Ao chegar em 80%, o WhatsApp avisa na hora do lançamento.
          </Empty>
        )}
        <ul className="meters meters-wide">
          {items.map((item) => (
            <BudgetMeter key={item.id} budget={item}
              onEdit={user.owner ? () => setForm(item) : undefined}
              onDelete={user.owner ? () => setDeleting(item) : undefined} />
          ))}
        </ul>
      </section>
      {form && <BudgetForm editing={form === 'new' ? undefined : form} onClose={() => setForm(null)} />}
      {deleting && (
        <ConfirmDelete title="Excluir limite" path={`/budgets/${deleting.id}`} done="Limite excluído"
          message={`O limite de ${categoryOf(deleting.category_id)?.name} será removido. Os lançamentos continuam.`}
          onClose={() => setDeleting(null)} />
      )}
    </div>
  );
}

function BudgetForm({ editing, onClose }: { editing?: Budget; onClose: () => void }) {
  const store = useStore();
  const categories = store.categories.filter((c) => c.kind === 'out');
  const [source, setSource] = useState(
    editing?.source_id ?? store.source ?? store.sources.find((s) => s.is_default)?.id ?? 0,
  );
  const [category, setCategory] = useState(editing?.category_id ?? categories[0]?.id ?? 0);
  const [limit, setLimit] = useState(editing?.limit_cents ?? 0);
  return (
    <Dialog title={editing ? 'Editar limite' : 'Novo limite'} onClose={onClose}
      onSubmit={async () => {
        await api.post('/budgets', { source_id: source, category_id: category, limit_cents: limit });
        await store.refresh();
        store.notify('Limite salvo');
      }}>
      <MoneyField big autoFocus label="Limite por mês" cents={limit} onChange={setLimit} />
      {!editing && (
        <div className="field-row">
          <Select label="Fonte" value={source} onChange={setSource}
            options={store.sources.filter((s) => !s.archived)
              .map((s) => ({ value: s.id, label: s.name, icon: <Dot color={s.color} /> }))} />
          <Select label="Categoria" value={category} onChange={setCategory}
            options={categories.map((c) => ({ value: c.id, label: c.name, icon: <CategoryIcon name={c.icon} /> }))} />
        </div>
      )}
    </Dialog>
  );
}
