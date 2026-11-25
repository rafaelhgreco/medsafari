use std::sync::Arc;

use domain::modules::auth::{AccountStatus, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::verification::VerificationError;

use crate::modules::auth::Principal;
use crate::modules::badges::BadgeRepository;
use crate::modules::notifications::NotificationPayload;
use crate::modules::verification::{DecisionError, DecisionNotifier, SuspensionRepository};
use crate::shared::Clock;

/// Fraude confirmada: revoga todos os selos e suspende a conta.
/// As questões do usuário irão para revisão quando o módulo de questões existir.
pub struct ConfirmFraud {
    badges: Arc<dyn BadgeRepository>,
    suspension: Arc<dyn SuspensionRepository>,
    notifier: Arc<DecisionNotifier>,
    clock: Arc<dyn Clock>,
}

impl ConfirmFraud {
    pub fn new(
        badges: Arc<dyn BadgeRepository>,
        suspension: Arc<dyn SuspensionRepository>,
        notifier: Arc<DecisionNotifier>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            badges,
            suspension,
            notifier,
            clock,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        user_id: UserId,
        note: &str,
    ) -> Result<(), DecisionError> {
        principal.require_staff()?;
        let note = note.trim();
        if note.is_empty() {
            return Err(DecisionError::Invalid(VerificationError::MissingReason));
        }
        let now = self.clock.now();
        self.badges.revoke_all(user_id, now).await?;
        self.suspension
            .suspend_and_revoke_sessions(user_id, now)
            .await?;
        self.notifier
            .notify_with_account(
                user_id,
                AccountStatus::Suspensa,
                NotificationKind::BadgeRevoked,
                NotificationPayload::default().with("reason", note),
            )
            .await
    }
}

#[cfg(test)]
#[path = "__tests__/confirm_fraud.usecase.test.rs"]
mod tests;
