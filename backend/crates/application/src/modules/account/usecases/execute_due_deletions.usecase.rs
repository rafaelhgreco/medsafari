use std::sync::Arc;

use domain::modules::auth::AccountStatus;
use domain::modules::notifications::NotificationKind;

use crate::modules::account::{AccountAppError, AccountRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::verification::FileStorage;
use crate::shared::Clock;

const BATCH: u32 = 100;

/// Rotina: executa as exclusões cuja carência acabou.
pub struct ExecuteDueDeletions {
    accounts: Arc<dyn AccountRepository>,
    storage: Arc<dyn FileStorage>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
}

impl ExecuteDueDeletions {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        storage: Arc<dyn FileStorage>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            accounts,
            storage,
            dispatch,
            clock,
        }
    }

    pub async fn execute(&self) -> Result<u64, AccountAppError> {
        let due = self
            .accounts
            .due_for_deletion(self.clock.now(), BATCH)
            .await?;
        let mut erased = 0;
        for account in due {
            // Os arquivos saem antes da conta: se algo falhar no meio, a conta continua
            // agendada e a rotina tenta de novo sem perder a referência aos arquivos.
            for key in self.accounts.stored_file_keys(account.user_id).await? {
                self.storage.delete(key).await?;
            }
            self.accounts.erase(account.user_id).await?;
            self.dispatch
                .execute(
                    NotificationTarget {
                        user_id: account.user_id,
                        email: account.email,
                        account: AccountStatus::ExclusaoAgendada,
                    },
                    NotificationKind::DeletionCompleted,
                    NotificationPayload::default(),
                )
                .await?;
            erased += 1;
        }
        Ok(erased)
    }
}

#[cfg(test)]
#[path = "__tests__/execute_due_deletions.usecase.test.rs"]
mod tests;
