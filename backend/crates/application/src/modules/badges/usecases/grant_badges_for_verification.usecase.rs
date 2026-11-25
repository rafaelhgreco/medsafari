use std::sync::Arc;

use domain::modules::auth::UserId;
use domain::modules::badges::BadgeType;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::auth::IdGenerator;
use crate::modules::badges::{BadgeRepository, BadgesAppError, NewBadge};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadgeSpec {
    pub kind: BadgeType,
    pub detail: Option<String>,
    pub valid_until: Option<OffsetDateTime>,
}

/// Selos pedidos por quem decidiu a verificação; o módulo `badges` só os grava.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadgeGrant {
    pub user_id: UserId,
    pub verification_id: Uuid,
    pub badges: Vec<BadgeSpec>,
}

pub struct GrantBadgesForVerification {
    badges: Arc<dyn BadgeRepository>,
    ids: Arc<dyn IdGenerator>,
}

impl GrantBadgesForVerification {
    pub fn new(badges: Arc<dyn BadgeRepository>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { badges, ids }
    }

    pub async fn execute(&self, grant: &BadgeGrant) -> Result<(), BadgesAppError> {
        for spec in &grant.badges {
            self.badges
                .insert(NewBadge {
                    id: self.ids.uuid(),
                    user_id: grant.user_id,
                    kind: spec.kind,
                    detail: spec.detail.clone(),
                    verification_id: grant.verification_id,
                    valid_until: spec.valid_until,
                })
                .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/grant_badges_for_verification.usecase.test.rs"]
mod tests;
