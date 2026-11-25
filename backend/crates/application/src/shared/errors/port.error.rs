#[derive(Debug, thiserror::Error)]
pub enum PortError {
    #[error("infrastructure failure: {0}")]
    Infra(String),
    /// Violação de unicidade: o registro já existe.
    #[error("conflict: {0}")]
    Conflict(String),
}
