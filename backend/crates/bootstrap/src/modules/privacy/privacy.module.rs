use std::sync::Arc;

use adapters_postgres::PgStore;
use application::modules::notifications::DispatchNotification;
use application::modules::privacy::{
    GetPublicAuthor, PreviewDisplay, PublicDisplayTermsPolicy, PublishedQuestionsCounter,
    SetDisplayMode,
};

use crate::shared::SystemClock;

/// Casos de uso do módulo `privacy`, prontos para entrar no `AccountApi`.
pub(crate) struct PrivacyUseCases {
    pub(crate) preview: Arc<PreviewDisplay>,
    pub(crate) set_mode: Arc<SetDisplayMode>,
    pub(crate) public_author: Arc<GetPublicAuthor>,
}

/// Fiação do módulo `privacy`: repositórios Postgres, termo vigente e contador de questões.
pub(crate) fn build(
    store: Arc<PgStore>,
    clock: Arc<SystemClock>,
    dispatch: Arc<DispatchNotification>,
    terms: Arc<dyn PublicDisplayTermsPolicy>,
    questions: Arc<dyn PublishedQuestionsCounter>,
) -> PrivacyUseCases {
    PrivacyUseCases {
        preview: Arc::new(PreviewDisplay::new(store.clone(), clock.clone())),
        set_mode: Arc::new(SetDisplayMode::new(
            store.clone(),
            store.clone(),
            terms,
            store.clone(),
            dispatch,
            clock.clone(),
        )),
        public_author: Arc::new(GetPublicAuthor::new(store, questions, clock)),
    }
}
