use crate::modules::account::AccountAppError;
use crate::modules::auth::Principal;

/// Os caminhos que a tela de exclusão oferece antes de apagar a conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionOptions {
    pub export: bool,
    pub deactivate: bool,
    pub my_questions: bool,
}

#[derive(Debug, Default)]
pub struct GetDeletionOptions;

impl GetDeletionOptions {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, principal: &Principal) -> Result<DeletionOptions, AccountAppError> {
        principal.require_active()?;
        Ok(DeletionOptions {
            export: true,
            deactivate: true,
            my_questions: true,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/get_deletion_options.usecase.test.rs"]
mod tests;
