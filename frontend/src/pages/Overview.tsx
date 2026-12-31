import { ArrowDownLeft, ArrowUpRight, CalendarCheck, ReceiptText } from 'lucide-react';
import type { Summary } from '../api';
import { brl, shortDate } from '../format';
import { useFetch, useStore } from '../store';
import { HistoryChart } from '../ui/charts';
import { Empty } from '../ui/fields';
import { CategoryIcon, Dot } from '../ui/icons';
import { BudgetMeter } from './Budgets';
import { TransactionRow } from './TransactionRow';

export function Overview() {
  const { month, source, sources, user, categoryOf, sourceOf } = useStore();
  const { data, error, loading, reload } = useFetch<Summary>(
    `/summary?month=${month}${source ? `&source=${source}` : ''}`,
  );
  if (error && !data) {
    return <Empty icon={null} title={error}><button className="button" onClick={reload}>Tentar de novo</button></Empty>;
  }
  if (!data) return null;

  const visible = sources.filter((s) => !s.archived && (source === null || s.id === source));
  const biggest = data.categories[0]?.amount_cents ?? 1;
  const result = data.totals.income - data.totals.expense;
  return (
    <div className={`stack ${loading ? 'loading' : ''}`}>
      <section className="hero">
        <div className="hero-balance">
          <span className="muted">Saldo hoje</span>
          <strong>{brl(data.balance_cents)}</strong>
          {visible.length > 1 && (
            <ul className="source-list">
              {visible.map((s) => (
                <li key={s.id}><Dot color={s.color} />{s.name}<b>{brl(s.balance_cents)}</b></li>
              ))}
            </ul>
          )}
        </div>
        <dl className="hero-stats">
          <div><dt><ArrowDownLeft size={16} className="ink-in" aria-hidden />Entradas</dt><dd>{brl(data.totals.income)}</dd></div>
          <div><dt><ArrowUpRight size={16} className="ink-out" aria-hidden />Saídas</dt><dd>{brl(data.totals.expense)}</dd></div>
          <div><dt>Resultado do mês</dt><dd>{result > 0 ? '+' : ''}{brl(result)}</dd></div>
        </dl>
      </section>

      <div className="grid">
        <div className="column">
          <HistoryChart points={data.history} />
          <section className="card order-last">
            <header className="card-head"><h2>Últimos lançamentos</h2></header>
            {data.recent.length === 0 ? (
              <Empty icon={<ReceiptText size={22} />} title="Nada lançado neste mês">
                {user.owner && 'Mande “20 reais pastel saída” no WhatsApp ou use o botão Lançar.'}
              </Empty>
            ) : (
              <ul className="rows">{data.recent.map((item) => <TransactionRow key={item.id} item={item} showDate />)}</ul>
            )}
          </section>
        </div>

        <div className="column">
        <section className="card">
          <header className="card-head"><h2>Para onde foi</h2></header>
          {data.categories.length === 0 ? (
            <Empty icon={<ReceiptText size={22} />} title="Nenhuma saída neste mês" />
          ) : (
            <ul className="bars">
              {data.categories.slice(0, 7).map((item) => {
                const category = categoryOf(item.category_id);
                return (
                  <li key={item.category_id}
                    title={`${Math.round((item.amount_cents / data.totals.expense) * 100)}% das saídas`}>
                    <CategoryIcon name={category?.icon} />
                    <span className="bars-name">{category?.name}</span>
                    <span className="bars-value">{brl(item.amount_cents)}</span>
                    <span className="bars-track">
                      <span style={{ width: `${Math.max(1, (item.amount_cents / biggest) * 100)}%` }} />
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </section>

          {data.budgets.length > 0 && (
            <section className="card">
              <header className="card-head"><h2>Limites</h2></header>
              <ul className="meters">{data.budgets.slice(0, 4).map((b) => <BudgetMeter key={b.id} budget={b} />)}</ul>
            </section>
          )}
          <section className="card">
            <header className="card-head"><h2>Próximos 30 dias</h2></header>
            {data.upcoming.length === 0 ? (
              <Empty icon={<CalendarCheck size={22} />} title="Nada a vencer" />
            ) : (
              <ul className="rows">
                {data.upcoming.slice(0, 6).map((item, index) => (
                  <li className="row" key={index}>
                    <span className="row-date">{shortDate(item.date)}</span>
                    <div className="row-main">
                      <span className="row-title">{item.description}</span>
                      <span className="row-sub">
                        <Dot color={sourceOf(item.source_id)?.color} />{sourceOf(item.source_id)?.name}
                      </span>
                    </div>
                    <span className={`amount ${item.kind === 'in' ? 'amount-in' : ''}`}>
                      {item.kind === 'in' ? '+' : '−'} {brl(item.amount_cents)}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
