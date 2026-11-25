use std::sync::Arc;

use adapters_postgres::PgStore;
use application::modules::notifications::{
    AccountMailer, DispatchNotification, ListNotifications, MarkNotificationRead,
};

use crate::shared::SystemClock;

/// Casos de uso do módulo `notifications`; o `dispatch` é compartilhado pelos outros módulos.
pub(crate) struct NotificationUseCases {
    pub(crate) dispatch: Arc<DispatchNotification>,
    pub(crate) list: Arc<ListNotifications>,
    pub(crate) mark_read: Arc<MarkNotificationRead>,
}

/// Fiação do módulo `notifications`: avisos no Postgres e e-mails pelo `AccountMailer`.
pub(crate) fn build(
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    mailer: Arc<dyn AccountMailer>,
) -> NotificationUseCases {
    NotificationUseCases {
        dispatch: Arc::new(DispatchNotification::new(
            store.clone(),
            mailer,
            clock.clone(),
        )),
        list: Arc::new(ListNotifications::new(store.clone())),
        mark_read: Arc::new(MarkNotificationRead::new(store, clock)),
    }
}
