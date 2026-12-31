use std::{collections::HashMap, env, fs, path::PathBuf};

/// Configuração lida das variáveis de ambiente (e de um `.env` local, se existir).
#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub database_path: PathBuf,
    pub static_dir: PathBuf,
    pub app_url: String,
    pub cookie_secure: bool,
    pub admin_name: String,
    pub admin_username: String,
    pub admin_password: String,
    pub admin_phone: String,
    pub internal_token: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub gemini_fallback_model: String,
    pub gemini_base_url: String,
}

impl Config {
    pub fn load() -> Self {
        let file = read_env_file(".env");
        let get = |key: &str, default: &str| -> String {
            env::var(key)
                .ok()
                .or_else(|| file.get(key).cloned())
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| default.to_string())
        };
        let app_url = get("APP_URL", "http://localhost:8080")
            .trim_end_matches('/')
            .to_string();
        Self {
            port: get("PORT", "8080").parse().unwrap_or(8080),
            database_path: get("DATABASE_PATH", "data/financeiro.db").into(),
            static_dir: get("STATIC_DIR", "../frontend/dist").into(),
            // Só desliga o cookie seguro em desenvolvimento local.
            cookie_secure: !app_url.starts_with("http://localhost")
                && !app_url.starts_with("http://127.0.0.1"),
            app_url,
            admin_name: get("ADMIN_NAME", "Administrador"),
            admin_username: get("ADMIN_USERNAME", "admin"),
            admin_password: get("ADMIN_PASSWORD", ""),
            admin_phone: get("ADMIN_PHONE", ""),
            internal_token: get("INTERNAL_TOKEN", ""),
            gemini_api_key: get("GEMINI_API_KEY", ""),
            gemini_model: get("GEMINI_MODEL", "gemini-3.1-flash-lite"),
            gemini_fallback_model: get("GEMINI_FALLBACK_MODEL", "gemini-3.5-flash-lite"),
            gemini_base_url: get(
                "GEMINI_BASE_URL",
                "https://generativelanguage.googleapis.com/v1beta",
            ),
        }
    }
}

fn read_env_file(path: &str) -> HashMap<String, String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string()))
        .collect()
}
