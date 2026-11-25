use application::modules::verification::{NewEvidence, StoredVerification, VerificationRepository};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{BrazilianUf, CrmNumber};
use domain::modules::verification::{
    ObservedCrmStatus, RejectionReason, Verification, VerificationItemType, VerificationMethod,
    VerificationStatus,
};
use sqlx::{Row, postgres::PgRow};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::{infra, infra_or_conflict};

/// `SELECT` de todas as colunas; literal em tempo de compilação, porque o sqlx não aceita SQL montado em execução.
macro_rules! select_verifications {
    ($tail:literal) => {
        concat!(
            "SELECT id, user_id, item_type, item_id, method, status, reason, rejection,
                submitted_at, decided_by, decided_at, crm_conflict, observed_status,
                observed_specialties, file_key, file_delete_at, issued_at
             FROM verifications ",
            $tail
        )
    };
}

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored verification is invalid: {message}"))
}

fn verification_from_row(row: &PgRow) -> Result<Verification, PortError> {
    let item_type: String = row.try_get("item_type").map_err(infra)?;
    let method: String = row.try_get("method").map_err(infra)?;
    let status: String = row.try_get("status").map_err(infra)?;
    let rejection: Option<String> = row.try_get("rejection").map_err(infra)?;
    let observed: Option<String> = row.try_get("observed_status").map_err(infra)?;
    Ok(Verification {
        id: row.try_get("id").map_err(infra)?,
        user_id: row.try_get("user_id").map_err(infra)?,
        item_type: VerificationItemType::parse(&item_type).map_err(stored)?,
        item_id: row.try_get("item_id").map_err(infra)?,
        method: VerificationMethod::parse(&method).map_err(stored)?,
        status: VerificationStatus::parse(&status).map_err(stored)?,
        reason: row.try_get("reason").map_err(infra)?,
        rejection: rejection
            .as_deref()
            .map(RejectionReason::parse)
            .transpose()
            .map_err(stored)?,
        submitted_at: row.try_get("submitted_at").map_err(infra)?,
        decided_by: row.try_get("decided_by").map_err(infra)?,
        decided_at: row.try_get("decided_at").map_err(infra)?,
        crm_conflict: row.try_get("crm_conflict").map_err(infra)?,
        observed_status: observed.as_deref().map(ObservedCrmStatus::parse),
        observed_specialties: row.try_get("observed_specialties").map_err(infra)?,
    })
}

#[async_trait]
impl VerificationRepository for PgStore {
    async fn insert(
        &self,
        verification: &Verification,
        evidence: Option<NewEvidence>,
    ) -> Result<(), PortError> {
        // Número e UF do CRM vêm do cadastro do perfil, para o índice único de CRM verificado.
        sqlx::query(
            "INSERT INTO verifications
                (id, user_id, item_type, item_id, method, status, reason, rejection, submitted_at,
                 decided_by, decided_at, crm_conflict, observed_status, observed_specialties,
                 file_key, issued_at, crm_number, crm_uf)
             SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                    c.number, c.uf
             FROM (SELECT 1) AS one
             LEFT JOIN crm_registrations c ON c.id = $4 AND $3 = 'crm'",
        )
        .bind(verification.id)
        .bind(verification.user_id)
        .bind(verification.item_type.as_str())
        .bind(verification.item_id)
        .bind(verification.method.as_str())
        .bind(verification.status.as_str())
        .bind(verification.reason.as_deref())
        .bind(verification.rejection.map(|r| r.as_str()))
        .bind(verification.submitted_at)
        .bind(verification.decided_by)
        .bind(verification.decided_at)
        .bind(verification.crm_conflict)
        .bind(
            verification
                .observed_status
                .as_ref()
                .map(ObservedCrmStatus::as_text),
        )
        .bind(&verification.observed_specialties)
        .bind(evidence.as_ref().map(|e| e.file_key.as_str()))
        .bind(evidence.as_ref().and_then(|e| e.issued_at))
        .execute(self.pool())
        .await
        .map_err(|error| infra_or_conflict(error, "verification"))?;
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<Option<StoredVerification>, PortError> {
        let row = sqlx::query(select_verifications!("WHERE id = $1"))
            .bind(id)
            .fetch_optional(self.pool())
            .await
            .map_err(infra)?;
        row.as_ref()
            .map(|row| {
                Ok(StoredVerification {
                    verification: verification_from_row(row)?,
                    file_key: row.try_get("file_key").map_err(infra)?,
                    issued_at: row.try_get("issued_at").map_err(infra)?,
                    evidence_delete_at: row.try_get("file_delete_at").map_err(infra)?,
                })
            })
            .transpose()
    }

    async fn queue(&self, limit: u32, offset: u32) -> Result<Vec<Verification>, PortError> {
        let rows = sqlx::query(select_verifications!(
            "WHERE status = 'pendente'
             ORDER BY submitted_at, id LIMIT $1 OFFSET $2"
        ))
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter().map(verification_from_row).collect()
    }

    async fn save_decision(
        &self,
        verification: &Verification,
        evidence_delete_at: Option<OffsetDateTime>,
    ) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE verifications SET
                status = $2, reason = $3, rejection = $4, decided_by = $5, decided_at = $6,
                observed_status = $7, observed_specialties = $8,
                file_delete_at = COALESCE($9, file_delete_at)
             WHERE id = $1",
        )
        .bind(verification.id)
        .bind(verification.status.as_str())
        .bind(verification.reason.as_deref())
        .bind(verification.rejection.map(|r| r.as_str()))
        .bind(verification.decided_by)
        .bind(verification.decided_at)
        .bind(
            verification
                .observed_status
                .as_ref()
                .map(ObservedCrmStatus::as_text),
        )
        .bind(&verification.observed_specialties)
        .bind(evidence_delete_at)
        .execute(self.pool())
        .await
        .map_err(|error| infra_or_conflict(error, "verified crm"))?;
        Ok(())
    }

    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<Verification>, PortError> {
        let rows = sqlx::query(select_verifications!(
            "WHERE user_id = $1 ORDER BY submitted_at, id"
        ))
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter().map(verification_from_row).collect()
    }

    async fn find_open(
        &self,
        user_id: UserId,
        item_type: VerificationItemType,
        item_id: Uuid,
    ) -> Result<Option<Verification>, PortError> {
        let row = sqlx::query(select_verifications!(
            "WHERE user_id = $1 AND item_type = $2 AND item_id = $3 AND status = 'pendente'
             LIMIT 1"
        ))
        .bind(user_id.0)
        .bind(item_type.as_str())
        .bind(item_id)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?;
        row.as_ref().map(verification_from_row).transpose()
    }

    async fn crm_verified_elsewhere(
        &self,
        number: CrmNumber,
        uf: BrazilianUf,
        except_user: UserId,
    ) -> Result<bool, PortError> {
        sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT 1 FROM verifications
                WHERE item_type = 'crm' AND status = 'aprovado'
                  AND crm_number = $1 AND crm_uf = $2 AND user_id <> $3)",
        )
        .bind(number.as_str())
        .bind(uf.as_str())
        .bind(except_user.0)
        .fetch_one(self.pool())
        .await
        .map_err(infra)
    }

    async fn expired_evidence(
        &self,
        now: OffsetDateTime,
    ) -> Result<Vec<(Uuid, String)>, PortError> {
        let rows = sqlx::query(
            "SELECT id, file_key FROM verifications
             WHERE file_key IS NOT NULL AND file_delete_at <= $1
             ORDER BY file_delete_at, id",
        )
        .bind(now)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                Ok((
                    row.try_get("id").map_err(infra)?,
                    row.try_get("file_key").map_err(infra)?,
                ))
            })
            .collect()
    }

    async fn clear_file(&self, verification_id: Uuid) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE verifications SET file_key = NULL, file_delete_at = NULL WHERE id = $1",
        )
        .bind(verification_id)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
