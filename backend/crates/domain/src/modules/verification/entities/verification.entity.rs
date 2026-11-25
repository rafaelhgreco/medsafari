use time::{Date, Duration, OffsetDateTime, Weekday};
use uuid::Uuid;

use crate::modules::verification::{
    ObservedCrmStatus, RejectionReason, VerificationError, VerificationItemType,
    VerificationMethod, VerificationStatus,
};

const SLA_BUSINESS_DAYS: u32 = 7;
const RESIDENCY_DECLARATION_MAX_DAYS: i64 = 90;

/// Pedido de verificação de um item do perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub item_type: VerificationItemType,
    pub item_id: Uuid,
    pub method: VerificationMethod,
    pub status: VerificationStatus,
    pub reason: Option<String>,
    pub rejection: Option<RejectionReason>,
    pub submitted_at: OffsetDateTime,
    pub decided_by: Option<Uuid>,
    pub decided_at: Option<OffsetDateTime>,
    pub crm_conflict: bool,
    pub observed_status: Option<ObservedCrmStatus>,
    pub observed_specialties: Vec<String>,
}

impl Verification {
    pub fn submit(
        id: Uuid,
        user_id: Uuid,
        item_type: VerificationItemType,
        item_id: Uuid,
        method: VerificationMethod,
        submitted_at: OffsetDateTime,
        crm_conflict: bool,
    ) -> Self {
        Self {
            id,
            user_id,
            item_type,
            item_id,
            method,
            status: VerificationStatus::Pendente,
            reason: None,
            rejection: None,
            submitted_at,
            decided_by: None,
            decided_at: None,
            crm_conflict,
            observed_status: None,
            observed_specialties: Vec::new(),
        }
    }

    /// Guarda só o que a curadoria conferiu sobre o próprio usuário.
    pub fn with_check(mut self, status: ObservedCrmStatus, specialties: Vec<String>) -> Self {
        self.observed_status = Some(status);
        self.observed_specialties = specialties;
        self
    }

    pub fn approve(
        mut self,
        decided_by: Uuid,
        at: OffsetDateTime,
    ) -> Result<Self, VerificationError> {
        self.require(VerificationStatus::Pendente, VerificationStatus::Aprovado)?;
        self.status = VerificationStatus::Aprovado;
        self.decided_by = Some(decided_by);
        self.decided_at = Some(at);
        Ok(self)
    }

    /// Aprovação sem revisão humana (código do e-mail institucional confirmado).
    pub fn approve_automatic(mut self, at: OffsetDateTime) -> Result<Self, VerificationError> {
        self.require(VerificationStatus::Pendente, VerificationStatus::Aprovado)?;
        self.status = VerificationStatus::Aprovado;
        self.decided_at = Some(at);
        Ok(self)
    }

    pub fn reject(
        mut self,
        reason: RejectionReason,
        decided_by: Uuid,
        at: OffsetDateTime,
    ) -> Result<Self, VerificationError> {
        self.require(VerificationStatus::Pendente, VerificationStatus::Recusado)?;
        self.status = VerificationStatus::Recusado;
        self.rejection = Some(reason);
        self.decided_by = Some(decided_by);
        self.decided_at = Some(at);
        Ok(self)
    }

    pub fn revoke(mut self, reason: &str, at: OffsetDateTime) -> Result<Self, VerificationError> {
        self.require(VerificationStatus::Aprovado, VerificationStatus::Revogado)?;
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(VerificationError::MissingReason);
        }
        self.status = VerificationStatus::Revogado;
        self.reason = Some(reason.to_string());
        self.decided_at = Some(at);
        Ok(self)
    }

    /// Pendente há mais de 7 dias úteis (sábado e domingo não contam).
    pub fn is_overdue(&self, now: OffsetDateTime) -> bool {
        self.status == VerificationStatus::Pendente
            && business_days_between(self.submitted_at.date(), now.date()) > SLA_BUSINESS_DAYS
    }

    /// A declaração da residência vale se foi emitida há até 90 dias.
    pub fn residency_declaration_is_fresh(issued_at: OffsetDateTime, now: OffsetDateTime) -> bool {
        now - issued_at <= Duration::days(RESIDENCY_DECLARATION_MAX_DAYS)
    }

    fn require(
        &self,
        expected: VerificationStatus,
        target: VerificationStatus,
    ) -> Result<(), VerificationError> {
        if self.status == expected {
            Ok(())
        } else {
            Err(VerificationError::InvalidTransition {
                from: self.status,
                to: target,
            })
        }
    }
}

/// Dias úteis depois de `from`, até `to` inclusive.
fn business_days_between(from: Date, to: Date) -> u32 {
    let mut count = 0;
    let mut day = from;
    while day < to {
        day = day.next_day().unwrap_or(to);
        if !matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday) {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
#[path = "__tests__/verification.entity.test.rs"]
mod tests;
