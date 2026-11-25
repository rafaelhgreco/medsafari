//! Página pública do autor: só existe no modo público e com a conta ativa.

use std::sync::Arc;

use domain::modules::privacy::{AuthorDisplay, AuthorDisplayInput};
use uuid::Uuid;

use crate::modules::privacy::{PrivacyAppError, PublicAuthorRepository, PublishedQuestionsCounter};
use crate::shared::Clock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicAuthorPage {
    pub display: AuthorDisplay,
    pub published_questions: u64,
}

pub struct GetPublicAuthor {
    authors: Arc<dyn PublicAuthorRepository>,
    questions: Arc<dyn PublishedQuestionsCounter>,
    clock: Arc<dyn Clock>,
}

impl GetPublicAuthor {
    pub fn new(
        authors: Arc<dyn PublicAuthorRepository>,
        questions: Arc<dyn PublishedQuestionsCounter>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            authors,
            questions,
            clock,
        }
    }

    pub async fn execute(&self, public_id: Uuid) -> Result<PublicAuthorPage, PrivacyAppError> {
        let record = self
            .authors
            .find_by_public_id(public_id)
            .await?
            .ok_or(PrivacyAppError::NotFound)?;
        let display = AuthorDisplay::compose(AuthorDisplayInput {
            mode: record.display_mode,
            full_name: record.full_name,
            situation: record.situation,
            university: record.university,
            badges: record.badges,
            stored_badge: None,
            account: record.account,
            now: self.clock.now(),
        });
        if display.public.is_none() {
            return Err(PrivacyAppError::NotFound);
        }
        Ok(PublicAuthorPage {
            display,
            published_questions: self.questions.count(record.user_id).await?,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/get_public_author.usecase.test.rs"]
mod tests;
