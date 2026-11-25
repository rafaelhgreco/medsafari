//! Composição: liga os adaptadores concretos aos casos de uso.
//! Só configuração e fiação; nenhuma regra de negócio.

mod config;
mod dotenv;
mod jobs;
mod modules;
mod shared;
mod wiring;

pub use config::{Config, ConfigError, DEFAULT_LISTEN_ADDR, EmailProvider};
pub use dotenv::Env;
pub use jobs::{Job, JobError, JobRunner};
pub use modules::health::CargoVersion;
pub use modules::notifications::LogAccountMailer;
pub use modules::privacy::{EnvPublicDisplayTerms, ZeroPublishedQuestions};
pub use modules::verification::LocalFileStorage;
pub use wiring::{build_jobs, build_router, build_router_with_email, build_router_with_ports};
