use std::sync::Arc;

use adapters_postgres::PgStore;
use application::modules::badges::{GrantBadgesForVerification, ListBadges};

use crate::modules::auth::OsIdGenerator;
use crate::shared::SystemClock;

/// Casos de uso do módulo `badges`; o `grant` é usado pela verificação.
pub(crate) struct BadgeUseCases {
    pub(crate) list: Arc<ListBadges>,
    pub(crate) grant: Arc<GrantBadgesForVerification>,
}

/// Fiação do módulo `badges`: repositório Postgres, relógio e gerador de ids.
pub(crate) fn build(
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    ids: Arc<OsIdGenerator>,
) -> BadgeUseCases {
    BadgeUseCases {
        list: Arc::new(ListBadges::new(store.clone(), clock)),
        grant: Arc::new(GrantBadgesForVerification::new(store, ids)),
    }
}
