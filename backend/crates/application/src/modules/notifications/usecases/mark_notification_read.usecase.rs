use std::sync::Arc;

use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::notifications::{NotificationAppError, NotificationRepository};
use crate::shared::Clock;

pub struct MarkNotificationRead {
    notifications: Arc<dyn NotificationRepository>,
    clock: Arc<dyn Clock>,
}

impl MarkNotificationRead {
    pub fn new(notifications: Arc<dyn NotificationRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            notifications,
            clock,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        id: Uuid,
    ) -> Result<(), NotificationAppError> {
        principal.require_active()?;
        if self
            .notifications
            .mark_read(principal.user_id, id, self.clock.now())
            .await?
        {
            Ok(())
        } else {
            Err(NotificationAppError::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "__tests__/mark_notification_read.usecase.test.rs"]
mod tests;
