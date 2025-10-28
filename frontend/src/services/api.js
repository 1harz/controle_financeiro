import axios from 'axios';

const API_BASE_URL = 'http://localhost:5000/api';

const api = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Interceptador para tratamento de erros
api.interceptors.response.use(
  (response) => response,
  (error) => {
    console.error('Erro na API:', error);
    return Promise.reject(error);
  }
);

const apiService = {
  // Transações
  getTransacoes: async () => {
    try {
      const response = await api.get('/transacoes');
      return response.data;
    } catch (error) {
      throw new Error('Falha ao buscar transações');
    }
  },

  getTransacao: async (id) => {
    try {
      const response = await api.get(`/transacoes/${id}`);
      return response.data;
    } catch (error) {
      throw new Error('Falha ao buscar transação');
    }
  },

  createTransacao: async (transacao) => {
    try {
      const response = await api.post('/transacoes', transacao);
      return response.data;
    } catch (error) {
      if (error.response && error.response.data) {
        throw new Error(error.response.data.erro || 'Falha ao criar transação');
      }
      throw new Error('Falha ao criar transação');
    }
  },

  updateTransacao: async (id, transacao) => {
    try {
      const response = await api.put(`/transacoes/${id}`, transacao);
      return response.data;
    } catch (error) {
      if (error.response && error.response.data) {
        throw new Error(error.response.data.erro || 'Falha ao atualizar transação');
      }
      throw new Error('Falha ao atualizar transação');
    }
  },

  deleteTransacao: async (id) => {
    try {
      await api.delete(`/transacoes/${id}`);
      return true;
    } catch (error) {
      if (error.response && error.response.data) {
        throw new Error(error.response.data.erro || 'Falha ao excluir transação');
      }
      throw new Error('Falha ao excluir transação');
    }
  },

  // Saldo
  getSaldo: async () => {
    try {
      const response = await api.get('/saldo');
      return response.data;
    } catch (error) {
      throw new Error('Falha ao buscar saldo');
    }
  },
};

export default apiService;