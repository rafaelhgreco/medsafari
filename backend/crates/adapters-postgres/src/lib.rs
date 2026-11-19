//! Adaptador Postgres: implementa as portas de repositório da `application` com sqlx.

use sqlx::{PgPool, migrate::MigrateError};

/// Aplica as migrações embutidas; é seguro chamar mais de uma vez.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Ponto único de acesso ao banco; cada porta é implementada sobre ele.
#[derive(Clone)]
pub struct PgStore {
    #[allow(dead_code)] // usado pelos repositórios das próximas tarefas
    pool: PgPool,
}

impl PgStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}
