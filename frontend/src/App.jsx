import React, { useState, useEffect } from 'react';
import { TrendingUp, TrendingDown, DollarSign, RefreshCw, AlertCircle, ChartBar, Wallet, Calendar, Plus } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faChartLine, faMoneyBillWave, faPiggyBank, faCreditCard, faPlus } from '@fortawesome/free-solid-svg-icons';
import './styles/App.css';
import Navbar from './components/Navbar';
import Footer from './components/Footer';
import Saldo from './components/Saldo';
import ListaTransacoes from './components/ListaTransacoes';
import ModalEdicao from './components/ModalEdicao';
import ModalNovaTransacao from './components/ModalNovaTransacao';
import ModalExclusao from './components/ModalExclusao';
import Notificacao from './components/Notificacao';
import api from './services/api';

function App() {
  const [transacoes, setTransacoes] = useState([]);
  const [saldo, setSaldo] = useState({ valor: 0, ganhos: 0, gastos: 0 });
  const [erro, setErro] = useState('');
  const [transacaoEditando, setTransacaoEditando] = useState(null);
  const [transacaoExcluindo, setTransacaoExcluindo] = useState(null);
  const [mostrarModalEdicao, setMostrarModalEdicao] = useState(false);
  const [mostrarModalNovaTransacao, setMostrarModalNovaTransacao] = useState(false);
  const [mostrarModalExclusao, setMostrarModalExclusao] = useState(false);
  const [notificacao, setNotificacao] = useState(null);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    carregarDados();
  }, []);

  const carregarDados = async () => {
    try {
      setIsLoading(true);
      const [transacoesData, saldoData] = await Promise.all([
        api.getTransacoes(),
        api.getSaldo(),
      ]);
      setTransacoes(transacoesData);
      setSaldo(saldoData);
      setErro('');
    } catch (error) {
      console.error('Erro ao carregar dados:', error);
      setErro('Falha ao carregar dados do servidor');
    } finally {
      setIsLoading(false);
    }
  };

  const adicionarTransacao = async (novaTransacao) => {
    try {
      const transacaoCriada = await api.createTransacao(novaTransacao);
      setTransacoes([transacaoCriada, ...transacoes]);
      
      // Atualiza o saldo
      const novoSaldo = { ...saldo };
      if (novaTransacao.tipo === 'ganho') {
        novoSaldo.ganhos += novaTransacao.valor;
      } else {
        novoSaldo.gastos += Math.abs(novaTransacao.valor);
      }
      novoSaldo.valor = novoSaldo.ganhos - novoSaldo.gastos;
      setSaldo(novoSaldo);
      setErro('');
      
      // Fecha o modal
      setMostrarModalNovaTransacao(false);
      
      // Exibe notificação de sucesso
      setNotificacao({
        mensagem: 'Transação adicionada com sucesso!',
        tipo: 'sucesso'
      });
    } catch (error) {
      console.error('Erro ao adicionar transação:', error);
      setErro(error.message || 'Erro ao adicionar transação');
    }
  };

  const editarTransacao = (transacao) => {
    setTransacaoEditando(transacao);
    setMostrarModalEdicao(true);
  };

  const excluirTransacao = (transacao) => {
    setTransacaoExcluindo(transacao);
    setMostrarModalExclusao(true);
  };

  const confirmarExclusao = async (id) => {
    try {
      await api.deleteTransacao(id);
      
      // Remove da lista
      const novasTransacoes = transacoes.filter(t => t.id !== id);
      setTransacoes(novasTransacoes);
      
      // Recalcula o saldo
      const transacaoExcluida = transacoes.find(t => t.id === id);
      const novoSaldo = { ...saldo };
      
      if (transacaoExcluida.tipo === 'ganho') {
        novoSaldo.ganhos -= transacaoExcluida.valor;
      } else {
        novoSaldo.gastos -= Math.abs(transacaoExcluida.valor);
      }
      
      novoSaldo.valor = novoSaldo.ganhos - novoSaldo.gastos;
      setSaldo(novoSaldo);
      
      // Fecha o modal
      setMostrarModalExclusao(false);
      setTransacaoExcluindo(null);
      setErro('');
      
      // Exibe notificação de sucesso
      setNotificacao({
        mensagem: 'Transação excluída com sucesso!',
        tipo: 'sucesso'
      });
    } catch (error) {
      console.error('Erro ao excluir transação:', error);
      setErro(error.message || 'Erro ao excluir transação');
    }
  };

  const cancelarExclusao = () => {
    setMostrarModalExclusao(false);
    setTransacaoExcluindo(null);
  };

  const cancelarEdicao = () => {
    setTransacaoEditando(null);
    setMostrarModalEdicao(false);
  };

  const abrirModalNovaTransacao = () => {
    setMostrarModalNovaTransacao(true);
  };

  const fecharModalNovaTransacao = () => {
    setMostrarModalNovaTransacao(false);
  };

  const fecharNotificacao = () => {
    setNotificacao(null);
  };

  const salvarEdicao = async (id, transacaoAtualizada) => {
    try {
      const transacaoAtualizadaResult = await api.updateTransacao(id, transacaoAtualizada);
      
      // Atualiza a lista de transações
      const novasTransacoes = transacoes.map(t =>
        t.id === id ? transacaoAtualizadaResult : t
      );
      setTransacoes(novasTransacoes);
      
      // Recalcula o saldo
      const transacaoAnterior = transacoes.find(t => t.id === id);
      const novoSaldo = { ...saldo };
      
      // Remove o valor antigo
      if (transacaoAnterior.tipo === 'ganho') {
        novoSaldo.ganhos -= transacaoAnterior.valor;
      } else {
        novoSaldo.gastos -= Math.abs(transacaoAnterior.valor);
      }
      
      // Adiciona o valor novo
      if (transacaoAtualizada.tipo === 'ganho') {
        novoSaldo.ganhos += transacaoAtualizada.valor;
      } else {
        novoSaldo.gastos += Math.abs(transacaoAtualizada.valor);
      }
      
      novoSaldo.valor = novoSaldo.ganhos - novoSaldo.gastos;
      setSaldo(novoSaldo);
      
      setTransacaoEditando(null);
      setMostrarModalEdicao(false);
      setErro('');
    } catch (error) {
      console.error('Erro ao atualizar transação:', error);
      setErro(error.message || 'Erro ao atualizar transação');
    }
  };


  const getEstatisticas = () => {
    const totalTransacoes = transacoes.length;
    const transacoesMes = transacoes.filter(t => {
      const dataTransacao = new Date(t.data);
      const dataAtual = new Date();
      return dataTransacao.getMonth() === dataAtual.getMonth() && 
             dataTransacao.getFullYear() === dataAtual.getFullYear();
    }).length;

    const mediaGastos = transacoes
      .filter(t => t.tipo === 'gasto')
      .reduce((acc, t) => acc + Math.abs(t.valor), 0) / 
      transacoes.filter(t => t.tipo === 'gasto').length || 0;

    const maiorGanho = transacoes
      .filter(t => t.tipo === 'ganho')
      .reduce((max, t) => Math.max(max, t.valor), 0);

    return { totalTransacoes, transacoesMes, mediaGastos, maiorGanho };
  };

  const stats = getEstatisticas();

  if (isLoading) {
    return (
      <div className="app-loading">
        <div className="loading-spinner"></div>
        <p>Carregando suas finanças...</p>
      </div>
    );
  }

  return (
    <div className="app">
      <Navbar />
      
      <main className="main-content">
        <div className="container">
          {/* Header do Dashboard */}
          <section className="dashboard-header">
            <div className="dashboard-title">
              <h1>Dashboard Financeiro</h1>
              <p>Visão geral da sua saúde financeira</p>
            </div>
            <div className="dashboard-actions">
              <button onClick={abrirModalNovaTransacao} className="btn btn-primary">
                <Plus size={16} />
                Nova Transação
              </button>
              <button onClick={carregarDados} className="btn btn-outline">
                <RefreshCw size={16} />
                Atualizar
              </button>
            </div>
          </section>

          {/* Alerta de Erro Global */}
          {erro && (
            <div className="alert alert-error">
              <AlertCircle size={20} />
              <div>
                <p>{erro}</p>
                <button onClick={carregarDados} className="btn btn-sm btn-primary">
                  <RefreshCw size={14} />
                  Tentar novamente
                </button>
              </div>
            </div>
          )}

          {/* Cards de Estatísticas */}
          <section className="stats-grid">
            <div className="stat-card">
              <div className="stat-icon">
                <FontAwesomeIcon icon={faChartLine} />
              </div>
              <div className="stat-content">
                <h3>{stats.totalTransacoes}</h3>
                <p>Total de Transações</p>
              </div>
            </div>
            
            <div className="stat-card">
              <div className="stat-icon">
                <Calendar size={24} />
              </div>
              <div className="stat-content">
                <h3>{stats.transacoesMes}</h3>
                <p>Transações este Mês</p>
              </div>
            </div>
            
            <div className="stat-card">
              <div className="stat-icon">
                <FontAwesomeIcon icon={faMoneyBillWave} />
              </div>
              <div className="stat-content">
                <h3>R$ {stats.mediaGastos.toFixed(2)}</h3>
                <p>Média de Gastos</p>
              </div>
            </div>
            
            <div className="stat-card">
              <div className="stat-icon">
                <FontAwesomeIcon icon={faPiggyBank} />
              </div>
              <div className="stat-content">
                <h3>R$ {stats.maiorGanho.toFixed(2)}</h3>
                <p>Maior Ganho</p>
              </div>
            </div>
          </section>

          {/* Grid Principal */}
          <div className="dashboard-grid">
            {/* Coluna Esquerda */}
            <div className="dashboard-column">
              {/* Card de Saldo */}
              <div className="card">
                <Saldo saldo={saldo} />
              </div>
            </div>
            
            {/* Coluna Direita */}
            <div className="dashboard-column">
              {/* Card de Transações */}
              <div className="card">
                <ListaTransacoes
                  transacoes={transacoes}
                  onEditarTransacao={editarTransacao}
                  onExcluirTransacao={excluirTransacao}
                />
              </div>
            </div>
          </div>
        </div>
      </main>
      
      <Footer />
      
      {/* Modal de Edição */}
      {mostrarModalEdicao && (
        <ModalEdicao
          transacao={transacaoEditando}
          isVisible={mostrarModalEdicao}
          onSave={salvarEdicao}
          onCancel={cancelarEdicao}
        />
      )}
      
      {/* Modal de Nova Transação */}
      {mostrarModalNovaTransacao && (
        <ModalNovaTransacao
          isVisible={mostrarModalNovaTransacao}
          onAdicionarTransacao={adicionarTransacao}
          onCancel={fecharModalNovaTransacao}
        />
      )}
      
      {/* Modal de Exclusão */}
      {mostrarModalExclusao && (
        <ModalExclusao
          transacao={transacaoExcluindo}
          isVisible={mostrarModalExclusao}
          onConfirm={confirmarExclusao}
          onCancel={cancelarExclusao}
        />
      )}
      
      {notificacao && (
        <Notificacao
          mensagem={notificacao.mensagem}
          tipo={notificacao.tipo}
          onFechar={fecharNotificacao}
        />
      )}
    </div>
  );
}

export default App;
