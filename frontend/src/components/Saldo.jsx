import React from 'react';
import { TrendingUp, TrendingDown, DollarSign } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faArrowTrendUp, faArrowTrendDown, faWallet, faChartPie } from '@fortawesome/free-solid-svg-icons';
import '../styles/Saldo.css';

const Saldo = ({ saldo }) => {
  const formatarMoeda = (valor) => {
    return new Intl.NumberFormat('pt-BR', {
      style: 'currency',
      currency: 'BRL',
    }).format(valor);
  };

  const saldoClass = saldo.valor >= 0 ? 'positivo' : 'negativo';
  
  // Calcular percentuais para o gráfico
  const total = saldo.ganhos + saldo.gastos;
  const percentualGanhos = total > 0 ? (saldo.ganhos / total) * 100 : 0;
  const percentualGastos = total > 0 ? (saldo.gastos / total) * 100 : 0;

  return (
    <div className="saldo-container">
      <div className="saldo-header">
        <h2>Resumo Financeiro</h2>
        <p>Visão geral das suas finanças</p>
      </div>
      
      <div className="saldo-valor">
        <div className="saldo-valor-label">Saldo Total</div>
        <div className="saldo-valor-container">
          <div className={`saldo-valor-montante ${saldoClass}`}>
            {formatarMoeda(saldo.valor)}
          </div>
          <div className={`saldo-valor-indicador ${saldoClass}`}>
            {saldo.valor >= 0 ? (
              <FontAwesomeIcon icon={faArrowTrendUp} />
            ) : (
              <FontAwesomeIcon icon={faArrowTrendDown} />
            )}
          </div>
        </div>
      </div>
      
      <div className="saldo-detalhes">
        <div className="saldo-item ganhos">
          <div className="saldo-item-label">
            <FontAwesomeIcon icon={faArrowTrendUp} className="saldo-item-icon" />
            Ganhos
          </div>
          <div className="saldo-item-valor">
            {formatarMoeda(saldo.ganhos)}
          </div>
        </div>
        
        <div className="saldo-item gastos">
          <div className="saldo-item-label">
            <FontAwesomeIcon icon={faArrowTrendDown} className="saldo-item-icon" />
            Gastos
          </div>
          <div className="saldo-item-valor">
            {formatarMoeda(saldo.gastos)}
          </div>
        </div>
      </div>
      
      {total > 0 && (
        <div className="saldo-grafico">
          <div className="saldo-grafico-titulo">
            <FontAwesomeIcon icon={faChartPie} style={{ marginRight: '8px' }} />
            Distribuição Financeira
          </div>
          <div className="saldo-barra-container">
            <div 
              className="saldo-barra-ganhos" 
              style={{ width: `${percentualGanhos}%` }}
            >
              {percentualGanhos > 10 && `${percentualGanhos.toFixed(1)}%`}
            </div>
            <div 
              className="saldo-barra-gastos" 
              style={{ width: `${percentualGastos}%` }}
            >
              {percentualGastos > 10 && `${percentualGastos.toFixed(1)}%`}
            </div>
          </div>
          <div className="saldo-legenda">
            <div className="saldo-legenda-item">
              <div className="saldo-legenda-cor ganhos"></div>
              <span>Ganhos ({percentualGanhos.toFixed(1)}%)</span>
            </div>
            <div className="saldo-legenda-item">
              <div className="saldo-legenda-cor gastos"></div>
              <span>Gastos ({percentualGastos.toFixed(1)}%)</span>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

export default Saldo;
