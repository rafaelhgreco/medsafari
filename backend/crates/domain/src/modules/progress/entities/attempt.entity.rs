use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::progress::AttemptId;

/// Uma resposta dada a uma questão. O `question_id` não é validado nesta etapa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub attempt_id: AttemptId,
    pub question_id: String,
    pub selected_option: String,
    pub is_correct: bool,
    pub answered_at: OffsetDateTime,
    pub device_id: Option<Uuid>,
}

#[cfg(test)]
#[path = "__tests__/attempt.entity.test.rs"]
mod tests;
