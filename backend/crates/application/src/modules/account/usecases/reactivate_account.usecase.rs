use std::sync::Arc;

use crate::modules::account::{AccountAppError, AccountRepository};
use crate::modules::auth::Principal;

/// Volta a conta desativada ao normal; não exige conta ativa, porque ainda não está.
pub struct ReactivateAccount {
    accounts: Arc<dyn AccountRepository>,
}

impl ReactivateAccount {
    pub fn new(accounts: Arc<dyn AccountRepository>) -> Self {
        Self { accounts }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<(), AccountAppError> {
        let status = principal.account_status.reactivate()?;
        self.accounts
            .set_status(principal.user_id, status, None, None)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/reactivate_account.usecase.test.rs"]
mod tests;
