use std::sync::Arc;

use domain::modules::profile::{
    AcademicYear, InstitutionText, Postgraduate, PostgraduateKind, ProgramStatus,
};

use crate::modules::auth::{IdGenerator, Principal};
use crate::modules::profile::{PostgraduateRepository, ProfileAppError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPostgraduateInput {
    pub kind: String,
    pub area: String,
    pub institution: String,
    pub year: Option<i32>,
    pub status: String,
}

pub struct AddPostgraduate {
    postgraduates: Arc<dyn PostgraduateRepository>,
    ids: Arc<dyn IdGenerator>,
}

impl AddPostgraduate {
    pub fn new(postgraduates: Arc<dyn PostgraduateRepository>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { postgraduates, ids }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        input: AddPostgraduateInput,
    ) -> Result<Postgraduate, ProfileAppError> {
        principal.require_active()?;
        let postgraduate = Postgraduate {
            id: self.ids.uuid(),
            kind: PostgraduateKind::parse(&input.kind)?,
            area: InstitutionText::parse(&input.area)?,
            institution: InstitutionText::parse(&input.institution)?,
            year: input.year.map(AcademicYear::parse).transpose()?,
            status: ProgramStatus::parse(&input.status)?,
        };
        self.postgraduates
            .insert(principal.user_id, &postgraduate)
            .await?;
        Ok(postgraduate)
    }
}

#[cfg(test)]
#[path = "__tests__/add_postgraduate.usecase.test.rs"]
mod tests;
