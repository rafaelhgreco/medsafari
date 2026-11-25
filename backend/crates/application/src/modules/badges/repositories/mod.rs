#[path = "badge.repository.rs"]
mod badge_repository;

pub use badge_repository::{BadgeRepository, ExpiringBadge, NewBadge};

#[cfg(any(test, feature = "mocks"))]
pub use badge_repository::MockBadgeRepository;
