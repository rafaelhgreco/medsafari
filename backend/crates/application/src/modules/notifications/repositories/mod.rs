#[path = "notification.repository.rs"]
mod notification_repository;

pub use notification_repository::{NewNotification, NotificationRepository, StoredNotification};

#[cfg(any(test, feature = "mocks"))]
pub use notification_repository::MockNotificationRepository;
