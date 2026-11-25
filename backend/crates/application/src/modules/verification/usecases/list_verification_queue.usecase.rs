use std::sync::Arc;

use domain::modules::verification::VerificationItemType;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::verification::{DecisionError, VerificationRepository};
use crate::shared::Clock;

const QUEUE_LIMIT: u32 = 100;

/// Linha da fila: o que a equipe precisa para escolher o próximo pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueItem {
    pub id: Uuid,
    pub item_type: VerificationItemType,
    pub submitted_at: OffsetDateTime,
    pub overdue: bool,
    pub crm_conflict: bool,
}

pub struct ListVerificationQueue {
    verifications: Arc<dyn VerificationRepository>,
    clock: Arc<dyn Clock>,
}

impl ListVerificationQueue {
    pub fn new(verifications: Arc<dyn VerificationRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            verifications,
            clock,
        }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<Vec<QueueItem>, DecisionError> {
        principal.require_staff()?;
        let now = self.clock.now();
        let pending = self.verifications.queue(QUEUE_LIMIT, 0).await?;
        Ok(pending
            .into_iter()
            .map(|verification| QueueItem {
                id: verification.id,
                item_type: verification.item_type,
                submitted_at: verification.submitted_at,
                overdue: verification.is_overdue(now),
                crm_conflict: verification.crm_conflict,
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "__tests__/list_verification_queue.usecase.test.rs"]
mod tests;
