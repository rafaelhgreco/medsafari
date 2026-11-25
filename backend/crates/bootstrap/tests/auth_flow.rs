//! Fluxo completo sobre Postgres real: pedido de acesso, confirmação, cadastro,
//! progresso e logout, passando pelo router de verdade.

use std::sync::{Arc, Mutex};

use application::modules::auth::EmailSender;
use application::shared::PortError;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};
use bootstrap::{Config, build_router_with_email};
use domain::modules::auth::{AccessCode, Email};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};
use tower::ServiceExt;
use uuid::Uuid;

const DEVICE: &str = "8f1d2c3e-0000-4000-8000-000000000001";

/// E-mail capturado em vez de enviado.
#[derive(Clone, Default)]
struct CapturedEmails(Arc<Mutex<Vec<(String, String)>>>);

impl CapturedEmails {
    /// Último `(token do link, código)` enviado.
    fn last(&self) -> (String, String) {
        self.0
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("an email was sent")
    }
}

#[async_trait]
impl EmailSender for CapturedEmails {
    async fn send_access(
        &self,
        _to: &Email,
        link: &str,
        code: &AccessCode,
        _valid_minutes: u32,
    ) -> Result<(), PortError> {
        let token = link.split("token=").nth(1).unwrap_or_default().to_string();
        self.0
            .lock()
            .unwrap()
            .push((token, code.as_str().to_string()));
        Ok(())
    }
}

struct World {
    app: Router,
    emails: CapturedEmails,
    _container: ContainerAsync<Postgres>,
}

async fn world() -> World {
    let container = Postgres::default()
        .with_tag("17")
        .start()
        .await
        .expect("postgres container must start (is DOCKER_HOST pointing to podman?)");
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = adapters_postgres::connect(&url).await.unwrap();
    adapters_postgres::migrate(&pool).await.unwrap();

    let config = Config::from_lookup(|key| {
        match key {
            "DATABASE_URL" => Some(url.as_str()),
            "AUTH_SECRET" => Some("0123456789abcdef0123456789abcdef"),
            "TERMS_VERSION" => Some("1"),
            "PRIVACY_VERSION" => Some("1"),
            "PUBLIC_DISPLAY_TERMS_VERSION" => Some("1"),
            "APP_ENV" => Some("dev"),
            _ => None,
        }
        .map(str::to_string)
    })
    .unwrap();
    let emails = CapturedEmails::default();
    let app = build_router_with_email(&config, pool, Arc::new(emails.clone()));
    World {
        app,
        emails,
        _container: container,
    }
}

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Response<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let request = match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    };
    app.clone().oneshot(request.unwrap()).await.unwrap()
}

async fn json_of(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

/// `session=<token>` pronto para reenviar como `Cookie`.
fn session_cookie(response: &Response<Body>) -> String {
    let header = response
        .headers()
        .get(header::SET_COOKIE)
        .expect("Set-Cookie present")
        .to_str()
        .unwrap();
    header.split(';').next().unwrap().to_string()
}

fn attempt(n: u128) -> Value {
    json!({
        "attempt_id": Uuid::from_u128(n).to_string(),
        "question_id": format!("q-{n}"),
        "selected_option": "C",
        "is_correct": true,
        "answered_at": "2026-11-15T12:34:56Z"
    })
}

async fn sync(app: &Router, cookie: &str, range: std::ops::RangeInclusive<u128>) -> Value {
    let attempts: Vec<Value> = range.map(attempt).collect();
    let response = call(
        app,
        Method::POST,
        "/api/progress/sync",
        Some(cookie),
        Some(json!({"schema_version": 1, "device_id": DEVICE, "attempts": attempts})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    json_of(response).await
}

async fn request_access(world: &World) {
    let response = call(
        &world.app,
        Method::POST,
        "/api/auth/access-requests",
        None,
        Some(json!({"email": "ana@exemplo.com"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
}

/// Novo cadastro pelo código; devolve o cookie da sessão.
async fn sign_up(world: &World) -> String {
    request_access(world).await;
    let (_, code) = world.emails.last();
    let verify = call(
        &world.app,
        Method::POST,
        "/api/auth/verify",
        None,
        Some(json!({"email": "ana@exemplo.com", "code": code})),
    )
    .await;
    assert_eq!(verify.status(), StatusCode::OK);
    let body = json_of(verify).await;
    assert_eq!(body["status"], "terms_required");
    let signup = call(
        &world.app,
        Method::POST,
        "/api/auth/signup",
        None,
        Some(json!({
            "signup_token": body["signup_token"],
            "accepted": {"termos": "1", "privacidade": "1"},
            "display_name": "Ana"
        })),
    )
    .await;
    assert_eq!(signup.status(), StatusCode::CREATED);
    session_cookie(&signup)
}

/// Login de conta existente pelo link; devolve o cookie da sessão.
async fn log_in_with_link(world: &World) -> String {
    request_access(world).await;
    let (token, _) = world.emails.last();
    let verify = call(
        &world.app,
        Method::POST,
        "/api/auth/verify",
        None,
        Some(json!({"token": token})),
    )
    .await;
    assert_eq!(verify.status(), StatusCode::OK);
    let cookie = session_cookie(&verify);
    assert_eq!(json_of(verify).await["status"], "authenticated");
    cookie
}

#[tokio::test]
async fn ac_15_br_01_visitor_signs_up_and_keeps_progress() {
    let world = world().await;

    let cookie = sign_up(&world).await;
    let progress = sync(&world.app, &cookie, 1..=12).await;

    assert_eq!(progress["attempts"].as_array().unwrap().len(), 12);
    let session = call(
        &world.app,
        Method::GET,
        "/api/auth/session",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(session.status(), StatusCode::OK);
    let session = json_of(session).await;
    assert_eq!(session["email"], "ana@exemplo.com");
    assert_eq!(session["display_name"], "Ana");
    assert_eq!(session["terms_pending"], false);
}

#[tokio::test]
async fn ac_08_br_16_login_in_second_browser_sums_attempts_without_duplicates() {
    let world = world().await;
    let first = sign_up(&world).await;
    assert_eq!(
        sync(&world.app, &first, 1..=30).await["attempts"]
            .as_array()
            .unwrap()
            .len(),
        30
    );

    let second = log_in_with_link(&world).await;
    let summed = sync(&world.app, &second, 31..=35).await;
    let repeated = sync(&world.app, &second, 31..=35).await;

    assert_eq!(summed["attempts"].as_array().unwrap().len(), 35);
    assert_eq!(repeated["attempts"].as_array().unwrap().len(), 35);
    assert_ne!(first, second);
}

#[tokio::test]
async fn ac_25_br_12_logout_all_invalidates_both_sessions() {
    let world = world().await;
    let first = sign_up(&world).await;
    let second = log_in_with_link(&world).await;

    let logout = call(
        &world.app,
        Method::POST,
        "/api/auth/logout-all",
        Some(&first),
        None,
    )
    .await;

    assert_eq!(logout.status(), StatusCode::NO_CONTENT);
    for cookie in [&first, &second] {
        let session = call(
            &world.app,
            Method::GET,
            "/api/auth/session",
            Some(cookie),
            None,
        )
        .await;
        assert_eq!(session.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn ac_10_br_06_link_can_only_be_used_once_end_to_end() {
    let world = world().await;
    sign_up(&world).await;
    request_access(&world).await;
    let (token, _) = world.emails.last();

    let first = call(
        &world.app,
        Method::POST,
        "/api/auth/verify",
        None,
        Some(json!({"token": token})),
    )
    .await;
    let second = call(
        &world.app,
        Method::POST,
        "/api/auth/verify",
        None,
        Some(json!({"token": token})),
    )
    .await;

    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(second.status(), StatusCode::GONE);
}
