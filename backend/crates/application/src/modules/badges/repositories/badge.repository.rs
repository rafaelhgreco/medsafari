use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, Email, UserId};
use domain::modules::badges::{Badge, BadgeType};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBadge {
    pub id: Uuid,
    pub user_id: UserId,
    pub kind: BadgeType,
    pub detail: Option<String>,
    pub verification_id: Uuid,
    pub valid_until: Option<OffsetDateTime>,
}

/// Selo de Estudante perto de vencer, com o destino do aviso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpiringBadge {
    pub badge_id: Uuid,
    pub user_id: UserId,
    pub email: Email,
    pub account: AccountStatus,
    pub valid_until: OffsetDateTime,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait BadgeRepository: Send + Sync {
    async fn insert(&self, badge: NewBadge) -> Result<(), PortError>;
    async fn list_active(
        &self,
        user_id: UserId,
        now: OffsetDateTime,
    ) -> Result<Vec<Badge>, PortError>;
    /// Revoga os selos que nasceram de uma verificação.
    async fn revoke_for_verification(
        &self,
        verification_id: Uuid,
        at: OffsetDateTime,
    ) -> Result<u64, PortError>;
    async fn revoke_all(&self, user_id: UserId, at: OffsetDateTime) -> Result<u64, PortError>;
    /// Revoga os selos cuja validade já passou e devolve quantos eram.
    async fn revoke_expired(&self, now: OffsetDateTime) -> Result<u64, PortError>;
    /// Selos de Estudante ativos que vencem em `[from, to]` e ainda não receberam o aviso.
    async fn expiring_students(
        &self,
        from: OffsetDateTime,
        to: OffsetDateTime,
    ) -> Result<Vec<ExpiringBadge>, PortError>;
    async fn mark_warned(&self, badge_id: Uuid) -> Result<(), PortError>;
}
