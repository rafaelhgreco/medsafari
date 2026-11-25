use application::modules::auth::EmailSender;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccessCode, Email};

/// Só para desenvolvimento: registra o link e o código no log em vez de enviar e-mail.
/// É a única exceção à regra de nunca logar segredos de acesso.
pub struct LogEmailSender;

#[async_trait]
impl EmailSender for LogEmailSender {
    async fn send_access(
        &self,
        to: &Email,
        link: &str,
        code: &AccessCode,
        valid_minutes: u32,
    ) -> Result<(), PortError> {
        tracing::info!(
            to = to.as_str(),
            link,
            code = code.as_str(),
            valid_minutes,
            "dev email: access link and code"
        );
        Ok(())
    }
}
