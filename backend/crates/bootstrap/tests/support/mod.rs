//! Arcabouço dos fluxos completos: API de verdade sobre Postgres real, com os e-mails
//! capturados e os arquivos numa pasta temporária.

#![allow(dead_code)] // cada binário de teste usa uma parte diferente deste módulo

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use adapters_postgres::{FlowProbe, PgPool};
use application::modules::auth::EmailSender;
use application::modules::notifications::{AccountMailer, NotificationPayload};
use application::shared::PortError;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};
use bootstrap::{Config, LocalFileStorage, build_router_with_ports};
use domain::modules::auth::{AccessCode, Email};
use domain::modules::notifications::NotificationKind;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};
use tower::ServiceExt;
use uuid::Uuid;

pub const PDF: &[u8] = b"%PDF-1.7 comprovante de teste";
const BOUNDARY: &str = "X-FLOW-BOUNDARY";

/// E-mail de acesso capturado em vez de enviado.
#[derive(Clone, Default)]
pub struct CapturedEmails(Arc<Mutex<Vec<(String, String)>>>);

impl CapturedEmails {
    /// Último `(token do link, código)` enviado.
    pub fn last(&self) -> (String, String) {
        self.0
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("an access email was sent")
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

type Sent = (NotificationKind, BTreeMap<String, String>);

/// E-mails da conta capturados em vez de enviados.
#[derive(Clone, Default)]
pub struct CapturedMails(Arc<Mutex<Vec<Sent>>>);

impl CapturedMails {
    pub fn kinds(&self) -> Vec<NotificationKind> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .map(|(kind, _)| *kind)
            .collect()
    }
}

#[async_trait]
impl AccountMailer for CapturedMails {
    async fn send(
        &self,
        _to: &Email,
        kind: NotificationKind,
        payload: &NotificationPayload,
    ) -> Result<(), PortError> {
        let fields = payload
            .fields()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        self.0.lock().unwrap().push((kind, fields));
        Ok(())
    }
}

pub struct World {
    pub app: Router,
    pub config: Config,
    pub pool: PgPool,
    pub emails: CapturedEmails,
    pub mails: CapturedMails,
    pub storage_dir: PathBuf,
    _container: ContainerAsync<Postgres>,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.storage_dir);
    }
}

pub async fn world() -> World {
    let container = Postgres::default()
        .with_tag("17")
        .start()
        .await
        .expect("postgres container must start (is DOCKER_HOST pointing to podman?)");
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = adapters_postgres::connect(&url).await.unwrap();
    adapters_postgres::migrate(&pool).await.unwrap();

    let storage_dir = std::env::temp_dir().join(format!("medsafari-flow-{}", Uuid::new_v4()));
    let storage_text = storage_dir.to_string_lossy().to_string();
    let config = Config::from_lookup(|key| {
        match key {
            "DATABASE_URL" => Some(url.as_str()),
            "AUTH_SECRET" => Some("0123456789abcdef0123456789abcdef"),
            "TERMS_VERSION" => Some("1"),
            "PRIVACY_VERSION" => Some("1"),
            "PUBLIC_DISPLAY_TERMS_VERSION" => Some("1"),
            "STORAGE_DIR" => Some(storage_text.as_str()),
            "APP_ENV" => Some("dev"),
            _ => None,
        }
        .map(str::to_string)
    })
    .unwrap();
    let emails = CapturedEmails::default();
    let mails = CapturedMails::default();
    let app = build_router_with_ports(
        &config,
        pool.clone(),
        Arc::new(emails.clone()),
        Arc::new(mails.clone()),
        Arc::new(LocalFileStorage::new(storage_dir.clone())),
    );
    World {
        app,
        config,
        pool,
        emails,
        mails,
        storage_dir,
        _container: container,
    }
}

pub async fn call(
    world: &World,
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
    world.app.clone().oneshot(request.unwrap()).await.unwrap()
}

pub async fn upload(
    world: &World,
    cookie: &str,
    fields: &[(&str, &str)],
    file: &[u8],
) -> Response<Body> {
    let mut body: Vec<u8> = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"carteira.pdf\"\r\nContent-Type: application/pdf\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/verifications")
        .header(header::COOKIE, cookie)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap();
    world.app.clone().oneshot(request).await.unwrap()
}

pub async fn bytes_of(response: Response<Body>) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec()
}

pub async fn json_of(response: Response<Body>) -> Value {
    serde_json::from_slice(&bytes_of(response).await).unwrap_or(Value::Null)
}

/// `session=<token>` pronto para reenviar como `Cookie`.
pub fn session_cookie(response: &Response<Body>) -> String {
    let header = response
        .headers()
        .get(header::SET_COOKIE)
        .expect("Set-Cookie present")
        .to_str()
        .unwrap();
    header.split(';').next().unwrap().to_string()
}

/// Pede acesso, confirma pelo código e, se a conta é nova, aceita os termos.
/// Devolve a resposta final do `verify` ou do `signup`.
pub async fn login_response(world: &World, email: &str) -> Response<Body> {
    let requested = call(
        world,
        Method::POST,
        "/api/auth/access-requests",
        None,
        Some(json!({"email": email})),
    )
    .await;
    assert_eq!(requested.status(), StatusCode::ACCEPTED);
    let (_, code) = world.emails.last();
    let verify = call(
        world,
        Method::POST,
        "/api/auth/verify",
        None,
        Some(json!({"email": email, "code": code})),
    )
    .await;
    if verify.status() != StatusCode::OK {
        return verify;
    }
    let verify_cookie = verify.headers().get(header::SET_COOKIE).cloned();
    let body = json_of(verify).await;
    if body["status"] == "terms_required" {
        return call(
            world,
            Method::POST,
            "/api/auth/signup",
            None,
            Some(json!({
                "signup_token": body["signup_token"],
                "accepted": {"termos": "1", "privacidade": "1"},
                "display_name": "Teste"
            })),
        )
        .await;
    }
    let mut response = Response::new(Body::empty());
    if let Some(cookie) = verify_cookie {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    response
}

pub async fn login(world: &World, email: &str) -> String {
    let response = login_response(world, email).await;
    assert!(
        response.status().is_success(),
        "login failed: {}",
        response.status()
    );
    session_cookie(&response)
}

pub async fn make_staff(world: &World, email: &str) {
    FlowProbe::new(world.pool.clone())
        .grant_staff(email)
        .await
        .unwrap();
}

/// Informa um CRM e envia a carteira; devolve `(id do CRM, id da verificação)`.
pub async fn submit_crm(world: &World, cookie: &str, number: &str, uf: &str) -> (String, String) {
    let crm = call(
        world,
        Method::POST,
        "/api/profile/crm-registrations",
        Some(cookie),
        Some(json!({"number": number, "uf": uf})),
    )
    .await;
    assert_eq!(crm.status(), StatusCode::CREATED);
    let crm_id = json_of(crm).await["id"].as_str().unwrap().to_string();
    let sent = upload(
        world,
        cookie,
        &[("item_type", "crm"), ("item_id", crm_id.as_str())],
        PDF,
    )
    .await;
    assert_eq!(sent.status(), StatusCode::CREATED);
    let verification_id = json_of(sent).await["id"].as_str().unwrap().to_string();
    (crm_id, verification_id)
}

pub async fn save_profile(world: &World, cookie: &str, name: &str) {
    let universities = json_of(
        call(
            world,
            Method::GET,
            "/api/reference/universities?q=Paulo",
            Some(cookie),
            None,
        )
        .await,
    )
    .await;
    let university_id = universities[0]["id"].as_str().unwrap().to_string();
    let saved = call(
        world,
        Method::PUT,
        "/api/profile",
        Some(cookie),
        Some(json!({
            "full_name": name,
            "situation": "medico",
            "university_id": university_id,
            "graduation_year": 2020
        })),
    )
    .await;
    assert_eq!(saved.status(), StatusCode::OK);
}

pub async fn approve_crm(
    world: &World,
    staff: &str,
    verification_id: &str,
    name: &str,
) -> StatusCode {
    call(
        world,
        Method::POST,
        &format!("/api/staff/verifications/{verification_id}/approve"),
        Some(staff),
        Some(json!({"registry_name": name, "observed_status": "ativa", "rqe_specialties": ["Cardiologia"]})),
    )
    .await
    .status()
}
