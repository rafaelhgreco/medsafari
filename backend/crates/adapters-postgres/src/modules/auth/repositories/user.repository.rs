use application::modules::auth::{
    Acceptance, Document, NewUser, TermsVersions, User, UserRepository,
};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, DocumentVersion, Email, UserId};
use sqlx::{Postgres, Row, Transaction, postgres::PgRow};
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

fn document_name(document: Document) -> &'static str {
    match document {
        Document::Terms => "termos",
        Document::Privacy => "privacidade",
    }
}

fn user_from_row(row: &PgRow) -> Result<User, PortError> {
    let email: String = row.try_get("email").map_err(infra)?;
    Ok(User {
        id: UserId(row.try_get::<Uuid, _>("id").map_err(infra)?),
        email: Email::parse(&email)
            .map_err(|error| PortError::Infra(format!("stored email is invalid: {error}")))?,
        display_name: row.try_get("display_name").map_err(infra)?,
    })
}

async fn insert_acceptances(
    tx: &mut Transaction<'_, Postgres>,
    user_id: UserId,
    acceptances: &[Acceptance],
) -> Result<(), PortError> {
    for acceptance in acceptances {
        sqlx::query(
            "INSERT INTO terms_acceptances (user_id, document, version, accepted_at, ip)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(user_id.0)
        .bind(document_name(acceptance.document))
        .bind(acceptance.version.as_str())
        .bind(acceptance.accepted_at)
        .bind(&acceptance.ip)
        .execute(&mut **tx)
        .await
        .map_err(infra)?;
    }
    Ok(())
}

#[async_trait]
impl UserRepository for PgStore {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError> {
        sqlx::query(
            "SELECT id, email, display_name FROM users WHERE email = $1 AND deleted_at IS NULL",
        )
        .bind(email.as_str())
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?
        .as_ref()
        .map(user_from_row)
        .transpose()
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError> {
        sqlx::query(
            "SELECT id, email, display_name FROM users WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id.0)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?
        .as_ref()
        .map(user_from_row)
        .transpose()
    }

    async fn create_with_acceptances(
        &self,
        user: NewUser,
        acceptances: Vec<Acceptance>,
    ) -> Result<User, PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        let inserted = sqlx::query(
            "INSERT INTO users (id, email, display_name, email_verified_at, created_at)
             VALUES ($1, $2, $3, $4, $4)
             ON CONFLICT (email) DO NOTHING
             RETURNING id, email, display_name",
        )
        .bind(user.id.0)
        .bind(user.email.as_str())
        .bind(user.display_name.as_deref())
        .bind(user.verified_at)
        .fetch_optional(&mut *tx)
        .await
        .map_err(infra)?;

        let Some(row) = inserted else {
            // Outra requisição criou a conta antes: devolve a existente, sem novos aceites.
            tx.rollback().await.map_err(infra)?;
            return self
                .find_by_email(&user.email)
                .await?
                .ok_or_else(|| PortError::Infra("user vanished after conflict".into()));
        };
        let created = user_from_row(&row)?;
        insert_acceptances(&mut tx, created.id, &acceptances).await?;
        tx.commit().await.map_err(infra)?;
        Ok(created)
    }

    async fn find_account_status(&self, id: UserId) -> Result<Option<AccountStatus>, PortError> {
        let status: Option<String> = sqlx::query_scalar("SELECT status FROM users WHERE id = $1")
            .bind(id.0)
            .fetch_optional(self.pool())
            .await
            .map_err(infra)?;
        status
            .map(|text| {
                AccountStatus::parse(&text)
                    .map_err(|error| PortError::Infra(format!("stored status is invalid: {error}")))
            })
            .transpose()
    }

    async fn cancel_scheduled_deletion(&self, id: UserId) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE users SET status = 'ativa', deletion_due_at = NULL
             WHERE id = $1 AND status = 'exclusao_agendada'",
        )
        .bind(id.0)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn latest_accepted(&self, id: UserId) -> Result<Option<TermsVersions>, PortError> {
        let rows = sqlx::query(
            "SELECT DISTINCT ON (document) document, version
             FROM terms_acceptances WHERE user_id = $1
             ORDER BY document, accepted_at DESC, id",
        )
        .bind(id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;

        let mut termos = None;
        let mut privacidade = None;
        for row in &rows {
            let document: String = row.try_get("document").map_err(infra)?;
            let version: String = row.try_get("version").map_err(infra)?;
            let version = DocumentVersion::new(version)
                .map_err(|error| PortError::Infra(format!("stored version is invalid: {error}")))?;
            match document.as_str() {
                "termos" => termos = Some(version),
                "privacidade" => privacidade = Some(version),
                _ => {}
            }
        }
        Ok(termos
            .zip(privacidade)
            .map(|(termos, privacidade)| TermsVersions {
                termos,
                privacidade,
            }))
    }

    async fn record_acceptances(
        &self,
        id: UserId,
        acceptances: Vec<Acceptance>,
    ) -> Result<(), PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        insert_acceptances(&mut tx, id, &acceptances).await?;
        tx.commit().await.map_err(infra)?;
        Ok(())
    }
}
