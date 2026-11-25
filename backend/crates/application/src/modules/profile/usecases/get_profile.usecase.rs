//! Perfil do usuário com as entradas de CRM, residência e pós-graduação.

use std::sync::Arc;

use domain::modules::profile::{CrmRegistration, Postgraduate, Profile, Residency};

use crate::modules::auth::Principal;
use crate::modules::profile::{
    CrmRegistrationRepository, PostgraduateRepository, ProfileAppError, ProfileRepository,
    ResidencyRepository,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileView {
    pub profile: Profile,
    pub complete: bool,
    pub full_name_locked: bool,
    pub crm_registrations: Vec<CrmRegistration>,
    pub residencies: Vec<Residency>,
    pub postgraduates: Vec<Postgraduate>,
}

pub struct GetProfile {
    profiles: Arc<dyn ProfileRepository>,
    crms: Arc<dyn CrmRegistrationRepository>,
    residencies: Arc<dyn ResidencyRepository>,
    postgraduates: Arc<dyn PostgraduateRepository>,
}

impl GetProfile {
    pub fn new(
        profiles: Arc<dyn ProfileRepository>,
        crms: Arc<dyn CrmRegistrationRepository>,
        residencies: Arc<dyn ResidencyRepository>,
        postgraduates: Arc<dyn PostgraduateRepository>,
    ) -> Self {
        Self {
            profiles,
            crms,
            residencies,
            postgraduates,
        }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<ProfileView, ProfileAppError> {
        principal.require_active()?;
        let stored = self.profiles.find(principal.user_id).await?;
        let (profile, full_name_locked) = stored
            .map(|stored| (stored.profile, stored.full_name_locked))
            .unwrap_or_default();
        Ok(ProfileView {
            complete: profile.is_complete(),
            profile,
            full_name_locked,
            crm_registrations: self.crms.list(principal.user_id).await?,
            residencies: self.residencies.list(principal.user_id).await?,
            postgraduates: self.postgraduates.list(principal.user_id).await?,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/get_profile.usecase.test.rs"]
mod tests;
