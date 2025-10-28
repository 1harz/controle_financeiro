# Quickstart: Gestor Financeiro Pessoal

**Date**: 2025-10-28  
**Feature**: Gestor Financeiro Pessoal  
**Phase**: 1 - Design & Contracts

## Visão Geral

Este guia rápido fornece instruções passo a passo para configurar e executar o sistema de controle financeiro pessoal. O sistema consiste em uma API backend em Python/Flask e uma interface frontend em React.

## Pré-requisitos

- Python 3.11+ instalado
- Node.js 18+ e npm instalados
- Terminal de linha de comando (PowerShell no Windows)

## Estrutura do Projeto

```
controle_financeiro/
├── backend/
│   ├── app.py                 # Aplicação Flask principal
│   ├── requirements.txt       # Dependências Python
│   ├── data.txt              # Arquivo de persistência (criado automaticamente)
│   ├── models/
│   │   └── transacao.py      # Modelo de dados
│   ├── services/
│   │   ├── data_service.py   # Funções de I/O
│   │   └── categoria_service.py # Lógica de categorização
│
└── frontend/
    ├── package.json          # Dependências Node.js
    ├── public/
    │   └── index.html        # Template HTML
    ├── src/
    │   ├── App.js            # Componente principal
    │   ├── components/
    │   │   ├── Saldo.js      # Componente de saldo
    │   │   ├── Formulario.js # Formulário
    │   │   ├── ListaTransacoes.js # Lista
    │   │   └── ModalEdicao.js # Modal de edição
    │   └── services/
    │       └── api.js        # Cliente Axios
```

## Configuração do Backend

### 1. Criar diretório do backend

```bash
mkdir backend
cd backend
```

### 2. Criar ambiente virtual

```bash
python -m venv venv
```

### 3. Ativar ambiente virtual

**Windows (PowerShell):**
```bash
.\venv\Scripts\Activate.ps1
```

**Linux/Mac:**
```bash
source venv/bin/activate
```

### 4. Instalar dependências

Criar arquivo `requirements.txt`:
```
Flask==2.3.3
Flask-CORS==4.0.0
```

Instalar dependências:
```bash
pip install -r requirements.txt
```

### 5. Iniciar o servidor

```bash
python app.py
```

O servidor backend estará rodando em `http://localhost:5000`

## Configuração do Frontend

### 1. Criar projeto React (em novo terminal)

```bash
npx create-react-app frontend
cd frontend
```

### 2. Instalar dependências adicionais

```bash
npm install axios
```

### 3. Iniciar o servidor de desenvolvimento

```bash
npm start
```

O frontend estará rodando em `http://localhost:3000`

## Endpoints da API

### Transações

- `GET /api/transacoes` - Lista todas as transações
- `POST /api/transacoes` - Cria nova transação
- `GET /api/transacoes/{id}` - Obtém transação específica
- `PUT /api/transacoes/{id}` - Atualiza transação
- `DELETE /api/transacoes/{id}` - Exclui transação

### Saldo

- `GET /api/saldo` - Retorna saldo atual

## Exemplos de Uso

### Criar uma transação de ganho

```bash
curl -X POST http://localhost:5000/api/transacoes \
  -H "Content-Type: application/json" \
  -d '{
    "descricao": "Salário mensal",
    "valor": 5000,
    "tipo": "ganho"
  }'
```

### Criar uma transação de gasto

```bash
curl -X POST http://localhost:5000/api/transacoes \
  -H "Content-Type: application/json" \
  -d '{
    "descricao": "Almoço no restaurante",
    "valor": -45,
    "tipo": "gasto"
  }'
```

### Listar todas as transações

```bash
curl http://localhost:5000/api/transacoes
```

### Consultar saldo

```bash
curl http://localhost:5000/api/saldo
```

## Funcionalidades da Interface

### Componente Saldo
- Exibe saldo total formatado
- Diferencia visualmente positivo (verde) e negativo (vermelho)
- Atualiza automaticamente após qualquer operação

### Formulário de Criação
- Campos para descrição, valor e tipo
- Validação em tempo real
- Feedback visual de sucesso/erro

### Lista de Transações
- Exibe todas as transações em ordem cronológica
- Diferenciação visual entre ganhos e gastos
- Botões de edição e exclusão para cada item

### Modal de Edição
- Pré-preenchido com dados da transação
- Validação antes de salvar
- Atualização automática da lista após salvar

## Solução de Problemas

### CORS Errors
Verifique se o backend está configurado para aceitar requisições do frontend:
```python
from flask_cors import CORS
app = Flask(__name__)
CORS(app, origins=["http://localhost:3000"])
```

### Arquivo data.txt não encontrado
O arquivo será criado automaticamente na primeira execução. Verifique as permissões de escrita no diretório do backend.

### Portas em uso
Se as portas 5000 ou 3000 estiverem ocupadas, modifique as configurações:
- Backend: Altere `app.run(port=5000)` em `app.py`
- Frontend: Use `npm start -- --port=3001`

## Próximos Passos

1. Implementar autenticação de usuários
2. Adicionar gráficos e relatórios
3. Implementar exportação de dados
4. Adicionar metas financeiras
5. Implementar notificações de lembretes

## Contribuição

1. Faça fork do projeto
2. Crie branch para sua feature
3. Faça commit das mudanças
4. Abra pull request

## Licença

Este projeto está licenciado sob a MIT License.