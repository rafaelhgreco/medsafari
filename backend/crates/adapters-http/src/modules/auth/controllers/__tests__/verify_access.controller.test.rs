use crate::test_support::{NOW, Ports};

use application::modules::auth::{CodeOutcome, ConsumeOutcome, User};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};

use domain::modules::auth::{AccountStatus, Email, UserId};

use http_body_util::BodyExt;

use serde_json::{Value, json};

use time::Duration;

use tower::ServiceExt;

use uuid::Uuid;

fn email() -> Email {
    Email::parse("ana@exemplo.com").unwrap()
}

fn user() -> User {
    User {
        id: UserId(Uuid::from_u128(1)),
        email: email(),
        display_name: None,
    }
}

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

fn code_ports(outcome: CodeOutcome) -> Ports {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_count_code_attempts_by_ip_since()
        .returning(|_, _| Ok(0));
    ports
        .requests
        .expect_log_code_attempt()
        .returning(|_, _| Ok(()));
    ports
        .requests
        .expect_verify_code()
        .returning(move |_, _, _, _| Ok(outcome.clone()));
    ports
}

fn existing_user(ports: Ports) -> Ports {
    existing_user_in(ports, AccountStatus::Ativa)
}

fn existing_user_in(mut ports: Ports, status: AccountStatus) -> Ports {
    ports
        .users
        .expect_find_by_email()
        .returning(|_| Ok(Some(user())));
    ports
        .users
        .expect_find_account_status()
        .returning(move |_| Ok(Some(status)));
    ports.sessions.expect_insert().returning(|_| Ok(()));
    ports
}

#[tokio::test]
async fn ac_08_br_06_verify_token_sets_session_cookie_without_token_in_body() {
    let mut ports = existing_user(Ports::new());
    ports
        .requests
        .expect_consume_by_token()
        .withf(|hash, now| hash == "h:link-token" && *now == NOW)
        .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));

    let response = post(
        app(ports),
        "/api/auth/verify",
        json!({"token": "link-token"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(cookie.starts_with("session=tok;"));
    assert!(cookie.contains("HttpOnly"));
    let body = body_of(response).await;
    assert_eq!(body, json!({"status": "authenticated"}));
}

#[tokio::test]
async fn ac_09_br_06_verify_code_returns_authenticated() {
    let ports = existing_user(code_ports(CodeOutcome::Consumed));

    let response = post(
        app(ports),
        "/api/auth/verify",
        json!({"email": "ana@exemplo.com", "code": "483920"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().contains_key(header::SET_COOKIE));
    assert_eq!(body_of(response).await["status"], "authenticated");
}

#[tokio::test]
async fn ac_15_br_21_verify_for_unknown_email_returns_terms_required() {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_consume_by_token()
        .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));
    ports.users.expect_find_by_email().returning(|_| Ok(None));
    ports.pending.expect_insert().returning(|_, _, _| Ok(()));

    let response = post(
        app(ports),
        "/api/auth/verify",
        json!({"token": "link-token"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(!response.headers().contains_key(header::SET_COOKIE));
    let expires = (NOW + Duration::minutes(15))
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    assert_eq!(
        body_of(response).await,
        json!({
            "status": "terms_required",
            "signup_token": "tok",
            "expires_at": expires,
            "terms": {"termos": "2", "privacidade": "2"}
        })
    );
}

#[tokio::test]
async fn ac_10_br_06_used_token_is_410() {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_consume_by_token()
        .returning(|_, _| Ok(ConsumeOutcome::Gone));

    let response = post(app(ports), "/api/auth/verify", json!({"token": "usado"})).await;

    assert_eq!(response.status(), StatusCode::GONE);
    assert_eq!(content_type(&response), "application/problem+json");
}

#[tokio::test]
async fn ac_11_br_06_expired_code_is_410() {
    let response = post(
        app(code_ports(CodeOutcome::Gone)),
        "/api/auth/verify",
        json!({"email": "ana@exemplo.com", "code": "483920"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::GONE);
}

#[tokio::test]
async fn ac_12_br_07_wrong_code_is_422_with_attempts_remaining() {
    let response = post(
        app(code_ports(CodeOutcome::Wrong { remaining: 3 })),
        "/api/auth/verify",
        json!({"email": "ana@exemplo.com", "code": "000000"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = body_of(response).await;
    assert_eq!(body["attempts_remaining"], 3);
}

#[tokio::test]
async fn ac_12_br_07_malformed_code_is_422_without_attempts_remaining() {
    let response = post(
        app(Ports::new()),
        "/api/auth/verify",
        json!({"email": "ana@exemplo.com", "code": "abc"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_of(response).await.get("attempts_remaining").is_none());
}

#[tokio::test]
async fn ac_14_br_09_ip_limit_is_429() {
    let mut ports = Ports::new();
    ports
        .requests
        .expect_count_code_attempts_by_ip_since()
        .returning(|_, _| Ok(30));

    let response = post(
        app(ports),
        "/api/auth/verify",
        json!({"email": "ana@exemplo.com", "code": "483920"}),
    )
    .await;

    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn ac_08_br_06_verify_without_credential_is_422() {
    for body in [
        json!({}),
        json!({"email": "ana@exemplo.com"}),
        json!({"code": "483920"}),
    ] {
        let response = post(app(Ports::new()), "/api/auth/verify", body).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn br_35_verify_for_a_suspended_account_is_403_without_cookie() {
    let mut ports = existing_user_in(Ports::new(), AccountStatus::Suspensa);
    ports
        .requests
        .expect_consume_by_token()
        .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));

    let response = post(app(ports), "/api/auth/verify", json!({"token": "t"})).await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(response.headers().get(header::SET_COOKIE).is_none());
    assert_eq!(content_type(&response), "application/problem+json");
}
