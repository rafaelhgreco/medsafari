use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State, http::StatusCode};

use crate::error::*;
use crate::modules::account::dtos::*;
use crate::{AccountApi, ApiError, ApiJson, Problem};

/// Pausa reversível: encerra as sessões e tira o autor do ar.
#[utoipa::path(
    post,
    path = "/api/account/deactivate",
    security(("session" = [])),
    responses(
        (status = 204, description = "Account deactivated"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn deactivate_account(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<StatusCode, ApiError> {
    api.deactivate
        .execute(&principal)
        .await
        .map_err(account_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Reativa a conta desativada; a única ação da conta desativada, além de sair.
#[utoipa::path(
    post,
    path = "/api/account/reactivate",
    security(("session" = [])),
    responses(
        (status = 204, description = "Account reactivated"),
        (status = 409, description = "The account is not deactivated", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn reactivate_account(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<StatusCode, ApiError> {
    api.reactivate
        .execute(&principal)
        .await
        .map_err(account_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Agenda a exclusão da conta; entrar de novo antes do prazo cancela.
#[utoipa::path(
    post,
    path = "/api/account/deletion",
    request_body = ScheduleDeletionBody,
    security(("session" = [])),
    responses(
        (status = 202, description = "Deletion scheduled", body = DeletionScheduledResponse),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "The typed email does not match", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn schedule_account_deletion(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<ScheduleDeletionBody>,
) -> Result<(StatusCode, Json<DeletionScheduledResponse>), ApiError> {
    let due = api
        .schedule_deletion
        .execute(&principal, &body.email_confirmation)
        .await
        .map_err(account_error)?;
    Ok((
        StatusCode::ACCEPTED,
        Json(DeletionScheduledResponse::new(due)),
    ))
}

/// O que a tela de exclusão oferece antes de apagar: exportar, desativar e Minhas questões.
#[utoipa::path(
    get,
    path = "/api/account/deletion-options",
    security(("session" = [])),
    responses(
        (status = 200, description = "The options", body = DeletionOptionsResponse),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn get_deletion_options(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<DeletionOptionsResponse>, ApiError> {
    let options = api
        .deletion_options
        .execute(&principal)
        .map_err(account_error)?;
    Ok(Json(options.into()))
}

#[cfg(test)]
#[path = "__tests__/account.controller.test.rs"]
mod tests;
