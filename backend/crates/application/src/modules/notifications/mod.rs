mod errors;
mod ports;
mod repositories;
mod usecases;

pub use errors::NotificationAppError;
#[cfg(any(test, feature = "mocks"))]
pub use ports::MockAccountMailer;
pub use ports::{AccountMailer, NotificationPayload};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::MockNotificationRepository;
pub use repositories::{NewNotification, NotificationRepository, StoredNotification};
pub use usecases::{
    DispatchNotification, ListNotifications, MarkNotificationRead, NotificationTarget,
};
