//! Montagem compartilhada dos testes de rota: portas mockadas ligadas aos casos de uso reais.

use std::sync::Arc;

use application::AuthSettings;
use application::modules::auth::{
    AcceptTerms, CompleteSignup, MockEmailSender, MockIdGenerator, MockLoginRequestRepository,
    MockPendingSignupRepository, MockSecretGenerator, MockSessionRepository, MockTermsPolicy,
    MockTokenHasher, MockUserRepository, RequestAccess, SessionRecord, SessionService,
    TermsVersions, VerifyAccess,
};
use application::modules::progress::{MockAttemptRepository, RecordAttempt, SyncProgress};
use application::shared::MockClock;
use domain::modules::auth::{AccessCode, AccountStatus, DocumentVersion, SessionPolicy};
use time::{OffsetDateTime, macros::datetime};
use uuid::Uuid;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, header},
};
use domain::modules::auth::{SessionId, UserId};
use http_body_util::BodyExt;
use serde_json::Value;
use time::Duration;
use tower::ServiceExt;

use crate::AuthApi;

pub const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

pub fn versions(termos: &str, privacidade: &str) -> TermsVersions {
    TermsVersions {
        termos: DocumentVersion::new(termos).unwrap(),
        privacidade: DocumentVersion::new(privacidade).unwrap(),
    }
}

/// Portas mockadas sem expectativas; cada teste configura só o que usa.
pub struct Ports {
    pub requests: MockLoginRequestRepository,
    pub pending: MockPendingSignupRepository,
    pub users: MockUserRepository,
    pub sessions: MockSessionRepository,
    pub attempts: MockAttemptRepository,
    pub email: MockEmailSender,
    pub trusted_ip_header: Option<String>,
}

impl Ports {
    pub fn new() -> Self {
        Self {
            requests: MockLoginRequestRepository::new(),
            pending: MockPendingSignupRepository::new(),
            users: MockUserRepository::new(),
            sessions: MockSessionRepository::new(),
            attempts: MockAttemptRepository::new(),
            email: MockEmailSender::new(),
            trusted_ip_header: None,
        }
    }

    /// Relógio em `NOW`, hash `h:<valor>`, termos vigentes `2`/`2`, token `tok`,
    /// código `483920` e UUID fixo `5`.
    pub fn api(self) -> Arc<AuthApi> {
        let mut clock = MockClock::new();
        clock.expect_now().returning(|| NOW);
        let mut hasher = MockTokenHasher::new();
        hasher.expect_hash().returning(|value| format!("h:{value}"));
        let mut secrets = MockSecretGenerator::new();
        secrets.expect_token().returning(|| "tok".to_string());
        secrets
            .expect_code()
            .returning(|| AccessCode::parse("483920").unwrap());
        let mut ids = MockIdGenerator::new();
        ids.expect_uuid().returning(|| Uuid::from_u128(5));
        let mut terms = MockTermsPolicy::new();
        terms.expect_current().returning(|| versions("2", "2"));

        let clock = Arc::new(clock);
        let hasher = Arc::new(hasher);
        let secrets = Arc::new(secrets);
        let ids = Arc::new(ids);
        let terms = Arc::new(terms);
        let requests = Arc::new(self.requests);
        let pending = Arc::new(self.pending);
        let users = Arc::new(self.users);
        let attempts = Arc::new(self.attempts);
        let settings = AuthSettings::default();

        let sessions = Arc::new(SessionService::new(
            Arc::new(self.sessions),
            users.clone(),
            secrets.clone(),
            hasher.clone(),
            clock.clone(),
            ids.clone(),
            terms.clone(),
            SessionPolicy::default(),
        ));
        Arc::new(AuthApi {
            request_access: Arc::new(RequestAccess::new(
                requests.clone(),
                secrets.clone(),
                hasher.clone(),
                ids.clone(),
                Arc::new(self.email),
                clock.clone(),
                settings.clone(),
            )),
            verify: Arc::new(VerifyAccess::new(
                requests,
                pending.clone(),
                users.clone(),
                sessions.clone(),
                secrets,
                hasher.clone(),
                clock.clone(),
                terms.clone(),
                settings.clone(),
            )),
            signup: Arc::new(CompleteSignup::new(
                pending,
                users.clone(),
                sessions.clone(),
                ids,
                hasher,
                clock.clone(),
                terms.clone(),
            )),
            accept_terms: Arc::new(AcceptTerms::new(users, clock.clone(), terms)),
            sync: Arc::new(SyncProgress::new(attempts.clone(), clock.clone(), settings)),
            record: Arc::new(RecordAttempt::new(attempts, clock)),
            sessions,
            client_ip_header: self.trusted_ip_header,
        })
    }
}

pub const COOKIE: &str = "session=tok";

pub fn record() -> SessionRecord {
    SessionRecord {
        id: SessionId(Uuid::from_u128(2)),
        user_id: UserId(Uuid::from_u128(1)),
        created_at: NOW - Duration::days(1),
        expires_at: NOW + Duration::days(29),
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

/// Sessão válida (cookie `session=tok`); `accepted` define se há termos pendentes.
pub fn authed(accepted: Option<TermsVersions>) -> Ports {
    let mut ports = Ports::new();
    ports
        .sessions
        .expect_find_active()
        .withf(|hash, now| hash == "h:tok" && *now == NOW)
        .returning(|_, _| Ok(Some(record())));
    ports.sessions.expect_touch().returning(|_, _, _| Ok(()));
    ports
        .users
        .expect_latest_accepted()
        .returning(move |_| Ok(accepted.clone()));
    ports
}

pub async fn send(
    app: Router,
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
    app.oneshot(request.unwrap()).await.unwrap()
}

pub async fn body_of(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}
