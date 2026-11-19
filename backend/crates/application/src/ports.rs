//! Portas do módulo de acesso: tudo o que os casos de uso pedem ao mundo externo.

use async_trait::async_trait;
use domain::{AccessCode, Attempt, DocumentVersion, Email, SessionId, UserId};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum PortError {
    #[error("infrastructure failure: {0}")]
    Infra(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Document {
    Terms,
    Privacy,
}

/// Versões vigentes (ou aceitas) dos dois documentos legais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermsVersions {
    pub termos: DocumentVersion,
    pub privacidade: DocumentVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewUser {
    pub id: UserId,
    pub email: Email,
    pub display_name: Option<String>,
    pub verified_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    pub document: Document,
    pub version: DocumentVersion,
    pub accepted_at: OffsetDateTime,
    pub ip: String,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    pub id: SessionId,
    pub user_id: UserId,
    pub token_hash: String,
    pub label: String,
    pub created_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: SessionId,
    pub user_id: UserId,
    pub created_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait Clock: Send + Sync {
    fn now(&self) -> OffsetDateTime;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait IdGenerator: Send + Sync {
    fn uuid(&self) -> Uuid;
}

/// Gera os segredos de acesso: token do link e código de 6 dígitos.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait SecretGenerator: Send + Sync {
    fn token(&self) -> String;
    fn code(&self) -> AccessCode;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait TokenHasher: Send + Sync {
    fn hash(&self, value: &str) -> String;
    /// Comparação em tempo constante entre um valor e um hash guardado.
    fn matches(&self, value: &str, hash: &str) -> bool;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait TermsPolicy: Send + Sync {
    fn current(&self) -> TermsVersions;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait EmailSender: Send + Sync {
    async fn send_access(
        &self,
        to: &Email,
        link: &str,
        code: &AccessCode,
        valid_minutes: u32,
    ) -> Result<(), PortError>;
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

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait PendingSignupRepository: Send + Sync {
    async fn insert(
        &self,
        email: &Email,
        token_hash: &str,
        expires_at: OffsetDateTime,
    ) -> Result<(), PortError>;
    async fn consume(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<Email>, PortError>;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError>;
    /// Cria usuário e aceites numa transação; e-mail já existente devolve o usuário existente.
    async fn create_with_acceptances(
        &self,
        user: NewUser,
        acceptances: Vec<Acceptance>,
    ) -> Result<User, PortError>;
    async fn latest_accepted(&self, id: UserId) -> Result<Option<TermsVersions>, PortError>;
    async fn record_acceptances(
        &self,
        id: UserId,
        acceptances: Vec<Acceptance>,
    ) -> Result<(), PortError>;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn insert(&self, session: NewSession) -> Result<(), PortError>;
    async fn find_active(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<SessionRecord>, PortError>;
    async fn touch(
        &self,
        id: SessionId,
        last_used_at: OffsetDateTime,
        new_expires_at: OffsetDateTime,
    ) -> Result<(), PortError>;
    async fn revoke(&self, id: SessionId, now: OffsetDateTime) -> Result<(), PortError>;
    async fn revoke_all(&self, user_id: UserId, now: OffsetDateTime) -> Result<(), PortError>;
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait AttemptRepository: Send + Sync {
    /// Devolve quantas tentativas eram novas.
    async fn insert_many(
        &self,
        user_id: UserId,
        attempts: &[Attempt],
        now: OffsetDateTime,
    ) -> Result<u32, PortError>;
    /// Devolve `true` quando a tentativa era nova.
    async fn insert_one(
        &self,
        user_id: UserId,
        attempt: &Attempt,
        now: OffsetDateTime,
    ) -> Result<bool, PortError>;
    async fn list(&self, user_id: UserId) -> Result<Vec<Attempt>, PortError>;
}
