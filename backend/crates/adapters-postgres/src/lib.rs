//! Adaptador Postgres: implementa as portas de repositório da `application` com sqlx.

mod error;
mod login_requests;
mod pending_signups;

use sqlx::{PgPool, migrate::MigrateError};

/// Aplica as migrações embutidas; é seguro chamar mais de uma vez.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Ponto único de acesso ao banco; cada porta é implementada sobre ele.
#[derive(Clone)]
pub struct PgStore {
    pool: PgPool,
}

impl PgStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}
