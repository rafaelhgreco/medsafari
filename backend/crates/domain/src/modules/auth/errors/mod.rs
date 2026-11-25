#[path = "account.error.rs"]
mod account_error;

#[path = "auth.error.rs"]
mod auth_error;

pub use account_error::AccountError;
pub use auth_error::AuthError;
