use std::sync::Arc;

use domain::modules::notifications::NotificationKind;
use time::Duration;

use crate::AuthSettings;
use crate::modules::badges::{BadgeRepository, BadgesAppError};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::shared::Clock;

/// Rotina: avisa quem tem o selo de Estudante perto de vencer, uma vez por selo.
pub struct WarnExpiringStudentBadges {
    badges: Arc<dyn BadgeRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl WarnExpiringStudentBadges {
    pub fn new(
        badges: Arc<dyn BadgeRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            badges,
            dispatch,
            clock,
            settings,
        }
    }

    pub async fn execute(&self) -> Result<u64, BadgesAppError> {
        let now = self.clock.now();
        let until = now + Duration::days(self.settings.badge_warning_days);
        let expiring = self.badges.expiring_students(now, until).await?;
        let mut warned = 0;
        for badge in expiring {
            let payload = NotificationPayload::default()
                .with("valid_until", &badge.valid_until.date().to_string());
            self.dispatch
                .execute(
                    NotificationTarget {
                        user_id: badge.user_id,
                        email: badge.email,
                        account: badge.account,
                    },
                    NotificationKind::StudentBadgeExpiring,
                    payload,
                )
                .await?;
            self.badges.mark_warned(badge.badge_id).await?;
            warned += 1;
        }
        Ok(warned)
    }
}

#[cfg(test)]
#[path = "__tests__/warn_expiring_student_badges.usecase.test.rs"]
mod tests;
