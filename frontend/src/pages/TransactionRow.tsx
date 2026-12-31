import { MessageCircle, Pencil, Trash2 } from 'lucide-react';
import type { Transaction } from '../api';
import { brl, paymentLabel, shortDate } from '../format';
import { useStore } from '../store';
import { CategoryIcon, Dot } from '../ui/icons';

export function TransactionRow({ item, showDate, onEdit, onDelete }: {
  item: Transaction; showDate?: boolean; onEdit?: () => void; onDelete?: () => void;
}) {
  const { sourceOf, categoryOf, sources } = useStore();
  const category = categoryOf(item.category_id);
  const source = sourceOf(item.source_id);
  const details = [
    showDate && shortDate(item.date),
    category?.name,
    item.installment_total && `${item.installment_no}/${item.installment_total}`,
    paymentLabel(item.payment),
  ].filter(Boolean).join(' · ');
  return (
    <li className="row">
      <span className="row-icon"><CategoryIcon name={category?.icon} /></span>
      <div className="row-main">
        <span className="row-title">
          {item.description}
          {item.origin === 'whatsapp' && (
            <MessageCircle size={13} className="muted" role="img" aria-label="Enviado pelo WhatsApp" />
          )}
        </span>
        <span className="row-sub">
          {sources.length > 1 && <><Dot color={source?.color} />{source?.name} · </>}{details}
        </span>
      </div>
      <span className={`amount ${item.kind === 'in' ? 'amount-in' : ''}`}>
        {item.kind === 'in' ? '+' : '−'} {brl(item.amount_cents)}
      </span>
      {onEdit && onDelete && (
        <span className="row-actions">
          <button type="button" className="icon-button" onClick={onEdit} aria-label={`Editar ${item.description}`}>
            <Pencil size={16} />
          </button>
          <button type="button" className="icon-button" onClick={onDelete} aria-label={`Excluir ${item.description}`}>
            <Trash2 size={16} />
          </button>
        </span>
      )}
    </li>
  );
}
