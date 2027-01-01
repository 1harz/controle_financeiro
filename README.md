# Financeiro

Controle financeiro pessoal pelo WhatsApp, com painel web. Backend em Rust (Axum + SQLite) e frontend em React; tudo sai em um único binário que serve a API e o site.

## Como funciona

```
WhatsApp → Meta → maxfrio (webhook) ─┬─ mensagem de dinheiro → financeiro → resposta
                                     └─ o resto → agenda da MaxFrio
```

O número do WhatsApp é o mesmo da MaxFrio. O maxfrio confere a assinatura da Meta, oferece ao financeiro as mensagens dos números em `FINANCE_PHONES` e envia a resposta. O financeiro não precisa do token da Meta.

A IA (Gemini) só transforma texto em dados; quem soma é o banco. Se nenhuma categoria servir, ela cria uma nova e passa a reaproveitá-la. Mensagens no formato curto (`20 reais pastel saída`) nem passam por ela. Se o Gemini estiver fora do ar, regras locais atendem o básico.

| Mensagem | O que acontece |
|---|---|
| `20 reais pastel saída` | Saída na fonte padrão |
| `300 reais maxfrio entrada` | Entrada na fonte MaxFrio |
| `600 tênis em 3x no crédito` | 3 parcelas mensais de R$ 200 |
| `internet 100 todo mês dia 10` | Conta fixa, lançada sozinha todo mês |
| `quanto gastei com comida esse mês?` | Total, separado por fonte |
| `na verdade foi 25` / `desfazer` | Corrige ou apaga o último lançamento |
| `o da vps foi no pix` / `os 2 de ontem foram no débito` / `apaga o do pastel` | Corrige ou apaga os citados, entre os 15 mais recentes |

O dono vê e altera tudo. Convidados só consultam as fontes liberadas em **Ajustes → Pessoas**, no site e no WhatsApp.

## Rodar localmente

Precisa de Rust e Node 22+.

```sh
cd frontend && npm install && npm run build
cd ../backend && cp .env.example .env   # defina ADMIN_PASSWORD
cargo run
```

Abra http://localhost:8080. Para mexer no site com recarga automática, deixe o backend rodando e use `npm run dev` em `frontend/`.

Testes: `cargo test` em `backend/`.

## Publicar no Easypanel

O GitHub Actions compila a imagem, para não pesar na VPS, e publica em `ghcr.io/1harz/controle_financeiro:latest`.

1. Crie um serviço **App** com essa imagem e porta `8080`.
2. Monte um volume em `/data`. Sem ele, os dados somem a cada deploy.
3. Preencha as variáveis de [backend/.env.example](backend/.env.example), exceto `PORT`, `DATABASE_PATH` e `STATIC_DIR`, que já vêm na imagem.
4. No serviço do maxfrio, defina:

| Variável | Valor |
|---|---|
| `WHATSAPP_APP_SECRET` | App Secret do app da Meta |
| `FINANCE_URL` | Endereço interno do financeiro, como `http://projeto_financeiro:8080` |
| `FINANCE_TOKEN` | O mesmo valor de `INTERNAL_TOKEN` |
| `FINANCE_PHONES` | Números do dono e dos convidados, separados por vírgula |

Para o deploy automático, salve a URL de deploy do serviço no segredo `EASYPANEL_DEPLOY_URL` do repositório.

## Backup

Uma cópia diária do banco fica em `/data/backups`, com as 7 mais recentes. Elas estão na mesma VPS: baixe uma de vez em quando.
