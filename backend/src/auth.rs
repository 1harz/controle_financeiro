use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{
    Json,
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, Method, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{
    App, Shared,
    error::{AppError, AppResult, bad},
    finance::Scope,
};

pub const MIN_PASSWORD: usize = 8;
const SESSION_SECONDS: i64 = 30 * 86400;
const MAX_FAILURES: u32 = 8;
const LOCK: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub username: String,
    pub owner: bool,
    pub scope: Scope,
}

/// Extrator que só aceita o dono do sistema.
pub struct Owner(pub User);

impl FromRequestParts<Shared> for User {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, app: &Shared) -> Result<Self, AppError> {
        let token = session_token(&parts.headers).ok_or(AppError::Unauthorized)?;
        let conn = app.db();
        let id: i64 = conn
            .prepare_cached("SELECT user_id FROM sessions WHERE token_hash = ?1 AND expires_at > unixepoch()")?
            .query_row([sha256(token)], |r| r.get(0))
            .optional()?
            .ok_or(AppError::Unauthorized)?;
        load_user(&conn, id)
    }
}

impl FromRequestParts<Shared> for Owner {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, app: &Shared) -> Result<Self, AppError> {
        let user = User::from_request_parts(parts, app).await?;
        if user.owner { Ok(Owner(user)) } else { Err(AppError::Forbidden) }
    }
}

pub fn load_user(conn: &Connection, id: i64) -> AppResult<User> {
    let (name, username, role): (String, String, String) = conn
        .prepare_cached("SELECT name, username, role FROM users WHERE id = ?1")?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let owner = role == "owner";
    let scope = if owner {
        Scope(None)
    } else {
        Scope(Some(
            conn.prepare_cached("SELECT source_id FROM user_sources WHERE user_id = ?1")?
                .query_map([id], |r| r.get(0))?
                .collect::<Result<_, _>>()?,
        ))
    };
    Ok(User { id, name, username, owner, scope })
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let hash: PasswordHash = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|e| AppError::Internal(format!("argon2: {e}")))?;
    Ok(hash.to_string())
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

/// Argon2 usa ~19 MB e bastante CPU: roda fora das threads do servidor e um por vez.
pub async fn hash_password_async(app: &App, password: String) -> AppResult<String> {
    let _permit = app.password_slot.acquire().await;
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

async fn verify_password_async(app: &App, password: String, hash: String) -> AppResult<bool> {
    let _permit = app.password_slot.acquire().await;
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn check_password(password: &str) -> AppResult<()> {
    match password.chars().count() {
        MIN_PASSWORD..=200 => Ok(()),
        _ => Err(bad(format!("A senha deve ter pelo menos {MIN_PASSWORD} caracteres."))),
    }
}

fn sha256(value: &str) -> String {
    Sha256::digest(value.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn random_id() -> AppResult<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| part.trim().strip_prefix("sid="))
}

fn cookie(app: &App, value: &str, max_age: i64) -> String {
    let secure = if app.cfg.cookie_secure { "; Secure" } else { "" };
    format!("sid={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}{secure}")
}

/// Bloqueia escrita vinda de outros sites, além da proteção do cookie SameSite.
pub async fn block_cross_site(request: Request, next: Next) -> Response {
    let site = request.headers().get("sec-fetch-site").and_then(|v| v.to_str().ok());
    if request.method() != Method::GET && matches!(site, Some("cross-site" | "same-site")) {
        return AppError::Forbidden.into_response();
    }
    next.run(request).await
}

/// Conta falhas de login por IP + usuário, só em memória.
#[derive(Default)]
pub struct LoginLimiter(HashMap<String, (u32, Instant)>);

impl LoginLimiter {
    fn blocked(&mut self, key: &str) -> bool {
        self.0.retain(|_, (_, since)| since.elapsed() < LOCK);
        self.0.get(key).is_some_and(|(failures, _)| *failures >= MAX_FAILURES)
    }

    fn fail(&mut self, key: String) {
        if self.0.len() < 10_000 {
            self.0.entry(key).or_insert((0, Instant::now())).0 += 1;
        }
    }
}

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}

pub async fn login(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Credentials>,
) -> AppResult<Response> {
    // O último IP da lista é o que o proxy do painel acrescentou; os anteriores podem ser forjados.
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.rsplit(',').next())
        .unwrap_or("local")
        .trim();
    let username = body.username.trim().to_lowercase();
    if username.len() > 100 || body.password.len() > 800 {
        return Err(bad("Usuário ou senha incorretos."));
    }
    let key = format!("{ip}|{username}");
    if app.logins.lock().unwrap_or_else(|e| e.into_inner()).blocked(&key) {
        return Err(AppError::TooManyRequests);
    }

    let found: Option<(i64, String)> = app
        .db()
        .query_row("SELECT id, password_hash FROM users WHERE username = ?1", [&username], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()?;
    // Usuário inexistente também passa pelo Argon2, para o tempo de resposta não revelar quem existe.
    let (id, hash) = found.unwrap_or_else(|| (0, app.dummy_hash.clone()));
    if !verify_password_async(&app, body.password, hash).await? || id == 0 {
        app.logins.lock().unwrap_or_else(|e| e.into_inner()).fail(key);
        return Err(bad("Usuário ou senha incorretos."));
    }

    let token = random_id()?;
    app.db().execute(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?1, ?2, unixepoch() + ?3)",
        params![sha256(&token), id, SESSION_SECONDS],
    )?;
    Ok(([(header::SET_COOKIE, cookie(&app, &token, SESSION_SECONDS))], Json(json!({ "ok": true }))).into_response())
}

pub async fn logout(State(app): State<Shared>, headers: HeaderMap) -> AppResult<Response> {
    if let Some(token) = session_token(&headers) {
        app.db().execute("DELETE FROM sessions WHERE token_hash = ?1", [sha256(token)])?;
    }
    Ok(([(header::SET_COOKIE, cookie(&app, "", 0))], Json(json!({ "ok": true }))).into_response())
}

pub async fn me(user: User) -> Json<serde_json::Value> {
    Json(json!({ "id": user.id, "name": user.name, "username": user.username, "owner": user.owner }))
}

#[derive(Deserialize)]
pub struct PasswordChange {
    current: String,
    new: String,
}

pub async fn change_password(
    State(app): State<Shared>,
    user: User,
    headers: HeaderMap,
    Json(body): Json<PasswordChange>,
) -> AppResult<Json<serde_json::Value>> {
    check_password(&body.new)?;
    let hash: String =
        app.db().query_row("SELECT password_hash FROM users WHERE id = ?1", [user.id], |r| r.get(0))?;
    if !verify_password_async(&app, body.current, hash).await? {
        return Err(bad("A senha atual não confere."));
    }
    let hash = hash_password_async(&app, body.new).await?;
    let current = session_token(&headers).map(sha256).unwrap_or_default();
    let conn = app.db();
    conn.execute("UPDATE users SET password_hash = ?1 WHERE id = ?2", params![hash, user.id])?;
    // Trocar a senha derruba os outros aparelhos.
    conn.execute("DELETE FROM sessions WHERE user_id = ?1 AND token_hash <> ?2", params![user.id, current])?;
    Ok(Json(json!({ "ok": true })))
}
