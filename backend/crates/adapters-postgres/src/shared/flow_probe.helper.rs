//! Consultas de apoio aos testes de fluxo completo (feature `test-support`). Elas ficam aqui
//! porque só este crate pode falar SQL; o `bootstrap` os usa para preparar e conferir o banco.

use sqlx::PgPool;
use time::OffsetDateTime;

use crate::error::infra;

/// Linhas que sobraram depois de uma exclusão de conta.
#[derive(Debug, PartialEq, Eq)]
pub struct RemainingRows {
    pub users: i64,
    pub profiles: i64,
    pub attempts: i64,
    pub verifications: i64,
    pub data_exports: i64,
    pub sessions: i64,
}

/// O que sobrou de um aceite de termos: se ainda aponta para alguém e qual IP guardou.
#[derive(Debug, PartialEq, Eq)]
pub struct AcceptanceTrace {
    pub has_owner: bool,
    pub ip: String,
}

pub struct FlowProbe {
    pool: PgPool,
}

impl FlowProbe {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Promove uma conta existente a equipe, como faz `dev/create-staff.sh`.
    pub async fn grant_staff(&self, email: &str) -> Result<(), String> {
        sqlx::query("UPDATE users SET is_staff = true WHERE email = $1")
            .bind(email)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(|error| infra(error).to_string())
    }

    /// Faz a carência de exclusão da conta vencer ontem.
    pub async fn make_deletion_due(&self, email: &str) -> Result<(), String> {
        sqlx::query("UPDATE users SET deletion_due_at = now() - interval '1 day' WHERE email = $1")
            .bind(email)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(|error| infra(error).to_string())
    }

    pub async fn deletion_due_at(&self, email: &str) -> Result<Option<OffsetDateTime>, String> {
        sqlx::query_scalar("SELECT deletion_due_at FROM users WHERE email = $1")
            .bind(email)
            .fetch_one(&self.pool)
            .await
            .map_err(|error| infra(error).to_string())
    }

    pub async fn remaining_rows(&self) -> Result<RemainingRows, String> {
        let row: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM profiles),
                    (SELECT count(*) FROM attempts), (SELECT count(*) FROM verifications),
                    (SELECT count(*) FROM data_exports), (SELECT count(*) FROM sessions)",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|error| infra(error).to_string())?;
        Ok(RemainingRows {
            users: row.0,
            profiles: row.1,
            attempts: row.2,
            verifications: row.3,
            data_exports: row.4,
            sessions: row.5,
        })
    }

    pub async fn acceptances(&self) -> Result<Vec<AcceptanceTrace>, String> {
        let rows: Vec<(Option<uuid::Uuid>, String)> =
            sqlx::query_as("SELECT user_id, ip FROM terms_acceptances ORDER BY document")
                .fetch_all(&self.pool)
                .await
                .map_err(|error| infra(error).to_string())?;
        Ok(rows
            .into_iter()
            .map(|(user, ip)| AcceptanceTrace {
                has_owner: user.is_some(),
                ip,
            })
            .collect())
    }

    pub async fn active_badges(&self) -> Result<i64, String> {
        sqlx::query_scalar("SELECT count(*) FROM badges WHERE revoked_at IS NULL")
            .fetch_one(&self.pool)
            .await
            .map_err(|error| infra(error).to_string())
    }
}
