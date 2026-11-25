use std::sync::Arc;

use crate::modules::auth::Principal;
use crate::modules::notifications::{
    NotificationAppError, NotificationRepository, StoredNotification,
};

const MAX_RESULTS: u32 = 100;

pub struct ListNotifications {
    notifications: Arc<dyn NotificationRepository>,
}

impl ListNotifications {
    pub fn new(notifications: Arc<dyn NotificationRepository>) -> Self {
        Self { notifications }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        limit: u32,
    ) -> Result<Vec<StoredNotification>, NotificationAppError> {
        principal.require_active()?;
        Ok(self
            .notifications
            .list(principal.user_id, limit.clamp(1, MAX_RESULTS))
            .await?)
    }
}

#[cfg(test)]
#[path = "__tests__/list_notifications.usecase.test.rs"]
mod tests;
