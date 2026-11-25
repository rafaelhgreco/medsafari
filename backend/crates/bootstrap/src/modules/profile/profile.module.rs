use std::sync::Arc;

use adapters_postgres::PgStore;
use application::modules::profile::{
    AddCrmRegistration, AddPostgraduate, AddResidency, GetProfile, ListSpecialties,
    ListUniversities, RemoveCrmRegistration, RemovePostgraduate, RemoveResidency, UpdateProfile,
};

use crate::modules::auth::OsIdGenerator;

/// Casos de uso do módulo `profile`, prontos para entrar no `AccountApi`.
pub(crate) struct ProfileUseCases {
    pub(crate) get: Arc<GetProfile>,
    pub(crate) update: Arc<UpdateProfile>,
    pub(crate) add_crm: Arc<AddCrmRegistration>,
    pub(crate) remove_crm: Arc<RemoveCrmRegistration>,
    pub(crate) add_residency: Arc<AddResidency>,
    pub(crate) remove_residency: Arc<RemoveResidency>,
    pub(crate) add_postgraduate: Arc<AddPostgraduate>,
    pub(crate) remove_postgraduate: Arc<RemovePostgraduate>,
    pub(crate) list_universities: Arc<ListUniversities>,
    pub(crate) list_specialties: Arc<ListSpecialties>,
}

/// Fiação do módulo `profile`: repositórios Postgres e gerador de ids.
pub(crate) fn build(store: Arc<PgStore>, ids: Arc<OsIdGenerator>) -> ProfileUseCases {
    ProfileUseCases {
        get: Arc::new(GetProfile::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
        )),
        update: Arc::new(UpdateProfile::new(store.clone(), store.clone())),
        add_crm: Arc::new(AddCrmRegistration::new(store.clone(), ids.clone())),
        remove_crm: Arc::new(RemoveCrmRegistration::new(store.clone())),
        add_residency: Arc::new(AddResidency::new(store.clone(), store.clone(), ids.clone())),
        remove_residency: Arc::new(RemoveResidency::new(store.clone())),
        add_postgraduate: Arc::new(AddPostgraduate::new(store.clone(), ids)),
        remove_postgraduate: Arc::new(RemovePostgraduate::new(store.clone())),
        list_universities: Arc::new(ListUniversities::new(store.clone())),
        list_specialties: Arc::new(ListSpecialties::new(store)),
    }
}
