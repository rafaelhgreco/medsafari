use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Specialty {
    pub id: Uuid,
    pub name: String,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait SpecialtyRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Specialty>, PortError>;
    async fn exists(&self, id: Uuid) -> Result<bool, PortError>;
}
