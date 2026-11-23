//! Adaptador HTTP: rotas, handlers finos, DTOs, erros problem+json e contrato OpenAPI.

mod client_ip;
mod controllers;
mod cookie;
mod dtos;
mod error;
mod json;
mod middlewares;
pub mod modules;
mod openapi;
mod router;
mod state;
#[cfg(test)]
mod test_support;
mod user_agent_label;

pub use client_ip::ClientIp;
pub use dtos::HealthResponse;
pub use error::{ApiError, Problem};
pub use openapi::ApiDoc;
pub use router::{auth_router, router};
pub use state::AuthApi;
