#[path = "attempt.repository.rs"]
mod attempt_repository;

pub use attempt_repository::AttemptRepository;
#[cfg(any(test, feature = "mocks"))]
pub use attempt_repository::MockAttemptRepository;
