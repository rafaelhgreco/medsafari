use async_trait::async_trait;

use crate::shared::PortError;

/// Armazenamento privado de comprovantes e exportações; as chaves são opacas.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait FileStorage: Send + Sync {
    async fn put(&self, key: String, bytes: Vec<u8>, content_type: String)
    -> Result<(), PortError>;
    async fn get(&self, key: String) -> Result<Option<Vec<u8>>, PortError>;
    /// Apagar uma chave que não existe é sucesso.
    async fn delete(&self, key: String) -> Result<(), PortError>;
}
