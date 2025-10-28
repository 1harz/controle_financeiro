---

description: "Task list for feature implementation"
---

# Tasks: Gestor Financeiro Pessoal

**Input**: Design documents from `/specs/001-gestor-financeiro/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: The examples below include test tasks. Tests are OPTIONAL - only include them if explicitly requested in the feature specification.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Gestor Financeiro Simples**: Backend em Python e Frontend em JavaScript
  - Backend: `backend/` (Python, APIs REST, gerenciamento de data.txt)
  - Frontend: `frontend/` (HTML, CSS, JavaScript, consumo de APIs)
- Paths shown below assume backend/frontend structure as defined in plan.md

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create project structure per implementation plan
- [ ] T002 Initialize Python backend with Flask dependencies
- [ ] T003 Initialize React frontend with dependencies
- [ ] T004 [P] Configure linting and formatting tools for backend
- [ ] T005 [P] Configure linting and formatting tools for frontend

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T006 Setup Python backend with Flask and CORS
- [ ] T007 [P] Create Transacao model in backend/models/transacao.py
- [ ] T008 [P] Implement data service for data.txt in backend/services/data_service.py
- [ ] T009 [P] Implement categoria service in backend/services/categoria_service.py
- [ ] T010 [P] Setup API routes structure in backend/app.py
- [ ] T011 Create basic React app structure in frontend/src/
- [ ] T012 [P] Create API client in frontend/src/services/api.js
- [ ] T013 [P] Setup basic components structure in frontend/src/components/

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Registro de Transações (Priority: P1) 🎯 MVP

**Goal**: Permitir que usuários registrem novas transações financeiras, distinguindo rendas e despesas

**Independent Test**: Usuários podem criar transações e verificar se são armazenadas corretamente no arquivo data.txt

### Implementation for User Story 1

- [ ] T014 [P] [US1] Implement POST /api/transacoes endpoint in backend/app.py
- [ ] T015 [US1] Implement transaction creation logic in backend/services/data_service.py
- [ ] T016 [US1] Implement automatic categorization in backend/services/categoria_service.py
- [ ] T017 [P] [US1] Create Formulario component in frontend/src/components/Formulario.js
- [ ] T018 [P] [US1] Implement API client for creating transactions in frontend/src/services/api.js
- [ ] T019 [US1] Implement form validation and submission in frontend/src/components/Formulario.js
- [ ] T020 [US1] Add error handling for transaction creation in backend and frontend
- [ ] T021 [US1] Initialize data.txt file if it doesn't exist in backend/services/data_service.py

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Visualização de Saldo e Transações (Priority: P1)

**Goal**: Exibir saldo total atualizado e lista completa de transações

**Independent Test**: Saldo é calculado corretamente (soma de ganhos menos soma de gastos) e todas as transações são exibidas

### Implementation for User Story 2

- [ ] T022 [P] [US2] Implement GET /api/transacoes endpoint in backend/app.py
- [ ] T023 [P] [US2] Implement GET /api/saldo endpoint in backend/app.py
- [ ] T024 [US2] Implement balance calculation logic in backend/services/data_service.py
- [ ] T025 [P] [US2] Create Saldo component in frontend/src/components/Saldo.js
- [ ] T026 [P] [US2] Create ListaTransacoes component in frontend/src/components/ListaTransacoes.js
- [ ] T027 [P] [US2] Implement API client for fetching transactions in frontend/src/services/api.js
- [ ] T028 [P] [US2] Implement API client for fetching balance in frontend/src/services/api.js
- [ ] T029 [US2] Implement transaction list display in frontend/src/components/ListaTransacoes.js
- [ ] T030 [US2] Implement balance display with visual indicators in frontend/src/components/Saldo.js
- [ ] T031 [US2] Integrate components in main App.js component

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - Edição e Exclusão de Transações (Priority: P2)

**Goal**: Permitir modificar ou remover transações existentes

**Independent Test**: Usuários podem editar ou excluir transações e verificar se as alterações são refletidas corretamente no saldo

### Implementation for User Story 3

- [ ] T032 [P] [US3] Implement PUT /api/transacoes/{id} endpoint in backend/app.py
- [ ] T033 [P] [US3] Implement DELETE /api/transacoes/{id} endpoint in backend/app.py
- [ ] T034 [US3] Implement transaction update logic in backend/services/data_service.py
- [ ] T035 [US3] Implement transaction deletion logic in backend/services/data_service.py
- [ ] T036 [P] [US3] Create ModalEdicao component in frontend/src/components/ModalEdicao.js
- [ ] T037 [P] [US3] Implement API client for updating transactions in frontend/src/services/api.js
- [ ] T038 [P] [US3] Implement API client for deleting transactions in frontend/src/services/api.js
- [ ] T039 [US3] Add edit buttons to transaction list in frontend/src/components/ListaTransacoes.js
- [ ] T040 [US3] Add delete buttons to transaction list in frontend/src/components/ListaTransacoes.js
- [ ] T041 [US3] Implement edit modal functionality in frontend/src/components/ModalEdicao.js
- [ ] T042 [US3] Implement delete confirmation dialog in frontend/src/components/ListaTransacoes.js
- [ ] T043 [US3] Update balance and list after edit/delete operations

**Checkpoint**: All user stories should now be independently functional

---

## Phase 6: User Story 4 - Categorização Automática de Gastos (Priority: P2)

**Goal**: Analisar automaticamente descrições dos gastos e atribuir categorias relevantes

**Independent Test**: Gastos com descrições variadas são categorizados corretamente

### Implementation for User Story 4

- [ ] T044 [P] [US4] Enhance keyword mapping in backend/services/categoria_service.py
- [ ] T045 [US4] Implement keyword-based categorization algorithm in backend/services/categoria_service.py
- [ ] T046 [US4] Add category display for expenses in frontend/src/components/ListaTransacoes.js
- [ ] T047 [US4] Add category display in edit modal in frontend/src/components/ModalEdicao.js
- [ ] T048 [US4] Test categorization with various expense descriptions

**Checkpoint**: All user stories should now be independently functional

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T049 [P] Add responsive design for mobile devices
- [ ] T050 [P] Add loading states for API operations
- [ ] T051 [P] Add error notifications for failed operations
- [ ] T052 [P] Add success notifications for completed operations
- [ ] T053 Implement input validation for monetary values
- [ ] T054 Implement input validation for description length
- [ ] T055 Add sorting options to transaction list
- [ ] T056 Add filtering options by category or type
- [ ] T057 Optimize performance for large transaction lists
- [ ] T058 Add accessibility features (ARIA labels, keyboard navigation)
- [ ] T059 Update documentation in README.md
- [ ] T060 Run quickstart.md validation

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3 → P4)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P1)**: Can start after Foundational (Phase 2) - May integrate with US1 but should be independently testable
- **User Story 3 (P2)**: Can start after Foundational (Phase 2) - Depends on US1 and US2 for full functionality
- **User Story 4 (P2)**: Can start after Foundational (Phase 2) - Enhances US1, US2, and US3

### Within Each User Story

- Models before services
- Services before endpoints
- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- Once Foundational phase completes, all user stories can start in parallel (if team capacity allows)
- All models for a user story marked [P] can run in parallel
- Different user stories can be worked on in parallel by different team members

---

## Parallel Example: User Story 1

```bash
# Launch all models for User Story 1 together:
Task: "Create Transacao model in backend/models/transacao.py"
Task: "Implement data service for data.txt in backend/services/data_service.py"
Task: "Implement categoria service in backend/services/categoria_service.py"

# Launch all frontend components for User Story 1 together:
Task: "Create Formulario component in frontend/src/components/Formulario.js"
Task: "Implement API client for creating transactions in frontend/src/services/api.js"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Add User Story 4 → Test independently → Deploy/Demo
6. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1
   - Developer B: User Story 2
   - Developer C: User Story 3
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence