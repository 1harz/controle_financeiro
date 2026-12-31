const money = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });
const compactMoney = new Intl.NumberFormat('pt-BR', { notation: 'compact', maximumFractionDigits: 1 });
const monthLong = new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric' });
const monthShort = new Intl.DateTimeFormat('pt-BR', { month: 'short' });
const dayMonth = new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: 'short' });
const fullDay = new Intl.DateTimeFormat('pt-BR', { weekday: 'long', day: 'numeric', month: 'long' });

export const brl = (cents: number) => money.format(cents / 100);
export const compact = (cents: number) => compactMoney.format(cents / 100);

/** Datas "AAAA-MM-DD" são locais; passar direto ao Date as leria em UTC. */
const local = (iso: string) => {
  const [year = 0, month = 1, day = 1] = iso.split('-').map(Number);
  return new Date(year, month - 1, day);
};
const toIso = (date: Date) =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
const trimDot = (value: string) => value.replace('.', '');

export const monthName = (month: string) => {
  const label = monthLong.format(local(month)).replace(' de ', ' ');
  return label.charAt(0).toUpperCase() + label.slice(1);
};
export const monthAbbr = (month: string) => trimDot(monthShort.format(local(month)));
export const shortDate = (iso: string) => trimDot(dayMonth.format(local(iso))).replace(' de ', ' ');

export function dayLabel(iso: string, today: string): string {
  const days = Math.round((local(today).getTime() - local(iso).getTime()) / 86_400_000);
  if (days === 0) return 'Hoje';
  if (days === 1) return 'Ontem';
  if (days === -1) return 'Amanhã';
  const label = fullDay.format(local(iso));
  return label.charAt(0).toUpperCase() + label.slice(1);
}

export function shiftMonth(month: string, by: number): string {
  const [year = 0, number = 1] = month.split('-').map(Number);
  const date = new Date(year, number - 1 + by, 1);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}`;
}

export function monthBounds(month: string): { from: string; to: string } {
  const [year = 0, number = 1] = month.split('-').map(Number);
  const last = new Date(year, number, 0).getDate();
  return { from: `${month}-01`, to: `${month}-${String(last).padStart(2, '0')}` };
}

export function addDays(iso: string, by: number): string {
  const date = local(iso);
  date.setDate(date.getDate() + by);
  return toIso(date);
}

/** Mesmo dia em outro mês, sem passar do último: 31 vira 28 ou 30. */
export function addMonths(iso: string, by: number): string {
  const month = shiftMonth(iso.slice(0, 7), by);
  const last = monthBounds(month).to.slice(8);
  return `${month}-${iso.slice(8) > last ? last : iso.slice(8)}`;
}

/** Semanas completas (domingo a sábado) que cobrem o mês. */
export function monthWeeks(month: string): string[][] {
  const { from, to } = monthBounds(month);
  let day = addDays(from, -local(from).getDay());
  const weeks: string[][] = [];
  while (day <= to) {
    weeks.push(Array.from({ length: 7 }, (_, i) => addDays(day, i)));
    day = addDays(day, 7);
  }
  return weeks;
}

export const numericDate = (iso: string) => iso.split('-').reverse().join('/');
export const longDate = (iso: string) => fullDay.format(local(iso));

export const PAYMENTS = [
  { value: '', label: 'Não informar' },
  { value: 'pix', label: 'Pix' },
  { value: 'dinheiro', label: 'Dinheiro' },
  { value: 'debito', label: 'Débito' },
  { value: 'credito', label: 'Crédito' },
  { value: 'boleto', label: 'Boleto' },
  { value: 'transferencia', label: 'Transferência' },
];
export const paymentLabel = (value: string) =>
  value ? (PAYMENTS.find((p) => p.value === value)?.label ?? value) : '';
