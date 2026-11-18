use axum::Json;
use utoipa::OpenApi;

use crate::error::Problem;
use crate::health::{__path_health, HealthResponse};

#[derive(OpenApi)]
#[openapi(paths(health), components(schemas(HealthResponse, Problem)))]
pub struct ApiDoc;

pub async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
