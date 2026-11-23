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
