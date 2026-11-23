use std::sync::Arc;

use adapters_postgres::PgStore;
use application::AuthSettings;
use application::modules::progress::{RecordAttempt, SyncProgress};

use crate::system_clock::SystemClock;

/// Casos de uso do módulo `progress`, prontos para entrar no `AuthApi`.
pub(crate) struct ProgressUseCases {
    pub(crate) sync: Arc<SyncProgress>,
    pub(crate) record: Arc<RecordAttempt>,
}

/// Fiação do módulo `progress`: repositório Postgres, relógio e configurações.
pub(crate) fn build(
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    settings: AuthSettings,
) -> ProgressUseCases {
    ProgressUseCases {
        sync: Arc::new(SyncProgress::new(store.clone(), clock.clone(), settings)),
        record: Arc::new(RecordAttempt::new(store, clock)),
    }
}
