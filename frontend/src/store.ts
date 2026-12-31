import { createContext, useCallback, useContext, useEffect, useRef, useState } from 'react';
import { api, type Category, type Meta, type Source, type User } from './api';

export interface Store extends Meta {
  user: User;
  /** Mês e fonte escolhidos valem para todas as telas. */
  month: string;
  setMonth: (month: string) => void;
  source: number | null;
  setSource: (source: number | null) => void;
  /** Muda a cada gravação, para as telas buscarem de novo. */
  version: number;
  refresh: () => Promise<void>;
  notify: (message: string) => void;
  sourceOf: (id: number) => Source | undefined;
  categoryOf: (id: number) => Category | undefined;
}

export const StoreContext = createContext<Store | null>(null);

export function useStore(): Store {
  const store = useContext(StoreContext);
  if (!store) throw new Error('StoreContext ausente');
  return store;
}

/** Busca dados mantendo os anteriores na tela enquanto recarrega. */
export function useFetch<T>(path: string) {
  const { version } = useStore();
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);
  const latest = useRef(0);

  const load = useCallback(async () => {
    const ticket = ++latest.current;
    setLoading(true);
    try {
      const result = await api.get<T>(path);
      if (ticket !== latest.current) return;
      setData(result);
      setError('');
    } catch (cause) {
      if (ticket === latest.current) setError(cause instanceof Error ? cause.message : 'Erro ao carregar.');
    } finally {
      if (ticket === latest.current) setLoading(false);
    }
  }, [path]);

  useEffect(() => { void load(); }, [load, version]);
  return { data, error, loading, reload: load };
}
