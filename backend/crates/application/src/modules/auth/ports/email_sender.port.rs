use async_trait::async_trait;
use domain::modules::auth::{AccessCode, Email};

use crate::shared::PortError;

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
