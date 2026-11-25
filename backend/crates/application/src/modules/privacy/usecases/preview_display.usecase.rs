//! Prévia de como o autor aparece em cada modo.

use std::sync::Arc;

use domain::modules::privacy::{
    AuthorAccountState, AuthorDisplay, AuthorDisplayInput, DisplayMode,
};

use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::privacy::{AuthorRecord, PrivacyAppError, PublicAuthorRepository};
use crate::shared::Clock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayPreview {
    /// Identificador da página pública; só existe depois que o perfil tem uma linha.
    pub public_id: Option<Uuid>,
    pub public: AuthorDisplay,
    pub hidden: AuthorDisplay,
}

pub struct PreviewDisplay {
    authors: Arc<dyn PublicAuthorRepository>,
    clock: Arc<dyn Clock>,
}

impl PreviewDisplay {
    pub fn new(authors: Arc<dyn PublicAuthorRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { authors, clock }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<DisplayPreview, PrivacyAppError> {
        principal.require_active()?;
        let record = self
            .authors
            .find_by_user(principal.user_id)
            .await?
            .ok_or(PrivacyAppError::NotFound)?;
        let now = self.clock.now();
        Ok(DisplayPreview {
            public_id: Some(record.public_id).filter(|id| !id.is_nil()),
            public: compose(&record, DisplayMode::Publico, now),
            hidden: compose(&record, DisplayMode::Oculto, now),
        })
    }
}

fn compose(record: &AuthorRecord, mode: DisplayMode, now: time::OffsetDateTime) -> AuthorDisplay {
    AuthorDisplay::compose(AuthorDisplayInput {
        mode,
        full_name: record.full_name.clone(),
        situation: record.situation,
        university: record.university.clone(),
        badges: record.badges.clone(),
        stored_badge: None,
        account: AuthorAccountState::Active,
        now,
    })
}

#[cfg(test)]
#[path = "__tests__/preview_display.usecase.test.rs"]
mod tests;
