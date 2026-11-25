#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum HealthError {
    #[error("application version must not be empty")]
    EmptyVersion,
}
