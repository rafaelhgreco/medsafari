//! Código de 6 dígitos enviado ao e-mail institucional da universidade do perfil.

use std::sync::Arc;

use domain::modules::auth::Email;
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::UniversityRef;
use domain::modules::verification::InstitutionalEmailChallenge;
use time::Duration;

use crate::AuthSettings;
use crate::modules::auth::{IdGenerator, Principal, SecretGenerator, TokenHasher};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::profile::ProfileRepository;
use crate::modules::verification::{
    EmailDomainRepository, InstitutionalEmailChallengeRepository, VerificationAppError,
};
use crate::shared::Clock;

/// O hash do código fica amarrado ao e-mail institucional informado.
pub(crate) fn code_hash_input(email: &Email, code: &str) -> String {
    format!("inst:{}:{code}", email.as_str())
}

pub struct RequestInstitutionalCode {
    profiles: Arc<dyn ProfileRepository>,
    domains: Arc<dyn EmailDomainRepository>,
    challenges: Arc<dyn InstitutionalEmailChallengeRepository>,
    secrets: Arc<dyn SecretGenerator>,
    hasher: Arc<dyn TokenHasher>,
    ids: Arc<dyn IdGenerator>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl RequestInstitutionalCode {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        profiles: Arc<dyn ProfileRepository>,
        domains: Arc<dyn EmailDomainRepository>,
        challenges: Arc<dyn InstitutionalEmailChallengeRepository>,
        secrets: Arc<dyn SecretGenerator>,
        hasher: Arc<dyn TokenHasher>,
        ids: Arc<dyn IdGenerator>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            profiles,
            domains,
            challenges,
            secrets,
            hasher,
            ids,
            dispatch,
            clock,
            settings,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        email: &str,
    ) -> Result<(), VerificationAppError> {
        principal.require_active()?;
        let email = Email::parse(email).map_err(|_| VerificationAppError::InvalidEmail)?;
        let university = match self
            .profiles
            .find(principal.user_id)
            .await?
            .and_then(|stored| stored.profile.university)
        {
            Some(UniversityRef::Listed(id)) => id,
            _ => return Err(VerificationAppError::NoUniversity),
        };
        let now = self.clock.now();
        match self
            .domains
            .university_for_domain(email.domain().to_string())
            .await?
        {
            None => {
                self.domains
                    .record_request(principal.user_id, email.domain().to_string(), now)
                    .await?;
                return Err(VerificationAppError::DomainNotListed);
            }
            Some(found) if found != university => {
                return Err(VerificationAppError::WrongUniversity);
            }
            Some(_) => {}
        }

        let code = self.secrets.code();
        let valid_minutes = self.settings.institutional_code_valid_minutes;
        let challenge = InstitutionalEmailChallenge::new(
            self.ids.uuid(),
            principal.user_id.0,
            email.as_str().to_string(),
            self.hasher.hash(&code_hash_input(&email, code.as_str())),
            now + Duration::minutes(i64::from(valid_minutes)),
        );
        self.challenges.replace(&challenge).await?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id: principal.user_id,
                    email,
                    account: principal.account_status,
                },
                NotificationKind::InstitutionalCode,
                NotificationPayload::default()
                    .with("code", code.as_str())
                    .with("valid_minutes", &valid_minutes.to_string()),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/request_institutional_code.usecase.test.rs"]
mod tests;
