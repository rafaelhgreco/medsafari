use std::sync::Arc;

use application::modules::auth::EmailSender;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccessCode, Email};

/// Envia em segundo plano: a resposta HTTP não espera o provedor nem muda se ele falhar,
/// o que mantém a resposta do pedido de acesso igual para qualquer e-mail.
pub struct BackgroundEmailSender {
    inner: Arc<dyn EmailSender>,
}

impl BackgroundEmailSender {
    pub fn new(inner: Arc<dyn EmailSender>) -> Self {
        Self { inner }
    }
}

#[async_trait]
impl EmailSender for BackgroundEmailSender {
    async fn send_access(
        &self,
        to: &Email,
        link: &str,
        code: &AccessCode,
        valid_minutes: u32,
    ) -> Result<(), PortError> {
        let inner = self.inner.clone();
        let (to, link, code) = (to.clone(), link.to_string(), code.clone());
        tokio::spawn(async move {
            if let Err(error) = inner.send_access(&to, &link, &code, valid_minutes).await {
                tracing::warn!(%error, "access email could not be sent");
            }
        });
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/background_email_sender.provider.test.rs"]
mod tests;
