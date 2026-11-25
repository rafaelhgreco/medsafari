use std::collections::BTreeMap;

use application::modules::notifications::StoredNotification;
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationDto {
    pub id: Uuid,
    /// Tipo do evento, por exemplo `verification_decided`.
    pub kind: String,
    /// Dados do evento (motivo, data, item).
    pub payload: BTreeMap<String, String>,
    pub created_at: String,
    pub read_at: Option<String>,
}

impl From<StoredNotification> for NotificationDto {
    fn from(notification: StoredNotification) -> Self {
        Self {
            id: notification.id,
            kind: notification.kind.as_str().to_string(),
            payload: notification
                .payload
                .fields()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
            created_at: notification.created_at.format(&Rfc3339).unwrap_or_default(),
            read_at: notification.read_at.and_then(|at| at.format(&Rfc3339).ok()),
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct NotificationQuery {
    /// Quantidade máxima (padrão 20, máximo 100).
    pub limit: Option<u32>,
}
