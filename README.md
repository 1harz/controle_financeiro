# Gestor Financeiro Pessoal

Um sistema completo para controle financeiro pessoal desenvolvido com arquitetura moderna, permitindo registrar, visualizar, editar e excluir transações financeiras com categorização automática de gastos.

> **Nota**: Este foi o primeiro projeto desenvolvido utilizando a tecnologia do GitHub SpecKit, uma ferramenta incrível para desenvolvimento com IA orientado a specs.

## 🚀 Tecnologias Utilizadas

### Backend
- **Python 3.11+**: Linguagem principal do backend
- **Flask 2.3.3**: Framework web para criação da API REST
- **Flask-CORS 4.0.0**: Middleware para habilitar requisições cross-origin
- **Black 23.9.1**: Formatador de código Python
- **Flake8 6.1.0**: Linter para análise estática de código

### Frontend
- **React 18.2.0**: Biblioteca JavaScript para construção da interface
- **React DOM 18.2.0**: Renderização do React no navegador
- **React Scripts 5.0.1**: Conjunto de scripts para desenvolvimento e build
- **Axios 1.6.0**: Cliente HTTP para comunicação com a API
- **Lucide React 0.548.0**: Biblioteca de ícones
- **Font Awesome 7.1.0**: Ícones adicionais para a interface

### Ferramentas de Desenvolvimento
- **ESLint 8.54.0**: Análise estática de código JavaScript
- **Prettier 3.1.0**: Formatador de código JavaScript/JSX

## 📋 Funcionalidades

- ✅ **Registro de Transações**: Adicione ganhos e gastos com descrição e valor
- ✅ **Categorização Automática**: Sistema inteligente que categoriza gastos automaticamente (Comida, Transporte, Contas, Lazer, Outros)
- ✅ **Visualização de Saldo**: Acompanhe seu saldo total em tempo real
- ✅ **Histórico Completo**: Visualize todas as transações registradas
- ✅ **Edição de Transações**: Modifique descrição ou valor de transações existentes
- ✅ **Exclusão de Transações**: Remova transações quando necessário
- ✅ **Interface Responsiva**: Funciona perfeitamente em desktop e dispositivos móveis
- ✅ **Validação de Dados**: Validação automática para garantir integridade dos dados
- ✅ **Persistência**: Dados salvos localmente entre sessões

## 🏗️ Arquitetura

O sistema segue uma arquitetura de frontend e backend separados, comunicando-se através de uma API REST:

```
┌─────────────────┐    HTTP/REST    ┌─────────────────┐
│   Frontend      │◄──────────────►│    Backend      │
│   (React)       │                 │   (Flask API)   │
│                 │                 │                 │
│ - Interface UI  │                 │ - Lógica de     │
│ - Validação     │                 │   negócio       │
│ - Exibição      │                 │ - Persistência  │
└─────────────────┘                 └─────────────────┘
```

## 📁 Estrutura do Projeto

```
controle_financeiro/
├── backend/                    # API Flask
│   ├── app.py                 # Aplicação principal Flask
│   ├── requirements.txt        # Dependências Python
│   ├── data.txt               # Armazenamento de dados
│   ├── models/                # Modelos de dados
│   │   ├── __init__.py
│   │   └── transacao.py       # Modelo Transação
│   └── services/              # Lógica de negócio
│       ├── __init__.py
│       ├── data_service.py    # Gerenciamento de dados
│       └── categoria_service.py # Categorização automática
├── frontend/                   # Aplicação React
│   ├── package.json           # Dependências Node.js
│   ├── public/
│   │   └── index.html         # Template HTML
│   └── src/
│       ├── App.jsx            # Componente principal
│       ├── index.js           # Ponto de entrada
│       ├── components/        # Componentes React
│       │   ├── Formulario.jsx
│       │   ├── ListaTransacoes.jsx
│       │   ├── Saldo.jsx
│       │   ├── ModalEdicao.jsx
│       │   ├── ModalExclusao.jsx
│       │   ├── ModalNovaTransacao.jsx
│       │   └── [outros componentes]
│       ├── services/
│       │   └── api.js         # Cliente HTTP
│       └── styles/            # Arquivos CSS
│           ├── App.css
│           ├── ModalEdicao.css
│           ├── ModalExclusao.css
│           ├── ModalNovaTransacao.css
│           └── [outros estilos]
├── specs/                      # Especificações do sistema
└── README.md                   # Este arquivo
```

## 🚀 Como Executar o Sistema

### Pré-requisitos

- Python 3.11+ instalado
- Node.js 18+ e npm instalados
- Terminal de linha de comando (PowerShell no Windows)

### Opção 1: Scripts Automáticos (Recomendado)

O sistema inclui scripts que automatizam todo o processo de configuração e inicialização:

#### Usando Arquivo Batch (.bat) - Windows
1. Dê um duplo clique no arquivo `iniciar_sistema.bat`
2. Aguarde o processo de instalação e inicialização
3. O sistema abrirá automaticamente no navegador

#### Usando Script PowerShell (.ps1) - Windows
1. Dê um duplo clique no arquivo `iniciar_sistema.ps1`
2. Se aparecer um aviso de segurança, clique em "Mais informações" e depois em "Executar assim mesmo"
3. Aguarde o processo de instalação e inicialização
4. O sistema abrirá automaticamente no navegador

### Opção 2: Inicialização Manual

Se preferir configurar manualmente:

#### Passo 1: Iniciar o Backend

1. Abra um terminal e navegue para o diretório do backend:
   ```bash
   cd backend
   ```

2. Crie e ative o ambiente virtual (se ainda não existir):
   ```bash
   python -m venv venv
   # Windows (PowerShell)
   .\venv\Scripts\Activate.ps1
   # Linux/Mac
   source venv/bin/activate
   ```

3. Instale as dependências:
   ```bash
   pip install -r requirements.txt
   ```

4. Inicie o servidor Flask:
   ```bash
   python app.py
   ```

O servidor backend estará rodando em `http://localhost:5000`

#### Passo 2: Iniciar o Frontend

1. Abra um novo terminal e navegue para o diretório do frontend:
   ```bash
   cd frontend
   ```

2. Instale as dependências:
   ```bash
   npm install
   ```

3. Inicie o servidor de desenvolvimento React:
   ```bash
   npm start
   ```

O frontend estará rodando em `http://localhost:3000`

### Acessando o Sistema

Após a inicialização, acesse `http://localhost:3000` no seu navegador para começar a usar o sistema.

## 🔧 Solução de Problemas

### Problemas Comuns

#### "Python não encontrado"
- Instale Python 3.11+ de https://python.org
- Marque a opção "Add Python to PATH" durante a instalação

#### "Node.js não encontrado"
- Instale Node.js 18+ de https://nodejs.org

#### Erros de permissão no PowerShell
- Clique com o botão direito no arquivo .ps1
- Selecione "Executar com PowerShell"
- Se aparecer aviso, clique em "Mais informações" e "Executar assim mesmo"

#### Portas já em uso
- Feche outros programas que possam estar usando as portas 3000 ou 5000
- Ou reinicie seu computador para liberar as portas

### Dicas Adicionais

- Use `Ctrl+C` no terminal para parar os servidores
- O navegador pode ser atualizado com `F5` após alterações no código
- Use as Ferramentas de Desenvolvedor do navegador para inspecionar requisições
- Para desenvolvimento avançado, considere usar `npm run build` para criar a versão de produção

## 📊 API REST

O sistema expõe uma API REST para comunicação entre frontend e backend:

### Endpoints Principais

- `GET /api/transacoes` - Lista todas as transações
- `POST /api/transacoes` - Cria uma nova transação
- `PUT /api/transacoes/<id>` - Atualiza uma transação existente
- `DELETE /api/transacoes/<id>` - Exclui uma transação

### Formato de Dados

```json
{
  "id": "uuid",
  "descricao": "Descrição da transação",
  "valor": 100.50,
  "tipo": "ganho|gasto",
  "categoria": "Comida|Transporte|Contas|Lazer|Outros",
  "data": "2023-10-28T12:00:00Z"
}
```

## 🎯 Critérios de Sucesso

- Usuários podem registrar uma nova transação em menos de 30 segundos
- Saldo total é atualizado e exibido em menos de 1 segundo após qualquer alteração
- Sistema suporta até 1000 transações sem degradação perceptível de performance
- 95% dos gastos são categorizados corretamente pelo sistema sem intervenção manual
- 90% dos usuários conseguem completar as operações básicas sem necessidade de ajuda

## 📝 Licença

MIT License - Sinta-se livre para usar, modificar e distribuir este projeto.

## 🤝 Contribuições

Contribuições são bem-vindas! Sinta-se à vontade para abrir issues para reportar bugs ou sugerir melhorias.