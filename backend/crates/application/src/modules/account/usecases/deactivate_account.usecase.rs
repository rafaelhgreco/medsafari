use std::sync::Arc;

use domain::modules::notifications::NotificationKind;

use crate::modules::account::{AccountAppError, AccountRepository};
use crate::modules::auth::{Principal, UserRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::shared::{Clock, PortError};

/// Pausa reversível: encerra as sessões e esconde o autor, sem apagar nada.
pub struct DeactivateAccount {
    accounts: Arc<dyn AccountRepository>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
}

impl DeactivateAccount {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            accounts,
            users,
            dispatch,
            clock,
        }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<(), AccountAppError> {
        principal.require_active()?;
        let status = principal.account_status.deactivate()?;
        self.accounts
            .set_status(principal.user_id, status, None, Some(self.clock.now()))
            .await?;
        let user = self
            .users
            .find_by_id(principal.user_id)
            .await?
            .ok_or_else(|| PortError::Infra("authenticated user not found".into()))?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id: principal.user_id,
                    email: user.email,
                    account: status,
                },
                NotificationKind::AccountDeactivated,
                NotificationPayload::default(),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/deactivate_account.usecase.test.rs"]
mod tests;
