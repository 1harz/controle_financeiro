<!--
Sync Impact Report:
- Version change: 1.0.0 → 1.1.0 (MINOR: Mudança significativa na arquitetura e persistência)
- Modified principles: Todos os princípios foram atualizados para refletir arquitetura com backend
- Added sections: Funcionalidades de Edição e Exclusão
- Removed sections: Restrição de Implementação (não mais aplicável)
- Templates requiring updates: 
  ✅ .specify/templates/plan-template.md (precisa atualização para refletir backend)
  ✅ .specify/templates/tasks-template.md (precisa atualização para estrutura backend/frontend)
  ⚠️ .specify/templates/spec-template.md (pode precisar ajustes para CRUD)
  ⚠️ .specify/templates/checklist-template.md (no changes needed)
- Follow-up TODOs: Atualizar templates para refletir arquitetura backend/frontend
-->

# Gestor Financeiro Simples Constitution

## Core Principles

### Arquitetura Backend-Frontend
O sistema deve ter uma arquitetura dividida em backend (preferencialmente Python) e frontend. O backend será responsável pela lógica de negócio, persistência de dados e APIs REST. O frontend será responsável pela interface do usuário e interação com as APIs. Não há restrições quanto ao uso de bibliotecas e frameworks em nenhuma das camadas.

### Persistência Automática de Dados
A única fonte de verdade para os dados deve ser um arquivo de texto chamado data.txt, gerenciado pelo backend. O arquivo deve ser atualizado automaticamente sempre que um usuário salvar uma transação (criar, editar ou excluir). O frontend não deve manipular diretamente o arquivo de dados, apenas interagir com as APIs do backend.

### Lógica de Negócio Completa
O sistema deve suportar apenas dois tipos de lançamento: Ganhos (valores positivos) e Gastos (valores negativos). Deve implementar categorização automática para gastos baseada em mapa de palavras-chave predefinidas. Se nenhuma palavra-chave for encontrada na descrição, deve atribuir uma categoria padrão. O sistema deve permitir operações completas de CRUD: Criar, Ler, Atualizar e Deletar transações.

### Interface Responsiva e Funcional
A interface deve ser limpa, intuitiva e responsiva, focada na rápida inserção e edição de dados. Deve exibir no mínimo um saldo atual, uma lista/tabela de transações recentes com opções de edição e exclusão, e formulários para adicionar ganhos e gastos. A interface deve ser atualizada automaticamente após qualquer operação.

### Integração Backend-Frontend
O backend deve expor APIs REST para todas as operações CRUD. O frontend deve consumir essas APIs de forma assíncrona, atualizando a interface dinamicamente sem recarregar a página. Todas as operações devem fornecer feedback visual claro ao usuário sobre o sucesso ou falha das operações.

## Restrições Técnicas

O backend deve ser implementado preferencialmente em Python, sem restrições quanto ao uso de frameworks (Flask, Django, FastAPI, etc.). O frontend pode usar qualquer framework ou biblioteca JavaScript (React, Vue, Angular, jQuery, etc.). O arquivo data.txt deve ser gerenciado exclusivamente pelo backend, sem acesso direto do frontend.

## Funcionalidades de Edição e Exclusão

O sistema deve permitir que usuários editem qualquer transação existente (ganhos ou gastos), modificando descrição, valor e categoria. Também deve permitir a exclusão de transações, com confirmação visual antes da operação. Todas as operações de edição e exclusão devem atualizar automaticamente o saldo atual e a lista de transações exibida.

## Padrões de Desenvolvimento

Todo o desenvolvimento deve seguir princípios de código limpo, boas práticas de API e design responsivo. O código deve ser bem organizado, documentado e testável. Qualquer alteração na arquitetura ou nos princípios definidos nesta constituição deve ser discutida e aprovada antes da implementação.

## Governance

Esta constituição prevalece sobre todas as outras práticas de desenvolvimento. Emendas requerem documentação, aprovação e plano de migração. Todas as pull requests e revisões devem verificar a conformidade com estes princípios. Qualquer complexidade deve ser justificada.

**Version**: 1.1.0 | **Ratified**: 2025-10-28 | **Last Amended**: 2025-10-28
