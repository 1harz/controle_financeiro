use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post, put},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    Shared,
    auth::{self, Owner, User},
    dates, db,
    error::{AppError, AppResult, bad},
    finance::{self, Entry, Filter},
    text,
};

type Reply = AppResult<Json<Value>>;

pub fn router() -> Router<Shared> {
    Router::new()
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/me/password", put(auth::change_password))
        .route("/meta", get(meta))
        .route("/summary", get(summary))
        .route("/transactions", get(list_transactions).post(create_transaction))
        .route("/transactions/{id}", put(update_transaction).delete(delete_transaction))
        .route("/sources", post(create_source))
        .route("/sources/{id}", put(update_source).delete(delete_source))
        .route("/categories", post(create_category))
        .route("/categories/{id}", put(update_category).delete(delete_category))
        .route("/budgets", get(list_budgets).post(save_budget))
        .route("/budgets/{id}", axum::routing::delete(delete_budget))
        .route("/recurring", get(list_recurring).post(create_recurring))
        .route("/recurring/{id}", put(update_recurring).delete(delete_recurring))
        .route("/users", get(list_users).post(create_user))
        .route("/users/{id}", put(update_user).delete(delete_user))
}

fn ok() -> Reply {
    Ok(Json(json!({ "ok": true })))
}

fn affected(rows: usize) -> Reply {
    if rows == 0 { Err(AppError::NotFound) } else { ok() }
}

fn name(value: &str, max: usize) -> AppResult<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        return Err(bad(format!("O nome deve ter de 1 a {max} caracteres.")));
    }
    Ok(value.to_string())
}

/// Cores e ícones são chaves curtas que o frontend conhece.
fn token(value: &str) -> AppResult<&str> {
    let valid = (1..=20).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
    if valid { Ok(value) } else { Err(bad("Cor ou ícone inválido.")) }
}

async fn meta(State(app): State<Shared>, user: User) -> Reply {
    let conn = app.db();
    Ok(Json(json!({
        "sources": finance::sources(&conn, &user.scope)?,
        "categories": finance::categories(&conn)?,
        "today": dates::iso(dates::today()),
    })))
}

#[derive(Deserialize)]
struct SummaryQuery {
    month: String,
    source: Option<i64>,
}

async fn summary(State(app): State<Shared>, user: User, Query(query): Query<SummaryQuery>) -> Reply {
    let (from, to) = dates::month_range(&query.month).ok_or_else(|| bad("Mês inválido."))?;
    let scope = user.scope.narrow(query.source)?;
    let month = Filter { from: Some(dates::iso(from)), to: Some(dates::iso(to)), ..Default::default() };
    let expenses = Filter { kind: Some("out".into()), ..month.clone() };
    let conn = app.db();
    let balance: i64 = finance::sources(&conn, &scope)?.iter().map(|s| s.balance_cents).sum();
    let categories: Vec<Value> = finance::by_category(&conn, &scope, &expenses)?
        .into_iter()
        .map(|(id, cents)| json!({ "category_id": id, "amount_cents": cents }))
        .collect();
    Ok(Json(json!({
        "balance_cents": balance,
        "totals": finance::totals(&conn, &scope, &month)?,
        "history": finance::history(&conn, &scope, &query.month)?,
        "categories": categories,
        "budgets": finance::budgets(&conn, &scope, &query.month)?,
        "upcoming": finance::upcoming(&conn, &scope)?,
        "recent": finance::list(&conn, &scope, &Filter { limit: Some(6), ..month })?.items,
    })))
}

async fn list_transactions(State(app): State<Shared>, user: User, Query(filter): Query<Filter>) -> Reply {
    Ok(Json(json!(finance::list(&app.db(), &user.scope, &filter)?)))
}

async fn create_transaction(State(app): State<Shared>, Owner(user): Owner, Json(entry): Json<Entry>) -> Reply {
    let conn = app.db();
    let tx = conn.unchecked_transaction()?;
    let id = finance::insert(&tx, &entry, &auth::random_id()?, "web", user.id)?;
    tx.commit()?;
    Ok(Json(json!({ "id": id })))
}

async fn update_transaction(
    State(app): State<Shared>,
    _: Owner,
    Path(id): Path<i64>,
    Json(entry): Json<Entry>,
) -> Reply {
    let conn = app.db();
    let date = finance::validate(&conn, &entry)?;
    affected(conn.execute(
        "UPDATE transactions SET source_id = ?2, category_id = ?3, kind = ?4, amount_cents = ?5,
                description = ?6, date = ?7, payment = ?8 WHERE id = ?1",
        params![
            id,
            entry.source_id,
            entry.category_id,
            entry.kind,
            entry.amount_cents,
            entry.description.trim(),
            dates::iso(date),
            entry.payment
        ],
    )?)
}

#[derive(Deserialize)]
struct DeleteQuery {
    #[serde(default)]
    all_installments: bool,
}

async fn delete_transaction(
    State(app): State<Shared>,
    _: Owner,
    Path(id): Path<i64>,
    Query(query): Query<DeleteQuery>,
) -> Reply {
    let sql = if query.all_installments {
        // A mesma mensagem pode criar várias compras; só apaga as parcelas desta.
        "DELETE FROM transactions WHERE installment_total IS NOT NULL AND EXISTS (
           SELECT 1 FROM transactions t WHERE t.id = ?1 AND t.batch = transactions.batch
             AND t.description = transactions.description AND t.installment_total = transactions.installment_total)"
    } else {
        "DELETE FROM transactions WHERE id = ?1"
    };
    affected(app.db().execute(sql, [id])?)
}

#[derive(Deserialize)]
struct SourceBody {
    name: String,
    color: String,
    #[serde(default)]
    initial_cents: i64,
    #[serde(default)]
    is_default: bool,
    #[serde(default)]
    archived: bool,
}

fn save_source(conn: &Connection, id: Option<i64>, body: &SourceBody) -> AppResult<()> {
    let name = name(&body.name, 40)?;
    let color = token(&body.color)?;
    if body.initial_cents.abs() > finance::MAX_CENTS {
        return Err(bad("Saldo inicial inválido."));
    }
    if body.is_default && body.archived {
        return Err(bad("A fonte padrão não pode ser arquivada."));
    }
    let tx = conn.unchecked_transaction()?;
    let id = match id {
        Some(id) => {
            let was_default: bool =
                tx.query_row("SELECT is_default FROM sources WHERE id = ?1", [id], |r| r.get(0))?;
            if was_default && !body.is_default {
                return Err(bad("Defina outra fonte como padrão antes de mudar esta."));
            }
            tx.execute(
                "UPDATE sources SET name = ?2, color = ?3, initial_cents = ?4, archived = ?5 WHERE id = ?1",
                params![id, name, color, body.initial_cents, body.archived],
            )?;
            id
        }
        None => {
            tx.execute(
                "INSERT INTO sources (name, color, initial_cents) VALUES (?1, ?2, ?3)",
                params![name, color, body.initial_cents],
            )?;
            tx.last_insert_rowid()
        }
    };
    if body.is_default {
        tx.execute("UPDATE sources SET is_default = (id = ?1)", [id])?;
    }
    tx.commit()?;
    Ok(())
}

async fn create_source(State(app): State<Shared>, _: Owner, Json(body): Json<SourceBody>) -> Reply {
    save_source(&app.db(), None, &body)?;
    ok()
}

async fn update_source(
    State(app): State<Shared>,
    _: Owner,
    Path(id): Path<i64>,
    Json(body): Json<SourceBody>,
) -> Reply {
    save_source(&app.db(), Some(id), &body)?;
    ok()
}

async fn delete_source(State(app): State<Shared>, _: Owner, Path(id): Path<i64>) -> Reply {
    let conn = app.db();
    let (default, used): (bool, bool) = conn.query_row(
        "SELECT is_default, EXISTS (SELECT 1 FROM transactions WHERE source_id = ?1)
                         OR EXISTS (SELECT 1 FROM recurring WHERE source_id = ?1)
         FROM sources WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if default {
        return Err(bad("A fonte padrão não pode ser excluída."));
    }
    if used {
        return Err(bad("Esta fonte tem lançamentos. Arquive em vez de excluir."));
    }
    affected(conn.execute("DELETE FROM sources WHERE id = ?1", [id])?)
}

#[derive(Deserialize)]
struct CategoryBody {
    name: String,
    kind: String,
    icon: String,
}

async fn create_category(State(app): State<Shared>, _: Owner, Json(body): Json<CategoryBody>) -> Reply {
    if !matches!(body.kind.as_str(), "in" | "out") {
        return Err(bad("Tipo inválido."));
    }
    app.db().execute(
        "INSERT INTO categories (name, kind, icon) VALUES (?1, ?2, ?3)",
        params![name(&body.name, 40)?, body.kind, token(&body.icon)?],
    )?;
    ok()
}

/// "Outros" é o destino padrão da IA e das regras, então não pode sumir.
fn protect_fallback(conn: &Connection, id: i64) -> AppResult<()> {
    let current: String = conn.query_row("SELECT name FROM categories WHERE id = ?1", [id], |r| r.get(0))?;
    if current == "Outros" {
        return Err(bad("A categoria \"Outros\" é usada pelo sistema e não pode ser alterada."));
    }
    Ok(())
}

async fn update_category(
    State(app): State<Shared>,
    _: Owner,
    Path(id): Path<i64>,
    Json(body): Json<CategoryBody>,
) -> Reply {
    let conn = app.db();
    protect_fallback(&conn, id)?;
    affected(conn.execute(
        "UPDATE categories SET name = ?2, icon = ?3 WHERE id = ?1",
        params![id, name(&body.name, 40)?, token(&body.icon)?],
    )?)
}

/// Lançamentos da categoria excluída passam para "Outros".
async fn delete_category(State(app): State<Shared>, _: Owner, Path(id): Path<i64>) -> Reply {
    let conn = app.db();
    protect_fallback(&conn, id)?;
    let tx = conn.unchecked_transaction()?;
    let fallback: i64 = tx.query_row(
        "SELECT o.id FROM categories o JOIN categories c ON c.kind = o.kind WHERE c.id = ?1 AND o.name = 'Outros'",
        [id],
        |r| r.get(0),
    )?;
    for table in ["transactions", "recurring"] {
        tx.execute(&format!("UPDATE {table} SET category_id = ?2 WHERE category_id = ?1"), [id, fallback])?;
    }
    tx.execute("DELETE FROM categories WHERE id = ?1", [id])?;
    tx.commit()?;
    ok()
}

#[derive(Deserialize)]
struct MonthQuery {
    month: String,
}

async fn list_budgets(State(app): State<Shared>, user: User, Query(query): Query<MonthQuery>) -> Reply {
    Ok(Json(json!(finance::budgets(&app.db(), &user.scope, &query.month)?)))
}

#[derive(Deserialize)]
struct BudgetBody {
    source_id: i64,
    category_id: i64,
    limit_cents: i64,
}

async fn save_budget(State(app): State<Shared>, _: Owner, Json(body): Json<BudgetBody>) -> Reply {
    if !(1..=finance::MAX_CENTS).contains(&body.limit_cents) {
        return Err(bad("Informe um limite maior que zero."));
    }
    let conn = app.db();
    finance::check_links(&conn, body.source_id, body.category_id, "out")?;
    conn.execute(
        "INSERT INTO budgets (source_id, category_id, limit_cents) VALUES (?1, ?2, ?3)
         ON CONFLICT (source_id, category_id) DO UPDATE SET limit_cents = excluded.limit_cents",
        params![body.source_id, body.category_id, body.limit_cents],
    )?;
    ok()
}

async fn delete_budget(State(app): State<Shared>, _: Owner, Path(id): Path<i64>) -> Reply {
    affected(app.db().execute("DELETE FROM budgets WHERE id = ?1", [id])?)
}

#[derive(Serialize)]
struct Recurring {
    id: i64,
    source_id: i64,
    category_id: i64,
    kind: String,
    amount_cents: i64,
    description: String,
    payment: String,
    next_date: String,
    active: bool,
}

async fn list_recurring(State(app): State<Shared>, user: User) -> Reply {
    let conn = app.db();
    let rows: Vec<Recurring> = conn
        .prepare_cached(&format!(
            "SELECT id, source_id, category_id, kind, amount_cents, description, payment, next_date, active
             FROM recurring WHERE {} ORDER BY active DESC, next_date",
            user.scope.sql("source_id")
        ))?
        .query_map([], |r| {
            Ok(Recurring {
                id: r.get(0)?,
                source_id: r.get(1)?,
                category_id: r.get(2)?,
                kind: r.get(3)?,
                amount_cents: r.get(4)?,
                description: r.get(5)?,
                payment: r.get(6)?,
                next_date: r.get(7)?,
                active: r.get(8)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(Json(json!(rows)))
}

#[derive(Deserialize)]
struct RecurringBody {
    #[serde(flatten)]
    entry: Entry,
    #[serde(default = "yes")]
    active: bool,
}

fn yes() -> bool {
    true
}

/// `entry.date` é o próximo vencimento; o dia dele define os seguintes.
pub fn insert_recurring(conn: &Connection, entry: &Entry, batch: Option<&str>) -> AppResult<()> {
    let date = finance::validate(conn, entry)?;
    conn.execute(
        "INSERT INTO recurring (source_id, category_id, kind, amount_cents, description, payment, day, next_date, batch)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            entry.source_id,
            entry.category_id,
            entry.kind,
            entry.amount_cents,
            entry.description.trim(),
            entry.payment,
            chrono::Datelike::day(&date),
            dates::iso(date),
            batch
        ],
    )?;
    Ok(())
}

/// Evita que uma data antiga gere anos de lançamentos de uma vez.
fn check_start(entry: &Entry) -> AppResult<()> {
    let oldest = dates::today() - chrono::Months::new(12);
    match dates::parse(&entry.date) {
        Some(date) if date >= oldest => Ok(()),
        _ => Err(bad("O próximo vencimento deve ser no máximo 12 meses atrás.")),
    }
}

async fn create_recurring(State(app): State<Shared>, _: Owner, Json(body): Json<RecurringBody>) -> Reply {
    check_start(&body.entry)?;
    let conn = app.db();
    insert_recurring(&conn, &body.entry, None)?;
    db::run_recurring(&conn, dates::today())?;
    ok()
}

async fn update_recurring(
    State(app): State<Shared>,
    _: Owner,
    Path(id): Path<i64>,
    Json(body): Json<RecurringBody>,
) -> Reply {
    check_start(&body.entry)?;
    let conn = app.db();
    let entry = &body.entry;
    let date = finance::validate(&conn, entry)?;
    let (next, day): (String, u32) = conn.query_row(
        "SELECT next_date, day FROM recurring WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    // Sem mudança de data, preserva o dia original (31 pode aparecer como 28 em fevereiro).
    let day = if next == entry.date { day } else { chrono::Datelike::day(&date) };
    conn.execute(
        "UPDATE recurring SET source_id = ?2, category_id = ?3, kind = ?4, amount_cents = ?5, description = ?6,
                payment = ?7, day = ?8, next_date = ?9, active = ?10 WHERE id = ?1",
        params![
            id,
            entry.source_id,
            entry.category_id,
            entry.kind,
            entry.amount_cents,
            entry.description.trim(),
            entry.payment,
            day,
            dates::iso(date),
            body.active
        ],
    )?;
    db::run_recurring(&conn, dates::today())?;
    ok()
}

async fn delete_recurring(State(app): State<Shared>, _: Owner, Path(id): Path<i64>) -> Reply {
    affected(app.db().execute("DELETE FROM recurring WHERE id = ?1", [id])?)
}

async fn list_users(State(app): State<Shared>, _: Owner) -> Reply {
    let conn = app.db();
    let rows: Vec<Value> = conn
        .prepare_cached(
            "SELECT u.id, u.name, u.username, u.role, u.phone,
                    (SELECT group_concat(source_id) FROM user_sources WHERE user_id = u.id)
             FROM users u ORDER BY u.id",
        )?
        .query_map([], |r| {
            let sources: Option<String> = r.get(5)?;
            let ids: Vec<i64> =
                sources.unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "username": r.get::<_, String>(2)?,
                "owner": r.get::<_, String>(3)? == "owner",
                "phone": r.get::<_, String>(4)?,
                "source_ids": ids,
            }))
        })?
        .collect::<Result<_, _>>()?;
    Ok(Json(json!(rows)))
}

#[derive(Deserialize)]
struct UserBody {
    name: String,
    username: String,
    #[serde(default)]
    phone: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    source_ids: Vec<i64>,
}

fn check_user(conn: &Connection, id: i64, body: &UserBody) -> AppResult<(String, String, String)> {
    let username = body.username.trim().to_lowercase();
    if !(3..=40).contains(&username.len())
        || !username.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(bad("O usuário deve ter de 3 a 40 letras, números, ponto ou hífen."));
    }
    let phone = text::digits(&body.phone);
    if !phone.is_empty() {
        if !(10..=13).contains(&phone.len()) {
            return Err(bad("Informe o telefone com DDD."));
        }
        let key = text::phone_key(&phone);
        let others: Vec<String> = conn
            .prepare("SELECT phone FROM users WHERE id <> ?1 AND phone <> ''")?
            .query_map([id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        if others.iter().any(|p| text::phone_key(p) == key) {
            return Err(bad("Este telefone já está em outro usuário."));
        }
    }
    Ok((name(&body.name, 60)?, username, phone))
}

fn set_sources(conn: &Connection, user: i64, sources: &[i64]) -> AppResult<()> {
    conn.execute("DELETE FROM user_sources WHERE user_id = ?1", [user])?;
    for source in sources {
        conn.execute("INSERT OR IGNORE INTO user_sources (user_id, source_id) VALUES (?1, ?2)", [user, *source])?;
    }
    Ok(())
}

async fn create_user(State(app): State<Shared>, _: Owner, Json(body): Json<UserBody>) -> Reply {
    auth::check_password(&body.password)?;
    let (name, username, phone) = check_user(&app.db(), 0, &body)?;
    if body.source_ids.is_empty() {
        return Err(bad("Escolha pelo menos uma fonte que a pessoa pode ver."));
    }
    let hash = auth::hash_password_async(&app, body.password.clone()).await?;
    let conn = app.db();
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO users (name, username, password_hash, role, phone) VALUES (?1, ?2, ?3, 'viewer', ?4)",
        params![name, username, hash, phone],
    )?;
    set_sources(&tx, tx.last_insert_rowid(), &body.source_ids)?;
    tx.commit()?;
    ok()
}

async fn update_user(
    State(app): State<Shared>,
    Owner(me): Owner,
    Path(id): Path<i64>,
    Json(body): Json<UserBody>,
) -> Reply {
    let (name, username, phone) = check_user(&app.db(), id, &body)?;
    let hash = if body.password.is_empty() {
        None
    } else if id == me.id {
        // A própria senha só muda confirmando a atual.
        return Err(bad("Troque a sua senha na área \"Minha senha\"."));
    } else {
        auth::check_password(&body.password)?;
        Some(auth::hash_password_async(&app, body.password.clone()).await?)
    };
    let conn = app.db();
    let tx = conn.unchecked_transaction()?;
    let role: Option<String> =
        tx.query_row("SELECT role FROM users WHERE id = ?1", [id], |r| r.get(0)).optional()?;
    let viewer = role.ok_or(AppError::NotFound)? == "viewer";
    tx.execute(
        "UPDATE users SET name = ?2, username = ?3, phone = ?4 WHERE id = ?1",
        params![id, name, username, phone],
    )?;
    if viewer {
        if body.source_ids.is_empty() {
            return Err(bad("Escolha pelo menos uma fonte que a pessoa pode ver."));
        }
        set_sources(&tx, id, &body.source_ids)?;
    }
    if let Some(hash) = hash {
        tx.execute("UPDATE users SET password_hash = ?2 WHERE id = ?1", params![id, hash])?;
        tx.execute("DELETE FROM sessions WHERE user_id = ?1", [id])?;
    }
    tx.commit()?;
    ok()
}

async fn delete_user(State(app): State<Shared>, _: Owner, Path(id): Path<i64>) -> Reply {
    affected(app.db().execute("DELETE FROM users WHERE id = ?1 AND role = 'viewer'", [id])?)
}
