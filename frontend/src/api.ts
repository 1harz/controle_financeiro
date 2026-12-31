export type Kind = 'in' | 'out';

export interface User { id: number; name: string; username: string; owner: boolean }
export interface Source {
  id: number; name: string; color: string; initial_cents: number;
  is_default: boolean; archived: boolean; balance_cents: number;
}
export interface Category { id: number; name: string; kind: Kind; icon: string }
export interface Transaction {
  id: number; source_id: number; category_id: number; kind: Kind; amount_cents: number;
  description: string; date: string; payment: string;
  installment_no: number | null; installment_total: number | null; origin: string;
}
export interface Totals { income: number; expense: number; count: number }
export interface Budget { id: number; source_id: number; category_id: number; limit_cents: number; spent_cents: number }
export interface MonthPoint { month: string; income: number; expense: number }
export interface Upcoming {
  date: string; description: string; kind: Kind; amount_cents: number; source_id: number; category_id: number;
}
export interface Summary {
  balance_cents: number; totals: Totals; history: MonthPoint[];
  categories: { category_id: number; amount_cents: number }[];
  budgets: Budget[]; upcoming: Upcoming[]; recent: Transaction[];
}
export interface Recurring {
  id: number; source_id: number; category_id: number; kind: Kind; amount_cents: number;
  description: string; payment: string; next_date: string; active: boolean;
}
export interface Person { id: number; name: string; username: string; owner: boolean; phone: string; source_ids: number[] }
export interface Meta { sources: Source[]; categories: Category[]; today: string }

export class ApiError extends Error {
  constructor(message: string, readonly status: number) {
    super(message);
  }
}

/** Avisado quando a sessão expira no meio do uso. */
export const session = { onExpired: () => {} };

async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, {
      method,
      headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new ApiError('Sem conexão com o servidor.', 0);
  }
  const data = await response.json().catch(() => null);
  if (!response.ok) {
    if (response.status === 401 && path !== '/me') session.onExpired();
    throw new ApiError(data?.error ?? 'Algo deu errado. Tente novamente.', response.status);
  }
  return data as T;
}

export const api = {
  get: <T>(path: string) => request<T>('GET', path),
  post: (path: string, body: unknown) => request<unknown>('POST', path, body),
  put: (path: string, body: unknown) => request<unknown>('PUT', path, body),
  remove: (path: string) => request<unknown>('DELETE', path),
};
