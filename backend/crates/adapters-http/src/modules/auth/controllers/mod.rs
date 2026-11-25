#[path = "accept_terms.controller.rs"]
mod accept_terms_controller;

#[path = "access_request.controller.rs"]
mod access_request_controller;

#[path = "logout.controller.rs"]
mod logout_controller;

#[path = "logout_all.controller.rs"]
mod logout_all_controller;

#[path = "session.controller.rs"]
mod session_controller;

#[path = "signup.controller.rs"]
mod signup_controller;

#[path = "verify_access.controller.rs"]
mod verify_access_controller;

pub use accept_terms_controller::*;
pub use access_request_controller::*;
pub use logout_all_controller::*;
pub use logout_controller::*;
pub use session_controller::*;
pub use signup_controller::*;
pub use verify_access_controller::*;
