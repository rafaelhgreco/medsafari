//! Confirmação do código do e-mail institucional: aprova a matrícula e concede o selo de Estudante.

use std::sync::Arc;

use domain::modules::auth::{AccessCode, Email};
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::notifications::NotificationKind;
use domain::modules::verification::{
    ChallengeOutcome, Verification, VerificationItemType, VerificationMethod,
};

use crate::AuthSettings;
use crate::modules::auth::{IdGenerator, Principal, TokenHasher, UserRepository};
use crate::modules::badges::{BadgeGrant, BadgeSpec, GrantBadgesForVerification};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::profile::ProfileRepository;
use crate::modules::verification::usecases::request_institutional_code_usecase::code_hash_input;
use crate::modules::verification::{
    InstitutionalEmailChallengeRepository, VerificationAppError, VerificationRepository,
};
use crate::shared::{Clock, PortError};

pub struct ConfirmInstitutionalCode {
    profiles: Arc<dyn ProfileRepository>,
    challenges: Arc<dyn InstitutionalEmailChallengeRepository>,
    verifications: Arc<dyn VerificationRepository>,
    grant: Arc<GrantBadgesForVerification>,
    hasher: Arc<dyn TokenHasher>,
    ids: Arc<dyn IdGenerator>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl ConfirmInstitutionalCode {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        profiles: Arc<dyn ProfileRepository>,
        challenges: Arc<dyn InstitutionalEmailChallengeRepository>,
        verifications: Arc<dyn VerificationRepository>,
        grant: Arc<GrantBadgesForVerification>,
        hasher: Arc<dyn TokenHasher>,
        ids: Arc<dyn IdGenerator>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            profiles,
            challenges,
            verifications,
            grant,
            hasher,
            ids,
            users,
            dispatch,
            clock,
            settings,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        email: &str,
        code: &str,
    ) -> Result<(), VerificationAppError> {
        principal.require_active()?;
        let email = Email::parse(email).map_err(|_| VerificationAppError::InvalidEmail)?;
        let code = AccessCode::parse(code).map_err(|_| VerificationAppError::InvalidCode)?;
        // Sem o ano de conclusão não há validade para o selo; o código fica intacto
        // para o usuário completar o perfil e tentar de novo.
        let graduation = self
            .profiles
            .find(principal.user_id)
            .await?
            .and_then(|stored| stored.profile.graduation_year)
            .ok_or(VerificationAppError::GraduationYearRequired)?;

        let mut challenge = self
            .challenges
            .find_open(principal.user_id, email.as_str().to_string())
            .await?
            .ok_or(VerificationAppError::CodeExpired)?;
        let now = self.clock.now();
        let matches = self.hasher.matches(
            &code_hash_input(&email, code.as_str()),
            &challenge.code_hash,
        );
        let outcome = challenge.attempt(matches, now, self.settings.institutional_max_attempts);
        match outcome {
            ChallengeOutcome::Expired => return Err(VerificationAppError::CodeExpired),
            ChallengeOutcome::Exhausted => return Err(VerificationAppError::CodeLocked),
            ChallengeOutcome::Wrong { remaining } => {
                self.challenges.save(&challenge).await?;
                return Err(VerificationAppError::WrongCode { remaining });
            }
            ChallengeOutcome::Confirmed => self.challenges.save(&challenge).await?,
        }

        let verification = Verification::submit(
            self.ids.uuid(),
            principal.user_id.0,
            VerificationItemType::Matricula,
            principal.user_id.0,
            VerificationMethod::EmailInstitucional,
            now,
            false,
        )
        .approve_automatic(now)?;
        self.verifications.insert(&verification, None).await?;
        self.grant
            .execute(&BadgeGrant {
                user_id: principal.user_id,
                verification_id: verification.id,
                badges: vec![BadgeSpec {
                    kind: BadgeType::Estudante,
                    detail: None,
                    valid_until: Some(Badge::student_valid_until(graduation.value())),
                }],
            })
            .await?;

        let user = self
            .users
            .find_by_id(principal.user_id)
            .await?
            .ok_or_else(|| PortError::Infra("authenticated user not found".into()))?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id: principal.user_id,
                    email: user.email,
                    account: principal.account_status,
                },
                NotificationKind::VerificationDecided,
                NotificationPayload::default()
                    .with("item", VerificationItemType::Matricula.as_str())
                    .with("result", "aprovado"),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/confirm_institutional_code.usecase.test.rs"]
mod tests;
