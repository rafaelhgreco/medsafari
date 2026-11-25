//! Envio de comprovante para verificação.

use std::sync::Arc;

use domain::modules::notifications::NotificationKind;
use domain::modules::verification::{
    EvidenceFile, Verification, VerificationItemType, VerificationMethod,
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::modules::auth::{IdGenerator, Principal, UserRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::profile::{
    CrmRegistrationRepository, PostgraduateRepository, ResidencyRepository,
};
use crate::modules::verification::{
    FileStorage, NewEvidence, VerificationAppError, VerificationRepository,
};
use crate::shared::{Clock, PortError};
use domain::modules::profile::CrmRegistration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmitInput {
    pub item_type: VerificationItemType,
    /// CRM, residência ou pós-graduação do perfil; para matrícula e especialista, o id do usuário.
    pub item_id: Uuid,
    pub bytes: Vec<u8>,
    pub content_type: String,
    /// Data de emissão da declaração; obrigatória para residência.
    pub issued_at: Option<OffsetDateTime>,
}

pub struct SubmitVerification {
    verifications: Arc<dyn VerificationRepository>,
    crms: Arc<dyn CrmRegistrationRepository>,
    residencies: Arc<dyn ResidencyRepository>,
    postgraduates: Arc<dyn PostgraduateRepository>,
    storage: Arc<dyn FileStorage>,
    ids: Arc<dyn IdGenerator>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    clock: Arc<dyn Clock>,
}

impl SubmitVerification {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        crms: Arc<dyn CrmRegistrationRepository>,
        residencies: Arc<dyn ResidencyRepository>,
        postgraduates: Arc<dyn PostgraduateRepository>,
        storage: Arc<dyn FileStorage>,
        ids: Arc<dyn IdGenerator>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            verifications,
            crms,
            residencies,
            postgraduates,
            storage,
            ids,
            users,
            dispatch,
            clock,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        input: SubmitInput,
    ) -> Result<Uuid, VerificationAppError> {
        principal.require_active()?;
        let file = EvidenceFile::validate(&input.bytes, &input.content_type)?;
        let crm = self.resolve_item(principal, &input).await?;
        if input.item_type == VerificationItemType::Residencia && input.issued_at.is_none() {
            return Err(VerificationAppError::IssuedAtRequired);
        }
        let open = self
            .verifications
            .find_open(principal.user_id, input.item_type, input.item_id)
            .await?;
        if open.is_some() {
            return Err(VerificationAppError::AlreadyPending);
        }
        let conflict = match crm {
            Some(crm) => {
                self.verifications
                    .crm_verified_elsewhere(crm.number, crm.uf, principal.user_id)
                    .await?
            }
            None => false,
        };

        let id = self.ids.uuid();
        let verification = Verification::submit(
            id,
            principal.user_id.0,
            input.item_type,
            input.item_id,
            method_for(input.item_type),
            self.clock.now(),
            conflict,
        );
        let file_key = format!("evidence-{id}");
        self.storage
            .put(
                file_key.clone(),
                input.bytes,
                file.content_type().to_string(),
            )
            .await?;
        self.verifications
            .insert(
                &verification,
                Some(NewEvidence {
                    file_key,
                    issued_at: input.issued_at,
                }),
            )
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
                NotificationKind::ProofReceived,
                NotificationPayload::default().with("item", input.item_type.as_str()),
            )
            .await?;
        Ok(id)
    }

    /// Confere que o item é do usuário; para CRM devolve o registro (número e UF).
    async fn resolve_item(
        &self,
        principal: &Principal,
        input: &SubmitInput,
    ) -> Result<Option<CrmRegistration>, VerificationAppError> {
        let owned = match input.item_type {
            VerificationItemType::Crm => {
                let found = self
                    .crms
                    .list(principal.user_id)
                    .await?
                    .into_iter()
                    .find(|crm| crm.id == input.item_id);
                return found.map(Some).ok_or(VerificationAppError::UnknownItem);
            }
            VerificationItemType::Residencia => self
                .residencies
                .list(principal.user_id)
                .await?
                .iter()
                .any(|residency| residency.id == input.item_id),
            VerificationItemType::Pos => self
                .postgraduates
                .list(principal.user_id)
                .await?
                .iter()
                .any(|postgraduate| postgraduate.id == input.item_id),
            VerificationItemType::Matricula | VerificationItemType::Especialista => {
                input.item_id == principal.user_id.0
            }
        };
        if owned {
            Ok(None)
        } else {
            Err(VerificationAppError::UnknownItem)
        }
    }
}

fn method_for(item_type: VerificationItemType) -> VerificationMethod {
    match item_type {
        VerificationItemType::Crm => VerificationMethod::CarteiraCrm,
        _ => VerificationMethod::Comprovante,
    }
}

#[cfg(test)]
#[path = "__tests__/submit_verification.usecase.test.rs"]
mod tests;
