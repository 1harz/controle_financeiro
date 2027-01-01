//! Porta de entrada das mensagens que o maxfrio repassa. A resposta volta como texto e
//! quem envia pela API da Meta é o próprio maxfrio, que já tem o token.

use axum::{Json, extract::State, http::HeaderMap};
use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::{
    App, Shared,
    ai::{self, Item, Question, Reading},
    api,
    auth::{self, User},
    dates, db,
    error::{AppError, AppResult},
    finance::{self, Category, Entry, Filter, Source},
    rules,
    text::{self, brl},
};

const MAX_LISTED: i64 = 12;
/// Lançamentos que a IA enxerga para corrigir ou apagar.
const MAX_RECENT: usize = 15;
/// Acima disso, apagar só pelo site: evita que uma frase mal interpretada leve tudo.
const MAX_DELETED: usize = 5;
/// A Meta guarda por até 7 dias o que não conseguiu entregar. Responder tão tarde confunde, e a pessoa
/// pode já ter mandado de novo.
const MAX_DELAY_SECONDS: i64 = 10 * 60;
/// Trava para a IA não encher o sistema de categorias.
const MAX_CATEGORIES: usize = 40;

#[derive(Deserialize)]
pub struct Incoming {
    id: String,
    from: String,
    text: String,
    /// Quando a pessoa enviou, em segundos (Unix).
    #[serde(default)]
    sent_at: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Outcome {
    /// Falso quando a mensagem não é do financeiro e o maxfrio deve seguir o fluxo dele.
    pub handled: bool,
    pub reply: Option<String>,
}

fn authorized(app: &App, headers: &HeaderMap) -> bool {
    let expected = app.cfg.internal_token.as_bytes();
    let given = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default();
    !expected.is_empty() && bool::from(expected.ct_eq(given.as_bytes()))
}

pub async fn receive(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(message): Json<Incoming>,
) -> AppResult<Json<Outcome>> {
    if !authorized(&app, &headers) {
        return Err(AppError::Unauthorized);
    }
    Ok(Json(process(&app, &message).await?))
}

struct Context {
    user: User,
    owner_name: String,
    /// Nomes de quem usa o sistema, para a IA não tratar ninguém por parentesco.
    people: Vec<String>,
    sources: Vec<Source>,
    categories: Vec<Category>,
    history: Vec<(String, String)>,
    /// Do mais novo ao mais antigo. A IA os cita pelo número, que começa em 1.
    purchases: Vec<Purchase>,
}

/// Uma compra registrada: um lançamento, todas as parcelas dele ou uma conta fixa recém-criada.
#[derive(Clone)]
struct Purchase {
    ids: Vec<i64>,
    entry: Entry,
    batch: String,
    origin: String,
    monthly: bool,
    created_at: i64,
}

async fn process(app: &App, message: &Incoming) -> AppResult<Outcome> {
    let text = message.text.trim();
    let ignored = Outcome { handled: false, reply: None };
    let mut context = {
        let conn = app.db();
        let Some(user) = find_by_phone(&conn, &message.from)? else { return Ok(ignored) };
        let owner_name: String =
            conn.query_row("SELECT name FROM users WHERE role = 'owner' ORDER BY id LIMIT 1", [], |r| r.get(0))?;
        let sources: Vec<Source> =
            finance::sources(&conn, &user.scope)?.into_iter().filter(|s| !s.archived).collect();
        if !user.owner && !rules::viewer_question(text, &owner_name, &sources) {
            return Ok(ignored);
        }
        if message.sent_at.is_some_and(|sent| chrono::Utc::now().timestamp() - sent > MAX_DELAY_SECONDS) {
            tracing::info!("mensagem do WhatsApp ignorada: chegou com mais de 10 minutos de atraso");
            return Ok(Outcome { handled: true, reply: None });
        }
        // A Meta reenvia o webhook quando a resposta demora: a mesma mensagem só conta uma vez.
        let fresh = conn.execute(
            "INSERT OR IGNORE INTO wa_messages (id, user_id, text) VALUES (?1, ?2, ?3)",
            params![message.id, user.id, text.chars().take(1000).collect::<String>()],
        )?;
        if fresh == 0 {
            return Ok(Outcome { handled: true, reply: None });
        }
        Context {
            history: recent(&conn, user.id, &message.id)?,
            purchases: if user.owner { purchases(&conn)? } else { Vec::new() },
            categories: finance::categories(&conn)?,
            people: conn
                .prepare_cached("SELECT name FROM users ORDER BY id")?
                .query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?,
            user,
            owner_name,
            sources,
        }
    };

    let reply = match answer(app, &mut context, &message.id, text).await {
        Ok(reply) => reply,
        Err(AppError::BadRequest(reason)) => format!("⚠️ {reason}"),
        Err(error) => {
            tracing::error!("falha ao responder no WhatsApp: {error:?}");
            "⚠️ Não consegui concluir agora. Nada foi salvo; tente de novo.".into()
        }
    };
    app.db().execute("UPDATE wa_messages SET reply = ?2 WHERE id = ?1", params![message.id, reply])?;
    Ok(Outcome { handled: true, reply: Some(reply) })
}

fn find_by_phone(conn: &Connection, phone: &str) -> AppResult<Option<User>> {
    let key = text::phone_key(phone);
    if key.len() < 10 {
        return Ok(None);
    }
    let users: Vec<(i64, String)> = conn
        .prepare_cached("SELECT id, phone FROM users WHERE phone <> ''")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    users
        .into_iter()
        .find(|(_, saved)| text::phone_key(saved) == key)
        .map(|(id, _)| auth::load_user(conn, id))
        .transpose()
}

/// Últimas trocas dos 15 minutos anteriores, para entender "na verdade foi 25".
fn recent(conn: &Connection, user: i64, current: &str) -> AppResult<Vec<(String, String)>> {
    let mut rows: Vec<(String, String)> = conn
        .prepare_cached(
            "SELECT text, reply FROM wa_messages
             WHERE user_id = ?1 AND id <> ?2 AND reply IS NOT NULL AND created_at > unixepoch() - 900
             ORDER BY created_at DESC, rowid DESC LIMIT 3",
        )?
        .query_map(params![user, current], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    rows.reverse();
    Ok(rows)
}

fn purchases(conn: &Connection) -> AppResult<Vec<Purchase>> {
    // As parcelas têm ids seguidos, então a janela de ids evita ler a tabela inteira.
    let mut list: Vec<Purchase> = conn
        .prepare_cached(
            "SELECT group_concat(id), source_id, category_id, kind, sum(amount_cents), description, min(date), payment,
                    count(*), batch, origin, created_at
             FROM transactions WHERE id > (SELECT coalesce(max(id), 0) FROM transactions) - 1500
             GROUP BY CASE WHEN installment_total IS NULL THEN id
                      ELSE batch || '|' || description || '|' || kind || '|' || source_id || '|' || installment_total END
             ORDER BY created_at DESC, min(id) DESC LIMIT ?1",
        )?
        .query_map([MAX_RECENT as i64], |r| {
            Ok(Purchase {
                ids: r.get::<_, String>(0)?.split(',').filter_map(|id| id.parse().ok()).collect(),
                entry: Entry {
                    source_id: r.get(1)?,
                    category_id: r.get(2)?,
                    kind: r.get(3)?,
                    amount_cents: r.get(4)?,
                    description: r.get(5)?,
                    date: r.get(6)?,
                    payment: r.get(7)?,
                    installments: Some(r.get(8)?),
                },
                batch: r.get(9)?,
                origin: r.get(10)?,
                monthly: false,
                created_at: r.get(11)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let monthly: Vec<Purchase> = conn
        .prepare_cached(
            "SELECT r.id, r.source_id, r.category_id, r.kind, r.amount_cents, r.description, r.next_date, r.payment,
                    r.batch, m.created_at
             FROM recurring r JOIN wa_messages m ON m.id = r.batch WHERE m.created_at > unixepoch() - 86400",
        )?
        .query_map([], |r| {
            Ok(Purchase {
                ids: vec![r.get(0)?],
                entry: Entry {
                    source_id: r.get(1)?,
                    category_id: r.get(2)?,
                    kind: r.get(3)?,
                    amount_cents: r.get(4)?,
                    description: r.get(5)?,
                    date: r.get(6)?,
                    payment: r.get(7)?,
                    installments: None,
                },
                batch: r.get(8)?,
                origin: "whatsapp".into(),
                monthly: true,
                created_at: r.get(9)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    list.extend(monthly);
    // A ordenação é estável: no empate, mantém a ordem do banco.
    list.sort_by_key(|p| std::cmp::Reverse(p.created_at));
    list.truncate(MAX_RECENT);
    Ok(list)
}

/// A lista de recentes como a IA a recebe.
fn numbered(ctx: &Context) -> String {
    let last = ctx.purchases.iter().find(|p| p.origin == "whatsapp").map(|p| p.batch.as_str());
    let mut text = String::new();
    for (i, purchase) in ctx.purchases.iter().enumerate() {
        let entry = &purchase.entry;
        let mut line = format!(
            "{}. {} de {}: {} | data {} | {} | {}",
            i + 1,
            if entry.kind == "in" { "entrada" } else { "saída" },
            brl(entry.amount_cents),
            entry.description.split_whitespace().collect::<Vec<_>>().join(" "),
            entry.date,
            source_name(ctx, entry.source_id),
            category_name(ctx, entry.category_id),
        );
        if !entry.payment.is_empty() {
            line.push_str(&format!(" | {}", finance::payment_label(&entry.payment)));
        }
        if let Some(count) = entry.installments.filter(|n| *n > 1) {
            line.push_str(&format!(" | {count} parcelas"));
        }
        if purchase.monthly {
            line.push_str(" | conta fixa");
        }
        if last == Some(purchase.batch.as_str()) {
            line.push_str(" | última mensagem");
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

async fn answer(app: &App, ctx: &mut Context, id: &str, message: &str) -> AppResult<String> {
    if message.chars().count() > 1000 {
        return Ok("A mensagem ficou longa demais. Mande em partes menores.".into());
    }
    let command = rules::command(message)
        .map(|intent| Reading { intencao: intent.into(), ..Default::default() })
        .or_else(|| rules::fast(message, &ctx.sources, &ctx.categories));
    let people = format!("Quem escreve: {}. Pessoas do sistema: {}.", ctx.user.name, ctx.people.join(", "));
    let reading = match command {
        Some(reading) => Some(reading),
        None => match ai::read(app, message, &ctx.history, &people, &numbered(ctx), &ctx.sources, &ctx.categories).await {
            Some(reading) => Some(reading),
            None => rules::fallback(message, &ctx.sources, &ctx.categories),
        },
    };
    let Some(reading) = reading else {
        return Ok("A IA não respondeu e nada foi salvo. Tente de novo em instantes ou use o formato *20 reais pastel saída*, que funciona sem ela.".into());
    };

    if !ctx.user.owner && matches!(reading.intencao.as_str(), "registrar" | "corrigir" | "desfazer") {
        return Ok(format!("Aqui você consulta os valores. Quem registra é {}.", ctx.owner_name));
    }
    let conn = app.db();
    match reading.intencao.as_str() {
        "registrar" => {
            let mut items = reading.lancamentos;
            items.iter_mut().for_each(|item| fix_date(item, message));
            register(&conn, ctx, id, &mut items)
        }
        "corrigir" => {
            let mut items = reading.correcoes;
            items.iter_mut().for_each(|item| fix_date(item, message));
            correct(&conn, ctx, &items, &app.cfg.app_url)
        }
        "desfazer" if reading.apagar.is_empty() => undo(&conn, ctx),
        "desfazer" => delete(&conn, ctx, &reading.apagar, &reading.citado),
        "consultar" => {
            let question = reading.consulta.unwrap_or_default();
            let mut reply = query(&conn, ctx, &question)?;
            if !ctx.user.owner || matches!(question.metrica.as_str(), "lista" | "resumo" | "por_categoria") {
                reply.push_str(&format!("\n\n🔗 Detalhes: {}", app.cfg.app_url));
            }
            Ok(reply)
        }
        "link" => Ok(format!("🔗 {}", app.cfg.app_url)),
        "conversa" => Ok(reading
            .resposta
            .filter(|r| !r.trim().is_empty())
            .map(|r| r.chars().take(600).collect())
            .unwrap_or_else(|| help(ctx))),
        _ => Ok(help(ctx)),
    }
}

fn help(ctx: &Context) -> String {
    let source = ctx.sources.iter().find(|s| !s.is_default).map_or("fonte", |s| s.name.as_str());
    if !ctx.user.owner {
        return format!("Pergunte, por exemplo:\n• quanto tem da {source}\n• quais os gastos da {source}");
    }
    format!(
        "*Registrar*\n• 20 reais pastel saída\n• 300 reais {source} entrada\n• 600 tênis em 3x no crédito\n• internet 100 todo mês dia 10\n\n\
         *Perguntar*\n• quanto gastei com comida esse mês?\n• quanto tem da {source}?\n• quais contas vencem?\n\n\
         *Arrumar*\n• na verdade foi 25\n• o do tênis foi no pix\n• apaga o do pastel\n• desfazer"
    )
}

fn find_source<'a>(ctx: &'a Context, name: Option<&str>) -> Option<&'a Source> {
    let name = text::normalize(name?);
    ctx.sources.iter().find(|s| text::normalize(&s.name) == name)
}

fn find_category<'a>(ctx: &'a Context, name: Option<&str>, kind: Option<&str>) -> Option<&'a Category> {
    let name = text::normalize(name?);
    ctx.categories.iter().find(|c| text::normalize(&c.name) == name && kind.is_none_or(|k| c.kind == k))
}

fn source_name(ctx: &Context, id: i64) -> &str {
    ctx.sources.iter().find(|s| s.id == id).map_or("?", |s| &s.name)
}

fn category_name(ctx: &Context, id: i64) -> &str {
    ctx.categories.iter().find(|c| c.id == id).map_or("?", |c| &c.name)
}

fn cents(value: f64) -> i64 {
    // A conversão satura e NaN vira 0, que a validação recusa.
    (value * 100.0).round() as i64
}

/// Cria a categoria sugerida pela IA quando nenhuma existente serve e a deixa pronta para uso em `ctx`.
/// Devolve o nome só quando criou.
fn ensure_category(conn: &Connection, ctx: &mut Context, item: &mut Item, kind: &str) -> AppResult<Option<String>> {
    let known = item.categoria.as_deref().is_some_and(|name| {
        text::normalize(name) != "outros" && find_category(ctx, Some(name), Some(kind)).is_some()
    });
    let Some(name) = item.categoria_nova.take().filter(|_| !known) else { return Ok(None) };
    let name = text::capitalize(&name.split_whitespace().collect::<Vec<_>>().join(" "));
    if let Some(existing) = find_category(ctx, Some(&name), Some(kind)) {
        item.categoria = Some(existing.name.clone());
        return Ok(None);
    }
    let sensible = (3..=30).contains(&name.chars().count())
        && name.split(' ').count() <= 3
        && name.chars().all(|c| c.is_alphabetic() || " -&".contains(c))
        && find_source(ctx, Some(&name)).is_none()
        && !matches!(text::normalize(&name).as_str(), "outro" | "nenhuma" | "nova" | "todas");
    if !sensible || ctx.categories.iter().filter(|c| c.kind == kind).count() >= MAX_CATEGORIES {
        return Ok(None);
    }
    let icon = item.icone_novo.as_deref().filter(|i| ai::ICONS.contains(i)).unwrap_or("tag").to_string();
    conn.execute("INSERT INTO categories (name, kind, icon) VALUES (?1, ?2, ?3)", params![name, kind, icon])?;
    ctx.categories.push(Category { id: conn.last_insert_rowid(), name: name.clone(), kind: kind.into(), icon });
    item.categoria = Some(name.clone());
    Ok(Some(name))
}

fn created_note(created: &[String]) -> String {
    match created {
        [] => String::new(),
        [one] => format!("\n🆕 Criei a categoria *{one}*"),
        many => format!("\n🆕 Criei as categorias *{}*", many.join("*, *")),
    }
}

/// Campos de `base` trocados pelos que vieram na mensagem.
fn merge(ctx: &Context, item: &Item, base: Entry) -> AppResult<Entry> {
    let kind = match item.tipo.as_deref() {
        Some("entrada") => "in".to_string(),
        Some("saida") => "out".to_string(),
        _ => base.kind,
    };
    let category = find_category(ctx, item.categoria.as_deref(), Some(&kind))
        .map(|c| c.id)
        .or_else(|| ctx.categories.iter().find(|c| c.id == base.category_id && c.kind == kind).map(|c| c.id))
        .or_else(|| find_category(ctx, Some("Outros"), Some(&kind)).map(|c| c.id))
        .ok_or(AppError::NotFound)?;
    let given = |value: &Option<String>| value.clone().filter(|v| !v.trim().is_empty());
    Ok(Entry {
        source_id: find_source(ctx, item.fonte.as_deref()).map_or(base.source_id, |s| s.id),
        category_id: category,
        amount_cents: item.valor.map_or(base.amount_cents, cents),
        description: given(&item.descricao).map_or(base.description, |d| text::capitalize(d.trim()).chars().take(200).collect()),
        date: given(&item.data).unwrap_or(base.date),
        payment: given(&item.pagamento).unwrap_or(base.payment),
        installments: item.parcelas.or(base.installments),
        kind,
    })
}

/// A IA às vezes erra o ano. Sem ano escrito na mensagem, vale o mais próximo de hoje;
/// em conta mensal só o dia importa.
fn fix_date(item: &mut Item, message: &str) {
    let Some(date) = item.data.as_deref().and_then(dates::parse) else {
        item.data = None;
        return;
    };
    let today = dates::today();
    let has_year = text::words(message).iter().any(|w| w.len() == 4 && w.starts_with("20") && w.parse::<u32>().is_ok());
    let fixed = if item.mensal == Some(true) {
        let day = rules::day_of_month(message).unwrap_or(chrono::Datelike::day(&date));
        dates::next_day(day, today)
    } else if has_year {
        date
    } else {
        dates::nearest_year(date, today)
    };
    item.data = Some(dates::iso(fixed));
}

fn describe(ctx: &Context, entry: &Entry) -> String {
    let icon = if entry.kind == "in" { "🟢 +" } else { "🔴 -" };
    let mut line = format!("{icon}{} · *{}*", brl(entry.amount_cents), entry.description.trim());
    if let Some(count) = entry.installments.filter(|n| *n > 1) {
        line.push_str(&format!(" · {count}x"));
    }
    let date = dates::parse(&entry.date).map(dates::human).unwrap_or_default();
    line.push_str(&format!(
        "\n{} · {} · {date}",
        source_name(ctx, entry.source_id),
        category_name(ctx, entry.category_id)
    ));
    if !entry.payment.is_empty() {
        line.push_str(&format!(" · {}", finance::payment_label(&entry.payment)));
    }
    line
}

fn register(conn: &Connection, ctx: &mut Context, id: &str, items: &mut [Item]) -> AppResult<String> {
    if items.is_empty() || items.iter().any(|i| i.valor.is_none_or(|v| cents(v) <= 0)) {
        return Ok("Qual foi o valor? Mande tudo junto, por exemplo: *20 reais pastel saída*.".into());
    }
    if items.len() > 20 {
        return Ok("São muitos lançamentos de uma vez. Mande até 20 por mensagem.".into());
    }
    let default = ctx.sources.iter().find(|s| s.is_default).map(|s| s.id).ok_or(AppError::NotFound)?;
    let tx = conn.unchecked_transaction()?;
    let mut lines = Vec::new();
    let mut touched: Vec<(i64, i64, String)> = Vec::new();
    let mut created = Vec::new();
    for item in items.iter_mut() {
        let kind = if item.tipo.as_deref() == Some("entrada") { "in" } else { "out" };
        created.extend(ensure_category(&tx, ctx, item, kind)?);
        let entry = merge(
            ctx,
            item,
            Entry {
                source_id: default,
                category_id: 0,
                kind: "out".into(),
                amount_cents: 0,
                description: "Lançamento".into(),
                date: dates::iso(dates::today()),
                payment: String::new(),
                installments: None,
            },
        )?;
        let mut line = describe(ctx, &entry);
        if item.mensal == Some(true) {
            let entry = Entry { installments: None, ..entry.clone() };
            api::insert_recurring(&tx, &entry, Some(id))?;
            line.push_str(" · todo mês 🔁");
        } else {
            finance::insert(&tx, &entry, id, "whatsapp", ctx.user.id)?;
        }
        touched.push((entry.source_id, entry.category_id, entry.kind));
        lines.push(line);
    }
    tx.commit()?;
    db::run_recurring(conn, dates::today())?;

    let title = if items.len() == 1 { "✅ Anotado" } else { "✅ Anotados" };
    let mut reply = format!("{title}\n{}{}\n", lines.join("\n\n"), created_note(&created));
    reply.push_str(&balances(conn, ctx, touched.iter().map(|t| t.0))?);
    for budget in finance::budgets(conn, &ctx.user.scope, &dates::month_of(dates::today()))? {
        let hit = touched
            .iter()
            .any(|(s, c, k)| *s == budget.source_id && *c == budget.category_id && k == "out");
        let percent = budget.spent_cents * 100 / budget.limit_cents;
        if hit && percent >= 80 {
            reply.push_str(&format!(
                "\n⚠️ {}: {percent}% do limite de {}",
                category_name(ctx, budget.category_id),
                brl(budget.limit_cents)
            ));
        }
    }
    reply.push_str("\n\n_Errou? Responda *desfazer*._");
    Ok(reply)
}

fn balance(conn: &Connection, ctx: &Context, source: i64) -> AppResult<i64> {
    Ok(finance::sources(conn, &ctx.user.scope.narrow(Some(source))?)?.iter().map(|s| s.balance_cents).sum())
}

/// Uma linha de saldo para cada fonte, sem repetir.
fn balances(conn: &Connection, ctx: &Context, sources: impl Iterator<Item = i64>) -> AppResult<String> {
    let mut shown = Vec::new();
    let mut text = String::new();
    for source in sources {
        if !shown.contains(&source) {
            shown.push(source);
            text.push_str(&format!("\nSaldo {}: *{}*", source_name(ctx, source), brl(balance(conn, ctx, source)?)));
        }
    }
    Ok(text)
}

/// Último lote criado pelo WhatsApp nas últimas 24 horas.
fn last_batch(conn: &Connection, user: i64) -> AppResult<Option<String>> {
    Ok(conn
        .prepare_cached(
            "SELECT id FROM wa_messages m WHERE user_id = ?1 AND created_at > unixepoch() - 86400
               AND (EXISTS (SELECT 1 FROM transactions WHERE batch = m.id)
                 OR EXISTS (SELECT 1 FROM recurring WHERE batch = m.id))
             ORDER BY created_at DESC, rowid DESC LIMIT 1",
        )?
        .query_row([user], |r| r.get(0))
        .optional()?)
}

fn undo(conn: &Connection, ctx: &Context) -> AppResult<String> {
    let Some(batch) = last_batch(conn, ctx.user.id)? else {
        return Ok("Não há lançamento do WhatsApp nas últimas 24 horas para desfazer.".into());
    };
    let tx = conn.unchecked_transaction()?;
    let names: Vec<String> = tx
        .prepare(
            "SELECT DISTINCT description FROM transactions WHERE batch = ?1
             UNION SELECT description FROM recurring WHERE batch = ?1",
        )?
        .query_map([&batch], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    tx.execute(
        "DELETE FROM transactions WHERE batch = ?1 OR recurring_id IN (SELECT id FROM recurring WHERE batch = ?1)",
        [&batch],
    )?;
    tx.execute("DELETE FROM recurring WHERE batch = ?1", [&batch])?;
    tx.commit()?;
    Ok(format!("↩️ Desfeito: *{}*", names.join(", ")))
}

const WHICH: &str = "Não achei esse lançamento entre os mais recentes, então não mudei nada. Diga o nome dele, por exemplo: *o da gasolina foi no pix*. Os mais antigos dá para mudar no site.";

/// Compras citadas pela IA. `None` quando algum número não existe na lista.
fn pick(ctx: &Context, numbers: &[i64]) -> Option<Vec<Purchase>> {
    let found: Option<Vec<Purchase>> =
        numbers.iter().map(|n| ctx.purchases.get(usize::try_from(*n).ok()?.checked_sub(1)?).cloned()).collect();
    found.filter(|list| !list.is_empty())
}

/// Tira números repetidos, mantendo a ordem.
fn unique(numbers: impl Iterator<Item = i64>) -> Vec<i64> {
    numbers.fold(Vec::new(), |mut seen, n| {
        if !seen.contains(&n) {
            seen.push(n);
        }
        seen
    })
}

/// Confere se o nome citado aparece mesmo no lançamento: a IA às vezes escolhe outro quando não acha o pedido.
fn mentions(ctx: &Context, target: &Purchase, cited: &str) -> bool {
    let entry = &target.entry;
    let known = text::words(&format!(
        "{} {} {} {}",
        brl(entry.amount_cents),
        entry.description,
        category_name(ctx, entry.category_id),
        source_name(ctx, entry.source_id)
    ));
    // Só o começo da palavra, para "pasteis" combinar com "pastel".
    let start = |word: &str| word.chars().take(4).collect::<String>();
    let cited: Vec<String> = text::words(cited)
        .iter()
        .filter(|w| w.parse::<u32>().is_ok() || (w.chars().count() > 2 && *w != "reais"))
        .map(|w| start(w))
        .collect();
    cited.is_empty() || known.iter().any(|word| cited.contains(&start(word)))
}

fn delete(conn: &Connection, ctx: &Context, numbers: &[i64], cited: &str) -> AppResult<String> {
    let Some(targets) = pick(ctx, &unique(numbers.iter().copied())) else { return Ok(WHICH.into()) };
    if !targets.iter().all(|t| mentions(ctx, t, cited)) {
        return Ok(WHICH.into());
    }
    if targets.len() > MAX_DELETED {
        return Ok(format!("São {} lançamentos. Para não apagar por engano, aqui vão até {MAX_DELETED} por vez.", targets.len()));
    }
    let tx = conn.unchecked_transaction()?;
    for target in &targets {
        for id in &target.ids {
            if target.monthly {
                // Só entram na lista contas criadas há menos de 24 h: o que elas lançaram sai junto.
                tx.execute("DELETE FROM transactions WHERE recurring_id = ?1", [id])?;
                tx.execute("DELETE FROM recurring WHERE id = ?1", [id])?;
            } else {
                tx.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
            }
        }
    }
    tx.commit()?;
    let lines: Vec<String> = targets.iter().map(|t| describe(ctx, &t.entry)).collect();
    let balances = balances(conn, ctx, targets.iter().map(|t| t.entry.source_id))?;
    Ok(format!("🗑️ {}\n{}\n{balances}", if targets.len() == 1 { "Apagado" } else { "Apagados" }, lines.join("\n\n")))
}

fn save(conn: &Connection, ctx: &Context, target: &Purchase, entry: &Entry) -> AppResult<()> {
    let old = &target.entry;
    let reshaped = entry.installments != old.installments
        || (target.ids.len() > 1 && (entry.amount_cents != old.amount_cents || entry.date != old.date));
    if reshaped {
        for id in &target.ids {
            conn.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
        }
        finance::insert(conn, entry, &target.batch, &target.origin, ctx.user.id)?;
        return Ok(());
    }
    finance::validate(conn, entry)?;
    for id in &target.ids {
        // Em parcelas, valor e data são de cada uma e aqui não mudam.
        let changed = conn.execute(
            "UPDATE transactions SET source_id = ?2, category_id = ?3, kind = ?4, description = ?5, payment = ?6,
                    amount_cents = iif(?7, ?8, amount_cents), date = iif(?7, ?9, date) WHERE id = ?1",
            params![
                id,
                entry.source_id,
                entry.category_id,
                entry.kind,
                entry.description.trim(),
                entry.payment,
                target.ids.len() == 1,
                entry.amount_cents,
                entry.date
            ],
        )?;
        if changed == 0 {
            return Err(AppError::NotFound);
        }
    }
    Ok(())
}

fn correct(conn: &Connection, ctx: &mut Context, items: &[Item], site: &str) -> AppResult<String> {
    let numbers = unique(items.iter().map(|i| i.numero.unwrap_or(0)));
    let Some(targets) = pick(ctx, &numbers) else { return Ok(WHICH.into()) };
    if let Some(fixed) = targets.iter().find(|t| t.monthly) {
        return Ok(format!(
            "*{}* é uma conta fixa e não dá para corrigir por aqui. Mude em Contas fixas, no site: {site}",
            fixed.entry.description
        ));
    }
    let tx = conn.unchecked_transaction()?;
    let (mut lines, mut created, mut sources, mut changed) = (Vec::new(), Vec::new(), Vec::new(), false);
    for (number, target) in numbers.iter().zip(&targets) {
        let mut entry = target.entry.clone();
        for item in items.iter().filter(|i| i.numero == Some(*number)) {
            let mut item = item.clone();
            let kind = match item.tipo.as_deref() {
                Some("entrada") => "in".to_string(),
                Some("saida") => "out".to_string(),
                _ => entry.kind.clone(),
            };
            created.extend(ensure_category(&tx, ctx, &mut item, &kind)?);
            entry = merge(ctx, &item, entry)?;
        }
        if entry != target.entry {
            save(&tx, ctx, target, &entry)?;
            changed = true;
        }
        lines.push(describe(ctx, &entry));
        sources.push(entry.source_id);
    }
    tx.commit()?;
    let title = match (changed, lines.len()) {
        (false, _) => "👍 Já estava assim",
        (_, 1) => "✏️ Corrigido",
        _ => "✏️ Corrigidos",
    };
    Ok(format!(
        "{title}\n{}{}\n{}",
        lines.join("\n\n"),
        created_note(&created),
        balances(conn, ctx, sources.into_iter())?
    ))
}

const MONTHS: [&str; 12] = [
    "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro",
    "dezembro",
];

fn period_label(from: NaiveDate, to: NaiveDate) -> String {
    use chrono::Datelike;
    if dates::month_range(&dates::month_of(from)) == Some((from, to)) {
        format!("{} de {}", MONTHS[from.month0() as usize], from.year())
    } else if from == to {
        dates::human(from)
    } else {
        format!("{} a {}", from.format("%d/%m/%Y"), to.format("%d/%m/%Y"))
    }
}

fn query(conn: &Connection, ctx: &Context, question: &Question) -> AppResult<String> {
    let source = find_source(ctx, question.fonte.as_deref());
    let scope = ctx.user.scope.narrow(source.map(|s| s.id))?;
    let given = |value: &Option<String>| value.clone().filter(|v| !v.trim().is_empty());

    if question.metrica == "saldo" {
        let list: Vec<Source> = finance::sources(conn, &scope)?.into_iter().filter(|s| !s.archived).collect();
        if let [only] = list.as_slice() {
            return Ok(if ctx.user.owner {
                format!("💰 {}: *{}*", only.name, brl(only.balance_cents))
            } else {
                format!("💰 {} está com *{}* da {}.", ctx.owner_name, brl(only.balance_cents), only.name)
            });
        }
        let lines: Vec<String> = list.iter().map(|s| format!("{}: *{}*", s.name, brl(s.balance_cents))).collect();
        let total: i64 = list.iter().map(|s| s.balance_cents).sum();
        return Ok(format!("💰 *Saldo*\n{}\n\nTotal: *{}*", lines.join("\n"), brl(total)));
    }
    if question.metrica == "proximas" {
        let list = finance::upcoming(conn, &scope)?;
        if list.is_empty() {
            return Ok("Nada vence nos próximos 30 dias. 🎉".into());
        }
        let total: i64 = list.iter().filter(|u| u.kind == "out").map(|u| u.amount_cents).sum();
        let lines: Vec<String> = list
            .iter()
            .take(MAX_LISTED as usize)
            .map(|u| {
                let day = dates::parse(&u.date).map(|d| d.format("%d/%m").to_string()).unwrap_or_default();
                format!("{day} · {} · {}", u.description, brl(u.amount_cents))
            })
            .collect();
        return Ok(format!("📅 *Próximos 30 dias*\n{}\n\nA pagar: *{}*", lines.join("\n"), brl(total)));
    }
    if question.metrica == "limites" {
        let list = finance::budgets(conn, &scope, &dates::month_of(dates::today()))?;
        if list.is_empty() {
            return Ok("Você ainda não definiu limites. Dá para criar no site.".into());
        }
        let lines: Vec<String> = list
            .iter()
            .map(|b| {
                format!(
                    "{} ({}): {} de {} · {}%",
                    category_name(ctx, b.category_id),
                    source_name(ctx, b.source_id),
                    brl(b.spent_cents),
                    brl(b.limit_cents),
                    b.spent_cents * 100 / b.limit_cents
                )
            })
            .collect();
        return Ok(format!("🎯 *Limites do mês*\n{}", lines.join("\n")));
    }

    let (month_start, month_end) =
        dates::month_range(&dates::month_of(dates::today())).ok_or(AppError::NotFound)?;
    let start = given(&question.data_inicio).and_then(|d| dates::parse(&d));
    let end = given(&question.data_fim).and_then(|d| dates::parse(&d));
    let (from, to) = match (start, end) {
        (Some(from), Some(to)) => (from.min(to), from.max(to)),
        (Some(from), None) => (from, from.max(dates::today())),
        _ => (month_start, month_end),
    };
    let kind = match question.metrica.as_str() {
        "entradas" => Some("in"),
        "saidas" | "por_categoria" => Some("out"),
        _ => None,
    };
    let category = find_category(ctx, question.categoria.as_deref(), kind)
        .or_else(|| find_category(ctx, question.categoria.as_deref(), None));
    let filter = Filter {
        from: Some(dates::iso(from)),
        to: Some(dates::iso(to)),
        source: source.map(|s| s.id),
        category: category.map(|c| c.id),
        kind: kind.map(str::to_string),
        payment: given(&question.pagamento),
        q: given(&question.busca),
        limit: Some(MAX_LISTED),
        offset: None,
    };
    let mut tags = vec![period_label(from, to)];
    tags.extend(source.map(|s| s.name.clone()));
    tags.extend(category.map(|c| c.name.clone()));
    tags.extend(given(&question.busca).map(|b| format!("\"{b}\"")));
    let tags = tags.join(" · ");
    let totals = finance::totals(conn, &scope, &filter)?;
    if totals.count == 0 {
        return Ok(format!("Não encontrei lançamentos.\n_{tags}_"));
    }
    let plural = if totals.count == 1 { "lançamento" } else { "lançamentos" };

    Ok(match question.metrica.as_str() {
        "saidas" | "entradas" => {
            let income = kind == Some("in");
            let pick = |t: finance::Totals| if income { t.income } else { t.expense };
            let title = if income { "🟢 Entradas" } else { "🔴 Saídas" };
            let mut reply = format!("{title}: *{}*\n_{tags}_\n{} {plural}", brl(pick(totals)), totals.count);
            if source.is_none() && ctx.sources.len() > 1 {
                for s in &ctx.sources {
                    let part =
                        pick(finance::totals(conn, &scope, &Filter { source: Some(s.id), ..filter.clone() })?);
                    if part > 0 {
                        reply.push_str(&format!("\n• {}: {}", s.name, brl(part)));
                    }
                }
            }
            reply
        }
        "por_categoria" => {
            let lines: Vec<String> = finance::by_category(conn, &scope, &filter)?
                .iter()
                .take(MAX_LISTED as usize)
                .map(|(id, value)| {
                    format!("• {}: {} ({}%)", category_name(ctx, *id), brl(*value), value * 100 / totals.expense.max(1))
                })
                .collect();
            format!("📊 *Saídas por categoria*\n_{tags}_\n{}\n\nTotal: *{}*", lines.join("\n"), brl(totals.expense))
        }
        "lista" => {
            let page = finance::list(conn, &scope, &filter)?;
            let lines: Vec<String> = page
                .items
                .iter()
                .map(|t| {
                    let day = dates::parse(&t.date).map(|d| d.format("%d/%m").to_string()).unwrap_or_default();
                    let sign = if t.kind == "in" { "+" } else { "-" };
                    format!("{day} · {} · {sign}{}", t.description, brl(t.amount_cents))
                })
                .collect();
            let more = totals.count - page.items.len() as i64;
            let more = if more > 0 { format!("\n… e mais {more}") } else { String::new() };
            format!(
                "🧾 *Lançamentos*\n_{tags}_\n{}{more}\n\nEntradas: {}\nSaídas: {}",
                lines.join("\n"),
                brl(totals.income),
                brl(totals.expense)
            )
        }
        _ => format!(
            "📊 *Resumo*\n_{tags}_\nEntradas: {}\nSaídas: {}\nResultado: *{}*",
            brl(totals.income),
            brl(totals.expense),
            brl(totals.income - totals.expense)
        ),
    })
}
