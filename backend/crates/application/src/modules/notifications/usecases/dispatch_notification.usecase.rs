//! Aviso no site e e-mail de cada evento da conta.

use std::sync::Arc;

use domain::modules::auth::{AccountStatus, Email, UserId};
use domain::modules::notifications::{Channel, NotificationKind};

use crate::modules::notifications::{
    AccountMailer, NewNotification, NotificationPayload, NotificationRepository,
};
use crate::shared::{Clock, PortError};

/// Para quem avisar: o `email` é o destino do e-mail, que pode não ser o da conta
/// (o código do e-mail institucional vai para o endereço da universidade).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationTarget {
    pub user_id: UserId,
    pub email: Email,
    pub account: AccountStatus,
}

pub struct DispatchNotification {
    notifications: Arc<dyn NotificationRepository>,
    mailer: Arc<dyn AccountMailer>,
    clock: Arc<dyn Clock>,
}

impl DispatchNotification {
    pub fn new(
        notifications: Arc<dyn NotificationRepository>,
        mailer: Arc<dyn AccountMailer>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            notifications,
            mailer,
            clock,
        }
    }

    pub async fn execute(
        &self,
        target: NotificationTarget,
        kind: NotificationKind,
        payload: NotificationPayload,
    ) -> Result<(), PortError> {
        let channels = kind.channels();
        if channels.contains(&Channel::Site) {
            self.notifications
                .insert(NewNotification {
                    user_id: target.user_id,
                    kind,
                    payload: payload.clone(),
                    created_at: self.clock.now(),
                })
                .await?;
        }
        if channels.contains(&Channel::Email) && Self::may_email(target.account, kind) {
            self.mailer.send(&target.email, kind, &payload).await?;
        }
        Ok(())
    }

    /// Com a conta desativada, agendada para exclusão ou suspensa, só seguem os e-mails
    /// ligados à própria conta.
    fn may_email(account: AccountStatus, kind: NotificationKind) -> bool {
        account == AccountStatus::Ativa || kind.account_related()
    }
}

#[cfg(test)]
#[path = "__tests__/dispatch_notification.usecase.test.rs"]
mod tests;
