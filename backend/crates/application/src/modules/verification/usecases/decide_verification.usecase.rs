//! Decisão da equipe sobre um pedido: aprovar, com as conferências de cada tipo, ou recusar.

use std::sync::Arc;

use domain::modules::auth::UserId;
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::PostgraduateKind;
use domain::modules::verification::{
    ObservedCrmStatus, PersonNameMatch, RejectionReason, Verification, VerificationItemType,
    VerificationStatus,
};
use time::Duration;
use uuid::Uuid;

use crate::AuthSettings;
use crate::modules::auth::Principal;
use crate::modules::badges::{BadgeGrant, BadgeSpec, GrantBadgesForVerification};
use crate::modules::notifications::NotificationPayload;
use crate::modules::profile::{
    CrmRegistrationRepository, PostgraduateRepository, ProfileRepository,
};
use crate::modules::verification::{
    DecisionError, DecisionNotifier, StoredVerification, VerificationRepository,
};
use crate::shared::Clock;

/// O que a curadoria conferiu; cada tipo de pedido usa só uma parte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApproveInput {
    /// CRM: nome que consta no registro.
    pub registry_name: Option<String>,
    /// CRM: situação vista na Busca por Médicos; sem ela a consulta não foi concluída.
    pub observed_status: Option<String>,
    /// CRM: especialidades com RQE vistas na consulta.
    pub rqe_specialties: Vec<String>,
    /// Título de especialista sem RQE: a especialidade do certificado.
    pub specialty_title: Option<String>,
    /// Pós-graduação: a curadoria confirma que a área é da saúde.
    pub health_area: Option<bool>,
}

/// O resultado de conferir o pedido: os selos a conceder e, no CRM, o que foi visto.
struct Checked {
    badges: Vec<BadgeSpec>,
    crm_check: Option<(ObservedCrmStatus, Vec<String>)>,
    lock_name: bool,
}

pub struct DecideVerification {
    verifications: Arc<dyn VerificationRepository>,
    profiles: Arc<dyn ProfileRepository>,
    crms: Arc<dyn CrmRegistrationRepository>,
    postgraduates: Arc<dyn PostgraduateRepository>,
    grant: Arc<GrantBadgesForVerification>,
    notifier: Arc<DecisionNotifier>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl DecideVerification {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        profiles: Arc<dyn ProfileRepository>,
        crms: Arc<dyn CrmRegistrationRepository>,
        postgraduates: Arc<dyn PostgraduateRepository>,
        grant: Arc<GrantBadgesForVerification>,
        notifier: Arc<DecisionNotifier>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            verifications,
            profiles,
            crms,
            postgraduates,
            grant,
            notifier,
            clock,
            settings,
        }
    }

    pub async fn approve(
        &self,
        principal: &Principal,
        id: Uuid,
        input: ApproveInput,
    ) -> Result<(), DecisionError> {
        principal.require_staff()?;
        let stored = self.find_pending(id).await?;
        let verification = stored.verification.clone();
        let owner = UserId(verification.user_id);
        let checked = self.check(&stored, owner, input).await?;

        let now = self.clock.now();
        let mut approved = verification.approve(principal.user_id.0, now)?;
        if let Some((status, specialties)) = checked.crm_check {
            approved = approved.with_check(status, specialties);
        }
        let delete_at = now + Duration::days(self.settings.evidence_retention_days);
        self.verifications
            .save_decision(&approved, Some(delete_at))
            .await?;
        if checked.lock_name {
            self.profiles.lock_full_name(owner).await?;
        }
        self.grant
            .execute(&BadgeGrant {
                user_id: owner,
                verification_id: approved.id,
                badges: checked.badges,
            })
            .await?;
        self.notifier
            .notify(
                owner,
                NotificationKind::VerificationDecided,
                payload(approved.item_type, "aprovado"),
            )
            .await
    }

    pub async fn reject(
        &self,
        principal: &Principal,
        id: Uuid,
        reason: RejectionReason,
    ) -> Result<(), DecisionError> {
        principal.require_staff()?;
        let stored = self.find_pending(id).await?;
        let now = self.clock.now();
        let owner = UserId(stored.verification.user_id);
        let rejected = stored
            .verification
            .reject(reason, principal.user_id.0, now)?;
        let delete_at = now + Duration::days(self.settings.evidence_retention_days);
        self.verifications
            .save_decision(&rejected, Some(delete_at))
            .await?;
        self.notifier
            .notify(
                owner,
                NotificationKind::VerificationDecided,
                payload(rejected.item_type, "recusado").with("reason", reason.as_str()),
            )
            .await
    }

    async fn find_pending(&self, id: Uuid) -> Result<StoredVerification, DecisionError> {
        let stored = self
            .verifications
            .find(id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        if stored.verification.status != VerificationStatus::Pendente {
            return Err(DecisionError::AlreadyDecided);
        }
        Ok(stored)
    }

    async fn check(
        &self,
        stored: &StoredVerification,
        owner: UserId,
        input: ApproveInput,
    ) -> Result<Checked, DecisionError> {
        let verification = &stored.verification;
        match verification.item_type {
            VerificationItemType::Crm => self.check_crm(verification, owner, input).await,
            VerificationItemType::Especialista => {
                let title = input
                    .specialty_title
                    .filter(|text| !text.trim().is_empty())
                    .ok_or(DecisionError::MissingSpecialty)?;
                Ok(plain(vec![spec(
                    BadgeType::Especialista,
                    Some(title),
                    None,
                )]))
            }
            VerificationItemType::Residencia => {
                let fresh = stored.issued_at.is_some_and(|issued_at| {
                    Verification::residency_declaration_is_fresh(issued_at, self.clock.now())
                });
                if !fresh {
                    return Err(DecisionError::DeclarationExpired);
                }
                Ok(plain(vec![spec(BadgeType::Residente, None, None)]))
            }
            VerificationItemType::Pos => {
                let postgraduate = self
                    .postgraduates
                    .list(owner)
                    .await?
                    .into_iter()
                    .find(|entry| entry.id == verification.item_id)
                    .ok_or(DecisionError::NotFound)?;
                if input.health_area != Some(true) || !postgraduate.qualifies_for_badge() {
                    return Err(DecisionError::NotEligible);
                }
                let kind = match postgraduate.kind {
                    PostgraduateKind::Mestrado => BadgeType::Mestre,
                    PostgraduateKind::Doutorado => BadgeType::Doutor,
                };
                Ok(plain(vec![spec(kind, None, None)]))
            }
            VerificationItemType::Matricula => {
                let graduation = self
                    .profiles
                    .find(owner)
                    .await?
                    .and_then(|stored| stored.profile.graduation_year)
                    .ok_or(DecisionError::GraduationYearRequired)?;
                let until = Badge::student_valid_until(graduation.value());
                Ok(plain(vec![spec(BadgeType::Estudante, None, Some(until))]))
            }
        }
    }

    async fn check_crm(
        &self,
        verification: &Verification,
        owner: UserId,
        input: ApproveInput,
    ) -> Result<Checked, DecisionError> {
        let (Some(registry_name), Some(observed)) = (input.registry_name, input.observed_status)
        else {
            return Err(DecisionError::SourceUnavailable);
        };
        if verification.crm_conflict {
            return Err(DecisionError::Conflict);
        }
        let registration = self
            .crms
            .list(owner)
            .await?
            .into_iter()
            .find(|crm| crm.id == verification.item_id)
            .ok_or(DecisionError::NotFound)?;
        if self
            .verifications
            .crm_verified_elsewhere(registration.number, registration.uf, owner)
            .await?
        {
            return Err(DecisionError::Conflict);
        }
        let status = ObservedCrmStatus::parse(&observed);
        if !status.grants_badge() {
            return Err(DecisionError::NotActive);
        }
        let profile_name = self
            .profiles
            .find(owner)
            .await?
            .and_then(|stored| stored.profile.full_name);
        let name_matches = profile_name
            .is_some_and(|name| PersonNameMatch::matches(name.as_str(), &registry_name));
        if !name_matches {
            return Err(DecisionError::NameMismatch);
        }

        let mut badges = vec![spec(BadgeType::Medico, None, None)];
        badges.extend(
            input
                .rqe_specialties
                .iter()
                .map(|name| spec(BadgeType::Especialista, Some(name.clone()), None)),
        );
        Ok(Checked {
            badges,
            crm_check: Some((status, input.rqe_specialties)),
            lock_name: true,
        })
    }
}

fn plain(badges: Vec<BadgeSpec>) -> Checked {
    Checked {
        badges,
        crm_check: None,
        lock_name: false,
    }
}

fn spec(
    kind: BadgeType,
    detail: Option<String>,
    valid_until: Option<time::OffsetDateTime>,
) -> BadgeSpec {
    BadgeSpec {
        kind,
        detail,
        valid_until,
    }
}

fn payload(item_type: VerificationItemType, result: &str) -> NotificationPayload {
    NotificationPayload::default()
        .with("item", item_type.as_str())
        .with("result", result)
}

#[cfg(test)]
#[path = "__tests__/decide_verification.usecase.test.rs"]
mod tests;
