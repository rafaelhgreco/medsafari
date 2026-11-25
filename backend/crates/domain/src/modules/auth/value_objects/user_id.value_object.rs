use uuid::Uuid;

/// Identificador interno do usuário; nunca é exposto fora do backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);
