use time::{Duration, OffsetDateTime};

/// Validade da sessão: 30 dias deslizantes, com limite absoluto de 90 dias.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionPolicy {
    sliding: Duration,
    absolute: Duration,
}

impl Default for SessionPolicy {
    fn default() -> Self {
        Self {
            sliding: Duration::days(30),
            absolute: Duration::days(90),
        }
    }
}

impl SessionPolicy {
    /// Nova expiração após um uso: `min(agora + 30 dias, criação + 90 dias)`.
    pub fn next_expiry(&self, created_at: OffsetDateTime, now: OffsetDateTime) -> OffsetDateTime {
        (now + self.sliding).min(created_at + self.absolute)
    }

    pub fn is_expired(
        &self,
        created_at: OffsetDateTime,
        expires_at: OffsetDateTime,
        now: OffsetDateTime,
    ) -> bool {
        now >= expires_at || now >= created_at + self.absolute
    }
}

#[cfg(test)]
#[path = "__tests__/session_policy.value_object.test.rs"]
mod tests;
