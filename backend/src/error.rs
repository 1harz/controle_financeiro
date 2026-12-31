use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound,
    TooManyRequests,
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

pub fn bad(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound,
            rusqlite::Error::SqliteFailure(ref cause, _)
                if cause.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                bad("Já existe um registro igual ou há dados vinculados a ele.")
            }
            other => AppError::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Faça login para continuar.".into()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Você não tem permissão para isso.".into()),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Registro não encontrado.".into()),
            AppError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                "Muitas tentativas. Aguarde 15 minutos.".into(),
            ),
            AppError::Internal(detail) => {
                // O detalhe fica só no log do servidor.
                tracing::error!("erro interno: {detail}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Algo deu errado. Tente novamente.".into())
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
