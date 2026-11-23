use async_trait::async_trait;
use domain::modules::auth::Email;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLoginRequest {
    pub id: Uuid,
    pub email: Email,
    pub token_hash: String,
    pub code_hash: String,
    pub ip: String,
    pub created_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsumeOutcome {
    Consumed(Email),
    /// Inexistente, já usado, expirado ou invalidado.
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeOutcome {
    Consumed,
    Wrong { remaining: u8 },
    Gone,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait LoginRequestRepository: Send + Sync {
    async fn count_by_email_since(
        &self,
        email: &Email,
        since: OffsetDateTime,
    ) -> Result<u32, PortError>;
    async fn count_by_ip_since(&self, ip: &str, since: OffsetDateTime) -> Result<u32, PortError>;
    async fn invalidate_open(&self, email: &Email, now: OffsetDateTime) -> Result<(), PortError>;
    async fn insert(&self, request: NewLoginRequest) -> Result<(), PortError>;
    /// Consome o pedido pelo hash do token de forma atômica.
    async fn consume_by_token(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<ConsumeOutcome, PortError>;
    /// Confere o código do pedido aberto mais recente do e-mail, contando o erro.
    async fn verify_code(
        &self,
        email: &Email,
        code_hash: &str,
        now: OffsetDateTime,
        max_attempts: u8,
    ) -> Result<CodeOutcome, PortError>;
    async fn count_code_attempts_by_ip_since(
        &self,
        ip: &str,
        since: OffsetDateTime,
    ) -> Result<u32, PortError>;
    async fn log_code_attempt(&self, ip: &str, at: OffsetDateTime) -> Result<(), PortError>;
}
