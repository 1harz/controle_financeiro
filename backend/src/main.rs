mod ai;
mod api;
mod auth;
mod config;
mod dates;
mod db;
mod error;
mod finance;
mod rules;
#[cfg(test)]
mod tests;
mod text;
mod whatsapp;

use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use axum::{
    Router,
    extract::Request,
    http::{HeaderName, HeaderValue, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use rusqlite::Connection;
use tower_http::{
    compression::CompressionLayer,
    limit::RequestBodyLimitLayer,
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};

use crate::{config::Config, error::AppResult};

pub struct App {
    db: Mutex<Connection>,
    pub cfg: Config,
    pub http: reqwest::Client,
    pub logins: Mutex<auth::LoginLimiter>,
    pub password_slot: tokio::sync::Semaphore,
    pub dummy_hash: String,
}

pub type Shared = Arc<App>;

impl App {
    pub fn new(cfg: Config, conn: Connection) -> AppResult<Shared> {
        db::seed_owner(&conn, &cfg)?;
        Ok(Arc::new(Self {
            db: Mutex::new(conn),
            cfg,
            http: reqwest::Client::new(),
            logins: Mutex::default(),
            password_slot: tokio::sync::Semaphore::new(1),
            dummy_hash: auth::hash_password("senha que ninguém usa")?,
        }))
    }

    /// Uma conexão basta: as consultas levam microssegundos e o SQLite só aceita um escritor.
    pub fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
}

const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
                   connect-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

pub fn router(app: Shared) -> Router {
    let index = app.cfg.static_dir.join("index.html");
    let files = ServeDir::new(&app.cfg.static_dir).fallback(ServeFile::new(index));
    let header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    let api = api::router()
        .fallback(|| async { error::AppError::NotFound })
        .layer(middleware::from_fn(auth::block_cross_site));
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/internal/whatsapp", post(whatsapp::receive))
        .nest("/api", api)
        .fallback_service(files)
        .layer(middleware::from_fn(cache_policy))
        .layer(header(header::CONTENT_SECURITY_POLICY, CSP))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::REFERRER_POLICY, "same-origin"))
        .layer(header(header::STRICT_TRANSPORT_SECURITY, "max-age=31536000"))
        .layer(CompressionLayer::new())
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .with_state(app)
}

/// Arquivos com hash no nome ficam em cache para sempre; dados financeiros, nunca.
async fn cache_policy(request: Request, next: Next) -> Response {
    let asset = request.uri().path().starts_with("/assets/");
    let api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;
    let html = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes().starts_with(b"text/html"));
    if asset && html {
        // Arquivo antigo depois de um deploy: 404 em vez da página inicial.
        return error::AppError::NotFound.into_response();
    }
    let policy = if api {
        "no-store"
    } else if asset {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(policy));
    response
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().with_target(false).init();
    let cfg = Config::load();
    if cfg.internal_token.is_empty() {
        tracing::warn!("INTERNAL_TOKEN vazio: o WhatsApp fica desligado");
    }
    if cfg.gemini_api_key.is_empty() {
        tracing::warn!("GEMINI_API_KEY vazia: só o formato curto e as regras locais funcionam");
    }
    let port = cfg.port;
    let conn = db::open(&cfg.database_path).map_err(|e| format!("{e:?}"))?;
    let app = App::new(cfg, conn).map_err(|e| format!("{e:?}"))?;

    let jobs = app.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(1800));
        loop {
            tick.tick().await;
            let app = jobs.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let conn = app.db();
                match db::run_recurring(&conn, dates::today()) {
                    Ok(0) => {}
                    Ok(count) => tracing::info!("{count} conta(s) fixa(s) lançada(s)"),
                    Err(error) => tracing::error!("contas fixas: {error:?}"),
                }
                if let Err(error) = db::maintenance(&conn, &app.cfg.database_path) {
                    tracing::error!("manutenção: {error:?}");
                }
            })
            .await;
        }
    });

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("financeiro no ar na porta {port}");
    axum::serve(listener, router(app)).with_graceful_shutdown(shutdown()).await?;
    Ok(())
}

async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate()).expect("sinal SIGTERM");
        tokio::select! { _ = interrupt => {}, _ = terminate.recv() => {} }
    }
    #[cfg(not(unix))]
    interrupt.await;
}
