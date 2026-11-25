use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use time::OffsetDateTime;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    pub id: SessionId,
    pub user_id: UserId,
    pub token_hash: String,
    pub label: String,
    pub created_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: SessionId,
    pub user_id: UserId,
    pub created_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
    pub account_status: AccountStatus,
    pub is_staff: bool,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn insert(&self, session: NewSession) -> Result<(), PortError>;
    async fn find_active(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<SessionRecord>, PortError>;
    async fn touch(
        &self,
        id: SessionId,
        last_used_at: OffsetDateTime,
        new_expires_at: OffsetDateTime,
    ) -> Result<(), PortError>;
    async fn revoke(&self, id: SessionId, now: OffsetDateTime) -> Result<(), PortError>;
    async fn revoke_all(&self, user_id: UserId, now: OffsetDateTime) -> Result<(), PortError>;
}
