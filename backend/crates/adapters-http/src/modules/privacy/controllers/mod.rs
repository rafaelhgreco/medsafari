#[path = "privacy.controller.rs"]
mod privacy_controller;

#[path = "public_author.controller.rs"]
mod public_author_controller;

pub use privacy_controller::*;
pub use public_author_controller::*;
