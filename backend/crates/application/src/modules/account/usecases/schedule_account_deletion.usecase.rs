use std::sync::Arc;

use domain::modules::auth::Email;
use domain::modules::notifications::NotificationKind;
use time::{Duration, OffsetDateTime};

use crate::AuthSettings;
use crate::modules::account::{AccountAppError, AccountRepository};
use crate::modules::auth::{Principal, UserRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::shared::{Clock, PortError};

/// Exclusão agendada: a conta fica pausada pela carência e entrar de novo cancela.
pub struct ScheduleAccountDeletion {
    accounts: Arc<dyn AccountRepository>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl ScheduleAccountDeletion {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            accounts,
            users,
            dispatch,
            clock,
            settings,
        }
    }

    /// Devolve a data em que a exclusão será executada.
    pub async fn execute(
        &self,
        principal: &Principal,
        email_confirmation: &str,
    ) -> Result<OffsetDateTime, AccountAppError> {
        principal.require_active()?;
        let user = self
            .users
            .find_by_id(principal.user_id)
            .await?
            .ok_or_else(|| PortError::Infra("authenticated user not found".into()))?;
        let typed = Email::parse(email_confirmation).map_err(|_| AccountAppError::EmailMismatch)?;
        if typed != user.email {
            return Err(AccountAppError::EmailMismatch);
        }

        let status = principal.account_status.schedule_deletion()?;
        let now = self.clock.now();
        let due = now + Duration::days(self.settings.deletion_grace_days);
        self.accounts
            .set_status(principal.user_id, status, Some(due), Some(now))
            .await?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id: principal.user_id,
                    email: user.email,
                    account: status,
                },
                NotificationKind::DeletionScheduled,
                NotificationPayload::default().with("due_date", &due.date().to_string()),
            )
            .await?;
        Ok(due)
    }
}

#[cfg(test)]
#[path = "__tests__/schedule_account_deletion.usecase.test.rs"]
mod tests;
