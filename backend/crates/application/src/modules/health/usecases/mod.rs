#[path = "get_health.usecase.rs"]
mod get_health_usecase;

pub use get_health_usecase::{GetHealth, GetHealthError, Health, HealthStatus};
