use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State};

use crate::error::*;
use crate::modules::auth::dtos::*;
use crate::{ApiError, AuthApi, Problem};

/// Informa o usuário da sessão e se há termos novos a aceitar.
#[utoipa::path(
    get,
    path = "/api/auth/session",
    security(("session" = [])),
    responses(
        (status = 200, description = "Current session", body = SessionResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn session_info(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<SessionResponse>, ApiError> {
    let view = api.sessions.get(&principal).await.map_err(session_error)?;
    Ok(Json(SessionResponse {
        email: view.email.as_str().to_string(),
        display_name: view.display_name,
        terms_pending: view.terms_pending,
        account_status: principal.account_status.as_str().to_string(),
        is_staff: principal.is_staff,
        current_terms: TermsDto {
            termos: view.current_terms.termos.as_str().to_string(),
            privacidade: view.current_terms.privacidade.as_str().to_string(),
        },
    }))
}

#[cfg(test)]
#[path = "__tests__/session.controller.test.rs"]
mod tests;
