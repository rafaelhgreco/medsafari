//! Composição dos módulos: cada `<modulo>.module.rs` monta os casos de uso do seu módulo.

use std::sync::Arc;

use adapters_http::AuthApi;
use adapters_postgres::{PgPool, PgStore};
use application::AuthSettings;
use application::modules::auth::EmailSender;
use axum::Router;

use crate::config::{Config, EmailProvider};
use crate::modules::auth::BackgroundEmailSender;
use crate::modules::auth::LogEmailSender;
use crate::modules::health::health_use_case;
use crate::shared::SystemClock;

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
    let get_health = health_use_case();

    let store = Arc::new(PgStore::new(pool));
    let clock = Arc::new(SystemClock);
    let settings = AuthSettings {
        app_base_url: config.app_base_url.clone(),
        ..AuthSettings::default()
    };

    let auth = crate::modules::auth::build(
        config,
        store.clone(),
        clock.clone(),
        email,
        settings.clone(),
    );
    let progress = crate::modules::progress::build(store, clock, settings);
    let api = Arc::new(AuthApi {
        request_access: auth.request_access,
        verify: auth.verify,
        signup: auth.signup,
        accept_terms: auth.accept_terms,
        sync: progress.sync,
        record: progress.record,
        sessions: auth.sessions,
        client_ip_header: config.trusted_ip_header.clone(),
    });

    adapters_http::router(get_health).merge(adapters_http::auth_router(api))
}

#[cfg(test)]
#[path = "__tests__/wiring.test.rs"]
mod tests;
