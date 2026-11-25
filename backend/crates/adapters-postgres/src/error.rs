use application::shared::PortError;

/// Converte um erro do sqlx na falha genérica de infraestrutura da `application`.
pub(crate) fn infra(error: sqlx::Error) -> PortError {
    PortError::Infra(error.to_string())
}

pub(crate) fn to_u32(count: i64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Como `infra`, mas violação de unicidade (23505) vira `Conflict`.
pub(crate) fn infra_or_conflict(error: sqlx::Error, what: &str) -> PortError {
    let unique = error
        .as_database_error()
        .and_then(|db| db.code())
        .is_some_and(|code| code == "23505");
    if unique {
        PortError::Conflict(what.to_string())
    } else {
        infra(error)
    }
}
