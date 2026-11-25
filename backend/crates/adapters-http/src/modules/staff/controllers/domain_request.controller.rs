use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State};

use crate::error::*;
use crate::modules::staff::dtos::*;
use crate::{ApiError, Problem, StaffApi};

/// Domínios de e-mail institucional pedidos por usuários e ainda fora da lista.
#[utoipa::path(
    get,
    path = "/api/staff/domain-requests",
    security(("session" = [])),
    responses(
        (status = 200, description = "Requested domains, most asked first", body = Vec<DomainRequestDto>),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_domain_requests(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<Vec<DomainRequestDto>>, ApiError> {
    let found = api
        .list_domain_requests
        .execute(&principal)
        .await
        .map_err(decision_error)?;
    Ok(Json(found.into_iter().map(Into::into).collect()))
}

#[cfg(test)]
#[path = "__tests__/domain_request.controller.test.rs"]
mod tests;
