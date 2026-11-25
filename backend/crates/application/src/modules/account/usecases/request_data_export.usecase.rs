use std::sync::Arc;

use domain::modules::notifications::NotificationKind;
use time::Duration;
use uuid::Uuid;

use crate::AuthSettings;
use crate::modules::account::{AccountAppError, DataExportRepository, NewExport};
use crate::modules::auth::{IdGenerator, Principal, UserRepository};
use crate::modules::notifications::{
    DispatchNotification, NotificationPayload, NotificationTarget,
};
use crate::modules::verification::FileStorage;
use crate::shared::{Clock, PortError};

pub struct RequestDataExport {
    exports: Arc<dyn DataExportRepository>,
    storage: Arc<dyn FileStorage>,
    users: Arc<dyn UserRepository>,
    dispatch: Arc<DispatchNotification>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl RequestDataExport {
    pub fn new(
        exports: Arc<dyn DataExportRepository>,
        storage: Arc<dyn FileStorage>,
        users: Arc<dyn UserRepository>,
        dispatch: Arc<DispatchNotification>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            exports,
            storage,
            users,
            dispatch,
            ids,
            clock,
            settings,
        }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<Uuid, AccountAppError> {
        principal.require_active()?;
        let now = self.clock.now();
        let interval = Duration::hours(self.settings.export_interval_hours);
        if let Some(last) = self.exports.last_requested_at(principal.user_id).await?
            && now - last < interval
        {
            return Err(AccountAppError::TooSoon);
        }

        let document = self.exports.build_document(principal.user_id, now).await?;
        let id = self.ids.uuid();
        let file_key = format!("export-{id}");
        let expires_at = now + Duration::days(self.settings.export_link_days);
        self.storage
            .put(file_key.clone(), document, "application/json".to_string())
            .await?;
        self.exports
            .insert(&NewExport {
                id,
                user_id: principal.user_id,
                file_key,
                requested_at: now,
                expires_at,
            })
            .await?;

        let user = self
            .users
            .find_by_id(principal.user_id)
            .await?
            .ok_or_else(|| PortError::Infra("authenticated user not found".into()))?;
        self.dispatch
            .execute(
                NotificationTarget {
                    user_id: principal.user_id,
                    email: user.email,
                    account: principal.account_status,
                },
                NotificationKind::ExportReady,
                NotificationPayload::default()
                    .with("export_id", &id.to_string())
                    .with("expires_date", &expires_at.date().to_string()),
            )
            .await?;
        Ok(id)
    }
}

#[cfg(test)]
#[path = "__tests__/request_data_export.usecase.test.rs"]
mod tests;
