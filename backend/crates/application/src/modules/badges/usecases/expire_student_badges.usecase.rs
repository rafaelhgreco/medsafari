use std::sync::Arc;

use crate::modules::badges::{BadgeRepository, BadgesAppError};
use crate::shared::Clock;

/// Rotina: revoga os selos de Estudante vencidos.
pub struct ExpireStudentBadges {
    badges: Arc<dyn BadgeRepository>,
    clock: Arc<dyn Clock>,
}

impl ExpireStudentBadges {
    pub fn new(badges: Arc<dyn BadgeRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { badges, clock }
    }

    pub async fn execute(&self) -> Result<u64, BadgesAppError> {
        Ok(self.badges.revoke_expired(self.clock.now()).await?)
    }
}

#[cfg(test)]
#[path = "__tests__/expire_student_badges.usecase.test.rs"]
mod tests;
