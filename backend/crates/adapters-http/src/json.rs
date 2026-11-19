//! Extrator de JSON que devolve `problem+json` quando o corpo é inválido.

use axum::{
    Json,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde::de::DeserializeOwned;

use crate::ApiError;

pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => {
                let status: StatusCode = rejection.status();
                Err(ApiError::problem(
                    status,
                    "Invalid Request",
                    "The request body is invalid.",
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, body::Body, http::Request, routing::post};
    use http_body_util::BodyExt;
    use serde::Deserialize;
    use tower::ServiceExt;

    #[derive(Deserialize)]
    struct Body1 {
        #[allow(dead_code)]
        email: String,
    }

    async fn echo(ApiJson(_): ApiJson<Body1>) -> StatusCode {
        StatusCode::NO_CONTENT
    }

    async fn call(content_type: Option<&str>, body: &str) -> (StatusCode, String, String) {
        let mut builder = Request::builder().method("POST").uri("/x");
        if let Some(value) = content_type {
            builder = builder.header("content-type", value);
        }
        let response = Router::new()
            .route("/x", post(echo))
            .oneshot(builder.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let content_type = response
            .headers()
            .get("content-type")
            .map(|v| v.to_str().unwrap().to_string())
            .unwrap_or_default();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            content_type,
            String::from_utf8(bytes.to_vec()).unwrap(),
        )
    }

    #[tokio::test]
    async fn ac_04_br_24_malformed_body_is_problem_json() {
        let (status, content_type, body) = call(Some("application/json"), "{nao e json").await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(content_type, "application/problem+json");
        assert!(body.contains("Invalid Request"));
    }

    #[tokio::test]
    async fn ac_04_br_24_missing_field_is_422_problem_json() {
        let (status, content_type, _) = call(Some("application/json"), "{}").await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type, "application/problem+json");
    }

    #[tokio::test]
    async fn ac_04_br_24_wrong_content_type_is_problem_json() {
        let (status, content_type, _) = call(Some("text/plain"), "{\"email\":\"a\"}").await;

        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(content_type, "application/problem+json");
    }

    #[tokio::test]
    async fn ac_01_br_03_valid_body_passes_through() {
        let (status, _, _) =
            call(Some("application/json"), "{\"email\":\"ana@exemplo.com\"}").await;

        assert_eq!(status, StatusCode::NO_CONTENT);
    }
}
