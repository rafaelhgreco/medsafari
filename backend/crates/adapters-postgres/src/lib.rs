//! Adaptador Postgres: implementa as portas de repositório da `application` com sqlx.

mod attempts;
mod error;
mod login_requests;
mod pending_signups;
mod sessions;
mod users;

use std::time::Duration;

use sqlx::{migrate::MigrateError, postgres::PgPoolOptions};

pub use sqlx::PgPool;

const MAX_CONNECTIONS: u32 = 10;
/// Banco inalcançável tem de falhar rápido, em vez de segurar a requisição por 30 s.
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

/// Abre o pool de conexões. O `bootstrap` usa isto para não depender do sqlx.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect(database_url)
        .await
}

/// Como `connect`, mas só conecta no primeiro uso (útil em testes sem banco).
pub fn connect_lazy(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect_lazy(database_url)
}

/// Migrações já aplicadas, como `(versão, descrição)`, em ordem.
pub async fn applied_migrations(pool: &PgPool) -> Result<Vec<(i64, String)>, sqlx::Error> {
    sqlx::query_as("SELECT version, description FROM _sqlx_migrations ORDER BY version")
        .fetch_all(pool)
        .await
}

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
