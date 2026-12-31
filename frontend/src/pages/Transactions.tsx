import { ReceiptText, Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { api, type Kind, type Totals, type Transaction } from '../api';
import { ConfirmDelete, TransactionForm } from '../forms';
import { brl, dayLabel, monthBounds, PAYMENTS } from '../format';
import { useFetch, useStore } from '../store';
import { Dialog } from '../ui/Dialog';
import { Empty, Segmented } from '../ui/fields';
import { CategoryIcon } from '../ui/icons';
import { Select } from '../ui/Select';
import { TransactionRow } from './TransactionRow';

const STEP = 50;

export function Transactions() {
  const { month, source, categories, user, today } = useStore();
  const [kind, setKind] = useState<Kind | ''>('');
  const [category, setCategory] = useState<number | null>(null);
  const [payment, setPayment] = useState('');
  const [text, setText] = useState('');
  const [search, setSearch] = useState('');
  const [limit, setLimit] = useState(STEP);
  const [editing, setEditing] = useState<Transaction | null>(null);
  const [deleting, setDeleting] = useState<Transaction | null>(null);

  useEffect(() => {
    const timer = setTimeout(() => setSearch(text.trim()), 250);
    return () => clearTimeout(timer);
  }, [text]);
  useEffect(() => setLimit(STEP), [month, source, kind, category, payment, search]);

  const { from, to } = monthBounds(month);
  const params = new URLSearchParams({ from, to, limit: String(limit) });
  if (source) params.set('source', String(source));
  if (kind) params.set('kind', kind);
  if (category) params.set('category', String(category));
  if (payment) params.set('payment', payment);
  if (search) params.set('q', search);
  const { data, error, loading, reload } = useFetch<{ items: Transaction[]; totals: Totals }>(`/transactions?${params}`);

  const days: [string, Transaction[]][] = [];
  for (const item of data?.items ?? []) {
    const last = days.at(-1);
    if (last?.[0] === item.date) last[1].push(item);
    else days.push([item.date, [item]]);
  }

  return (
    <div className="stack">
      <div className="filters">
        <label className="search">
          <Search size={16} aria-hidden />
          <input type="search" placeholder="Buscar" aria-label="Buscar lançamentos" value={text}
            onChange={(event) => setText(event.target.value)} />
        </label>
        <Segmented<Kind | ''> label="Tipo" value={kind}
          options={[{ value: '', label: 'Tudo' }, { value: 'in', label: 'Entradas' }, { value: 'out', label: 'Saídas' }]}
          onChange={(value) => { setKind(value); setCategory(null); }} />
        <Select compact label="Categoria" value={category} onChange={setCategory}
          options={[
            { value: null, label: 'Todas as categorias' },
            ...categories.filter((c) => !kind || c.kind === kind).map((c) => ({
              value: c.id,
              label: c.name === 'Outros' && !kind ? `Outros (${c.kind === 'in' ? 'entrada' : 'saída'})` : c.name,
              icon: <CategoryIcon name={c.icon} />,
            })),
          ]} />
        <Select compact label="Pagamento" value={payment} onChange={setPayment}
          options={[{ value: '', label: 'Todos os pagamentos' }, ...PAYMENTS.slice(1)]} />
      </div>

      {error && <Empty icon={null} title={error}><button className="button" onClick={reload}>Tentar de novo</button></Empty>}
      {data && (
        <section className={`card ${loading ? 'loading' : ''}`}>
          <p className="list-totals">
            <span>{data.totals.count} {data.totals.count === 1 ? 'lançamento' : 'lançamentos'}</span>
            <span>Entradas <b>{brl(data.totals.income)}</b></span>
            <span>Saídas <b>{brl(data.totals.expense)}</b></span>
          </p>
          {days.length === 0 && (
            <Empty icon={<ReceiptText size={22} />} title="Nenhum lançamento encontrado">Mude o mês ou os filtros.</Empty>
          )}
          {days.map(([date, items]) => (
            <div key={date}>
              <h3 className="day">{dayLabel(date, today)}</h3>
              <ul className="rows">
                {items.map((item) => (
                  <TransactionRow key={item.id} item={item}
                    onEdit={user.owner ? () => setEditing(item) : undefined}
                    onDelete={user.owner ? () => setDeleting(item) : undefined} />
                ))}
              </ul>
            </div>
          ))}
          {data.items.length < data.totals.count && limit < 200 && (
            <button type="button" className="button wide" onClick={() => setLimit(limit + STEP)}>Mostrar mais</button>
          )}
          {data.items.length < data.totals.count && limit >= 200 && (
            <p className="field-hint">Mostrando os 200 mais recentes. Use os filtros para ver os demais.</p>
          )}
        </section>
      )}
      {editing && <TransactionForm editing={editing} onClose={() => setEditing(null)} />}
      {deleting && (deleting.installment_total
        ? <DeleteInstallment item={deleting} onClose={() => setDeleting(null)} />
        : <ConfirmDelete title="Excluir lançamento" path={`/transactions/${deleting.id}`} done="Lançamento excluído"
            message={`“${deleting.description}”, de ${brl(deleting.amount_cents)}, será apagado.`}
            onClose={() => setDeleting(null)} />)}
    </div>
  );
}

function DeleteInstallment({ item, onClose }: { item: Transaction; onClose: () => void }) {
  const store = useStore();
  const [scope, setScope] = useState<'one' | 'all'>('all');
  return (
    <Dialog title="Excluir compra parcelada" danger submitLabel="Excluir" onClose={onClose}
      onSubmit={async () => {
        await api.remove(`/transactions/${item.id}${scope === 'all' ? '?all_installments=true' : ''}`);
        await store.refresh();
        store.notify('Lançamento excluído');
      }}>
      <p>“{item.description}” é a parcela {item.installment_no} de {item.installment_total}.</p>
      <Segmented label="O que excluir" value={scope} onChange={setScope}
        options={[{ value: 'all', label: 'Todas as parcelas' }, { value: 'one', label: 'Só esta' }]} />
    </Dialog>
  );
}
