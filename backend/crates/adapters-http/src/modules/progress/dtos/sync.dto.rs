use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use uuid::Uuid;

use crate::modules::progress::dtos::AttemptDto;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SyncBody {
    pub schema_version: u32,
    pub device_id: Uuid,
    pub attempts: Vec<AttemptDto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncResponse {
    pub schema_version: u32,
    pub attempts: Vec<AttemptDto>,
}
