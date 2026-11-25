use std::sync::Arc;

use crate::modules::auth::Principal;
use crate::modules::profile::{ProfileAppError, University, UniversityRepository};

const MAX_RESULTS: u32 = 50;

pub struct ListUniversities {
    universities: Arc<dyn UniversityRepository>,
}

impl ListUniversities {
    pub fn new(universities: Arc<dyn UniversityRepository>) -> Self {
        Self { universities }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        query: Option<&str>,
        limit: u32,
    ) -> Result<Vec<University>, ProfileAppError> {
        principal.require_active()?;
        let limit = limit.clamp(1, MAX_RESULTS);
        Ok(self
            .universities
            .search(query.map(str::to_string), limit)
            .await?)
    }
}

#[cfg(test)]
#[path = "__tests__/list_universities.usecase.test.rs"]
mod tests;
