#[path = "account.module.rs"]
mod account_module;

pub(crate) use account_module::{AccountUseCases, build};
