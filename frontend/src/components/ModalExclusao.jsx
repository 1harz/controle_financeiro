import React from 'react';
import { AlertTriangle, Trash2, X } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faCoins, faMoneyBillWave } from '@fortawesome/free-solid-svg-icons';
import useClickOutside from '../hooks/useClickOutside';
import '../styles/ModalExclusao.css';

const ModalExclusao = ({
  transacao,
  isVisible,
  onConfirm,
  onCancel
}) => {
  const modalRef = useClickOutside(onCancel);

  const formatarMoeda = (valor) => {
    return new Intl.NumberFormat('pt-BR', {
      style: 'currency',
      currency: 'BRL',
    }).format(valor);
  };

  const formatarData = (dataString) => {
    const data = new Date(dataString);
    return data.toLocaleDateString('pt-BR', {
      day: '2-digit',
      month: '2-digit',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    });
  };

  const getTipoIcon = (tipo) => {
    return tipo === 'ganho' ? 
      <FontAwesomeIcon icon={faCoins} /> : 
      <FontAwesomeIcon icon={faMoneyBillWave} />;
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Escape') {
      onCancel();
    }
  };

  if (!isVisible || !transacao) {
    return null;
  }

  return (
    <div className="modal-overlay" onKeyDown={handleKeyDown} tabIndex="-1">
      <div className="modal-content" ref={modalRef}>
        <div className="modal-header">
          <h2>
            <AlertTriangle size={20} />
            Confirmar Exclusão
          </h2>
          <button 
            className="modal-close" 
            onClick={onCancel}
            aria-label="Fechar modal"
          >
            <X size={24} />
          </button>
        </div>

        <div className="modal-body">
          <p>
            Tem certeza que deseja excluir permanentemente a transação abaixo?
          </p>
          
          <div className="transacao-preview">
            <div className="transacao-preview-info">
              <span className={`transacao-preview-icon ${transacao.tipo}`}>
                {getTipoIcon(transacao.tipo)}
              </span>
              <strong>{transacao.descricao}</strong>
            </div>
            <div className={`valor-preview ${transacao.tipo}`}>
              {formatarMoeda(transacao.valor)}
            </div>
            <div className="data-preview">
              {formatarData(transacao.data)}
            </div>
          </div>
        </div>

        <div className="modal-actions">
          <button 
            className="btn-cancelar" 
            onClick={onCancel}
          >
            Cancelar
          </button>
          <button 
            className="btn-confirmar" 
            onClick={() => onConfirm(transacao.id)}
          >
            <Trash2 size={16} style={{ marginRight: '8px' }} />
            Excluir
          </button>
        </div>
      </div>
    </div>
  );
};

export default ModalExclusao;