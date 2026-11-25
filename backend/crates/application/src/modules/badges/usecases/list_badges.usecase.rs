use std::sync::Arc;

use domain::modules::badges::{Badge, BadgeType};

use crate::modules::auth::Principal;
use crate::modules::badges::{BadgeRepository, BadgesAppError};
use crate::shared::Clock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadgesView {
    pub active: Vec<Badge>,
    pub primary: Option<BadgeType>,
}

pub struct ListBadges {
    badges: Arc<dyn BadgeRepository>,
    clock: Arc<dyn Clock>,
}

impl ListBadges {
    pub fn new(badges: Arc<dyn BadgeRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { badges, clock }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<BadgesView, BadgesAppError> {
        principal.require_active()?;
        let active = self
            .badges
            .list_active(principal.user_id, self.clock.now())
            .await?;
        let primary = Badge::primary_badge(&active).map(|badge| badge.kind);
        Ok(BadgesView { active, primary })
    }
}

#[cfg(test)]
#[path = "__tests__/list_badges.usecase.test.rs"]
mod tests;
