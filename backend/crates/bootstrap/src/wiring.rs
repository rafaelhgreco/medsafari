//! Injeção de dependência manual: adaptadores concretos nos casos de uso.

use std::sync::Arc;

use adapters_http::AuthApi;
use adapters_postgres::{PgPool, PgStore};
use application::{
    AcceptTerms, AuthSettings, CompleteSignup, EmailSender, GetHealth, RecordAttempt,
    RequestAccess, SessionService, SyncProgress, VerifyAccess,
};
use axum::Router;
use domain::SessionPolicy;

use crate::background_email_sender::BackgroundEmailSender;
use crate::cargo_version::CargoVersion;
use crate::config::{Config, EmailProvider};
use crate::env_terms_policy::EnvTermsPolicy;
use crate::hmac_hasher::HmacHasher;
use crate::log_email_sender::LogEmailSender;
use crate::os_id_generator::OsIdGenerator;
use crate::os_secret_generator::OsSecretGenerator;
use crate::system_clock::SystemClock;

/// Injeção de dependência manual: adaptadores concretos nos casos de uso.
pub fn build_router(config: &Config, pool: PgPool) -> Router {
    let email: Arc<dyn EmailSender> = match config.email {
        EmailProvider::DevLog => Arc::new(BackgroundEmailSender::new(Arc::new(LogEmailSender))),
    };
    build_router_with_email(config, pool, email)
}

/// Como `build_router`, mas com o remetente de e-mail escolhido por quem chama
/// (os testes de fluxo completo usam um que captura o link e o código).
pub fn build_router_with_email(
    config: &Config,
    pool: PgPool,
    email: Arc<dyn EmailSender>,
) -> Router {
    let get_health = GetHealth::new(Arc::new(CargoVersion));

    let store = Arc::new(PgStore::new(pool));
    let clock = Arc::new(SystemClock);
    let ids = Arc::new(OsIdGenerator);
    let secrets = Arc::new(OsSecretGenerator);
    let hasher = Arc::new(HmacHasher::new(&config.auth_secret));
    let terms = Arc::new(
        EnvTermsPolicy::new(&config.terms_version, &config.privacy_version)
            // `Config` já recusa versão em branco, então isto só falha por bug de configuração.
            .expect("configured document versions are valid"),
    );
    let settings = AuthSettings {
        app_base_url: config.app_base_url.clone(),
        ..AuthSettings::default()
    };

    let sessions = Arc::new(SessionService::new(
        store.clone(),
        store.clone(),
        secrets.clone(),
        hasher.clone(),
        clock.clone(),
        ids.clone(),
        terms.clone(),
        SessionPolicy::default(),
    ));
    let api = Arc::new(AuthApi {
        request_access: Arc::new(RequestAccess::new(
            store.clone(),
            secrets.clone(),
            hasher.clone(),
            ids.clone(),
            email,
            clock.clone(),
            settings.clone(),
        )),
        verify: Arc::new(VerifyAccess::new(
            store.clone(),
            store.clone(),
            store.clone(),
            sessions.clone(),
            secrets,
            hasher.clone(),
            clock.clone(),
            terms.clone(),
            settings.clone(),
        )),
        signup: Arc::new(CompleteSignup::new(
            store.clone(),
            store.clone(),
            sessions.clone(),
            ids,
            hasher,
            clock.clone(),
            terms.clone(),
        )),
        accept_terms: Arc::new(AcceptTerms::new(store.clone(), clock.clone(), terms)),
        sync: Arc::new(SyncProgress::new(store.clone(), clock.clone(), settings)),
        record: Arc::new(RecordAttempt::new(store, clock)),
        sessions,
        client_ip_header: config.trusted_ip_header.clone(),
    });

    adapters_http::router(Arc::new(get_health)).merge(adapters_http::auth_router(api))
}

#[cfg(test)]
#[path = "__tests__/wiring.test.rs"]
mod tests;
