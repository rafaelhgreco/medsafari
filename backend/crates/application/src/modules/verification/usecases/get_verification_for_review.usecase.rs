use std::sync::Arc;

use domain::modules::auth::UserId;
use domain::modules::profile::{CrmRegistration, Profile};
use domain::modules::verification::{EvidenceFile, Verification, VerificationItemType};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{CrmRegistrationRepository, ProfileRepository};
use crate::modules::verification::{DecisionError, FileStorage, VerificationRepository};

/// Pedido, dados do perfil e CRM lado a lado, para a revisão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewView {
    pub verification: Verification,
    pub profile: Option<Profile>,
    pub crm_registration: Option<CrmRegistration>,
    pub issued_at: Option<OffsetDateTime>,
    pub has_file: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFile {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

pub struct GetVerificationForReview {
    verifications: Arc<dyn VerificationRepository>,
    profiles: Arc<dyn ProfileRepository>,
    crms: Arc<dyn CrmRegistrationRepository>,
    storage: Arc<dyn FileStorage>,
}

impl GetVerificationForReview {
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        profiles: Arc<dyn ProfileRepository>,
        crms: Arc<dyn CrmRegistrationRepository>,
        storage: Arc<dyn FileStorage>,
    ) -> Self {
        Self {
            verifications,
            profiles,
            crms,
            storage,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        id: Uuid,
    ) -> Result<ReviewView, DecisionError> {
        principal.require_staff()?;
        let stored = self
            .verifications
            .find(id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        let owner = UserId(stored.verification.user_id);
        let profile = self.profiles.find(owner).await?.map(|s| s.profile);
        let crm_registration = if stored.verification.item_type == VerificationItemType::Crm {
            self.crms
                .list(owner)
                .await?
                .into_iter()
                .find(|crm| crm.id == stored.verification.item_id)
        } else {
            None
        };
        Ok(ReviewView {
            has_file: stored.file_key.is_some(),
            issued_at: stored.issued_at,
            verification: stored.verification,
            profile,
            crm_registration,
        })
    }

    /// Só a equipe lê o comprovante; depois do prazo de guarda ele já foi apagado.
    pub async fn file(&self, principal: &Principal, id: Uuid) -> Result<ReviewFile, DecisionError> {
        principal.require_staff()?;
        let stored = self
            .verifications
            .find(id)
            .await?
            .ok_or(DecisionError::NotFound)?;
        let key = stored.file_key.ok_or(DecisionError::NotFound)?;
        let bytes = self
            .storage
            .get(key)
            .await?
            .ok_or(DecisionError::NotFound)?;
        let content_type = EvidenceFile::sniff(&bytes).unwrap_or("application/octet-stream");
        Ok(ReviewFile {
            bytes,
            content_type,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/get_verification_for_review.usecase.test.rs"]
mod tests;
