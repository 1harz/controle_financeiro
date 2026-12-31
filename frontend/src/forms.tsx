import { useState } from 'react';
import { api, type Kind, type Recurring, type Transaction } from './api';
import { brl, PAYMENTS } from './format';
import { useStore } from './store';
import { DateField } from './ui/DateField';
import { Dialog } from './ui/Dialog';
import { Field, MoneyField, Segmented, Toggle } from './ui/fields';
import { CategoryIcon, Dot } from './ui/icons';
import { Select } from './ui/Select';

const KINDS: { value: Kind; label: string }[] = [
  { value: 'out', label: 'Saída' },
  { value: 'in', label: 'Entrada' },
];

type Draft = Pick<
  Transaction, 'kind' | 'amount_cents' | 'description' | 'source_id' | 'category_id' | 'date' | 'payment'
>;

/** Campos comuns a lançamentos e contas fixas. */
function useDraft(initial?: Partial<Draft>) {
  const store = useStore();
  const [draft, setDraft] = useState<Draft>(() => ({
    kind: 'out',
    amount_cents: 0,
    description: '',
    source_id: store.source ?? store.sources.find((s) => s.is_default)?.id ?? store.sources[0]?.id ?? 0,
    category_id: 0,
    date: store.today,
    payment: '',
    ...initial,
  }));
  const set = (change: Partial<Draft>) => setDraft((current) => ({ ...current, ...change }));
  const categories = store.categories.filter((c) => c.kind === draft.kind);
  const category = categories.some((c) => c.id === draft.category_id)
    ? draft.category_id
    : (categories.find((c) => c.name === 'Outros')?.id ?? 0);
  return { store, draft: { ...draft, category_id: category }, set, categories };
}

function DraftFields({ form, dateLabel, children }: {
  form: ReturnType<typeof useDraft>; dateLabel: string; children?: React.ReactNode;
}) {
  const { store, draft, set, categories } = form;
  return (
    <>
      <Segmented label="Tipo" value={draft.kind} options={KINDS} onChange={(kind) => set({ kind })} />
      <MoneyField big autoFocus label="Valor" cents={draft.amount_cents}
        onChange={(amount_cents) => set({ amount_cents })} />
      <Field label="Descrição" value={draft.description} maxLength={200} placeholder="Ex.: Pastel"
        onChange={(description) => set({ description })} />
      <div className="field-row">
        <Select label="Fonte" value={draft.source_id} onChange={(source_id) => set({ source_id })}
          options={store.sources.filter((s) => !s.archived || s.id === draft.source_id)
            .map((s) => ({ value: s.id, label: s.name, icon: <Dot color={s.color} /> }))} />
        <Select label="Categoria" value={draft.category_id} onChange={(category_id) => set({ category_id })}
          options={categories.map((c) => ({ value: c.id, label: c.name, icon: <CategoryIcon name={c.icon} /> }))} />
      </div>
      <div className="field-row">
        <DateField label={dateLabel} value={draft.date} today={store.today} onChange={(date) => set({ date })} />
        <Select label="Pagamento" value={draft.payment} options={PAYMENTS} onChange={(payment) => set({ payment })} />
      </div>
      {children}
    </>
  );
}

export function TransactionForm({ editing, onClose }: { editing?: Transaction; onClose: () => void }) {
  const form = useDraft(editing);
  const [installments, setInstallments] = useState(1);
  const { draft, store } = form;
  return (
    <Dialog
      title={editing ? 'Editar lançamento' : 'Novo lançamento'}
      onClose={onClose}
      onSubmit={async () => {
        if (editing) await api.put(`/transactions/${editing.id}`, draft);
        else await api.post('/transactions', { ...draft, installments });
        await store.refresh();
        store.notify(editing ? 'Lançamento atualizado' : 'Lançamento salvo');
      }}
    >
      <DraftFields form={form} dateLabel="Data">
        {!editing && draft.kind === 'out' && (
          <Select
            label="Parcelas"
            value={installments}
            onChange={setInstallments}
            options={Array.from({ length: 24 }, (_, i) => i + 1).map((count) => ({
              value: count,
              label: count === 1 ? 'À vista' : `${count}x de ${brl(Math.floor(draft.amount_cents / count))}`,
            }))}
          />
        )}
        {editing?.installment_total && (
          <p className="field-hint">
            Parcela {editing.installment_no} de {editing.installment_total}. A edição muda só esta parcela.
          </p>
        )}
      </DraftFields>
    </Dialog>
  );
}

export function RecurringForm({ editing, onClose }: { editing?: Recurring; onClose: () => void }) {
  const form = useDraft(editing && { ...editing, date: editing.next_date });
  const [active, setActive] = useState(editing?.active ?? true);
  const { draft, store } = form;
  return (
    <Dialog
      title={editing ? 'Editar conta fixa' : 'Nova conta fixa'}
      onClose={onClose}
      onSubmit={async () => {
        const body = { ...draft, active };
        if (editing) await api.put(`/recurring/${editing.id}`, body);
        else await api.post('/recurring', body);
        await store.refresh();
        store.notify('Conta fixa salva');
      }}
    >
      <DraftFields form={form} dateLabel="Próximo vencimento">
        <p className="field-hint">É lançada sozinha todo mês no dia do vencimento.</p>
        {editing && <Toggle label="Ativa" checked={active} onChange={setActive} />}
      </DraftFields>
    </Dialog>
  );
}

export function ConfirmDelete({ title, message, path, done, onClose }: {
  title: string; message: string; path: string; done: string; onClose: () => void;
}) {
  const store = useStore();
  return (
    <Dialog title={title} danger submitLabel="Excluir" onClose={onClose}
      onSubmit={async () => {
        await api.remove(path);
        await store.refresh();
        store.notify(done);
      }}>
      <p>{message}</p>
    </Dialog>
  );
}
