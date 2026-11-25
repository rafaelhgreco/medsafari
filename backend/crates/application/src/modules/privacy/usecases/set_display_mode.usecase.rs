//! Troca do modo de exibição; o modo público exige o aceite da versão vigente do termo.

use std::sync::Arc;

use domain::modules::auth::DocumentVersion;
use domain::modules::notifications::NotificationKind;
use domain::modules::privacy::DisplayMode;

use crate::modules::auth::{Principal, UserRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::privacy::{
    DisplayConsentRepository, PrivacyAppError, PublicAuthorRepository, PublicDisplayTermsPolicy,
};
use crate::shared::{Clock, PortError};

pub struct SetDisplayMode {
    authors: Arc<dyn PublicAuthorRepository>,
    consent: Arc<dyn DisplayConsentRepository>,
    terms: Arc<dyn PublicDisplayTermsPolicy>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
}

impl SetDisplayMode {
    pub fn new(
        authors: Arc<dyn PublicAuthorRepository>,
        consent: Arc<dyn DisplayConsentRepository>,
        terms: Arc<dyn PublicDisplayTermsPolicy>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            authors,
            consent,
            terms,
            users,
            dispatch,
            clock,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        mode: DisplayMode,
        accepted: Option<DocumentVersion>,
        ip: &str,
    ) -> Result<(), PrivacyAppError> {
        principal.require_active()?;
        let now = self.clock.now();
        if mode == DisplayMode::Publico {
            let current = self.terms.current();
            if accepted.as_ref() != Some(&current) {
                return Err(PrivacyAppError::ConsentRequired);
            }
            self.consent
                .record(principal.user_id, current, ip.to_string(), now)
                .await?;
        }
        self.authors
            .set_display_mode(principal.user_id, mode)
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
                NotificationKind::DisplayModeChanged,
                NotificationPayload::default().with("mode", mode.as_str()),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/set_display_mode.usecase.test.rs"]
mod tests;
