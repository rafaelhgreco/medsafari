use uuid::Uuid;

/// Identificador interno do usuário; nunca é exposto fora do backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub Uuid);

/// Identificador da tentativa, gerado no navegador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttemptId(pub Uuid);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_15_br_01_ids_are_distinct_types_with_value_equality() {
        let raw = Uuid::from_u128(1);

        assert_eq!(UserId(raw), UserId(raw));
        assert_eq!(SessionId(raw).0, raw);
        assert_eq!(AttemptId(raw).0, raw);
    }
}
