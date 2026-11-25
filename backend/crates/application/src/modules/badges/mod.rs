mod errors;
mod repositories;
mod usecases;

pub use errors::BadgesAppError;
#[cfg(any(test, feature = "mocks"))]
pub use repositories::MockBadgeRepository;
pub use repositories::{BadgeRepository, ExpiringBadge, NewBadge};
pub use usecases::{
    BadgeGrant, BadgeSpec, BadgesView, ExpireStudentBadges, GrantBadgesForVerification, ListBadges,
    WarnExpiringStudentBadges,
};
