//! Pedido de acesso por e-mail: valida, aplica limites, grava hashes e envia link e código.

use std::sync::Arc;

use domain::modules::auth::Email;
use time::{Duration, OffsetDateTime};

use crate::AuthSettings;
use crate::modules::auth::{
    EmailSender, IdGenerator, LoginRequestRepository, NewLoginRequest, SecretGenerator, TokenHasher,
};
use crate::shared::{Clock, PortError};

#[derive(Debug, thiserror::Error)]
pub enum RequestAccessError {
    #[error("invalid email")]
    InvalidEmail,
    #[error(transparent)]
    Infra(#[from] PortError),
}

pub struct RequestAccess {
    requests: Arc<dyn LoginRequestRepository>,
    secrets: Arc<dyn SecretGenerator>,
    hasher: Arc<dyn TokenHasher>,
    ids: Arc<dyn IdGenerator>,
    email: Arc<dyn EmailSender>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

/// Texto que vira o hash do código: amarra o código ao e-mail do pedido.
pub(crate) fn code_hash_input(email: &Email, code: &str) -> String {
    format!("{}:{code}", email.as_str())
}

impl RequestAccess {
    pub fn new(
        requests: Arc<dyn LoginRequestRepository>,
        secrets: Arc<dyn SecretGenerator>,
        hasher: Arc<dyn TokenHasher>,
        ids: Arc<dyn IdGenerator>,
        email: Arc<dyn EmailSender>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            requests,
            secrets,
            hasher,
            ids,
            email,
            clock,
            settings,
        }
    }

    /// Devolve `Ok(())` tanto quando enviou quanto quando um limite impediu o envio,
    /// para que a resposta não revele nada.
    pub async fn execute(&self, email: &str, ip: &str) -> Result<(), RequestAccessError> {
        let email = Email::parse(email).map_err(|_| RequestAccessError::InvalidEmail)?;
        let now = self.clock.now();
        if self.over_limit(&email, ip, now).await? {
            return Ok(());
        }

        let token = self.secrets.token();
        let code = self.secrets.code();
        self.requests.invalidate_open(&email, now).await?;
        self.requests
            .insert(NewLoginRequest {
                id: self.ids.uuid(),
                email: email.clone(),
                token_hash: self.hasher.hash(&token),
                code_hash: self.hasher.hash(&code_hash_input(&email, code.as_str())),
                ip: ip.to_string(),
                created_at: now,
                expires_at: now + Duration::minutes(i64::from(self.settings.code_valid_minutes)),
            })
            .await?;

        let link = format!(
            "{}{}?token={token}",
            self.settings.app_base_url, self.settings.verify_path
        );
        self.email
            .send_access(&email, &link, &code, self.settings.code_valid_minutes)
            .await?;
        Ok(())
    }

    async fn over_limit(
        &self,
        email: &Email,
        ip: &str,
        now: OffsetDateTime,
    ) -> Result<bool, PortError> {
        let by_email_15min = self
            .requests
            .count_by_email_since(email, now - Duration::minutes(15))
            .await?;
        if by_email_15min >= self.settings.email_per_15min {
            return Ok(true);
        }
        let by_email_day = self
            .requests
            .count_by_email_since(email, now - Duration::days(1))
            .await?;
        if by_email_day >= self.settings.email_per_day {
            return Ok(true);
        }
        let by_ip = self
            .requests
            .count_by_ip_since(ip, now - Duration::hours(1))
            .await?;
        Ok(by_ip >= self.settings.ip_sends_per_hour)
    }
}

#[cfg(test)]
#[path = "__tests__/request_access.usecase.test.rs"]
mod tests;
