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
mod tests {
    use super::*;
    use time::macros::datetime;

    const CREATED: time::OffsetDateTime = datetime!(2026-01-01 00:00:00 UTC);

    #[test]
    fn ac_21_br_11_next_expiry_is_30_days_after_use() {
        let now = CREATED + Duration::days(10);

        let expiry = SessionPolicy::default().next_expiry(CREATED, now);

        assert_eq!(expiry, now + Duration::days(30));
    }

    #[test]
    fn ac_22_br_11_next_expiry_is_capped_at_90_days_from_creation() {
        let now = CREATED + Duration::days(80);

        let expiry = SessionPolicy::default().next_expiry(CREATED, now);

        assert_eq!(expiry, CREATED + Duration::days(90));
    }

    #[test]
    fn ac_22_br_11_is_expired_at_exactly_90_days() {
        let policy = SessionPolicy::default();
        let now = CREATED + Duration::days(90);
        let expires_at = now + Duration::days(30);

        assert!(policy.is_expired(CREATED, expires_at, now));
        assert!(!policy.is_expired(CREATED, expires_at, now - Duration::seconds(1)));
    }

    #[test]
    fn ac_21_br_11_is_not_expired_one_second_before_expiry() {
        let policy = SessionPolicy::default();
        let expires_at = CREATED + Duration::days(30);

        assert!(!policy.is_expired(CREATED, expires_at, expires_at - Duration::seconds(1)));
        assert!(policy.is_expired(CREATED, expires_at, expires_at));
    }
}
