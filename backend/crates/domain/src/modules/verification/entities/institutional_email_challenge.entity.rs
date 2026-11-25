use time::OffsetDateTime;
use uuid::Uuid;

/// Código de 6 dígitos enviado ao e-mail institucional; uso único, com limite de tentativas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstitutionalEmailChallenge {
    pub id: Uuid,
    pub user_id: Uuid,
    pub email: String,
    pub code_hash: String,
    pub attempts: u8,
    pub expires_at: OffsetDateTime,
    pub used_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeOutcome {
    Confirmed,
    Wrong { remaining: u8 },
    Expired,
    Exhausted,
}

impl InstitutionalEmailChallenge {
    pub fn new(
        id: Uuid,
        user_id: Uuid,
        email: String,
        code_hash: String,
        expires_at: OffsetDateTime,
    ) -> Self {
        Self {
            id,
            user_id,
            email,
            code_hash,
            attempts: 0,
            expires_at,
            used_at: None,
        }
    }

    /// Registra uma tentativa; `code_hash_matches` diz se o código informado confere.
    pub fn attempt(
        &mut self,
        code_hash_matches: bool,
        now: OffsetDateTime,
        max_attempts: u8,
    ) -> ChallengeOutcome {
        if self.used_at.is_some() || now > self.expires_at {
            return ChallengeOutcome::Expired;
        }
        if self.attempts >= max_attempts {
            return ChallengeOutcome::Exhausted;
        }
        if code_hash_matches {
            self.used_at = Some(now);
            return ChallengeOutcome::Confirmed;
        }
        self.attempts += 1;
        ChallengeOutcome::Wrong {
            remaining: max_attempts - self.attempts,
        }
    }
}

#[cfg(test)]
#[path = "__tests__/institutional_email_challenge.entity.test.rs"]
mod tests;
