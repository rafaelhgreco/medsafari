//! Composição dos módulos: cada `<modulo>.module.rs` monta os casos de uso do seu módulo.

use std::sync::Arc;

use adapters_http::{AccountApi, AuthApi, StaffApi};
use adapters_postgres::{PgPool, PgStore};
use application::AuthSettings;
use application::modules::auth::EmailSender;
use application::modules::notifications::AccountMailer;
use application::modules::verification::FileStorage;
use axum::Router;

use crate::config::{Config, EmailProvider};
use crate::jobs::JobRunner;
use crate::modules::auth::{
    BackgroundEmailSender, HmacHasher, LogEmailSender, OsIdGenerator, OsSecretGenerator,
};
use crate::modules::health::health_use_case;
use crate::modules::notifications::LogAccountMailer;
use crate::modules::privacy::{EnvPublicDisplayTerms, ZeroPublishedQuestions};
use crate::modules::verification::{LocalFileStorage, VerificationDeps};
use crate::shared::SystemClock;

/// Injeção de dependência manual: adaptadores concretos nos casos de uso.
pub fn build_router(config: &Config, pool: PgPool) -> Router {
    let email: Arc<dyn EmailSender> = match config.email {
        EmailProvider::DevLog => Arc::new(BackgroundEmailSender::new(Arc::new(LogEmailSender))),
    };
    build_router_with_email(config, pool, email)
}

/// Como `build_router`, mas com o remetente de e-mail de acesso escolhido por quem chama
/// (os testes de fluxo completo usam um que captura o link e o código).
pub fn build_router_with_email(
    config: &Config,
    pool: PgPool,
    email: Arc<dyn EmailSender>,
) -> Router {
    build_router_with_ports(
        config,
        pool,
        email,
        Arc::new(LogAccountMailer),
        Arc::new(LocalFileStorage::new(config.storage_dir.clone())),
    )
}

/// Os casos de uso de todos os módulos, montados uma vez para a API e para as rotinas.
struct Composition {
    auth: crate::modules::auth::AuthUseCases,
    progress: crate::modules::progress::ProgressUseCases,
    notifications: crate::modules::notifications::NotificationUseCases,
    profile: crate::modules::profile::ProfileUseCases,
    badges: crate::modules::badges::BadgeUseCases,
    verification: crate::modules::verification::VerificationUseCases,
    privacy: crate::modules::privacy::PrivacyUseCases,
    account: crate::modules::account::AccountUseCases,
}

fn compose(
    config: &Config,
    pool: PgPool,
    email: Arc<dyn EmailSender>,
    mailer: Arc<dyn AccountMailer>,
    storage: Arc<dyn FileStorage>,
) -> Composition {
    let store = Arc::new(PgStore::new(pool));
    let clock = Arc::new(SystemClock);
    let settings = AuthSettings {
        app_base_url: config.app_base_url.clone(),
        ..AuthSettings::default()
    };
    let ids = Arc::new(OsIdGenerator);

    let auth = crate::modules::auth::build(
        config,
        store.clone(),
        clock.clone(),
        email,
        settings.clone(),
    );
    let progress = crate::modules::progress::build(store.clone(), clock.clone(), settings.clone());
    let notifications = crate::modules::notifications::build(store.clone(), clock.clone(), mailer);
    let profile = crate::modules::profile::build(store.clone(), ids.clone());
    let badges = crate::modules::badges::build(
        store.clone(),
        clock.clone(),
        ids.clone(),
        notifications.dispatch.clone(),
        settings.clone(),
    );
    let verification = crate::modules::verification::build(VerificationDeps {
        store: store.clone(),
        storage: storage.clone(),
        clock: clock.clone(),
        ids: ids.clone(),
        secrets: Arc::new(OsSecretGenerator),
        hasher: Arc::new(HmacHasher::new(&config.auth_secret)),
        dispatch: notifications.dispatch.clone(),
        grant: badges.grant.clone(),
        settings: settings.clone(),
    });
    let privacy = crate::modules::privacy::build(
        store.clone(),
        clock.clone(),
        notifications.dispatch.clone(),
        Arc::new(
            EnvPublicDisplayTerms::new(&config.public_display_terms_version)
                // `Config` já recusa versão em branco, então isto só falha por bug de configuração.
                .expect("configured public display terms version is valid"),
        ),
        Arc::new(ZeroPublishedQuestions),
    );
    let account = crate::modules::account::build(
        store,
        storage,
        clock,
        ids,
        notifications.dispatch.clone(),
        settings,
    );
    Composition {
        auth,
        progress,
        notifications,
        profile,
        badges,
        verification,
        privacy,
        account,
    }
}

/// Como `build_router_with_email`, mas também com o e-mail da conta e o armazenamento
/// de arquivos escolhidos por quem chama.
pub fn build_router_with_ports(
    config: &Config,
    pool: PgPool,
    email: Arc<dyn EmailSender>,
    mailer: Arc<dyn AccountMailer>,
    storage: Arc<dyn FileStorage>,
) -> Router {
    let get_health = health_use_case();
    let Composition {
        auth,
        progress,
        notifications,
        profile,
        badges,
        verification,
        privacy,
        account,
    } = compose(config, pool, email, mailer, storage);

    let api = Arc::new(AuthApi {
        request_access: auth.request_access,
        verify: auth.verify,
        signup: auth.signup,
        accept_terms: auth.accept_terms,
        sync: progress.sync,
        record: progress.record,
        sessions: auth.sessions.clone(),
        client_ip_header: config.trusted_ip_header.clone(),
    });
    let account_api = Arc::new(AccountApi {
        sessions: auth.sessions.clone(),
        get_profile: profile.get,
        update_profile: profile.update,
        add_crm: profile.add_crm,
        remove_crm: profile.remove_crm,
        add_residency: profile.add_residency,
        remove_residency: profile.remove_residency,
        add_postgraduate: profile.add_postgraduate,
        remove_postgraduate: profile.remove_postgraduate,
        list_universities: profile.list_universities,
        list_specialties: profile.list_specialties,
        list_verifications: verification.list_mine,
        submit_verification: verification.submit,
        request_institutional_code: verification.request_code,
        confirm_institutional_code: verification.confirm_code,
        list_badges: badges.list,
        preview_display: privacy.preview,
        set_display_mode: privacy.set_mode,
        public_author: privacy.public_author,
        deactivate: account.deactivate,
        reactivate: account.reactivate,
        schedule_deletion: account.schedule_deletion,
        deletion_options: account.deletion_options,
        request_export: account.request_export,
        download_export: account.download_export,
        list_notifications: notifications.list,
        mark_notification_read: notifications.mark_read,
        client_ip_header: config.trusted_ip_header.clone(),
    });
    let staff_api = Arc::new(StaffApi {
        sessions: auth.sessions,
        queue: verification.queue,
        review: verification.review,
        decide: verification.decide,
        revoke: verification.revoke,
        fraud: verification.fraud,
        list_domain_requests: verification.list_domain_requests,
    });

    adapters_http::router(get_health)
        .merge(adapters_http::auth_router(api))
        .merge(adapters_http::account_router(account_api.clone()))
        .merge(adapters_http::public_router(account_api))
        .merge(adapters_http::staff_router(staff_api))
}

/// As rotinas agendadas, com o e-mail em log e o armazenamento em disco da configuração.
pub fn build_jobs(config: &Config, pool: PgPool) -> JobRunner {
    let composition = compose(
        config,
        pool,
        Arc::new(LogEmailSender),
        Arc::new(LogAccountMailer),
        Arc::new(LocalFileStorage::new(config.storage_dir.clone())),
    );
    JobRunner::new(
        composition.verification.purge_evidence,
        composition.account.execute_deletions,
        composition.badges.expire,
        composition.badges.warn,
        composition.account.purge_exports,
    )
}

#[cfg(test)]
#[path = "__tests__/wiring.test.rs"]
mod tests;
