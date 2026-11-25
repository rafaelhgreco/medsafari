//! Adaptador HTTP: rotas, handlers finos, DTOs, erros problem+json e contrato OpenAPI.

mod client_ip;
mod cookie;
mod error;
mod json;
pub mod modules;
mod openapi;
mod router;
mod state;
#[cfg(test)]
mod test_support;
mod user_agent_label;

pub use client_ip::ClientIp;
pub use error::{ApiError, Problem};
pub use modules::health::HealthResponse;
pub use openapi::ApiDoc;
pub use router::{auth_router, router};
pub use state::AuthApi;
