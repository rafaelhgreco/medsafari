use application::modules::privacy::PublishedQuestionsCounter;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;

/// O módulo de questões ainda não existe, então ninguém tem questão publicada.
/// Troque por um contador de verdade quando as questões chegarem.
pub struct ZeroPublishedQuestions;

#[async_trait]
impl PublishedQuestionsCounter for ZeroPublishedQuestions {
    async fn count(&self, _user_id: UserId) -> Result<u64, PortError> {
        Ok(0)
    }
}

#[cfg(test)]
#[path = "__tests__/zero_published_questions.provider.test.rs"]
mod tests;
