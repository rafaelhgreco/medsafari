use application::modules::notifications::{AccountMailer, NotificationPayload};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::Email;
use domain::modules::notifications::NotificationKind;

/// Só para desenvolvimento: registra o evento e os dados dele no log em vez de enviar e-mail.
/// O destinatário não vai para o log; o código do e-mail institucional vai, como o código de
/// acesso do módulo de login, para dar para testar o fluxo sem provedor de e-mail.
pub struct LogAccountMailer;

#[async_trait]
impl AccountMailer for LogAccountMailer {
    async fn send(
        &self,
        _to: &Email,
        kind: NotificationKind,
        payload: &NotificationPayload,
    ) -> Result<(), PortError> {
        let fields: Vec<String> = payload
            .fields()
            .map(|(key, value)| format!("{key}={value}"))
            .collect();
        tracing::info!(
            kind = kind.as_str(),
            fields = fields.join(", "),
            "dev email: account notice"
        );
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/log_account_mailer.provider.test.rs"]
mod tests;
