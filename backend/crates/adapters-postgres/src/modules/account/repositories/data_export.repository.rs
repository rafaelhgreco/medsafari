use application::modules::account::{DataExportRepository, NewExport, StoredExport};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use sqlx::Row;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

/// Documento da exportação montado no banco; comprovantes (`file_key`) ficam de fora.
const BUILD_DOCUMENT: &str = "
SELECT jsonb_build_object(
    'generated_at', $2::timestamptz,
    'account', (SELECT to_jsonb(u) FROM (
        SELECT email, display_name, email_verified_at, created_at, status
        FROM users WHERE id = $1) u),
    'profile', (SELECT to_jsonb(p) FROM (
        SELECT full_name, bio, lattes_url, situation, preparing_residency, university_id,
               foreign_university, admission_year, graduation_year, display_mode
        FROM profiles WHERE user_id = $1) p),
    'crm_registrations', COALESCE((SELECT jsonb_agg(to_jsonb(c)) FROM (
        SELECT number, uf FROM crm_registrations WHERE user_id = $1 ORDER BY created_at) c), '[]'),
    'residencies', COALESCE((SELECT jsonb_agg(to_jsonb(r)) FROM (
        SELECT specialty_id, institution, start_year, end_year, status
        FROM residencies WHERE user_id = $1 ORDER BY start_year) r), '[]'),
    'postgraduates', COALESCE((SELECT jsonb_agg(to_jsonb(g)) FROM (
        SELECT kind, area, institution, year, status
        FROM postgraduates WHERE user_id = $1 ORDER BY year) g), '[]'),
    'badges', COALESCE((SELECT jsonb_agg(to_jsonb(b)) FROM (
        SELECT type, detail, valid_until, revoked_at, created_at
        FROM badges WHERE user_id = $1 ORDER BY created_at) b), '[]'),
    'verifications', COALESCE((SELECT jsonb_agg(to_jsonb(v)) FROM (
        SELECT item_type, method, status, reason, rejection, submitted_at, decided_at
        FROM verifications WHERE user_id = $1 ORDER BY submitted_at) v), '[]'),
    'terms_acceptances', COALESCE((SELECT jsonb_agg(to_jsonb(t)) FROM (
        SELECT document, version, accepted_at
        FROM terms_acceptances WHERE user_id = $1 ORDER BY accepted_at) t), '[]'),
    'attempts', COALESCE((SELECT jsonb_agg(to_jsonb(a)) FROM (
        SELECT question_id, selected_option, is_correct, answered_at
        FROM attempts WHERE user_id = $1 ORDER BY answered_at) a), '[]')
)::text";

#[async_trait]
impl DataExportRepository for PgStore {
    async fn last_requested_at(
        &self,
        user_id: UserId,
    ) -> Result<Option<OffsetDateTime>, PortError> {
        sqlx::query_scalar("SELECT max(requested_at) FROM data_exports WHERE user_id = $1")
            .bind(user_id.0)
            .fetch_one(self.pool())
            .await
            .map_err(infra)
    }

    async fn build_document(
        &self,
        user_id: UserId,
        generated_at: OffsetDateTime,
    ) -> Result<Vec<u8>, PortError> {
        let document: String = sqlx::query_scalar(BUILD_DOCUMENT)
            .bind(user_id.0)
            .bind(generated_at)
            .fetch_one(self.pool())
            .await
            .map_err(infra)?;
        Ok(document.into_bytes())
    }

    async fn insert(&self, export: &NewExport) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO data_exports (id, user_id, file_key, requested_at, expires_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(export.id)
        .bind(export.user_id.0)
        .bind(&export.file_key)
        .bind(export.requested_at)
        .bind(export.expires_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<Option<StoredExport>, PortError> {
        let row =
            sqlx::query("SELECT id, user_id, file_key, expires_at FROM data_exports WHERE id = $1")
                .bind(id)
                .fetch_optional(self.pool())
                .await
                .map_err(infra)?;
        row.map(|row| {
            Ok(StoredExport {
                id: row.try_get("id").map_err(infra)?,
                user_id: UserId(row.try_get("user_id").map_err(infra)?),
                file_key: row.try_get("file_key").map_err(infra)?,
                expires_at: row.try_get("expires_at").map_err(infra)?,
            })
        })
        .transpose()
    }

    async fn expired(&self, now: OffsetDateTime) -> Result<Vec<(Uuid, String)>, PortError> {
        let rows = sqlx::query(
            "SELECT id, file_key FROM data_exports WHERE expires_at < $1 ORDER BY expires_at, id",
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

    async fn delete(&self, id: Uuid) -> Result<(), PortError> {
        sqlx::query("DELETE FROM data_exports WHERE id = $1")
            .bind(id)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }
}
