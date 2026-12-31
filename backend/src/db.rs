use std::{fs, path::Path};

use rusqlite::{Connection, params};

use crate::{auth, config::Config, dates, error::AppResult, text};

const SCHEMA: &str = r#"
CREATE TABLE users (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  password_hash TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('owner','viewer')),
  phone TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE sources (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  color TEXT NOT NULL DEFAULT 'blue',
  initial_cents INTEGER NOT NULL DEFAULT 0,
  is_default INTEGER NOT NULL DEFAULT 0,
  archived INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE user_sources (
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  PRIMARY KEY (user_id, source_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL COLLATE NOCASE,
  kind TEXT NOT NULL CHECK (kind IN ('in','out')),
  icon TEXT NOT NULL DEFAULT 'tag',
  UNIQUE (name, kind)
) STRICT;

CREATE TABLE recurring (
  id INTEGER PRIMARY KEY,
  source_id INTEGER NOT NULL REFERENCES sources(id),
  category_id INTEGER NOT NULL REFERENCES categories(id),
  kind TEXT NOT NULL CHECK (kind IN ('in','out')),
  amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
  description TEXT NOT NULL,
  payment TEXT NOT NULL DEFAULT '',
  day INTEGER NOT NULL CHECK (day BETWEEN 1 AND 31),
  next_date TEXT NOT NULL,
  active INTEGER NOT NULL DEFAULT 1,
  batch TEXT
) STRICT;

CREATE TABLE transactions (
  id INTEGER PRIMARY KEY,
  source_id INTEGER NOT NULL REFERENCES sources(id),
  category_id INTEGER NOT NULL REFERENCES categories(id),
  kind TEXT NOT NULL CHECK (kind IN ('in','out')),
  amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
  description TEXT NOT NULL,
  date TEXT NOT NULL,
  payment TEXT NOT NULL DEFAULT '',
  installment_no INTEGER,
  installment_total INTEGER,
  batch TEXT NOT NULL,
  origin TEXT NOT NULL CHECK (origin IN ('web','whatsapp','recurring')),
  recurring_id INTEGER REFERENCES recurring(id) ON DELETE SET NULL,
  created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
CREATE INDEX transactions_source_date ON transactions (source_id, date);
CREATE INDEX transactions_date ON transactions (date);
CREATE INDEX transactions_batch ON transactions (batch);

CREATE TABLE budgets (
  id INTEGER PRIMARY KEY,
  source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
  limit_cents INTEGER NOT NULL CHECK (limit_cents > 0),
  UNIQUE (source_id, category_id)
) STRICT;

CREATE TABLE wa_messages (
  id TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  text TEXT NOT NULL,
  reply TEXT,
  created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
CREATE INDEX wa_messages_user ON wa_messages (user_id, created_at);
"#;

const CATEGORIES: &[(&str, &str, &str)] = &[
    ("Alimentação", "out", "utensils"),
    ("Transporte", "out", "car"),
    ("Moradia", "out", "house"),
    ("Contas", "out", "receipt"),
    ("Lazer", "out", "gamepad"),
    ("Saúde", "out", "heart"),
    ("Compras", "out", "bag"),
    ("Educação", "out", "book"),
    ("Assinaturas", "out", "repeat"),
    ("Materiais e ferramentas", "out", "wrench"),
    ("Outros", "out", "tag"),
    ("Salário", "in", "banknote"),
    ("Serviços", "in", "wrench"),
    ("Vendas", "in", "store"),
    ("Outros", "in", "tag"),
];

pub fn open(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| crate::error::AppError::Internal(format!("pasta do banco: {e}")))?;
    }
    let conn = Connection::open(path)?;
    prepare(&conn)?;
    Ok(conn)
}

pub fn prepare(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA cache_size = -2000;
         PRAGMA journal_size_limit = 4194304;",
    )?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version == 0 {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(SCHEMA)?;
        for (name, kind, icon) in CATEGORIES {
            tx.execute(
                "INSERT INTO categories (name, kind, icon) VALUES (?1, ?2, ?3)",
                params![name, kind, icon],
            )?;
        }
        tx.execute_batch(
            "INSERT INTO sources (name, color, is_default) VALUES ('Pessoal', 'blue', 1), ('MaxFrio', 'violet', 0);
             PRAGMA user_version = 1;",
        )?;
        tx.commit()?;
    }
    Ok(())
}

/// Cria o dono do sistema no primeiro início. Depois disso, as variáveis ADMIN_* não têm efeito.
pub fn seed_owner(conn: &Connection, cfg: &Config) -> AppResult<()> {
    let users: i64 = conn.query_row("SELECT count(*) FROM users", [], |r| r.get(0))?;
    if users > 0 {
        return Ok(());
    }
    if cfg.admin_password.chars().count() < auth::MIN_PASSWORD {
        tracing::warn!(
            "nenhum usuário criado: defina ADMIN_PASSWORD com pelo menos {} caracteres",
            auth::MIN_PASSWORD
        );
        return Ok(());
    }
    conn.execute(
        "INSERT INTO users (name, username, password_hash, role, phone) VALUES (?1, ?2, ?3, 'owner', ?4)",
        params![
            cfg.admin_name,
            cfg.admin_username,
            auth::hash_password(&cfg.admin_password)?,
            text::digits(&cfg.admin_phone)
        ],
    )?;
    tracing::info!("usuário dono '{}' criado", cfg.admin_username);
    Ok(())
}

/// Lança as contas fixas vencidas até `today`, inclusive as que venceram com o sistema desligado.
pub fn run_recurring(conn: &Connection, today: chrono::NaiveDate) -> AppResult<usize> {
    let limit = dates::iso(today);
    let tx = conn.unchecked_transaction()?;
    let due: Vec<(i64, u32, String)> = tx
        .prepare_cached("SELECT id, day, next_date FROM recurring WHERE active = 1 AND next_date <= ?1")?
        .query_map([&limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    let mut created = 0;
    for (id, day, next) in due {
        let Some(mut date) = dates::parse(&next) else { continue };
        while date <= today {
            created += tx.execute(
                "INSERT INTO transactions (source_id, category_id, kind, amount_cents, description, date, payment, batch, origin, recurring_id)
                 SELECT source_id, category_id, kind, amount_cents, description, ?2, payment,
                        'fixa-' || id || '-' || ?2, 'recurring', id
                 FROM recurring WHERE id = ?1",
                params![id, dates::iso(date)],
            )?;
            date = dates::add_months(date, 1, day);
        }
        tx.execute(
            "UPDATE recurring SET next_date = ?2 WHERE id = ?1",
            params![id, dates::iso(date)],
        )?;
    }
    tx.commit()?;
    Ok(created)
}

/// Limpeza e backup diário. Mantém os 7 backups mais recentes ao lado do banco.
pub fn maintenance(conn: &Connection, database: &Path) -> AppResult<()> {
    conn.execute("DELETE FROM sessions WHERE expires_at < unixepoch()", [])?;
    conn.execute("DELETE FROM wa_messages WHERE created_at < unixepoch() - 90 * 86400", [])?;

    let dir = database.with_file_name("backups");
    let io = |e: std::io::Error| crate::error::AppError::Internal(format!("backup: {e}"));
    fs::create_dir_all(&dir).map_err(io)?;
    let file = dir.join(format!("financeiro-{}.db", dates::iso(dates::today())));
    if !file.exists() {
        conn.execute("VACUUM INTO ?1", [file.to_string_lossy()])?;
    }
    let mut backups: Vec<_> = fs::read_dir(&dir)
        .map_err(io)?
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("financeiro-") && n.ends_with(".db"))
        })
        .collect();
    backups.sort();
    for old in backups.iter().rev().skip(7) {
        let _ = fs::remove_file(old);
    }
    Ok(())
}
