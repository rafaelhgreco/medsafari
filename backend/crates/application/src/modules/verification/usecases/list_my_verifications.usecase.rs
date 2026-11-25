use std::sync::Arc;

use domain::modules::verification::{
    RejectionReason, Verification, VerificationItemType, VerificationStatus,
};
use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{
    CrmRegistrationRepository, PostgraduateRepository, ResidencyRepository,
};
use crate::modules::verification::{VerificationAppError, VerificationRepository};

/// Situação de cada item verificável do usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemStatus {
    pub item_type: VerificationItemType,
    pub item_id: Uuid,
    pub status: VerificationStatus,
    pub reason: Option<String>,
    pub rejection: Option<RejectionReason>,
    /// Falta enviar, ou o último envio foi recusado ou revogado.
    pub can_resubmit: bool,
}

pub struct ListMyVerifications {
    verifications: Arc<dyn VerificationRepository>,
    crms: Arc<dyn CrmRegistrationRepository>,
    residencies: Arc<dyn ResidencyRepository>,
    postgraduates: Arc<dyn PostgraduateRepository>,
}

impl ListMyVerifications {
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        crms: Arc<dyn CrmRegistrationRepository>,
        residencies: Arc<dyn ResidencyRepository>,
        postgraduates: Arc<dyn PostgraduateRepository>,
    ) -> Self {
        Self {
            verifications,
            crms,
            residencies,
            postgraduates,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
    ) -> Result<Vec<ItemStatus>, VerificationAppError> {
        principal.require_active()?;
        let user = principal.user_id;
        let stored = self.verifications.list_for_user(user).await?;

        let mut items = vec![
            (VerificationItemType::Matricula, user.0),
            (VerificationItemType::Especialista, user.0),
        ];
        items.extend(
            self.crms
                .list(user)
                .await?
                .into_iter()
                .map(|crm| (VerificationItemType::Crm, crm.id)),
        );
        items.extend(
            self.residencies
                .list(user)
                .await?
                .into_iter()
                .map(|residency| (VerificationItemType::Residencia, residency.id)),
        );
        items.extend(
            self.postgraduates
                .list(user)
                .await?
                .into_iter()
                .map(|postgraduate| (VerificationItemType::Pos, postgraduate.id)),
        );

        Ok(items
            .into_iter()
            .map(|(item_type, item_id)| status_of(&stored, item_type, item_id))
            .collect())
    }
}

fn status_of(
    stored: &[Verification],
    item_type: VerificationItemType,
    item_id: Uuid,
) -> ItemStatus {
    let latest = stored
        .iter()
        .filter(|v| v.item_type == item_type && v.item_id == item_id)
        .max_by_key(|v| v.submitted_at);
    let status = latest.map(|v| v.status).unwrap_or_default();
    ItemStatus {
        item_type,
        item_id,
        status,
        reason: latest.and_then(|v| v.reason.clone()),
        rejection: latest.and_then(|v| v.rejection),
        can_resubmit: matches!(
            status,
            VerificationStatus::NaoEnviado
                | VerificationStatus::Recusado
                | VerificationStatus::Revogado
        ),
    }
}

#[cfg(test)]
#[path = "__tests__/list_my_verifications.usecase.test.rs"]
mod tests;
