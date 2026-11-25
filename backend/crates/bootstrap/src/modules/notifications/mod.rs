#[path = "notifications.module.rs"]
mod notifications_module;
mod providers;

pub(crate) use notifications_module::build;
pub use providers::*;
