use uuid::Uuid;

/// Identificador da tentativa, gerado no navegador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttemptId(pub Uuid);
