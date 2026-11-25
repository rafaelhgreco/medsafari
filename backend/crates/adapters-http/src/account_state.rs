use std::sync::Arc;

use application::modules::account::{
    DeactivateAccount, DownloadDataExport, GetDeletionOptions, ReactivateAccount,
    RequestDataExport, ScheduleAccountDeletion,
};
use application::modules::auth::SessionService;
use application::modules::badges::ListBadges;
use application::modules::notifications::{ListNotifications, MarkNotificationRead};
use application::modules::privacy::{GetPublicAuthor, PreviewDisplay, SetDisplayMode};
use application::modules::profile::{
    AddCrmRegistration, AddPostgraduate, AddResidency, GetProfile, ListSpecialties,
    ListUniversities, RemoveCrmRegistration, RemovePostgraduate, RemoveResidency, UpdateProfile,
};
use application::modules::verification::{
    ConfirmInstitutionalCode, ListMyVerifications, RequestInstitutionalCode, SubmitVerification,
};

use crate::client_ip::ClientIpSource;

/// Casos de uso das rotas da área da conta: perfil, verificação, selos, privacidade,
/// desativar e excluir, exportação e avisos.
pub struct AccountApi {
    pub sessions: Arc<SessionService>,
    pub get_profile: Arc<GetProfile>,
    pub update_profile: Arc<UpdateProfile>,
    pub add_crm: Arc<AddCrmRegistration>,
    pub remove_crm: Arc<RemoveCrmRegistration>,
    pub add_residency: Arc<AddResidency>,
    pub remove_residency: Arc<RemoveResidency>,
    pub add_postgraduate: Arc<AddPostgraduate>,
    pub remove_postgraduate: Arc<RemovePostgraduate>,
    pub list_universities: Arc<ListUniversities>,
    pub list_specialties: Arc<ListSpecialties>,
    pub list_verifications: Arc<ListMyVerifications>,
    pub submit_verification: Arc<SubmitVerification>,
    pub request_institutional_code: Arc<RequestInstitutionalCode>,
    pub confirm_institutional_code: Arc<ConfirmInstitutionalCode>,
    pub list_badges: Arc<ListBadges>,
    pub preview_display: Arc<PreviewDisplay>,
    pub set_display_mode: Arc<SetDisplayMode>,
    pub public_author: Arc<GetPublicAuthor>,
    pub deactivate: Arc<DeactivateAccount>,
    pub reactivate: Arc<ReactivateAccount>,
    pub schedule_deletion: Arc<ScheduleAccountDeletion>,
    pub deletion_options: Arc<GetDeletionOptions>,
    pub request_export: Arc<RequestDataExport>,
    pub download_export: Arc<DownloadDataExport>,
    pub list_notifications: Arc<ListNotifications>,
    pub mark_notification_read: Arc<MarkNotificationRead>,
    /// Cabeçalho de proxy confiável que carrega o IP do cliente, se houver.
    pub client_ip_header: Option<String>,
}

impl ClientIpSource for AccountApi {
    fn client_ip_header(&self) -> Option<&str> {
        self.client_ip_header.as_deref()
    }
}
