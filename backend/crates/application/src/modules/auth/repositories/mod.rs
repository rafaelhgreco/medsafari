#[path = "login_request.repository.rs"]
mod login_request_repository;

#[path = "pending_signup.repository.rs"]
mod pending_signup_repository;

#[path = "session.repository.rs"]
mod session_repository;

#[path = "user.repository.rs"]
mod user_repository;

#[cfg(any(test, feature = "mocks"))]
pub use login_request_repository::MockLoginRequestRepository;
pub use login_request_repository::{
    CodeOutcome, ConsumeOutcome, LoginRequestRepository, NewLoginRequest,
};
#[cfg(any(test, feature = "mocks"))]
pub use pending_signup_repository::MockPendingSignupRepository;
pub use pending_signup_repository::PendingSignupRepository;
#[cfg(any(test, feature = "mocks"))]
pub use session_repository::MockSessionRepository;
pub use session_repository::{NewSession, SessionRecord, SessionRepository};
#[cfg(any(test, feature = "mocks"))]
pub use user_repository::MockUserRepository;
pub use user_repository::{Acceptance, Document, NewUser, User, UserRepository};
