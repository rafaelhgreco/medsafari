use uuid::Uuid;

/// Identificador da tentativa, gerado no navegador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttemptId(pub Uuid);

#[cfg(test)]
#[path = "__tests__/attempt_id.value_object.test.rs"]
mod tests;
