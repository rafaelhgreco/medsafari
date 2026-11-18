use std::sync::Arc;

use application::GetHealth;
use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::{ApiError, Problem};

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// Informa o estado e a versão da aplicação.
#[utoipa::path(
    get,
    path = "/api/health",
    responses(
        (status = 200, description = "Application is healthy", body = HealthResponse),
        (
            status = 500,
            description = "Internal error",
            body = Problem,
            content_type = "application/problem+json"
        )
    )
)]
pub async fn health(
    State(use_case): State<Arc<GetHealth>>,
) -> Result<Json<HealthResponse>, ApiError> {
    let health = use_case.execute()?;
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        version: health.version.as_str().to_string(),
    }))
}
