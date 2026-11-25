use std::sync::Arc;

use adapters_postgres::PgStore;
use application::AuthSettings;
use application::modules::badges::{
    ExpireStudentBadges, GrantBadgesForVerification, ListBadges, WarnExpiringStudentBadges,
};
use application::modules::notifications::DispatchNotification;

use crate::modules::auth::OsIdGenerator;
use crate::shared::SystemClock;

/// Casos de uso do módulo `badges`; o `grant` é usado pela verificação.
pub(crate) struct BadgeUseCases {
    pub(crate) list: Arc<ListBadges>,
    pub(crate) grant: Arc<GrantBadgesForVerification>,
    pub(crate) expire: Arc<ExpireStudentBadges>,
    pub(crate) warn: Arc<WarnExpiringStudentBadges>,
}

/// Fiação do módulo `badges`: repositório Postgres, relógio e gerador de ids.
pub(crate) fn build(
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    ids: Arc<OsIdGenerator>,
    dispatch: Arc<DispatchNotification>,
    settings: AuthSettings,
) -> BadgeUseCases {
    BadgeUseCases {
        list: Arc::new(ListBadges::new(store.clone(), clock.clone())),
        grant: Arc::new(GrantBadgesForVerification::new(store.clone(), ids)),
        expire: Arc::new(ExpireStudentBadges::new(store.clone(), clock.clone())),
        warn: Arc::new(WarnExpiringStudentBadges::new(
            store, dispatch, clock, settings,
        )),
    }
}
