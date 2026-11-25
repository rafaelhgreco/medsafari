#[path = "account_mailer.port.rs"]
mod account_mailer_port;

pub use account_mailer_port::{AccountMailer, NotificationPayload};

#[cfg(any(test, feature = "mocks"))]
pub use account_mailer_port::MockAccountMailer;
