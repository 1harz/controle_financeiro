import React, { useState } from 'react';
import { Edit2, Trash2, Calendar, Tag, Search, Filter, List } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faCoins, faMoneyBillWave, faEdit, faTrash, faSearch, faFilter, faList } from '@fortawesome/free-solid-svg-icons';
import '../styles/ListaTransacoes.css';

const ListaTransacoes = ({ transacoes, onEditarTransacao, onExcluirTransacao }) => {
  const [busca, setBusca] = useState('');
  const [filtroTipo, setFiltroTipo] = useState('todos');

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

  const formatarDataRelativa = (dataString) => {
    const data = new Date(dataString);
    const agora = new Date();
    const diferencaMs = agora - data;
    const diferencaDias = Math.floor(diferencaMs / (1000 * 60 * 60 * 24));
    
    if (diferencaDias === 0) {
      return 'Hoje';
    } else if (diferencaDias === 1) {
      return 'Ontem';
    } else if (diferencaDias < 7) {
      return `Há ${diferencaDias} dias`;
    } else if (diferencaDias < 30) {
      const semanas = Math.floor(diferencaDias / 7);
      return `Há ${semanas} ${semanas === 1 ? 'semana' : 'semanas'}`;
    } else {
      return formatarData(dataString);
    }
  };

  const handleExcluir = (transacao) => {
    onExcluirTransacao(transacao);
  };

  // Filtra e busca transações
  const transacoesFiltradas = transacoes.filter(transacao => {
    const matchesBusca = transacao.descricao.toLowerCase().includes(busca.toLowerCase()) ||
                         (transacao.categoria && transacao.categoria.toLowerCase().includes(busca.toLowerCase()));
    
    const matchesTipo = filtroTipo === 'todos' || 
                      (filtroTipo === 'ganho' && transacao.tipo === 'ganho') ||
                      (filtroTipo === 'gasto' && transacao.tipo === 'gasto');
    
    return matchesBusca && matchesTipo;
  });

  const getTipoIcon = (tipo) => {
    return tipo === 'ganho' ? 
      <FontAwesomeIcon icon={faCoins} /> : 
      <FontAwesomeIcon icon={faMoneyBillWave} />;
  };

  const getCategoriaIcon = (categoria) => {
    return categoria ? <Tag size={12} /> : null;
  };

  return (
    <div className="lista-transacoes-container">
      <div className="lista-header">
        <h2>
          <FontAwesomeIcon icon={faList} style={{ marginRight: '8px' }} />
          Histórico de Transações
        </h2>
      </div>
      
      {/* Campo de busca */}
      {transacoes.length > 0 && (
        <div className="lista-busca">
          <div className="busca-container">
            <FontAwesomeIcon icon={faSearch} className="busca-icon" />
            <input
              type="text"
              className="busca-input"
              placeholder="Pesquisar transações..."
              value={busca}
              onChange={(e) => setBusca(e.target.value)}
            />
          </div>
        </div>
      )}
      
      {/* Filtros */}
      {transacoes.length > 0 && (
        <div className="lista-filtros">
          <button
            className={`filtro-btn ${filtroTipo === 'todos' ? 'active' : ''}`}
            onClick={() => setFiltroTipo('todos')}
          >
            Todos
          </button>
          <button
            className={`filtro-btn ${filtroTipo === 'ganho' ? 'active' : ''}`}
            onClick={() => setFiltroTipo('ganho')}
          >
            Ganhos
          </button>
          <button
            className={`filtro-btn ${filtroTipo === 'gasto' ? 'active' : ''}`}
            onClick={() => setFiltroTipo('gasto')}
          >
            Gastos
          </button>
        </div>
      )}

      {transacoesFiltradas.length === 0 ? (
        <div className="lista-vazia">
          {transacoes.length === 0 ? (
            <>
              <FontAwesomeIcon icon={faList} size={48} />
              <h3>Nenhuma transação registrada</h3>
              <p>Adicione sua primeira transação para começar a controlar suas finanças.</p>
            </>
          ) : (
            <>
              <FontAwesomeIcon icon={faSearch} size={48} />
              <h3>Nenhuma transação encontrada</h3>
              <p>Tente ajustar os filtros ou o termo de busca.</p>
            </>
          )}
        </div>
      ) : (
        <div className="transacoes-list">
          {transacoesFiltradas.map((transacao, index) => (
            <div
              key={transacao.id}
              className={`transacao-item ${transacao.tipo}`}
              style={{ animationDelay: `${index * 0.1}s` }}
            >
              <div className="transacao-info">
                <div className="transacao-icon">
                  {getTipoIcon(transacao.tipo)}
                </div>
                <div className="transacao-detalhes">
                  <div className="transacao-descricao">
                    {transacao.descricao}
                  </div>
                  <div className="transacao-meta">
                    <span className="transacao-data">
                      <Calendar size={12} />
                      {formatarDataRelativa(transacao.data)}
                    </span>
                    {transacao.categoria && (
                      <span className="transacao-categoria">
                        {getCategoriaIcon(transacao.categoria)}
                        {transacao.categoria}
                      </span>
                    )}
                  </div>
                </div>
              </div>
              <div className="transacao-valor">
                {formatarMoeda(transacao.valor)}
              </div>
              <div className="transacao-acoes">
                <button
                  className="acao-btn editar"
                  onClick={() => onEditarTransacao(transacao)}
                  title="Editar transação"
                  aria-label="Editar transação"
                >
                  <FontAwesomeIcon icon={faEdit} />
                </button>
                <button
                  className="acao-btn excluir"
                  onClick={() => handleExcluir(transacao)}
                  title="Excluir transação"
                  aria-label="Excluir transação"
                >
                  <FontAwesomeIcon icon={faTrash} />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

    </div>
  );
};

export default ListaTransacoes;
