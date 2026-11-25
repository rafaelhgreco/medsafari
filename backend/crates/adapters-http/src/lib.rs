//! Adaptador HTTP: rotas, handlers finos, DTOs, erros problem+json e contrato OpenAPI.

mod account_state;
#[cfg(test)]
mod account_test_support;
mod client_ip;
mod cookie;
mod error;
mod json;
pub mod modules;
mod openapi;
mod router;
mod staff_state;
mod state;
#[cfg(test)]
mod test_support;
mod user_agent_label;

pub use account_state::AccountApi;
pub use client_ip::{ClientIp, ClientIpSource};
pub use error::{ApiError, Problem};
pub use json::ApiJson;
pub use modules::health::HealthResponse;
pub use openapi::ApiDoc;
pub use router::{account_router, auth_router, public_router, router, staff_router};
pub use staff_state::StaffApi;
pub use state::AuthApi;
