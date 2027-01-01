//! Regras financeiras. Tudo aqui trabalha em centavos e recebe o escopo de fontes do usuário.

use chrono::NaiveDate;
use rusqlite::{Connection, Row, ToSql, params, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::{
    dates,
    error::{AppError, AppResult, bad},
};

pub const MAX_CENTS: i64 = 100_000_000_000;
pub const PAYMENTS: &[&str] = &["pix", "dinheiro", "debito", "credito", "boleto", "transferencia"];

pub fn payment_label(value: &str) -> &str {
    match value {
        "debito" => "débito",
        "credito" => "crédito",
        "transferencia" => "transferência",
        other => other,
    }
}

/// Fontes que o usuário pode ver. `None` significa todas (dono).
#[derive(Clone, Debug)]
pub struct Scope(pub Option<Vec<i64>>);

impl Scope {
    /// Trecho SQL do filtro. Só contém números vindos do banco, nunca texto do usuário.
    pub fn sql(&self, column: &str) -> String {
        match &self.0 {
            None => "1=1".into(),
            Some(ids) if ids.is_empty() => "1=0".into(),
            Some(ids) => {
                let list: Vec<String> = ids.iter().map(i64::to_string).collect();
                format!("{column} IN ({})", list.join(","))
            }
        }
    }

    pub fn allows(&self, source: i64) -> bool {
        self.0.as_ref().is_none_or(|ids| ids.contains(&source))
    }

    /// Restringe a uma fonte, recusando a que o usuário não pode ver.
    pub fn narrow(&self, source: Option<i64>) -> AppResult<Scope> {
        match source {
            None => Ok(self.clone()),
            Some(id) if self.allows(id) => Ok(Scope(Some(vec![id]))),
            Some(_) => Err(AppError::NotFound),
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct Source {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub initial_cents: i64,
    pub is_default: bool,
    pub archived: bool,
    pub balance_cents: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub icon: String,
}

#[derive(Serialize, Debug)]
pub struct Transaction {
    pub id: i64,
    pub source_id: i64,
    pub category_id: i64,
    pub kind: String,
    pub amount_cents: i64,
    pub description: String,
    pub date: String,
    pub payment: String,
    pub installment_no: Option<i64>,
    pub installment_total: Option<i64>,
    pub origin: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub source_id: i64,
    pub category_id: i64,
    pub kind: String,
    /// Valor total. Em compras parceladas, é dividido entre as parcelas.
    pub amount_cents: i64,
    pub description: String,
    pub date: String,
    #[serde(default)]
    pub payment: String,
    #[serde(default)]
    pub installments: Option<u32>,
}

#[derive(Deserialize, Default, Clone, Debug)]
pub struct Filter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub source: Option<i64>,
    pub category: Option<i64>,
    pub kind: Option<String>,
    pub payment: Option<String>,
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize, Debug, Default, Clone, Copy, PartialEq)]
pub struct Totals {
    pub income: i64,
    pub expense: i64,
    pub count: i64,
}

#[derive(Serialize, Debug)]
pub struct Page {
    pub items: Vec<Transaction>,
    pub totals: Totals,
}

fn transaction(row: &Row) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get(0)?,
        source_id: row.get(1)?,
        category_id: row.get(2)?,
        kind: row.get(3)?,
        amount_cents: row.get(4)?,
        description: row.get(5)?,
        date: row.get(6)?,
        payment: row.get(7)?,
        installment_no: row.get(8)?,
        installment_total: row.get(9)?,
        origin: row.get(10)?,
    })
}

const COLUMNS: &str = "id, source_id, category_id, kind, amount_cents, description, date, payment, installment_no, installment_total, origin";

/// Saldo = valor inicial + entradas - saídas com data até hoje (parcelas futuras ficam de fora).
pub fn sources(conn: &Connection, scope: &Scope) -> AppResult<Vec<Source>> {
    let sql = format!(
        "SELECT s.id, s.name, s.color, s.initial_cents, s.is_default, s.archived,
                s.initial_cents + coalesce((
                  SELECT sum(CASE t.kind WHEN 'in' THEN t.amount_cents ELSE -t.amount_cents END)
                  FROM transactions t WHERE t.source_id = s.id AND t.date <= ?1), 0)
         FROM sources s WHERE {} ORDER BY s.is_default DESC, s.id",
        scope.sql("s.id")
    );
    let rows = conn
        .prepare_cached(&sql)?
        .query_map([dates::iso(dates::today())], |r| {
            Ok(Source {
                id: r.get(0)?,
                name: r.get(1)?,
                color: r.get(2)?,
                initial_cents: r.get(3)?,
                is_default: r.get(4)?,
                archived: r.get(5)?,
                balance_cents: r.get(6)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

pub fn categories(conn: &Connection) -> AppResult<Vec<Category>> {
    let rows = conn
        .prepare_cached("SELECT id, name, kind, icon FROM categories ORDER BY kind DESC, name = 'Outros', name")?
        .query_map([], |r| {
            Ok(Category { id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, icon: r.get(3)? })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

fn conditions(scope: &Scope, filter: &Filter) -> AppResult<(String, Vec<Box<dyn ToSql>>)> {
    let mut sql = scope.narrow(filter.source)?.sql("source_id");
    let mut values: Vec<Box<dyn ToSql>> = Vec::new();
    let mut add = |clause: &str, value: Box<dyn ToSql>| {
        values.push(value);
        sql.push_str(&format!(" AND {}", clause.replace('?', &format!("?{}", values.len()))));
    };
    for (clause, value) in [("date >= ?", &filter.from), ("date <= ?", &filter.to)] {
        if let Some(value) = value.as_deref().filter(|v| !v.is_empty()) {
            let date = dates::parse(value).ok_or_else(|| bad("Data inválida."))?;
            add(clause, Box::new(dates::iso(date)));
        }
    }
    if let Some(category) = filter.category {
        add("category_id = ?", Box::new(category));
    }
    if let Some(kind) = filter.kind.clone().filter(|v| !v.is_empty()) {
        add("kind = ?", Box::new(kind));
    }
    if let Some(payment) = filter.payment.clone().filter(|v| !v.is_empty()) {
        add("payment = ?", Box::new(payment));
    }
    if let Some(q) = filter.q.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        let escaped = q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        add("description LIKE ? ESCAPE '\\'", Box::new(format!("%{escaped}%")));
    }
    Ok((sql, values))
}

pub fn totals(conn: &Connection, scope: &Scope, filter: &Filter) -> AppResult<Totals> {
    let (sql, values) = conditions(scope, filter)?;
    Ok(conn
        .prepare_cached(&format!(
            "SELECT coalesce(sum(amount_cents) FILTER (WHERE kind = 'in'), 0),
                    coalesce(sum(amount_cents) FILTER (WHERE kind = 'out'), 0), count(*)
             FROM transactions WHERE {sql}"
        ))?
        .query_row(params_from_iter(values), |r| {
            Ok(Totals { income: r.get(0)?, expense: r.get(1)?, count: r.get(2)? })
        })?)
}

pub fn list(conn: &Connection, scope: &Scope, filter: &Filter) -> AppResult<Page> {
    let totals = totals(conn, scope, filter)?;
    let (sql, values) = conditions(scope, filter)?;
    let limit = filter.limit.unwrap_or(50).clamp(1, 200);
    let offset = filter.offset.unwrap_or(0).max(0);
    let items = conn
        .prepare_cached(&format!(
            "SELECT {COLUMNS} FROM transactions WHERE {sql} ORDER BY date DESC, id DESC LIMIT {limit} OFFSET {offset}"
        ))?
        .query_map(params_from_iter(values), transaction)?
        .collect::<Result<_, _>>()?;
    Ok(Page { items, totals })
}

pub fn by_category(conn: &Connection, scope: &Scope, filter: &Filter) -> AppResult<Vec<(i64, i64)>> {
    let (sql, values) = conditions(scope, filter)?;
    let rows = conn
        .prepare_cached(&format!(
            "SELECT category_id, sum(amount_cents) FROM transactions WHERE {sql} GROUP BY 1 ORDER BY 2 DESC"
        ))?
        .query_map(params_from_iter(values), |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

pub fn validate(conn: &Connection, entry: &Entry) -> AppResult<NaiveDate> {
    if !(1..=MAX_CENTS).contains(&entry.amount_cents) {
        return Err(bad("Informe um valor maior que zero."));
    }
    check_description(&entry.description)?;
    check_payment(&entry.payment)?;
    check_links(conn, entry.source_id, entry.category_id, &entry.kind)?;
    dates::parse(&entry.date).ok_or_else(|| bad("Data inválida."))
}

pub fn check_description(value: &str) -> AppResult<()> {
    match value.trim().chars().count() {
        0 => Err(bad("Informe uma descrição.")),
        1..=200 => Ok(()),
        _ => Err(bad("A descrição deve ter até 200 caracteres.")),
    }
}

pub fn check_payment(value: &str) -> AppResult<()> {
    if value.is_empty() || PAYMENTS.contains(&value) {
        Ok(())
    } else {
        Err(bad("Forma de pagamento inválida."))
    }
}

pub fn check_links(conn: &Connection, source: i64, category: i64, kind: &str) -> AppResult<()> {
    let source_ok: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sources WHERE id = ?1 AND archived = 0)",
        [source],
        |r| r.get(0),
    )?;
    if !source_ok {
        return Err(bad("Escolha uma fonte ativa."));
    }
    let category_ok: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM categories WHERE id = ?1 AND kind = ?2)",
        params![category, kind],
        |r| r.get(0),
    )?;
    if !category_ok {
        return Err(bad("A categoria não combina com o tipo do lançamento."));
    }
    Ok(())
}

/// Grava um lançamento, dividindo em parcelas mensais quando pedido.
pub fn insert(conn: &Connection, entry: &Entry, batch: &str, origin: &str, user: i64) -> AppResult<i64> {
    let date = validate(conn, entry)?;
    let count = entry.installments.unwrap_or(1).max(1);
    if count > 72 {
        return Err(bad("O máximo é de 72 parcelas."));
    }
    let share = entry.amount_cents / i64::from(count);
    if share == 0 {
        return Err(bad("O valor é pequeno demais para tantas parcelas."));
    }
    let rest = entry.amount_cents % i64::from(count);
    let mut first = 0;
    for i in 0..count {
        // Os centavos que sobram da divisão entram na primeira parcela.
        let amount = if i == 0 { share + rest } else { share };
        let when = dates::add_months(date, i, chrono::Datelike::day(&date));
        let (number, total) = if count > 1 { (Some(i + 1), Some(count)) } else { (None, None) };
        conn.prepare_cached(
            "INSERT INTO transactions (source_id, category_id, kind, amount_cents, description, date, payment,
                                       installment_no, installment_total, batch, origin, created_by)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )?
        .execute(params![
            entry.source_id,
            entry.category_id,
            entry.kind,
            amount,
            entry.description.trim(),
            dates::iso(when),
            entry.payment,
            number,
            total,
            batch,
            origin,
            user
        ])?;
        if i == 0 {
            first = conn.last_insert_rowid();
        }
    }
    Ok(first)
}

#[derive(Serialize, Debug)]
pub struct Budget {
    pub id: i64,
    pub source_id: i64,
    pub category_id: i64,
    pub limit_cents: i64,
    pub spent_cents: i64,
}

pub fn budgets(conn: &Connection, scope: &Scope, month: &str) -> AppResult<Vec<Budget>> {
    let (from, to) = dates::month_range(month).ok_or_else(|| bad("Mês inválido."))?;
    let rows = conn
        .prepare_cached(&format!(
            "SELECT b.id, b.source_id, b.category_id, b.limit_cents, coalesce((
               SELECT sum(t.amount_cents) FROM transactions t
               WHERE t.source_id = b.source_id AND t.category_id = b.category_id AND t.kind = 'out'
                 AND t.date BETWEEN ?1 AND ?2), 0) AS spent
             FROM budgets b WHERE {} ORDER BY spent * 1.0 / b.limit_cents DESC",
            scope.sql("b.source_id")
        ))?
        .query_map(params![dates::iso(from), dates::iso(to)], |r| {
            Ok(Budget {
                id: r.get(0)?,
                source_id: r.get(1)?,
                category_id: r.get(2)?,
                limit_cents: r.get(3)?,
                spent_cents: r.get(4)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

#[derive(Serialize, Debug)]
pub struct Upcoming {
    pub date: String,
    pub description: String,
    pub kind: String,
    pub amount_cents: i64,
    pub source_id: i64,
    pub category_id: i64,
}

/// Parcelas e contas fixas que vencem nos próximos 30 dias.
pub fn upcoming(conn: &Connection, scope: &Scope) -> AppResult<Vec<Upcoming>> {
    let today = dates::today();
    let filter = scope.sql("source_id");
    let rows = conn
        .prepare_cached(&format!(
            "SELECT date, description, kind, amount_cents, source_id, category_id FROM transactions
               WHERE {filter} AND date > ?1 AND date <= ?2
             UNION ALL
             SELECT next_date, description, kind, amount_cents, source_id, category_id FROM recurring
               WHERE {filter} AND active = 1 AND next_date > ?1 AND next_date <= ?2
             ORDER BY 1 LIMIT 50"
        ))?
        .query_map(params![dates::iso(today), dates::iso(today + chrono::Days::new(30))], |r| {
            Ok(Upcoming {
                date: r.get(0)?,
                description: r.get(1)?,
                kind: r.get(2)?,
                amount_cents: r.get(3)?,
                source_id: r.get(4)?,
                category_id: r.get(5)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

#[derive(Serialize, Debug)]
pub struct MonthPoint {
    pub month: String,
    pub income: i64,
    pub expense: i64,
}

/// Entradas e saídas de cada um dos 6 meses que terminam em `month`.
pub fn history(conn: &Connection, scope: &Scope, month: &str) -> AppResult<Vec<MonthPoint>> {
    let (first, last) = dates::month_range(month).ok_or_else(|| bad("Mês inválido."))?;
    let start = first - chrono::Months::new(5);
    let found: Vec<(String, i64, i64)> = conn
        .prepare_cached(&format!(
            "SELECT substr(date, 1, 7), coalesce(sum(amount_cents) FILTER (WHERE kind = 'in'), 0),
                    coalesce(sum(amount_cents) FILTER (WHERE kind = 'out'), 0)
             FROM transactions WHERE {} AND date BETWEEN ?1 AND ?2 GROUP BY 1",
            scope.sql("source_id")
        ))?
        .query_map(params![dates::iso(start), dates::iso(last)], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    Ok((0..6)
        .map(|i| {
            let month = dates::month_of(start + chrono::Months::new(i));
            let (income, expense) = found
                .iter()
                .find(|(m, ..)| *m == month)
                .map_or((0, 0), |(_, income, expense)| (*income, *expense));
            MonthPoint { month, income, expense }
        })
        .collect())
}
