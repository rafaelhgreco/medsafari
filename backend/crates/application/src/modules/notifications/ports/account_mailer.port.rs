use std::collections::BTreeMap;

use async_trait::async_trait;
use domain::modules::auth::Email;
use domain::modules::notifications::NotificationKind;

use crate::shared::PortError;

/// Dados do evento (motivo, data, link) que entram no e-mail e no aviso do site.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationPayload {
    fields: BTreeMap<String, String>,
}

impl NotificationPayload {
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.fields.insert(key.to_string(), value.to_string());
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }

    pub fn fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait AccountMailer: Send + Sync {
    async fn send(
        &self,
        to: &Email,
        kind: NotificationKind,
        payload: &NotificationPayload,
    ) -> Result<(), PortError>;
}
