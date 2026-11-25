use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::notifications::NotificationKind;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::notifications::NotificationPayload;
use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewNotification {
    pub user_id: UserId,
    pub kind: NotificationKind,
    pub payload: NotificationPayload,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredNotification {
    pub id: Uuid,
    pub kind: NotificationKind,
    pub payload: NotificationPayload,
    pub created_at: OffsetDateTime,
    pub read_at: Option<OffsetDateTime>,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait NotificationRepository: Send + Sync {
    async fn insert(&self, notification: NewNotification) -> Result<(), PortError>;
    /// Do mais novo para o mais antigo.
    async fn list(&self, user_id: UserId, limit: u32)
    -> Result<Vec<StoredNotification>, PortError>;
    /// `false` quando o aviso não existe ou é de outro usuário.
    async fn mark_read(
        &self,
        user_id: UserId,
        id: Uuid,
        at: OffsetDateTime,
    ) -> Result<bool, PortError>;
}
