use std::sync::Arc;

use adapters_postgres::PgStore;
use application::AuthSettings;
use application::modules::account::{
    DeactivateAccount, DownloadDataExport, ExecuteDueDeletions, GetDeletionOptions,
    PurgeExpiredExports, ReactivateAccount, RequestDataExport, ScheduleAccountDeletion,
};
use application::modules::notifications::DispatchNotification;
use application::modules::verification::FileStorage;

use crate::modules::auth::OsIdGenerator;
use crate::shared::SystemClock;

/// Casos de uso do módulo `account`, prontos para entrar no `AccountApi`.
pub(crate) struct AccountUseCases {
    pub(crate) deactivate: Arc<DeactivateAccount>,
    pub(crate) reactivate: Arc<ReactivateAccount>,
    pub(crate) schedule_deletion: Arc<ScheduleAccountDeletion>,
    pub(crate) deletion_options: Arc<GetDeletionOptions>,
    pub(crate) request_export: Arc<RequestDataExport>,
    pub(crate) download_export: Arc<DownloadDataExport>,
    pub(crate) execute_deletions: Arc<ExecuteDueDeletions>,
    pub(crate) purge_exports: Arc<PurgeExpiredExports>,
}

/// Fiação do módulo `account`: repositórios Postgres, armazenamento privado e avisos.
pub(crate) fn build(
    store: Arc<PgStore>,
    storage: Arc<dyn FileStorage>,
    clock: Arc<SystemClock>,
    ids: Arc<OsIdGenerator>,
    dispatch: Arc<DispatchNotification>,
    settings: AuthSettings,
) -> AccountUseCases {
    AccountUseCases {
        deactivate: Arc::new(DeactivateAccount::new(
            store.clone(),
            store.clone(),
            dispatch.clone(),
            clock.clone(),
        )),
        reactivate: Arc::new(ReactivateAccount::new(store.clone())),
        schedule_deletion: Arc::new(ScheduleAccountDeletion::new(
            store.clone(),
            store.clone(),
            dispatch.clone(),
            clock.clone(),
            settings.clone(),
        )),
        deletion_options: Arc::new(GetDeletionOptions::new()),
        request_export: Arc::new(RequestDataExport::new(
            store.clone(),
            storage.clone(),
            store.clone(),
            dispatch.clone(),
            ids,
            clock.clone(),
            settings,
        )),
        download_export: Arc::new(DownloadDataExport::new(
            store.clone(),
            storage.clone(),
            clock.clone(),
        )),
        execute_deletions: Arc::new(ExecuteDueDeletions::new(
            store.clone(),
            storage.clone(),
            dispatch,
            clock.clone(),
        )),
        purge_exports: Arc::new(PurgeExpiredExports::new(store, storage, clock)),
    }
}
