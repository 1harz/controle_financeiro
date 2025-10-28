import React from 'react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faChartLine, faWallet, faHome, faCog } from '@fortawesome/free-solid-svg-icons';
import '../styles/Navbar.css';

const Navbar = () => {
  return (
    <nav className="navbar">
      <div className="navbar-container">
        <div className="navbar-brand">
          <FontAwesomeIcon icon={faChartLine} className="brand-icon" />
          <span className="brand-text">RaulDev</span>
        </div>
        
        <div className="navbar-menu">
          <a href="#dashboard" className="nav-item active">
            <FontAwesomeIcon icon={faHome} />
            <span>Dashboard</span>
          </a>
          <a href="#transacoes" className="nav-item">
            <FontAwesomeIcon icon={faWallet} />
            <span>Transações</span>
          </a>
          <a href="#relatorios" className="nav-item">
            <FontAwesomeIcon icon={faChartLine} />
            <span>Relatórios</span>
          </a>
          <a href="#configuracoes" className="nav-item">
            <FontAwesomeIcon icon={faCog} />
            <span>Configurações</span>
          </a>
        </div>
        
        <div className="navbar-user">
          <div className="user-avatar">
            <span>R</span>
          </div>
        </div>
      </div>
    </nav>
  );
};

export default Navbar;