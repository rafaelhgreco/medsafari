use std::sync::Arc;

use domain::modules::auth::{AccountStatus, UserId};
use domain::modules::notifications::NotificationKind;

use crate::modules::auth::UserRepository;
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::verification::DecisionError;

/// Avisa o dono do item quando a equipe decide, revoga ou suspende.
pub struct DecisionNotifier {
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
}

impl DecisionNotifier {
    pub fn new(users: Arc<dyn UserRepository>, dispatch: Arc<DispatchNotification>) -> Self {
        Self { users, dispatch }
    }

    pub async fn notify(
        &self,
        user_id: UserId,
        kind: NotificationKind,
        payload: NotificationPayload,
    ) -> Result<(), DecisionError> {
        let account = self
            .users
            .find_account_status(user_id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        self.notify_with_account(user_id, account, kind, payload)
            .await
    }

    /// Para quando o estado da conta acabou de mudar e o valor certo já é conhecido.
    pub async fn notify_with_account(
        &self,
        user_id: UserId,
        account: AccountStatus,
        kind: NotificationKind,
        payload: NotificationPayload,
    ) -> Result<(), DecisionError> {
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id,
                    email: user.email,
                    account,
                },
                kind,
                payload,
            )
            .await?;
        Ok(())
    }
}
