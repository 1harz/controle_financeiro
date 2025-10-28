import React, { useState, useEffect } from 'react';
import { X, Plus, DollarSign, AlertCircle } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faMoneyBillWave, faCoins } from '@fortawesome/free-solid-svg-icons';
import useClickOutside from '../hooks/useClickOutside';
import '../styles/ModalNovaTransacao.css';

const ModalNovaTransacao = ({
  isVisible,
  onAdicionarTransacao,
  onCancel
}) => {
  const modalRef = useClickOutside(onCancel);
  const [descricao, setDescricao] = useState('');
  const [valor, setValor] = useState('');
  const [tipo, setTipo] = useState('gasto');
  const [erro, setErro] = useState('');
  const [isValidating, setIsValidating] = useState(false);
  const [fieldErrors, setFieldErrors] = useState({});

  useEffect(() => {
    if (isVisible) {
      // Reset form when modal opens
      setDescricao('');
      setValor('');
      setTipo('gasto');
      setErro('');
      setFieldErrors({});
      setIsValidating(false);
    }
  }, [isVisible]);

  useEffect(() => {
    // Validação em tempo real
    if (isValidating) {
      validateFields();
    }
  }, [descricao, valor, isValidating]);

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
    if (field === 'descricao') {
      setDescricao(value);
    } else if (field === 'valor') {
      // Remove caracteres não numéricos, exceto ponto e vírgula
      const cleanValue = value.replace(/[^\d.,]/g, '');
      setValor(cleanValue);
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
    const novaTransacao = {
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
      
      // Envia a transação
      await onAdicionarTransacao(novaTransacao);
      
      // Limpa o formulário
      setDescricao('');
      setValor('');
      setTipo('gasto');
      setFieldErrors({});
      setIsValidating(false);
      
      // Remove estado de loading
      formElement.classList.remove('loading');
      
    } catch (error) {
      setErro(error.message || 'Erro ao adicionar transação');
      const formElement = e.target;
      formElement.classList.remove('loading');
    }
  };

  const handleFocus = () => {
    setIsValidating(true);
  };

  const getDescricaoPlaceholder = () => {
    if (tipo === 'ganho') {
      return 'Ex: Salário do mês, Venda de produto, Freelance...';
    }
    return 'Ex: Almoço no restaurante, Conta de luz, Supermercado...';
  };

  if (!isVisible) {
    return null;
  }

  return (
    <div className="modal-overlay">
      <div className="modal-content">
        <div className="modal-header">
          <h2>
            <Plus size={20} />
            Nova Transação
          </h2>
          <button 
            className="modal-close" 
            onClick={onCancel}
            aria-label="Fechar modal"
          >
            <X size={24} />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="modal-form" noValidate>
          <div className="form-group">
            <label htmlFor="descricao-nova" data-required="*">
              Descrição
            </label>
            <input
              type="text"
              id="descricao-nova"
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
              Seja específico para facilitar o controle futuro
            </div>
          </div>

          <div className="form-group">
            <label htmlFor="valor-novo" data-required="*">
              Valor (R$)
            </label>
            <input
              type="text"
              id="valor-novo"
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
                  name="tipo-novo"
                  value="gasto"
                  checked={tipo === 'gasto'}
                  onChange={() => setTipo('gasto')}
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
                  name="tipo-novo"
                  value="ganho"
                  checked={tipo === 'ganho'}
                  onChange={() => setTipo('ganho')}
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
              onClick={onCancel}
            >
              Cancelar
            </button>
            <button 
              type="submit" 
              className="btn-submit"
              disabled={!descricao.trim() || !valor || Object.keys(fieldErrors).length > 0}
            >
              <DollarSign size={16} style={{ marginRight: '8px' }} />
              Adicionar Transação
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};

export default ModalNovaTransacao;