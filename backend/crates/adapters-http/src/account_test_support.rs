//! Montagem dos testes de rota da conta e da equipe: portas mockadas ligadas aos casos de uso reais.

use std::sync::Arc;

use application::AuthSettings;
use application::modules::account::{
    DeactivateAccount, DownloadDataExport, GetDeletionOptions, MockAccountRepository,
    MockDataExportRepository, ReactivateAccount, RequestDataExport, ScheduleAccountDeletion,
};
use application::modules::auth::{
    MockIdGenerator, MockSecretGenerator, MockSessionRepository, MockTokenHasher,
    MockUserRepository, SessionRecord, SessionService, User,
};
use application::modules::badges::{GrantBadgesForVerification, ListBadges, MockBadgeRepository};
use application::modules::notifications::{
    DispatchNotification, ListNotifications, MarkNotificationRead, MockAccountMailer,
    MockNotificationRepository,
};
use application::modules::privacy::{
    GetPublicAuthor, MockDisplayConsentRepository, MockPublicAuthorRepository,
    MockPublicDisplayTermsPolicy, MockPublishedQuestionsCounter, PreviewDisplay, SetDisplayMode,
};
use application::modules::profile::{
    AddCrmRegistration, AddPostgraduate, AddResidency, GetProfile, ListSpecialties,
    ListUniversities, MockCrmRegistrationRepository, MockPostgraduateRepository,
    MockProfileRepository, MockResidencyRepository, MockSpecialtyRepository,
    MockUniversityRepository, RemoveCrmRegistration, RemovePostgraduate, RemoveResidency,
    UpdateProfile,
};
use application::modules::verification::{
    ConfirmFraud, ConfirmInstitutionalCode, DecideVerification, DecisionNotifier,
    GetVerificationForReview, ListDomainRequests, ListMyVerifications, ListVerificationQueue,
    MockEmailDomainRepository, MockFileStorage, MockInstitutionalEmailChallengeRepository,
    MockSuspensionRepository, MockVerificationRepository, RequestInstitutionalCode,
    RevokeVerification, SubmitVerification,
};
use application::shared::MockClock;
use domain::modules::auth::{
    AccessCode, AccountStatus, DocumentVersion, Email, SessionId, SessionPolicy, UserId,
};
use time::Duration;
use uuid::Uuid;

use crate::test_support::{NOW, versions};
use crate::{AccountApi, StaffApi};

/// Portas mockadas sem expectativas; cada teste configura só o que usa.
pub struct AccountPorts {
    pub sessions: MockSessionRepository,
    pub users: MockUserRepository,
    pub profiles: MockProfileRepository,
    pub crms: MockCrmRegistrationRepository,
    pub residencies: MockResidencyRepository,
    pub postgraduates: MockPostgraduateRepository,
    pub universities: MockUniversityRepository,
    pub specialties: MockSpecialtyRepository,
    pub verifications: MockVerificationRepository,
    pub challenges: MockInstitutionalEmailChallengeRepository,
    pub domains: MockEmailDomainRepository,
    pub storage: MockFileStorage,
    pub badges: MockBadgeRepository,
    pub notifications: MockNotificationRepository,
    pub mailer: MockAccountMailer,
    pub accounts: MockAccountRepository,
    pub exports: MockDataExportRepository,
    pub authors: MockPublicAuthorRepository,
    pub consent: MockDisplayConsentRepository,
    pub questions: MockPublishedQuestionsCounter,
    pub suspension: MockSuspensionRepository,
}

fn session_record(status: AccountStatus, is_staff: bool) -> SessionRecord {
    SessionRecord {
        id: SessionId(Uuid::from_u128(2)),
        user_id: UserId(Uuid::from_u128(1)),
        created_at: NOW - Duration::days(1),
        expires_at: NOW + Duration::days(29),
        account_status: status,
        is_staff,
    }
}

impl AccountPorts {
    pub fn new() -> Self {
        Self {
            sessions: MockSessionRepository::new(),
            users: MockUserRepository::new(),
            profiles: MockProfileRepository::new(),
            crms: MockCrmRegistrationRepository::new(),
            residencies: MockResidencyRepository::new(),
            postgraduates: MockPostgraduateRepository::new(),
            universities: MockUniversityRepository::new(),
            specialties: MockSpecialtyRepository::new(),
            verifications: MockVerificationRepository::new(),
            challenges: MockInstitutionalEmailChallengeRepository::new(),
            domains: MockEmailDomainRepository::new(),
            storage: MockFileStorage::new(),
            badges: MockBadgeRepository::new(),
            notifications: MockNotificationRepository::new(),
            mailer: MockAccountMailer::new(),
            accounts: MockAccountRepository::new(),
            exports: MockDataExportRepository::new(),
            authors: MockPublicAuthorRepository::new(),
            consent: MockDisplayConsentRepository::new(),
            questions: MockPublishedQuestionsCounter::new(),
            suspension: MockSuspensionRepository::new(),
        }
    }

    /// Sessão válida (cookie `session=tok`) de `ana@exemplo.com`, sem termos pendentes.
    pub fn signed_in(mut self, status: AccountStatus, is_staff: bool) -> Self {
        self.sessions
            .expect_find_active()
            .withf(|hash, now| hash == "h:tok" && *now == NOW)
            .returning(move |_, _| Ok(Some(session_record(status, is_staff))));
        self.sessions.expect_touch().returning(|_, _, _| Ok(()));
        self.users
            .expect_latest_accepted()
            .returning(|_| Ok(Some(versions("2", "2"))));
        self.users.expect_find_by_id().returning(|_| {
            Ok(Some(User {
                id: UserId(Uuid::from_u128(1)),
                email: Email::parse("ana@exemplo.com").unwrap(),
                display_name: None,
            }))
        });
        self.users
            .expect_find_account_status()
            .returning(move |_| Ok(Some(status)));
        self
    }

    /// Avisos e e-mails aceitos sem conferência, para os testes que não os examinam.
    pub fn silent_notifications(mut self) -> Self {
        self.notifications.expect_insert().returning(|_| Ok(()));
        self.mailer.expect_send().returning(|_, _, _| Ok(()));
        self
    }

    pub fn staff_api(self) -> Arc<StaffApi> {
        self.build().1
    }

    pub fn account_api(self) -> Arc<AccountApi> {
        self.build().0
    }

    pub fn build(self) -> (Arc<AccountApi>, Arc<StaffApi>) {
        let mut clock = MockClock::new();
        clock.expect_now().returning(|| NOW);
        let mut hasher = MockTokenHasher::new();
        hasher.expect_hash().returning(|value| format!("h:{value}"));
        hasher
            .expect_matches()
            .returning(|value, hash| format!("h:{value}") == hash);
        let mut secrets = MockSecretGenerator::new();
        secrets.expect_token().returning(|| "tok".to_string());
        secrets
            .expect_code()
            .returning(|| AccessCode::parse("123456").unwrap());
        let mut ids = MockIdGenerator::new();
        ids.expect_uuid().returning(|| Uuid::from_u128(42));
        let mut auth_terms = application::modules::auth::MockTermsPolicy::new();
        auth_terms.expect_current().returning(|| versions("2", "2"));
        let mut display_terms = MockPublicDisplayTermsPolicy::new();
        display_terms
            .expect_current()
            .returning(|| DocumentVersion::new("3").unwrap());

        let clock = Arc::new(clock);
        let hasher = Arc::new(hasher);
        let secrets = Arc::new(secrets);
        let ids = Arc::new(ids);
        let settings = AuthSettings::default();
        let users = Arc::new(self.users);
        let profiles = Arc::new(self.profiles);
        let crms = Arc::new(self.crms);
        let residencies = Arc::new(self.residencies);
        let postgraduates = Arc::new(self.postgraduates);
        let universities = Arc::new(self.universities);
        let specialties = Arc::new(self.specialties);
        let verifications = Arc::new(self.verifications);
        let storage = Arc::new(self.storage);
        let badges = Arc::new(self.badges);
        let accounts = Arc::new(self.accounts);
        let exports = Arc::new(self.exports);
        let authors = Arc::new(self.authors);
        let notifications = Arc::new(self.notifications);

        let sessions = Arc::new(SessionService::new(
            Arc::new(self.sessions),
            users.clone(),
            secrets.clone(),
            hasher.clone(),
            clock.clone(),
            ids.clone(),
            Arc::new(auth_terms),
            SessionPolicy::default(),
        ));
        let dispatch = Arc::new(DispatchNotification::new(
            notifications.clone(),
            Arc::new(self.mailer),
            clock.clone(),
        ));
        let grant = Arc::new(GrantBadgesForVerification::new(badges.clone(), ids.clone()));
        let notifier = Arc::new(DecisionNotifier::new(users.clone(), dispatch.clone()));
        let challenges = Arc::new(self.challenges);
        let domains = Arc::new(self.domains);

        let account = AccountApi {
            sessions: sessions.clone(),
            get_profile: Arc::new(GetProfile::new(
                profiles.clone(),
                crms.clone(),
                residencies.clone(),
                postgraduates.clone(),
            )),
            update_profile: Arc::new(UpdateProfile::new(profiles.clone(), universities.clone())),
            add_crm: Arc::new(AddCrmRegistration::new(crms.clone(), ids.clone())),
            remove_crm: Arc::new(RemoveCrmRegistration::new(crms.clone())),
            add_residency: Arc::new(AddResidency::new(
                residencies.clone(),
                specialties.clone(),
                ids.clone(),
            )),
            remove_residency: Arc::new(RemoveResidency::new(residencies.clone())),
            add_postgraduate: Arc::new(AddPostgraduate::new(postgraduates.clone(), ids.clone())),
            remove_postgraduate: Arc::new(RemovePostgraduate::new(postgraduates.clone())),
            list_universities: Arc::new(ListUniversities::new(universities)),
            list_specialties: Arc::new(ListSpecialties::new(specialties)),
            list_verifications: Arc::new(ListMyVerifications::new(
                verifications.clone(),
                crms.clone(),
                residencies.clone(),
                postgraduates.clone(),
            )),
            submit_verification: Arc::new(SubmitVerification::new(
                verifications.clone(),
                crms.clone(),
                residencies,
                postgraduates.clone(),
                storage.clone(),
                ids.clone(),
                users.clone(),
                dispatch.clone(),
                clock.clone(),
            )),
            request_institutional_code: Arc::new(RequestInstitutionalCode::new(
                profiles.clone(),
                domains.clone(),
                challenges.clone(),
                secrets,
                hasher.clone(),
                ids.clone(),
                dispatch.clone(),
                clock.clone(),
                settings.clone(),
            )),
            confirm_institutional_code: Arc::new(ConfirmInstitutionalCode::new(
                profiles.clone(),
                challenges,
                verifications.clone(),
                grant.clone(),
                hasher,
                ids.clone(),
                users.clone(),
                dispatch.clone(),
                clock.clone(),
                settings.clone(),
            )),
            list_badges: Arc::new(ListBadges::new(badges.clone(), clock.clone())),
            preview_display: Arc::new(PreviewDisplay::new(authors.clone(), clock.clone())),
            set_display_mode: Arc::new(SetDisplayMode::new(
                authors.clone(),
                Arc::new(self.consent),
                Arc::new(display_terms),
                users.clone(),
                dispatch.clone(),
                clock.clone(),
            )),
            public_author: Arc::new(GetPublicAuthor::new(
                authors,
                Arc::new(self.questions),
                clock.clone(),
            )),
            deactivate: Arc::new(DeactivateAccount::new(
                accounts.clone(),
                users.clone(),
                dispatch.clone(),
                clock.clone(),
            )),
            reactivate: Arc::new(ReactivateAccount::new(accounts.clone())),
            schedule_deletion: Arc::new(ScheduleAccountDeletion::new(
                accounts,
                users.clone(),
                dispatch.clone(),
                clock.clone(),
                settings.clone(),
            )),
            deletion_options: Arc::new(GetDeletionOptions::new()),
            request_export: Arc::new(RequestDataExport::new(
                exports.clone(),
                storage.clone(),
                users.clone(),
                dispatch.clone(),
                ids,
                clock.clone(),
                settings.clone(),
            )),
            download_export: Arc::new(DownloadDataExport::new(
                exports,
                storage.clone(),
                clock.clone(),
            )),
            list_notifications: Arc::new(ListNotifications::new(notifications.clone())),
            mark_notification_read: Arc::new(MarkNotificationRead::new(
                notifications,
                clock.clone(),
            )),
            client_ip_header: None,
        };
        let staff = StaffApi {
            sessions,
            queue: Arc::new(ListVerificationQueue::new(
                verifications.clone(),
                clock.clone(),
            )),
            review: Arc::new(GetVerificationForReview::new(
                verifications.clone(),
                profiles.clone(),
                crms.clone(),
                storage,
            )),
            decide: Arc::new(DecideVerification::new(
                verifications.clone(),
                profiles,
                crms,
                postgraduates,
                grant,
                notifier.clone(),
                clock.clone(),
                settings,
            )),
            revoke: Arc::new(RevokeVerification::new(
                verifications,
                badges.clone(),
                notifier.clone(),
                clock.clone(),
            )),
            fraud: Arc::new(ConfirmFraud::new(
                badges,
                Arc::new(self.suspension),
                notifier,
                clock,
            )),
            list_domain_requests: Arc::new(ListDomainRequests::new(domains)),
        };
        (Arc::new(account), Arc::new(staff))
    }
}
