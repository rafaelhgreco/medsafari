#[path = "auth.module.rs"]
mod auth_module;
mod providers;

pub(crate) use auth_module::build;
pub use providers::{BackgroundEmailSender, LogEmailSender};
