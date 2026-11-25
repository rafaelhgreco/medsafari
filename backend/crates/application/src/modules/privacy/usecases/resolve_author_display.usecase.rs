//! Exibição do autor de uma questão, montada na hora; usada pelo módulo de questões.

use std::sync::Arc;

use domain::modules::auth::UserId;
use domain::modules::badges::BadgeType;
use domain::modules::privacy::{
    AuthorAccountState, AuthorDisplay, AuthorDisplayInput, DisplayMode,
};

use crate::modules::privacy::{PrivacyAppError, PublicAuthorRepository};
use crate::shared::Clock;

pub struct ResolveAuthorDisplay {
    authors: Arc<dyn PublicAuthorRepository>,
    clock: Arc<dyn Clock>,
}

impl ResolveAuthorDisplay {
    pub fn new(authors: Arc<dyn PublicAuthorRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { authors, clock }
    }

    /// `stored_badge` é o selo principal guardado na publicação; só vale se a conta foi excluída.
    pub async fn execute(
        &self,
        author: UserId,
        stored_badge: Option<BadgeType>,
    ) -> Result<AuthorDisplay, PrivacyAppError> {
        let now = self.clock.now();
        let Some(record) = self.authors.find_by_user(author).await? else {
            return Ok(AuthorDisplay::compose(AuthorDisplayInput {
                mode: DisplayMode::Oculto,
                full_name: None,
                situation: None,
                university: None,
                badges: Vec::new(),
                stored_badge,
                account: AuthorAccountState::Deleted,
                now,
            }));
        };
        Ok(AuthorDisplay::compose(AuthorDisplayInput {
            mode: record.display_mode,
            full_name: record.full_name,
            situation: record.situation,
            university: record.university,
            badges: record.badges,
            stored_badge,
            account: record.account,
            now,
        }))
    }
}

#[cfg(test)]
#[path = "__tests__/resolve_author_display.usecase.test.rs"]
mod tests;
