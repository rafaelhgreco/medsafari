#[path = "domain_request.controller.rs"]
mod domain_request_controller;

#[path = "fraud.controller.rs"]
mod fraud_controller;

#[path = "verification_decision.controller.rs"]
mod verification_decision_controller;

#[path = "verification_queue.controller.rs"]
mod verification_queue_controller;

#[path = "verification_review.controller.rs"]
mod verification_review_controller;

pub use domain_request_controller::*;
pub use fraud_controller::*;
pub use verification_decision_controller::*;
pub use verification_queue_controller::*;
pub use verification_review_controller::*;
