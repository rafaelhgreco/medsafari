#[path = "health.module.rs"]
mod health_module;
mod providers;

pub(crate) use health_module::health_use_case;
pub use providers::CargoVersion;
