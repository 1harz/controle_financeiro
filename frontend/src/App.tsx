import {
  ArrowLeftRight, CalendarClock, ChevronLeft, ChevronRight, CircleCheck, LayoutDashboard, LogOut, Moon, Plus,
  Settings as SettingsIcon, Sun, Target, Wallet,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useState, type MouseEvent } from 'react';
import { api, ApiError, session, type Meta, type User } from './api';
import { TransactionForm } from './forms';
import { monthName, shiftMonth } from './format';
import { Budgets } from './pages/Budgets';
import { Login } from './pages/Login';
import { Overview } from './pages/Overview';
import { RecurringPage } from './pages/Recurring';
import { Settings } from './pages/Settings';
import { Transactions } from './pages/Transactions';
import { StoreContext, type Store } from './store';
import { Dot } from './ui/icons';
import { Select } from './ui/Select';

const PAGES = [
  { path: '/', label: 'Visão geral', short: 'Início', icon: LayoutDashboard, view: Overview },
  { path: '/lancamentos', label: 'Lançamentos', short: 'Lançamentos', icon: ArrowLeftRight, view: Transactions },
  { path: '/fixas', label: 'Contas fixas', short: 'Fixas', icon: CalendarClock, view: RecurringPage },
  { path: '/limites', label: 'Limites', short: 'Limites', icon: Target, view: Budgets },
  { path: '/ajustes', label: 'Ajustes', short: 'Ajustes', icon: SettingsIcon, view: Settings },
];

function useTheme() {
  const [theme, setTheme] = useState<'light' | 'dark'>(() => {
    const saved = localStorage.getItem('tema');
    if (saved === 'light' || saved === 'dark') return saved;
    return matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  });
  useEffect(() => { document.documentElement.dataset.theme = theme; }, [theme]);
  const toggle = () => {
    const next = theme === 'dark' ? 'light' : 'dark';
    localStorage.setItem('tema', next);
    setTheme(next);
  };
  return { theme, toggle };
}

export function App() {
  const { theme, toggle } = useTheme();
  const [user, setUser] = useState<User | null | undefined>(undefined);
  const [error, setError] = useState('');

  const loadUser = useCallback(async () => {
    setError('');
    try {
      setUser(await api.get<User>('/me'));
    } catch (cause) {
      if (cause instanceof ApiError && cause.status === 401) setUser(null);
      else setError(cause instanceof Error ? cause.message : 'Erro ao carregar.');
    }
  }, []);

  useEffect(() => {
    session.onExpired = () => setUser(null);
    void loadUser();
  }, [loadUser]);

  if (error) return <Problem message={error} retry={loadUser} />;
  if (user === undefined) return null;
  if (user === null) return <Login onDone={loadUser} />;
  return <Shell key={user.id} user={user} theme={theme} toggleTheme={toggle} onLogout={() => setUser(null)} />;
}

function Problem({ message, retry }: { message: string; retry: () => void }) {
  return (
    <div className="empty full">
      <strong>{message}</strong>
      <button type="button" className="button" onClick={retry}>Tentar de novo</button>
    </div>
  );
}

function Shell({ user, theme, toggleTheme, onLogout }: {
  user: User; theme: 'light' | 'dark'; toggleTheme: () => void; onLogout: () => void;
}) {
  const [path, setPath] = useState(location.pathname);
  const [meta, setMeta] = useState<Meta | null>(null);
  const [error, setError] = useState('');
  const [month, setMonth] = useState('');
  const [source, setSource] = useState<number | null>(null);
  const [version, setVersion] = useState(0);
  const [toast, setToast] = useState('');
  const [creating, setCreating] = useState(false);

  const loadMeta = useCallback(async () => {
    try {
      const data = await api.get<Meta>('/meta');
      setMeta(data);
      setError('');
      setMonth((current) => current || data.today.slice(0, 7));
      setSource((current) => (data.sources.some((s) => s.id === current && !s.archived) ? current : null));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Erro ao carregar.');
    }
  }, []);

  useEffect(() => { void loadMeta(); }, [loadMeta]);
  useEffect(() => {
    const onPop = () => setPath(location.pathname);
    addEventListener('popstate', onPop);
    return () => removeEventListener('popstate', onPop);
  }, []);
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(''), 3000);
    return () => clearTimeout(timer);
  }, [toast]);
  // Lançamentos chegam pelo WhatsApp: ao voltar para a aba, atualiza sozinho.
  useEffect(() => {
    const onVisible = () => {
      if (document.visibilityState === 'visible') {
        void loadMeta();
        setVersion((v) => v + 1);
      }
    };
    document.addEventListener('visibilitychange', onVisible);
    return () => document.removeEventListener('visibilitychange', onVisible);
  }, [loadMeta]);

  const store = useMemo<Store | null>(() => meta && {
    ...meta, user, month, setMonth, source, setSource, version,
    refresh: async () => {
      await loadMeta();
      setVersion((v) => v + 1);
    },
    notify: setToast,
    sourceOf: (id) => meta.sources.find((s) => s.id === id),
    categoryOf: (id) => meta.categories.find((c) => c.id === id),
  }, [meta, user, month, source, version, loadMeta]);

  if (error && !store) return <Problem message={error} retry={loadMeta} />;
  if (!store) return null;

  const page = PAGES.find((p) => p.path === path) ?? PAGES[0]!;
  const go = (event: MouseEvent, to: string) => {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    history.pushState(null, '', to);
    setPath(to);
    scrollTo(0, 0);
  };
  const logout = async () => {
    await api.post('/logout', {}).catch(() => undefined);
    onLogout();
  };
  const sources = store.sources.filter((s) => !s.archived);
  const filtered = page.path !== '/ajustes';
  const monthly = filtered && page.path !== '/fixas';

  return (
    <StoreContext value={store}>
      <div className="shell">
        <aside className="sidebar">
          <div className="brand"><Wallet size={20} aria-hidden />Financeiro</div>
          <nav aria-label="Principal">
            {PAGES.map(({ path: to, label, short, icon: Icon }) => (
              <a key={to} href={to} aria-current={page.path === to ? 'page' : undefined} onClick={(e) => go(e, to)}>
                <Icon size={18} aria-hidden />
                <span className="nav-long">{label}</span>
                <span className="nav-short">{short}</span>
              </a>
            ))}
          </nav>
          <div className="account">
            <span className="account-name">{user.name}</span>
            <button type="button" className="icon-button" onClick={toggleTheme}
              aria-label={theme === 'dark' ? 'Usar tema claro' : 'Usar tema escuro'}>
              {theme === 'dark' ? <Sun size={17} /> : <Moon size={17} />}
            </button>
            <button type="button" className="icon-button" onClick={logout} aria-label="Sair"><LogOut size={17} /></button>
          </div>
        </aside>

        <main>
          <header className="topbar">
            <h1>{page.label}</h1>
            <div className="topbar-tools">
              {monthly && (
                <div className="month">
                  <button type="button" className="icon-button" aria-label="Mês anterior"
                    onClick={() => setMonth(shiftMonth(month, -1))}><ChevronLeft size={18} /></button>
                  <span aria-live="polite">{monthName(month)}</span>
                  <button type="button" className="icon-button" aria-label="Próximo mês"
                    onClick={() => setMonth(shiftMonth(month, 1))}><ChevronRight size={18} /></button>
                </div>
              )}
              {filtered && sources.length > 1 && (
                <Select
                  compact
                  label="Fonte"
                  value={source}
                  onChange={setSource}
                  options={[
                    { value: null, label: 'Todas as fontes', icon: <Wallet size={16} aria-hidden /> },
                    ...sources.map((s) => ({ value: s.id, label: s.name, icon: <Dot color={s.color} /> })),
                  ]}
                />
              )}
              {user.owner && page.path !== '/ajustes' && (
                <button type="button" className="button primary add" aria-label="Lançar" onClick={() => setCreating(true)}>
                  <Plus size={18} aria-hidden /><span>Lançar</span>
                </button>
              )}
            </div>
          </header>
          <page.view />
        </main>
      </div>
      {creating && <TransactionForm onClose={() => setCreating(false)} />}
      <div className="toast-area" role="status">
        {toast && <div className="toast"><CircleCheck size={16} aria-hidden />{toast}</div>}
      </div>
    </StoreContext>
  );
}
