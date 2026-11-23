use crate::test_support::Ports;

use application::modules::auth::User;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};

use domain::modules::auth::Email;

use http_body_util::BodyExt;

use serde_json::{Value, json};

use tower::ServiceExt;

fn email() -> Email {
    Email::parse("ana@exemplo.com").unwrap()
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

fn signup_body(termos: &str) -> Value {
    json!({
        "signup_token": "signup-tok",
        "accepted": {"termos": termos, "privacidade": "2"},
        "display_name": "Ana"
    })
}

fn signup_ports() -> Ports {
    let mut ports = Ports::new();
    ports
        .pending
        .expect_consume()
        .withf(|hash, _| hash == "h:signup-tok")
        .returning(|_, _| Ok(Some(email())));
    ports
        .users
        .expect_create_with_acceptances()
        .returning(|new_user, _| {
            Ok(User {
                id: new_user.id,
                email: new_user.email,
                display_name: new_user.display_name,
            })
        });
    ports.sessions.expect_insert().returning(|_| Ok(()));
    ports
}

#[tokio::test]
async fn ac_15_br_13_signup_returns_201_and_cookie() {
    let response = post(app(signup_ports()), "/api/auth/signup", signup_body("2")).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(cookie.starts_with("session=tok;"));
}

#[tokio::test]
async fn ac_16_br_22_signup_with_expired_token_is_410() {
    let mut ports = Ports::new();
    ports.pending.expect_consume().returning(|_, _| Ok(None));

    let response = post(app(ports), "/api/auth/signup", signup_body("2")).await;

    assert_eq!(response.status(), StatusCode::GONE);
}

#[tokio::test]
async fn ac_17_br_13_signup_with_old_version_is_422() {
    let response = post(app(Ports::new()), "/api/auth/signup", signup_body("1")).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Terms Version Mismatch");
}

#[tokio::test]
async fn ac_19_br_13_signup_without_display_name_is_201() {
    let body =
        json!({"signup_token": "signup-tok", "accepted": {"termos": "2", "privacidade": "2"}});

    let response = post(app(signup_ports()), "/api/auth/signup", body).await;

    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn ac_19_br_15_signup_with_81_char_display_name_is_422() {
    let body = json!({
        "signup_token": "signup-tok",
        "accepted": {"termos": "2", "privacidade": "2"},
        "display_name": "a".repeat(81)
    });

    let response = post(app(Ports::new()), "/api/auth/signup", body).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Invalid Display Name");
}
