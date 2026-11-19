//! Implementações `sqlx` das portas de repositório da `application`; uma por arquivo.

#[path = "attempt.repository.rs"]
pub mod attempt_repository;
#[path = "login_request.repository.rs"]
pub mod login_request_repository;
#[path = "pending_signup.repository.rs"]
pub mod pending_signup_repository;
#[path = "session.repository.rs"]
pub mod session_repository;
#[path = "user.repository.rs"]
pub mod user_repository;
