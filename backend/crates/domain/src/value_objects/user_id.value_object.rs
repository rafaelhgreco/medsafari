use uuid::Uuid;

/// Identificador interno do usuário; nunca é exposto fora do backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

#[cfg(test)]
#[path = "__tests__/user_id.value_object.test.rs"]
mod tests;
