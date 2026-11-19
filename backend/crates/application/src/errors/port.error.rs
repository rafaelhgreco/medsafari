#[derive(Debug, thiserror::Error)]
pub enum PortError {
    #[error("infrastructure failure: {0}")]
    Infra(String),
}
