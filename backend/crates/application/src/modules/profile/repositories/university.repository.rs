use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct University {
    pub id: Uuid,
    pub name: String,
    pub uf: String,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait UniversityRepository: Send + Sync {
    async fn search(&self, query: Option<String>, limit: u32)
    -> Result<Vec<University>, PortError>;
    async fn exists(&self, id: Uuid) -> Result<bool, PortError>;
}
