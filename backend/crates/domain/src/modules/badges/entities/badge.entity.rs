use time::{Date, Month, OffsetDateTime, Time};
use uuid::Uuid;

use crate::modules::badges::BadgeType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    pub id: Uuid,
    pub kind: BadgeType,
    /// Ex.: a especialidade de "Especialista · Cardiologia".
    pub detail: Option<String>,
    pub verification_id: Uuid,
    pub valid_until: Option<OffsetDateTime>,
    pub revoked_at: Option<OffsetDateTime>,
}

impl Badge {
    pub fn is_active(&self, now: OffsetDateTime) -> bool {
        self.revoked_at.is_none() && self.valid_until.is_none_or(|until| now <= until)
    }

    /// Entre os selos ativos, o de maior prioridade; sem selo, `None`.
    pub fn primary_badge(active: &[Badge]) -> Option<&Badge> {
        active.iter().max_by_key(|badge| badge.kind.priority())
    }

    /// O selo de Estudante vale até o fim do ano seguinte ao da conclusão prevista.
    pub fn student_valid_until(expected_graduation_year: i32) -> OffsetDateTime {
        let date = Date::from_calendar_date(expected_graduation_year + 1, Month::December, 31)
            .unwrap_or(Date::MAX);
        date.with_time(Time::from_hms(23, 59, 59).unwrap_or(Time::MIDNIGHT))
            .assume_utc()
    }
}

#[cfg(test)]
#[path = "__tests__/badge.entity.test.rs"]
mod tests;
