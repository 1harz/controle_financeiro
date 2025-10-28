import React, { useState, useEffect } from 'react';
import { X, Edit3, DollarSign, AlertCircle, Save } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faMoneyBillWave, faCoins } from '@fortawesome/free-solid-svg-icons';
import useClickOutside from '../hooks/useClickOutside';
import '../styles/ModalEdicao.css';

const ModalEdicao = ({
  transacao,
  isVisible,
  onSave,
  onCancel
}) => {
  const modalRef = useClickOutside(onCancel);
  const [descricao, setDescricao] = useState('');
  const [valor, setValor] = useState('');
  const [tipo, setTipo] = useState('gasto');
  const [erro, setErro] = useState('');
  const [isValidating, setIsValidating] = useState(false);
  const [fieldErrors, setFieldErrors] = useState({});
  const [isModified, setIsModified] = useState(false);

  useEffect(() => {
    if (transacao) {
      setDescricao(transacao.descricao);
      setValor(Math.abs(transacao.valor).toString());
      setTipo(transacao.tipo);
      setErro('');
      setFieldErrors({});
      setIsModified(false);
      setIsValidating(false);
    }
  }, [transacao]);

  useEffect(() => {
    // Validação em tempo real
    if (isValidating && isModified) {
      validateFields();
    }
  }, [descricao, valor, tipo, isValidating, isModified]);

  const validateFields = () => {
    const errors = {};
    
    if (!descricao.trim()) {
      errors.descricao = 'Descrição é obrigatória';
    } else if (descricao.length < 3) {
      errors.descricao = 'Descrição deve ter pelo menos 3 caracteres';
    }
    
    if (!valor) {
      errors.valor = 'Valor é obrigatório';
    } else if (isNaN(parseFloat(valor)) || parseFloat(valor) === 0) {
      errors.valor = 'Valor deve ser um número válido e diferente de zero';
    } else if (parseFloat(valor) < 0.01) {
      errors.valor = 'Valor mínimo é R$ 0,01';
    }
    
    setFieldErrors(errors);
    return Object.keys(errors).length === 0;
  };

  const handleInputChange = (field, value) => {
    setIsModified(true);
    
    if (field === 'descricao') {
      setDescricao(value);
    } else if (field === 'valor') {
      // Remove caracteres não numéricos, exceto ponto e vírgula
      const cleanValue = value.replace(/[^\d.,]/g, '');
      setValor(cleanValue);
    } else if (field === 'tipo') {
      setTipo(value);
    }
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setErro('');
    setIsValidating(true);

    if (!validateFields()) {
      setErro('Por favor, corrija os erros no formulário');
      return;
    }

    // Prepara os dados da transação
    const transacaoAtualizada = {
      descricao: descricao.trim(),
      valor: tipo === 'ganho' 
        ? parseFloat(valor.replace(',', '.')) 
        : -Math.abs(parseFloat(valor.replace(',', '.'))),
      tipo,
    };

    try {
      // Adiciona estado de loading
      const formElement = e.target;
      formElement.classList.add('loading');
      
      await onSave(transacao.id, transacaoAtualizada);
      setErro('');
      setIsModified(false);
      
      // Remove estado de loading
      formElement.classList.remove('loading');
      
    } catch (error) {
      setErro(error.message || 'Erro ao atualizar transação');
      const formElement = e.target;
      formElement.classList.remove('loading');
    }
  };

  const handleFocus = () => {
    setIsValidating(true);
  };

  const handleCancel = () => {
    if (isModified) {
      const confirmCancel = window.confirm('Você tem alterações não salvas. Tem certeza que deseja cancelar?');
      if (!confirmCancel) return;
    }
    onCancel();
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Escape') {
      handleCancel();
    }
  };

  const getDescricaoPlaceholder = () => {
    if (tipo === 'ganho') {
      return 'Ex: Salário ajustado, Bônus recebido, Venda adicional...';
    }
    return 'Ex: Conta corrigida, Gasto atualizado, Despesa revisada...';
  };

  if (!isVisible) {
    return null;
  }

  return (
    <div className="modal-overlay" onKeyDown={handleKeyDown} tabIndex="-1">
      <div className={`modal-content ${isModified ? 'modified' : ''}`}>
        <div className="modal-header">
          <h2>
            <Edit3 size={20} />
            Editar Transação
          </h2>
          <button 
            className="modal-close" 
            onClick={handleCancel}
            aria-label="Fechar modal"
          >
            <X size={24} />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="modal-form" noValidate>
          <div className="form-group">
            <label htmlFor="descricao-edit" data-required="*">
              Descrição
            </label>
            <input
              type="text"
              id="descricao-edit"
              value={descricao}
              onChange={(e) => handleInputChange('descricao', e.target.value)}
              placeholder={getDescricaoPlaceholder()}
              maxLength={200}
              className={fieldErrors.descricao ? 'invalid' : (descricao.length >= 3 ? 'valid' : '')}
              onFocus={handleFocus}
              autoComplete="off"
            />
            {fieldErrors.descricao && (
              <div className="validation-message error">
                <AlertCircle size={12} />
                {fieldErrors.descricao}
              </div>
            )}
            <div className="char-counter">
              {descricao.length}/200 caracteres
            </div>
            <div className="help-text">
              Descrição clara para fácil identificação futura
            </div>
          </div>

          <div className="form-group">
            <label htmlFor="valor-edit" data-required="*">
              Valor (R$)
            </label>
            <input
              type="text"
              id="valor-edit"
              value={valor}
              onChange={(e) => handleInputChange('valor', e.target.value)}
              placeholder="0,00"
              className={fieldErrors.valor ? 'invalid' : (valor && !isNaN(parseFloat(valor)) ? 'valid' : '')}
              onFocus={handleFocus}
              inputMode="decimal"
            />
            {fieldErrors.valor && (
              <div className="validation-message error">
                <AlertCircle size={12} />
                {fieldErrors.valor}
              </div>
            )}
            <div className="help-text">
              Use vírgula ou ponto para casas decimais
            </div>
          </div>

          <div className="form-group">
            <label data-required="*">
              Tipo da Transação
            </label>
            <div className="radio-group">
              <label className="radio-label">
                <input
                  type="radio"
                  name="tipo-edit"
                  value="gasto"
                  checked={tipo === 'gasto'}
                  onChange={(e) => handleInputChange('tipo', e.target.value)}
                />
                <div className="radio-content">
                  <div className="radio-icon">
                    <FontAwesomeIcon icon={faMoneyBillWave} />
                  </div>
                  <span>Gasto</span>
                </div>
              </label>
              <label className="radio-label">
                <input
                  type="radio"
                  name="tipo-edit"
                  value="ganho"
                  checked={tipo === 'ganho'}
                  onChange={(e) => handleInputChange('tipo', e.target.value)}
                />
                <div className="radio-content">
                  <div className="radio-icon">
                    <FontAwesomeIcon icon={faCoins} />
                  </div>
                  <span>Ganho</span>
                </div>
              </label>
            </div>
            <div className="help-text">
              {tipo === 'gasto' 
                ? 'Dinheiro saindo da sua conta' 
                : 'Dinheiro entrando na sua conta'
              }
            </div>
          </div>

          {transacao && transacao.categoria && (
            <div className="form-group">
              <label>Categoria</label>
              <div className="categoria-preview">
                {transacao.categoria}
              </div>
              <div className="help-text">
                Categoria não pode ser alterada nesta versão
              </div>
            </div>
          )}

          {erro && (
            <div className="erro">
              <AlertCircle size={20} />
              {erro}
            </div>
          )}

          <div className="modal-actions">
            <button 
              type="button" 
              className="btn-cancel" 
              onClick={handleCancel}
            >
              Cancelar
            </button>
            <button 
              type="submit" 
              className="btn-save"
              disabled={!isModified || Object.keys(fieldErrors).length > 0}
            >
              <Save size={16} style={{ marginRight: '8px' }} />
              Salvar Alterações
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};

export default ModalEdicao;
