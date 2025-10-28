# Data Model: Gestor Financeiro Pessoal

**Date**: 2025-10-28  
**Feature**: Gestor Financeiro Pessoal  
**Phase**: 1 - Design & Contracts

## Entidades

### Transação

Representa uma entrada financeira no sistema.

**Atributos**:
- `id` (string, UUID): Identificador único da transação
- `descricao` (string, obrigatório): Descrição da transação informada pelo usuário
- `valor` (number, obrigatório): Valor da transação (positivo para ganhos, negativo para gastos)
- `tipo` (string, obrigatório): Tipo da transação ("ganho" ou "gasto")
- `categoria` (string, opcional): Categoria atribuída automaticamente para gastos
- `data` (string, ISO 8601): Data e hora de criação da transação

**Regras de Validação**:
- `descricao` não pode ser vazia e deve ter no máximo 200 caracteres
- `valor` deve ser um número válido, diferente de zero
- `tipo` deve ser exatamente "ganho" ou "gasto"
- `categoria` é obrigatória apenas para transações do tipo "gasto"

### Categoria

Representa a classificação de gastos para organização.

**Valores Predefinidos**:
- "Comida": Para despesas com alimentação, restaurantes, lanches
- "Transporte": Para despesas com transporte público, combustível, aplicativos de transporte
- "Contas": Para despesas com contas fixas (água, luz, internet, aluguel)
- "Lazer": Para despesas com entretenimento, cinema, jogos, viagens
- "Outros": Categoria padrão para gastos não reconhecidos

**Regras de Categorização**:
- Apenas transações do tipo "gasto" recebem categoria
- A categorização é automática baseada em palavras-chave na descrição
- Se nenhuma palavra-chave for encontrada, atribui "Outros"

### Saldo

Representa o valor total calculado dinamicamente.

**Cálculo**:
- Soma de todos os valores de transações do tipo "ganho"
- Menos a soma dos valores absolutos das transações do tipo "gasto"

## Relacionamentos

- Uma `Transação` pertence a exatamente um `tipo` ("ganho" ou "gasto")
- Uma `Transação` pode ter zero ou uma `Categoria` (apenas para gastos)
- O `Saldo` é calculado dinamicamente a partir de todas as `Transações`

## Estado das Transações

### Ciclo de Vida

1. **Criação**: Transação é criada com dados básicos (descrição, valor, tipo)
2. **Processamento**: Sistema atribui ID único, data atual e categoria (se gasto)
3. **Persistência**: Transação é salva no arquivo data.txt
4. **Atualização**: Transação pode ser modificada (descrição, valor)
5. **Exclusão**: Transação pode ser removida do sistema

### Transições de Estado

```
[Novo] -> [Salvo] -> [Atualizado] -> [Excluído]
   |         |           |            |
   v         v           v            v
Criar    Persistir   Modificar    Remover
```

## Estrutura de Dados

### Formato do Arquivo (data.txt)

```json
[
  {
    "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "descricao": "Salário mensal",
    "valor": 5000,
    "tipo": "ganho",
    "data": "2025-10-28T10:30:00.000Z"
  },
  {
    "id": "b2c3d4e5-f6a7-8901-bcde-f23456789012",
    "descricao": "Almoço no restaurante",
    "valor": -45,
    "tipo": "gasto",
    "categoria": "Comida",
    "data": "2025-10-28T12:45:00.000Z"
  },
  {
    "id": "c3d4e5f6-a7b8-9012-cdef-345678901234",
    "descricao": "Uber para casa",
    "valor": -25,
    "tipo": "gasto",
    "categoria": "Transporte",
    "data": "2025-10-28T18:20:00.000Z"
  }
]
```

## Mapeamento de Palavras-chave para Categorias

### Comida
- "lanche", "lanchar"
- "restaurante", "restaurante"
- "comida", "alimentação"
- "almoço", "jantar", "café"
- "mercado", "supermercado"
- "pizza", "hambúrguer"

### Transporte
- "uber", "99", "taxi"
- "ônibus", "busão"
- "metrô", "trem"
- "gasolina", "combustível"
- "estacionamento"
- "pedágio"

### Contas
- "aluguel"
- "luz", "energia"
- "água"
- "internet", "wifi"
- "telefone", "celular"
- "condomínio"
- "iptu", "ipva"

### Lazer
- "cinema", "filme"
- "jogo", "games"
- "viagem", "viajar"
- "show", "concerto"
- "teatro"
- "parque"
- "shopping"

## Validações de Negócio

### Regras de Validação

1. **Valor**: Não pode ser zero ou nulo
2. **Descrição**: Obrigatória, máximo 200 caracteres
3. **Tipo**: Deve ser "ganho" ou "gasto"
4. **Categoria**: Obrigatória apenas para gastos
5. **ID**: Gerado automaticamente, deve ser único

### Tratamento de Erros

- Valores inválidos: Retornar erro 400 (Bad Request)
- Descrição vazia: Retornar erro 400 (Bad Request)
- Tipo inválido: Retornar erro 400 (Bad Request)
- ID não encontrado: Retornar erro 404 (Not Found)

## Operações CRUD

### Create (POST)
- Gera ID único (UUID)
- Define data atual
- Aplica categorização automática para gastos
- Valida todos os campos obrigatórios

### Read (GET)
- Retorna lista completa de transações
- Calcula saldo dinamicamente
- Mantém ordem cronológica inversa (mais recentes primeiro)

### Update (PUT)
- Localiza transação por ID
- Atualiza apenas campos permitidos
- Recalcula categoria se descrição alterada
- Mantém ID e data de criação originais

### Delete (DELETE)
- Localiza transação por ID
- Remove da lista
- Atualiza arquivo data.txt

## Considerações de Performance

- Manter lista em memória durante execução do servidor
- Sincronizar com arquivo apenas após modificações
- Limitar a 1000 transações para manter performance
- Implementar paginação se necessário no futuro