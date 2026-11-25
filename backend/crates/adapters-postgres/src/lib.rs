//! Adaptador Postgres: implementa as portas de repositório da `application` com sqlx.

mod database;
mod error;
mod modules;
mod pg_store;
mod shared;

pub use database::{PgPool, applied_migrations, connect, connect_lazy, migrate};
pub use pg_store::PgStore;
#[cfg(feature = "test-support")]
pub use shared::{AcceptanceTrace, FlowProbe, RemainingRows};
