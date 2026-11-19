use crate::test_support::Ports;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};

use http_body_util::BodyExt;

use serde_json::{Value, json};

use tower::ServiceExt;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

async fn post(app: Router, uri: &str, body: Value) -> Response<Body> {
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::USER_AGENT,
            "Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0",
        )
        .body(Body::from(body.to_string()))
        .unwrap();
    app.oneshot(request).await.unwrap()
}

async fn body_of(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn content_type(response: &Response<Body>) -> String {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string()
}

fn sending_ports() -> Ports {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_count_by_email_since()
        .returning(|_, _| Ok(0));
    ports
        .requests
        .expect_count_by_ip_since()
        .returning(|_, _| Ok(0));
    ports
        .requests
        .expect_invalidate_open()
        .returning(|_, _| Ok(()));
    ports.requests.expect_insert().returning(|_| Ok(()));
    ports
        .email
        .expect_send_access()
        .returning(|_, _, _, _| Ok(()));
    ports
}

fn limited_ports() -> Ports {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_count_by_email_since()
        .returning(|_, _| Ok(3));
    ports
        .requests
        .expect_count_by_ip_since()
        .returning(|_, _| Ok(0));
    ports
}

#[tokio::test]
async fn ac_02_br_04_access_response_is_identical_for_sent_and_rate_limited() {
    let sent = post(
        app(sending_ports()),
        "/api/auth/access-requests",
        json!({"email": "ana@exemplo.com"}),
    )
    .await;
    let limited = post(
        app(limited_ports()),
        "/api/auth/access-requests",
        json!({"email": "ana@exemplo.com"}),
    )
    .await;

    assert_eq!(sent.status(), StatusCode::ACCEPTED);
    assert_eq!(limited.status(), sent.status());
    let (sent, limited) = (body_of(sent).await, body_of(limited).await);
    assert_eq!(sent, limited);
    assert!(
        sent["message"]
            .as_str()
            .unwrap()
            .contains("Se este e-mail puder ser usado")
    );
}

#[tokio::test]
async fn ac_04_br_24_invalid_email_is_422_invalid_email_format() {
    let response = post(
        app(Ports::new()),
        "/api/auth/access-requests",
        json!({"email": "nao-e-email"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(content_type(&response), "application/problem+json");
    let body = body_of(response).await;
    assert_eq!(body["title"], "Invalid Email Format");
    assert_eq!(body["status"], 422);
}
