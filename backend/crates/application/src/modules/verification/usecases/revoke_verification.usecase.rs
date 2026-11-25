use std::sync::Arc;

use domain::modules::auth::UserId;
use domain::modules::notifications::NotificationKind;
use domain::modules::verification::{ObservedCrmStatus, VerificationStatus};
use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::badges::BadgeRepository;
use crate::modules::notifications::NotificationPayload;
use crate::modules::verification::{DecisionError, DecisionNotifier, VerificationRepository};
use crate::shared::Clock;

/// Revoga uma verificação aprovada e os selos que nasceram dela, sempre com motivo.
pub struct RevokeVerification {
    verifications: Arc<dyn VerificationRepository>,
    badges: Arc<dyn BadgeRepository>,
    notifier: Arc<DecisionNotifier>,
    clock: Arc<dyn Clock>,
}

impl RevokeVerification {
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        badges: Arc<dyn BadgeRepository>,
        notifier: Arc<DecisionNotifier>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            verifications,
            badges,
            notifier,
            clock,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        id: Uuid,
        reason: &str,
        observed_status: Option<&str>,
    ) -> Result<(), DecisionError> {
        principal.require_staff()?;
        let stored = self
            .verifications
            .find(id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        if stored.verification.status != VerificationStatus::Aprovado {
            return Err(DecisionError::AlreadyDecided);
        }
        let now = self.clock.now();
        let owner = UserId(stored.verification.user_id);
        let mut revoked = stored.verification.revoke(reason, now)?;
        if let Some(observed) = observed_status {
            let specialties = revoked.observed_specialties.clone();
            revoked = revoked.with_check(ObservedCrmStatus::parse(observed), specialties);
        }
        self.verifications.save_decision(&revoked, None).await?;
        self.badges.revoke_for_verification(revoked.id, now).await?;
        self.notifier
            .notify(
                owner,
                NotificationKind::BadgeRevoked,
                NotificationPayload::default()
                    .with("item", revoked.item_type.as_str())
                    .with("reason", reason.trim()),
            )
            .await
    }
}

#[cfg(test)]
#[path = "__tests__/revoke_verification.usecase.test.rs"]
mod tests;
