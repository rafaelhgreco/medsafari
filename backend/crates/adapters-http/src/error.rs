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
    /// Tentativas de código que ainda restam (só em erro de código).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts_remaining: Option<u8>,
}

/// Erro de API: vira `application/problem+json`. A causa interna nunca vai ao cliente.
#[derive(Debug)]
pub enum ApiError {
    Problem {
        status: StatusCode,
        title: &'static str,
        detail: String,
        attempts_remaining: Option<u8>,
    },
    Internal,
}

impl ApiError {
    pub fn problem(status: StatusCode, title: &'static str, detail: impl Into<String>) -> Self {
        Self::Problem {
            status,
            title,
            detail: detail.into(),
            attempts_remaining: None,
        }
    }

    pub fn with_attempts_remaining(mut self, remaining: u8) -> Self {
        if let Self::Problem {
            attempts_remaining, ..
        } = &mut self
        {
            *attempts_remaining = Some(remaining);
        }
        self
    }
}

impl From<GetHealthError> for ApiError {
    fn from(_: GetHealthError) -> Self {
        Self::Internal
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, detail, attempts_remaining) = match self {
            Self::Problem {
                status,
                title,
                detail,
                attempts_remaining,
            } => (status, title, detail, attempts_remaining),
            // O detalhe é fixo de propósito: a causa interna não pode vazar para o cliente.
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error",
                "The server could not complete the request.".to_string(),
                None,
            ),
        };
        let problem = Problem {
            kind: "about:blank".to_string(),
            title: title.to_string(),
            status: status.as_u16(),
            detail,
            attempts_remaining,
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use serde_json::Value;

    async fn body_of(error: ApiError) -> (StatusCode, String, Value) {
        let response = error.into_response();
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            content_type,
            serde_json::from_slice(&bytes).unwrap(),
        )
    }

    #[tokio::test]
    async fn ac_04_br_24_problem_json_has_type_title_status_detail() {
        let error = ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Email Format",
            "The email address is not valid.",
        );

        let (status, content_type, body) = body_of(error).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["type"], "about:blank");
        assert_eq!(body["title"], "Invalid Email Format");
        assert_eq!(body["status"], 422);
        assert_eq!(body["detail"], "The email address is not valid.");
        assert!(body.get("attempts_remaining").is_none());
    }

    #[tokio::test]
    async fn ac_12_br_07_problem_can_carry_attempts_remaining() {
        let error = ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Code",
            "Wrong code.",
        )
        .with_attempts_remaining(3);

        let (_, _, body) = body_of(error).await;

        assert_eq!(body["attempts_remaining"], 3);
    }

    #[tokio::test]
    async fn ac_02_br_04_internal_error_does_not_leak_cause() {
        let (status, content_type, body) = body_of(ApiError::Internal).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["title"], "Internal error");
        assert_eq!(body["detail"], "The server could not complete the request.");
    }
}
