use std::sync::Arc;

use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{PostgraduateRepository, ProfileAppError};

pub struct RemovePostgraduate {
    entries: Arc<dyn PostgraduateRepository>,
}

impl RemovePostgraduate {
    pub fn new(entries: Arc<dyn PostgraduateRepository>) -> Self {
        Self { entries }
    }

    pub async fn execute(&self, principal: &Principal, id: Uuid) -> Result<(), ProfileAppError> {
        principal.require_active()?;
        if self.entries.delete(principal.user_id, id).await? {
            Ok(())
        } else {
            Err(ProfileAppError::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "__tests__/remove_postgraduate.usecase.test.rs"]
mod tests;
