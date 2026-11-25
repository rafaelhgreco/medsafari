use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::error::*;
use crate::modules::privacy::dtos::*;
use crate::{AccountApi, ApiError, Problem};

/// Página pública do autor; só existe no modo público e com a conta ativa.
#[utoipa::path(
    get,
    path = "/api/authors/{public_id}",
    params(("public_id" = Uuid, Path, description = "Public id of the author")),
    responses(
        (status = 200, description = "The public page", body = PublicAuthorResponse),
        (status = 404, description = "Hidden, deactivated, deleted or unknown author", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn get_public_author(
    State(api): State<Arc<AccountApi>>,
    Path(public_id): Path<Uuid>,
) -> Result<Json<PublicAuthorResponse>, ApiError> {
    let page = api
        .public_author
        .execute(public_id)
        .await
        .map_err(privacy_error)?;
    Ok(Json(page.into()))
}

#[cfg(test)]
#[path = "__tests__/public_author.controller.test.rs"]
mod tests;
