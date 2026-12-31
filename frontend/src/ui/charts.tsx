import { ChartColumn, Table2 } from 'lucide-react';
import { useState } from 'react';
import type { MonthPoint } from '../api';
import { brl, compact, monthAbbr, monthName } from '../format';

/** Próximo valor "redondo" acima do máximo, para o eixo. */
function niceMax(value: number): number {
  if (value <= 0) return 10_000;
  const power = 10 ** Math.floor(Math.log10(value));
  return ([1, 2, 4, 5, 10].find((step) => step * power >= value) ?? 10) * power;
}

const W = 560, H = 200, LEFT = 60, BOTTOM = 24, TOP = 8;

/** Coluna com topo arredondado e base reta. */
function column(x: number, width: number, height: number): string {
  const base = H - BOTTOM;
  const radius = Math.min(4, height);
  return `M${x} ${base}v${-(height - radius)}q0 ${-radius} ${radius} ${-radius}h${width - 2 * radius}q${radius} 0 ${radius} ${radius}v${height - radius}z`;
}

export function HistoryChart({ points }: { points: MonthPoint[] }) {
  const [table, setTable] = useState(false);
  const [hover, setHover] = useState<number | null>(null);
  const max = niceMax(Math.max(...points.map((point) => Math.max(point.income, point.expense))));
  const plot = H - BOTTOM - TOP;
  const slot = (W - LEFT) / points.length;
  const bar = 20;
  const active = hover === null ? undefined : points[hover];

  return (
    <section className="card">
      <header className="card-head">
        <h2>Últimos 6 meses</h2>
        <div className="legend">
          <span><i className="key key-in" />Entradas</span>
          <span><i className="key key-out" />Saídas</span>
        </div>
        <button
          type="button"
          className="icon-button"
          onClick={() => setTable(!table)}
          aria-label={table ? 'Ver gráfico' : 'Ver tabela'}
          title={table ? 'Ver gráfico' : 'Ver tabela'}
        >
          {table ? <ChartColumn size={16} /> : <Table2 size={16} />}
        </button>
      </header>
      {table ? (
        <table className="data-table">
          <thead><tr><th>Mês</th><th>Entradas</th><th>Saídas</th><th>Resultado</th></tr></thead>
          <tbody>
            {points.map((point) => (
              <tr key={point.month}>
                <td>{monthName(point.month)}</td>
                <td>{brl(point.income)}</td>
                <td>{brl(point.expense)}</td>
                <td>{brl(point.income - point.expense)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <div className="chart" onPointerLeave={() => setHover(null)}>
          <svg viewBox={`0 0 ${W} ${H}`} role="group" aria-label="Entradas e saídas por mês">
            {[0, 0.5, 1].map((step) => {
              const y = H - BOTTOM - step * plot;
              return (
                <g key={step}>
                  <line x1={LEFT} x2={W} y1={y} y2={y} className={step === 0 ? 'axis' : 'grid'} />
                  <text x={LEFT - 8} y={y + 4} textAnchor="end">{compact(max * step)}</text>
                </g>
              );
            })}
            {points.map((point, index) => {
              const center = LEFT + slot * index + slot / 2;
              return (
                <g
                  key={point.month}
                  tabIndex={0}
                  role="img"
                  aria-label={`${monthName(point.month)}: entradas ${brl(point.income)}, saídas ${brl(point.expense)}`}
                  className={hover !== null && hover !== index ? 'dim' : undefined}
                  onPointerEnter={() => setHover(index)}
                  onFocus={() => setHover(index)}
                  onBlur={() => setHover(null)}
                >
                  <rect x={center - slot / 2} y={0} width={slot} height={H} className="hit" />
                  {point.income > 0 && (
                    <path d={column(center - bar - 1, bar, Math.max(2, (point.income / max) * plot))} className="bar-in" />
                  )}
                  {point.expense > 0 && (
                    <path d={column(center + 1, bar, Math.max(2, (point.expense / max) * plot))} className="bar-out" />
                  )}
                  <text x={center} y={H - 6} textAnchor="middle">{monthAbbr(point.month)}</text>
                </g>
              );
            })}
          </svg>
          {active && hover !== null && (
            <div
              className={`tooltip ${hover >= points.length / 2 ? 'tooltip-left' : ''}`}
              style={{ left: `${((LEFT + slot * hover + slot / 2) / W) * 100}%` }}
            >
              <span className="muted">{monthName(active.month)}</span>
              <span><i className="line-key key-in" /><b>{brl(active.income)}</b> entradas</span>
              <span><i className="line-key key-out" /><b>{brl(active.expense)}</b> saídas</span>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
