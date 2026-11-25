use std::sync::Arc;

use adapters_postgres::PgStore;
use application::AuthSettings;
use application::modules::auth::{
    AcceptTerms, CompleteSignup, EmailSender, RequestAccess, SessionService, VerifyAccess,
};
use domain::modules::auth::SessionPolicy;

use crate::config::Config;
use crate::modules::auth::providers::{
    EnvTermsPolicy, HmacHasher, OsIdGenerator, OsSecretGenerator,
};
use crate::shared::SystemClock;

/// Casos de uso do módulo `auth`, prontos para entrar no `AuthApi`.
pub(crate) struct AuthUseCases {
    pub(crate) request_access: Arc<RequestAccess>,
    pub(crate) verify: Arc<VerifyAccess>,
    pub(crate) signup: Arc<CompleteSignup>,
    pub(crate) accept_terms: Arc<AcceptTerms>,
    pub(crate) sessions: Arc<SessionService>,
}

/// Fiação do módulo `auth`: repositórios Postgres, geradores, hasher, política de termos e e-mail.
pub(crate) fn build(
    config: &Config,
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    email: Arc<dyn EmailSender>,
    settings: AuthSettings,
) -> AuthUseCases {
    let ids = Arc::new(OsIdGenerator);
    let secrets = Arc::new(OsSecretGenerator);
    let hasher = Arc::new(HmacHasher::new(&config.auth_secret));
    let terms = Arc::new(
        EnvTermsPolicy::new(&config.terms_version, &config.privacy_version)
            // `Config` já recusa versão em branco, então isto só falha por bug de configuração.
            .expect("configured document versions are valid"),
    );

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
    AuthUseCases {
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
            settings,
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
        accept_terms: Arc::new(AcceptTerms::new(store, clock, terms)),
        sessions,
    }
}
