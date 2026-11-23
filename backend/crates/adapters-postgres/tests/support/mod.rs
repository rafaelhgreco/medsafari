//! Sobe um Postgres descartável (imagem oficial `postgres:17`) e aplica as migrações.

use adapters_postgres::migrate;
use sqlx::{PgPool, postgres::PgPoolOptions};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

pub const POSTGRES_TAG: &str = "17";

/// Mantém o container vivo enquanto o teste usa o pool.
pub struct TestDb {
    pub pool: PgPool,
    _container: ContainerAsync<Postgres>,
}

pub async fn test_db() -> TestDb {
    let container = Postgres::default()
        .with_tag(POSTGRES_TAG)
        .start()
        .await
        .expect("postgres container must start (is DOCKER_HOST pointing to podman?)");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("postgres port must be mapped");
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await
        .expect("must connect to the test database");
    migrate(&pool).await.expect("migrations must apply");
    TestDb {
        pool,
        _container: container,
    }
}
