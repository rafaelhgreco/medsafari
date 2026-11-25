use application::modules::privacy::{AuthorRecord, PublicAuthorRepository};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
use domain::modules::profile::Situation;
use sqlx::{Row, postgres::PgRow};
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored author data is invalid: {message}"))
}

macro_rules! select_author {
    ($tail:literal) => {
        concat!(
            "SELECT u.id AS user_id, u.status, p.public_id, p.display_mode, p.full_name, p.situation,
                    COALESCE(uni.name, p.foreign_university) AS university
             FROM users u
             LEFT JOIN profiles p ON p.user_id = u.id
             LEFT JOIN universities uni ON uni.id = p.university_id ",
            $tail
        )
    };
}

impl PgStore {
    async fn author_from_row(&self, row: &PgRow) -> Result<AuthorRecord, PortError> {
        let user_id: Uuid = row.try_get("user_id").map_err(infra)?;
        let status: String = row.try_get("status").map_err(infra)?;
        let mode: Option<String> = row.try_get("display_mode").map_err(infra)?;
        let situation: Option<String> = row.try_get("situation").map_err(infra)?;
        let public_id: Option<Uuid> = row.try_get("public_id").map_err(infra)?;
        Ok(AuthorRecord {
            user_id: UserId(user_id),
            // Sem linha de perfil ainda não há página pública, então o id fica nulo.
            public_id: public_id.unwrap_or(Uuid::nil()),
            display_mode: mode
                .as_deref()
                .map(|text| DisplayMode::parse(text).ok_or_else(|| stored(text)))
                .transpose()?
                .unwrap_or_default(),
            account: if status == "ativa" {
                AuthorAccountState::Active
            } else {
                AuthorAccountState::Inactive
            },
            full_name: row.try_get("full_name").map_err(infra)?,
            situation: situation
                .as_deref()
                .map(Situation::parse)
                .transpose()
                .map_err(stored)?,
            university: row.try_get("university").map_err(infra)?,
            badges: self.unrevoked_badges(user_id).await?,
        })
    }

    async fn unrevoked_badges(&self, user_id: Uuid) -> Result<Vec<Badge>, PortError> {
        let rows = sqlx::query(
            "SELECT id, type, detail, verification_id, valid_until, revoked_at FROM badges
             WHERE user_id = $1 AND revoked_at IS NULL ORDER BY created_at, id",
        )
        .bind(user_id)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let kind: String = row.try_get("type").map_err(infra)?;
                Ok(Badge {
                    id: row.try_get("id").map_err(infra)?,
                    kind: BadgeType::parse(&kind).ok_or_else(|| stored(&kind))?,
                    detail: row.try_get("detail").map_err(infra)?,
                    verification_id: row.try_get("verification_id").map_err(infra)?,
                    valid_until: row.try_get("valid_until").map_err(infra)?,
                    revoked_at: row.try_get("revoked_at").map_err(infra)?,
                })
            })
            .collect()
    }
}

#[async_trait]
impl PublicAuthorRepository for PgStore {
    async fn find_by_public_id(&self, public_id: Uuid) -> Result<Option<AuthorRecord>, PortError> {
        let row = sqlx::query(select_author!("WHERE p.public_id = $1"))
            .bind(public_id)
            .fetch_optional(self.pool())
            .await
            .map_err(infra)?;
        match row {
            Some(row) => Ok(Some(self.author_from_row(&row).await?)),
            None => Ok(None),
        }
    }

    async fn find_by_user(&self, user_id: UserId) -> Result<Option<AuthorRecord>, PortError> {
        let row = sqlx::query(select_author!("WHERE u.id = $1"))
            .bind(user_id.0)
            .fetch_optional(self.pool())
            .await
            .map_err(infra)?;
        match row {
            Some(row) => Ok(Some(self.author_from_row(&row).await?)),
            None => Ok(None),
        }
    }

    async fn set_display_mode(&self, user_id: UserId, mode: DisplayMode) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO profiles (user_id, display_mode) VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET display_mode = EXCLUDED.display_mode, updated_at = now()",
        )
        .bind(user_id.0)
        .bind(mode.as_str())
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
