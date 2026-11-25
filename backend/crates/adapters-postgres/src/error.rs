use application::shared::PortError;

/// Converte um erro do sqlx na falha genérica de infraestrutura da `application`.
pub(crate) fn infra(error: sqlx::Error) -> PortError {
    PortError::Infra(error.to_string())
}

pub(crate) fn to_u32(count: i64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
