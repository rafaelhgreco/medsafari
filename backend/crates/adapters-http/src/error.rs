use application::GetHealthError;
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// Corpo de erro no formato RFC 7807.
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
}

pub struct ApiError(pub GetHealthError);

impl From<GetHealthError> for ApiError {
    fn from(error: GetHealthError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // O detalhe é fixo de propósito: a causa interna não pode vazar para o cliente.
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        let problem = Problem {
            kind: "about:blank".to_string(),
            title: "Internal error".to_string(),
            status: status.as_u16(),
            detail: "The server could not complete the request.".to_string(),
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}
