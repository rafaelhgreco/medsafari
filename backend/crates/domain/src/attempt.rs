use time::OffsetDateTime;
use uuid::Uuid;

use crate::AttemptId;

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
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn ac_33_br_19_attempt_accepts_any_question_id() {
        let attempt = Attempt {
            attempt_id: AttemptId(Uuid::from_u128(7)),
            question_id: "questao-que-ainda-nao-existe".to_string(),
            selected_option: "C".to_string(),
            is_correct: true,
            answered_at: datetime!(2026-11-15 12:34:56 UTC),
            device_id: None,
        };

        assert_eq!(attempt.question_id, "questao-que-ainda-nao-existe");
    }
}
