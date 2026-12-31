import { KeyRound, Pencil, Plus, Trash2 } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { api, type Category, type Kind, type Person, type Source } from '../api';
import { ConfirmDelete } from '../forms';
import { brl } from '../format';
import { useFetch, useStore } from '../store';
import { Dialog } from '../ui/Dialog';
import { Field, MoneyField, Segmented, Toggle } from '../ui/fields';
import { CATEGORY_ICONS, CategoryIcon, Dot, SOURCE_COLORS } from '../ui/icons';
import { Select } from '../ui/Select';

type Editing<T> = T | 'new' | null;
interface Removal { title: string; message: string; path: string; done: string }

function Actions({ name, onEdit, onDelete }: { name: string; onEdit: () => void; onDelete?: () => void }) {
  return (
    <span className="row-actions">
      <button type="button" className="icon-button" onClick={onEdit} aria-label={`Editar ${name}`}><Pencil size={16} /></button>
      {onDelete && (
        <button type="button" className="icon-button" onClick={onDelete} aria-label={`Excluir ${name}`}><Trash2 size={16} /></button>
      )}
    </span>
  );
}

function Section({ title, hint, onAdd, children }: {
  title: string; hint: string; onAdd?: () => void; children: ReactNode;
}) {
  return (
    <section className="card">
      <header className="card-head">
        <div><h2>{title}</h2><p className="field-hint">{hint}</p></div>
        {onAdd && <button type="button" className="button" onClick={onAdd}><Plus size={16} aria-hidden />Adicionar</button>}
      </header>
      {children}
    </section>
  );
}

export function Settings() {
  const { user } = useStore();
  return (
    <div className="stack settings">
      {user.owner && <OwnerSettings />}
      <PasswordSection />
    </div>
  );
}

function OwnerSettings() {
  const { sources, categories } = useStore();
  const people = useFetch<Person[]>('/users');
  const [source, setSource] = useState<Editing<Source>>(null);
  const [category, setCategory] = useState<Editing<Category>>(null);
  const [person, setPerson] = useState<Editing<Person>>(null);
  const [removal, setRemoval] = useState<Removal | null>(null);
  const [kind, setKind] = useState<Kind>('out');

  return (
    <>
      <Section title="Fontes" hint="De onde o dinheiro entra e sai. Cite o nome da fonte no WhatsApp; sem nome, vale a padrão."
        onAdd={() => setSource('new')}>
        <ul className="rows">
          {sources.map((item) => (
            <li className={`row ${item.archived ? 'off' : ''}`} key={item.id}>
              <Dot color={item.color} />
              <div className="row-main">
                <span className="row-title">{item.name}</span>
                <span className="row-sub">{item.archived ? 'Arquivada' : item.is_default ? 'Padrão' : 'Ativa'}</span>
              </div>
              <span className="amount">{brl(item.balance_cents)}</span>
              <Actions name={item.name} onEdit={() => setSource(item)}
                onDelete={item.is_default ? undefined : () => setRemoval({
                  title: 'Excluir fonte', path: `/sources/${item.id}`, done: 'Fonte excluída',
                  message: `“${item.name}” será apagada. Só dá para excluir uma fonte sem lançamentos.`,
                })} />
            </li>
          ))}
        </ul>
      </Section>

      <Section title="Pessoas" hint="Cada convidado só consulta as fontes que você liberar, no site e no WhatsApp."
        onAdd={() => setPerson('new')}>
        {people.error && <p className="form-error">{people.error}</p>}
        <ul className="rows">
          {people.data?.map((item) => (
            <li className="row" key={item.id}>
              <div className="row-main">
                <span className="row-title">{item.name}</span>
                <span className="row-sub">
                  {item.owner ? 'Dono · vê e altera tudo'
                    : `Consulta ${item.source_ids.map((id) => sources.find((s) => s.id === id)?.name).filter(Boolean).join(', ')}`}
                  {item.phone ? '' : ' · sem WhatsApp'}
                </span>
              </div>
              <Actions name={item.name} onEdit={() => setPerson(item)}
                onDelete={item.owner ? undefined : () => setRemoval({
                  title: 'Excluir pessoa', path: `/users/${item.id}`, done: 'Pessoa excluída',
                  message: `${item.name} perde o acesso ao site e ao WhatsApp do financeiro.`,
                })} />
            </li>
          ))}
        </ul>
      </Section>

      <Section title="Categorias" hint="Usadas nos relatórios, nos limites e pela IA." onAdd={() => setCategory('new')}>
        <Segmented<Kind> label="Tipo" value={kind} onChange={setKind}
          options={[{ value: 'out', label: 'Saídas' }, { value: 'in', label: 'Entradas' }]} />
        <ul className="rows">
          {categories.filter((c) => c.kind === kind).map((item) => (
            <li className="row" key={item.id}>
              <span className="row-icon"><CategoryIcon name={item.icon} /></span>
              <div className="row-main"><span className="row-title">{item.name}</span></div>
              {item.name !== 'Outros' && (
                <Actions name={item.name} onEdit={() => setCategory(item)}
                  onDelete={() => setRemoval({
                    title: 'Excluir categoria', path: `/categories/${item.id}`, done: 'Categoria excluída',
                    message: `Os lançamentos de “${item.name}” passam para “Outros” e o limite dela é removido.`,
                  })} />
              )}
            </li>
          ))}
        </ul>
      </Section>

      {source && <SourceForm editing={source === 'new' ? undefined : source} onClose={() => setSource(null)} />}
      {category && (
        <CategoryForm kind={kind} editing={category === 'new' ? undefined : category} onClose={() => setCategory(null)} />
      )}
      {person && <PersonForm editing={person === 'new' ? undefined : person} onClose={() => setPerson(null)} />}
      {removal && <ConfirmDelete {...removal} onClose={() => setRemoval(null)} />}
    </>
  );
}

function SourceForm({ editing, onClose }: { editing?: Source; onClose: () => void }) {
  const store = useStore();
  const [form, setForm] = useState({
    name: editing?.name ?? '', color: editing?.color ?? 'yellow', initial_cents: editing?.initial_cents ?? 0,
    is_default: editing?.is_default ?? false, archived: editing?.archived ?? false,
  });
  const set = (change: Partial<typeof form>) => setForm((current) => ({ ...current, ...change }));
  return (
    <Dialog title={editing ? 'Editar fonte' : 'Nova fonte'} onClose={onClose}
      onSubmit={async () => {
        await (editing ? api.put(`/sources/${editing.id}`, form) : api.post('/sources', form));
        await store.refresh();
        store.notify('Fonte salva');
      }}>
      <Field label="Nome" autoFocus maxLength={40} value={form.name} onChange={(name) => set({ name })} />
      <div className="field-row">
        <MoneyField signed label="Saldo inicial" cents={form.initial_cents} onChange={(initial_cents) => set({ initial_cents })} />
        <Select label="Cor" value={form.color} onChange={(color) => set({ color })}
          options={SOURCE_COLORS.map((c) => ({ ...c, icon: <Dot color={c.value} /> }))} />
      </div>
      <p className="field-hint">Saldo inicial é quanto já havia nessa fonte antes do primeiro lançamento.</p>
      {!editing?.is_default && (
        <Toggle label="Usar como fonte padrão" checked={form.is_default}
          onChange={(is_default) => set({ is_default, archived: is_default ? false : form.archived })} />
      )}
      {editing && !form.is_default && (
        <Toggle label="Arquivada" checked={form.archived} onChange={(archived) => set({ archived })} />
      )}
    </Dialog>
  );
}

function CategoryForm({ kind, editing, onClose }: { kind: Kind; editing?: Category; onClose: () => void }) {
  const store = useStore();
  const [name, setName] = useState(editing?.name ?? '');
  const [icon, setIcon] = useState(editing?.icon ?? 'tag');
  return (
    <Dialog title={editing ? 'Editar categoria' : `Nova categoria de ${kind === 'in' ? 'entrada' : 'saída'}`} onClose={onClose}
      onSubmit={async () => {
        const body = { name, icon, kind };
        await (editing ? api.put(`/categories/${editing.id}`, body) : api.post('/categories', body));
        await store.refresh();
        store.notify('Categoria salva');
      }}>
      <Field label="Nome" autoFocus maxLength={40} value={name} onChange={setName} />
      <Select label="Ícone" value={icon} onChange={setIcon}
        options={Object.entries(CATEGORY_ICONS).map(([value, { label }]) => ({ value, label, icon: <CategoryIcon name={value} /> }))} />
    </Dialog>
  );
}

function PersonForm({ editing, onClose }: { editing?: Person; onClose: () => void }) {
  const store = useStore();
  const [form, setForm] = useState({
    name: editing?.name ?? '', username: editing?.username ?? '', phone: editing?.phone ?? '', password: '',
    source_ids: editing?.source_ids ?? [],
  });
  const set = (change: Partial<typeof form>) => setForm((current) => ({ ...current, ...change }));
  return (
    <Dialog title={editing ? 'Editar pessoa' : 'Nova pessoa'} onClose={onClose}
      onSubmit={async () => {
        await (editing ? api.put(`/users/${editing.id}`, form) : api.post('/users', form));
        await store.refresh();
        store.notify('Pessoa salva');
      }}>
      <Field label="Nome" autoFocus maxLength={60} value={form.name} onChange={(name) => set({ name })} />
      <div className="field-row">
        <Field label="Usuário" maxLength={40} autoCapitalize="none" autoComplete="off" value={form.username}
          onChange={(username) => set({ username })} />
        <Field label="WhatsApp" type="tel" placeholder="61 99999-9999" value={form.phone} onChange={(phone) => set({ phone })} />
      </div>
      {!editing?.owner && (
        <>
          <Field label={editing ? 'Nova senha' : 'Senha'} type="password" autoComplete="new-password" value={form.password}
            hint={editing ? 'Deixe em branco para manter a atual.' : 'Pelo menos 8 caracteres.'}
            onChange={(password) => set({ password })} />
          <fieldset className="checks">
            <legend className="field-label">Pode ver</legend>
            {store.sources.map((s) => (
              <Toggle key={s.id} label={s.name} checked={form.source_ids.includes(s.id)}
                onChange={(on) => set({
                  source_ids: on ? [...form.source_ids, s.id] : form.source_ids.filter((id) => id !== s.id),
                })} />
            ))}
          </fieldset>
        </>
      )}
    </Dialog>
  );
}

function PasswordSection() {
  const { user } = useStore();
  const [open, setOpen] = useState(false);
  return (
    <Section title="Minha senha" hint={`Você entra como “${user.username}”. Trocar a senha desconecta os outros aparelhos.`}>
      <button type="button" className="button" onClick={() => setOpen(true)}><KeyRound size={16} aria-hidden />Trocar senha</button>
      {open && <PasswordForm onClose={() => setOpen(false)} />}
    </Section>
  );
}

function PasswordForm({ onClose }: { onClose: () => void }) {
  const { notify } = useStore();
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  return (
    <Dialog title="Trocar senha" onClose={onClose}
      onSubmit={async () => {
        await api.put('/me/password', { current, new: next });
        notify('Senha trocada');
      }}>
      <Field label="Senha atual" type="password" autoFocus autoComplete="current-password" value={current} onChange={setCurrent} />
      <Field label="Nova senha" type="password" autoComplete="new-password" hint="Pelo menos 8 caracteres." value={next} onChange={setNext} />
    </Dialog>
  );
}
