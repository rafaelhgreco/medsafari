//! Extrator de JSON que devolve `problem+json` quando o corpo é inválido.

use axum::{
    Json,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde::de::DeserializeOwned;

use crate::ApiError;

pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => {
                let status: StatusCode = rejection.status();
                Err(ApiError::problem(
                    status,
                    "Invalid Request",
                    "The request body is invalid.",
                ))
            }
        }
    }
}

#[cfg(test)]
#[path = "__tests__/json.test.rs"]
mod tests;
