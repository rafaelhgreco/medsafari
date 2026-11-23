//! Composição: liga os adaptadores concretos aos casos de uso.
//! Só configuração e fiação; nenhuma regra de negócio.

mod background_email_sender;
mod config;
mod dotenv;
mod env_terms_policy;
mod hmac_hasher;
mod log_email_sender;
mod modules;
mod os_id_generator;
mod os_secret_generator;
mod system_clock;
mod wiring;

pub use config::{Config, ConfigError, DEFAULT_LISTEN_ADDR, EmailProvider};
pub use dotenv::Env;
pub use modules::health::CargoVersion;
pub use wiring::{build_router, build_router_with_email};
