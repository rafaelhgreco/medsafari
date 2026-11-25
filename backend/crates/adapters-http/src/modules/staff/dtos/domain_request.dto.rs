use application::modules::verification::DomainRequest;
use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct DomainRequestDto {
    pub domain: String,
    pub requests: u64,
    pub last_requested_at: String,
}

impl From<DomainRequest> for DomainRequestDto {
    fn from(request: DomainRequest) -> Self {
        Self {
            domain: request.domain,
            requests: request.requests,
            last_requested_at: request
                .last_requested_at
                .format(&Rfc3339)
                .unwrap_or_default(),
        }
    }
}
