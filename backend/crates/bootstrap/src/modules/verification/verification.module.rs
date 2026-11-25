use std::sync::Arc;

use adapters_postgres::PgStore;
use application::AuthSettings;
use application::modules::badges::GrantBadgesForVerification;
use application::modules::notifications::DispatchNotification;
use application::modules::verification::{
    ConfirmFraud, ConfirmInstitutionalCode, DecideVerification, DecisionNotifier, FileStorage,
    GetVerificationForReview, ListDomainRequests, ListMyVerifications, ListVerificationQueue,
    PurgeExpiredEvidence, RequestInstitutionalCode, RevokeVerification, SubmitVerification,
};

use crate::modules::auth::{HmacHasher, OsIdGenerator, OsSecretGenerator};
use crate::shared::SystemClock;

/// Casos de uso do módulo `verification`: o lado do usuário e o da equipe.
pub(crate) struct VerificationUseCases {
    pub(crate) list_mine: Arc<ListMyVerifications>,
    pub(crate) submit: Arc<SubmitVerification>,
    pub(crate) request_code: Arc<RequestInstitutionalCode>,
    pub(crate) confirm_code: Arc<ConfirmInstitutionalCode>,
    pub(crate) queue: Arc<ListVerificationQueue>,
    pub(crate) review: Arc<GetVerificationForReview>,
    pub(crate) decide: Arc<DecideVerification>,
    pub(crate) revoke: Arc<RevokeVerification>,
    pub(crate) fraud: Arc<ConfirmFraud>,
    pub(crate) list_domain_requests: Arc<ListDomainRequests>,
    pub(crate) purge_evidence: Arc<PurgeExpiredEvidence>,
}

/// Tudo de que a verificação depende, vindo da fiação dos outros módulos.
pub(crate) struct VerificationDeps {
    pub(crate) store: Arc<PgStore>,
    pub(crate) storage: Arc<dyn FileStorage>,
    pub(crate) clock: Arc<SystemClock>,
    pub(crate) ids: Arc<OsIdGenerator>,
    pub(crate) secrets: Arc<OsSecretGenerator>,
    pub(crate) hasher: Arc<HmacHasher>,
    pub(crate) dispatch: Arc<DispatchNotification>,
    pub(crate) grant: Arc<GrantBadgesForVerification>,
    pub(crate) settings: AuthSettings,
}

/// Fiação do módulo `verification`: repositórios, armazenamento privado, hash, avisos e selos.
pub(crate) fn build(deps: VerificationDeps) -> VerificationUseCases {
    let VerificationDeps {
        store,
        storage,
        clock,
        ids,
        secrets,
        hasher,
        dispatch,
        grant,
        settings,
    } = deps;
    let notifier = Arc::new(DecisionNotifier::new(store.clone(), dispatch.clone()));
    VerificationUseCases {
        list_mine: Arc::new(ListMyVerifications::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
        )),
        submit: Arc::new(SubmitVerification::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
            storage.clone(),
            ids.clone(),
            store.clone(),
            dispatch.clone(),
            clock.clone(),
        )),
        request_code: Arc::new(RequestInstitutionalCode::new(
            store.clone(),
            store.clone(),
            store.clone(),
            secrets,
            hasher.clone(),
            ids.clone(),
            dispatch.clone(),
            clock.clone(),
            settings.clone(),
        )),
        confirm_code: Arc::new(ConfirmInstitutionalCode::new(
            store.clone(),
            store.clone(),
            store.clone(),
            grant.clone(),
            hasher,
            ids,
            store.clone(),
            dispatch,
            clock.clone(),
            settings.clone(),
        )),
        queue: Arc::new(ListVerificationQueue::new(store.clone(), clock.clone())),
        review: Arc::new(GetVerificationForReview::new(
            store.clone(),
            store.clone(),
            store.clone(),
            storage.clone(),
        )),
        decide: Arc::new(DecideVerification::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
            grant,
            notifier.clone(),
            clock.clone(),
            settings,
        )),
        revoke: Arc::new(RevokeVerification::new(
            store.clone(),
            store.clone(),
            notifier.clone(),
            clock.clone(),
        )),
        fraud: Arc::new(ConfirmFraud::new(
            store.clone(),
            store.clone(),
            notifier,
            clock.clone(),
        )),
        list_domain_requests: Arc::new(ListDomainRequests::new(store.clone())),
        purge_evidence: Arc::new(PurgeExpiredEvidence::new(store, storage, clock)),
    }
}
