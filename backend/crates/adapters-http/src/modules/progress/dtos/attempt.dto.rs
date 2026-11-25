use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use axum::http::StatusCode;
use domain::modules::progress::{Attempt, AttemptId};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::ApiError;

/// Uma resposta dada a uma questão, no formato guardado pelo navegador.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AttemptDto {
    pub attempt_id: Uuid,
    pub question_id: String,
    pub selected_option: String,
    pub is_correct: bool,
    /// Momento da resposta, em RFC 3339.
    pub answered_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<Uuid>,
}

pub(crate) fn invalid_request(detail: &'static str) -> ApiError {
    ApiError::problem(StatusCode::UNPROCESSABLE_ENTITY, "Invalid Request", detail)
}

pub(crate) fn to_attempt(dto: AttemptDto, device_id: Option<Uuid>) -> Result<Attempt, ApiError> {
    if dto.question_id.trim().is_empty() || dto.selected_option.trim().is_empty() {
        return Err(invalid_request(
            "question_id and selected_option are required.",
        ));
    }
    let answered_at = OffsetDateTime::parse(&dto.answered_at, &Rfc3339)
        .map_err(|_| invalid_request("answered_at must be an RFC 3339 timestamp."))?;
    Ok(Attempt {
        attempt_id: AttemptId(dto.attempt_id),
        question_id: dto.question_id,
        selected_option: dto.selected_option,
        is_correct: dto.is_correct,
        answered_at,
        device_id: device_id.or(dto.device_id),
    })
}

pub(crate) fn to_dto(attempt: Attempt) -> Result<AttemptDto, ApiError> {
    Ok(AttemptDto {
        attempt_id: attempt.attempt_id.0,
        question_id: attempt.question_id,
        selected_option: attempt.selected_option,
        is_correct: attempt.is_correct,
        answered_at: attempt
            .answered_at
            .format(&Rfc3339)
            .map_err(|_| ApiError::Internal)?,
        device_id: None,
    })
}
