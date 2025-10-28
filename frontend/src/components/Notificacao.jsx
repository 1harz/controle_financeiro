import React, { useEffect } from 'react';
import { CheckCircle, X } from 'lucide-react';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { faCheckCircle } from '@fortawesome/free-solid-svg-icons';
import '../styles/Notificacao.css';

const Notificacao = ({ 
  mensagem, 
  tipo = 'sucesso', 
  duracao = 3000, 
  onFechar 
}) => {
  const [visivel, setVisivel] = React.useState(true);
  const [animandoSaida, setAnimandoSaida] = React.useState(false);

  useEffect(() => {
    if (visivel) {
      const timer = setTimeout(() => {
        setAnimandoSaida(true);
        setTimeout(() => {
          setVisivel(false);
          if (onFechar) onFechar();
        }, 300);
      }, duracao);
      
      return () => clearTimeout(timer);
    }
  }, [visivel, duracao, onFechar]);

  const fecharNotificacao = () => {
    setAnimandoSaida(true);
    setTimeout(() => {
      setVisivel(false);
      if (onFechar) onFechar();
    }, 300);
  };

  const getIcone = () => {
    switch (tipo) {
      case 'sucesso':
        return <FontAwesomeIcon icon={faCheckCircle} />;
      case 'erro':
        return <X size={20} />;
      case 'info':
        return <CheckCircle size={20} />;
      default:
        return <CheckCircle size={20} />;
    }
  };

  if (!visivel) return null;

  return (
    <div className={`notificacao ${tipo} ${animandoSaida ? 'saindo' : ''}`}>
      <div className="notificacao-conteudo">
        <div className="notificacao-icon">
          {getIcone()}
        </div>
        <div className="notificacao-mensagem">
          {mensagem}
        </div>
        <button 
          className="notificacao-fechar" 
          onClick={fecharNotificacao}
          aria-label="Fechar notificação"
        >
          <X size={16} />
        </button>
      </div>
    </div>
  );
};

export default Notificacao;