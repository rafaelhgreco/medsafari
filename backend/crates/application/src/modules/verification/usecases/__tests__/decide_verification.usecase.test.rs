use super::*;
use crate::AuthSettings;
use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::badges::{GrantBadgesForVerification, MockBadgeRepository};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::profile::{
    MockCrmRegistrationRepository, MockPostgraduateRepository, MockProfileRepository, StoredProfile,
};
use crate::modules::verification::{
    DecisionError, DecisionNotifier, MockVerificationRepository, StoredVerification,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::badges::BadgeType;
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::{
    AcademicYear, BrazilianUf, CrmNumber, CrmRegistration, FullName, InstitutionText, Postgraduate,
    PostgraduateKind, Profile, ProgramStatus,
};
use domain::modules::verification::{
    RejectionReason, Verification, VerificationItemType, VerificationMethod, VerificationStatus,
};
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
const OWNER: u128 = 1;
const STAFF: u128 = 100;

fn principal(is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(if is_staff { STAFF } else { OWNER })),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff,
    }
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users.expect_find_by_id().returning(|_| {
        Ok(Some(User {
            id: UserId(Uuid::from_u128(OWNER)),
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });
    users
        .expect_find_account_status()
        .returning(|_| Ok(Some(AccountStatus::Ativa)));
    Arc::new(users)
}

fn notifier(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DecisionNotifier> {
    let dispatch = DispatchNotification::new(Arc::new(notifications), Arc::new(mailer), clock());
    Arc::new(DecisionNotifier::new(users(), Arc::new(dispatch)))
}

fn silent_notifier() -> Arc<DecisionNotifier> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    notifier(notifications, mailer)
}

fn pending(item_type: VerificationItemType, item_id: u128) -> Verification {
    Verification::submit(
        Uuid::from_u128(5),
        Uuid::from_u128(OWNER),
        item_type,
        Uuid::from_u128(item_id),
        VerificationMethod::Comprovante,
        datetime!(2026-11-20 10:00 UTC),
        false,
    )
}

fn stored(verification: Verification) -> StoredVerification {
    StoredVerification {
        verification,
        file_key: Some("evidence-5".into()),
        issued_at: None,
        evidence_delete_at: None,
    }
}

type GrantedBadges = Arc<Mutex<Vec<(BadgeType, Option<String>, Option<OffsetDateTime>)>>>;

struct Fx {
    verifications: MockVerificationRepository,
    profiles: MockProfileRepository,
    crms: MockCrmRegistrationRepository,
    postgraduates: MockPostgraduateRepository,
    badges: MockBadgeRepository,
    notifier: Arc<DecisionNotifier>,
}

impl Fx {
    fn new(stored: StoredVerification) -> Self {
        let mut verifications = MockVerificationRepository::new();
        verifications
            .expect_find()
            .returning(move |_| Ok(Some(stored.clone())));
        let mut crms = MockCrmRegistrationRepository::new();
        crms.expect_list().returning(|_| {
            Ok(vec![CrmRegistration::new(
                Uuid::from_u128(10),
                CrmNumber::parse("12345").unwrap(),
                BrazilianUf::parse("SP").unwrap(),
            )])
        });
        let mut postgraduates = MockPostgraduateRepository::new();
        postgraduates.expect_list().returning(|_| {
            Ok(vec![postgraduate(
                ProgramStatus::Concluida,
                PostgraduateKind::Mestrado,
            )])
        });
        let mut profiles = MockProfileRepository::new();
        profiles
            .expect_find()
            .returning(|_| Ok(Some(profile("Ana Souza"))));
        Self {
            verifications,
            profiles,
            crms,
            postgraduates,
            badges: MockBadgeRepository::new(),
            notifier: silent_notifier(),
        }
    }

    fn no_conflict(&mut self) {
        self.verifications
            .expect_crm_verified_elsewhere()
            .returning(|_, _, _| Ok(false));
    }

    /// Coleta os selos gravados na ordem em que chegam.
    fn collect_badges(&mut self) -> GrantedBadges {
        let sink = Arc::new(Mutex::new(Vec::new()));
        let writer = sink.clone();
        self.badges.expect_insert().returning(move |badge| {
            writer
                .lock()
                .unwrap()
                .push((badge.kind, badge.detail, badge.valid_until));
            Ok(())
        });
        sink
    }

    fn service(self) -> DecideVerification {
        let mut ids = crate::modules::auth::MockIdGenerator::new();
        ids.expect_uuid().returning(|| Uuid::from_u128(77));
        DecideVerification::new(
            Arc::new(self.verifications),
            Arc::new(self.profiles),
            Arc::new(self.crms),
            Arc::new(self.postgraduates),
            Arc::new(GrantBadgesForVerification::new(
                Arc::new(self.badges),
                Arc::new(ids),
            )),
            self.notifier,
            clock(),
            AuthSettings::default(),
        )
    }
}

fn profile(name: &str) -> StoredProfile {
    StoredProfile {
        profile: Profile {
            full_name: Some(FullName::parse(name).unwrap()),
            graduation_year: Some(AcademicYear::parse(2026).unwrap()),
            ..Profile::default()
        },
        full_name_locked: false,
    }
}

fn postgraduate(status: ProgramStatus, kind: PostgraduateKind) -> Postgraduate {
    Postgraduate {
        id: Uuid::from_u128(12),
        kind,
        area: InstitutionText::parse("Cardiologia").unwrap(),
        institution: InstitutionText::parse("USP").unwrap(),
        year: Some(AcademicYear::parse(2022).unwrap()),
        status,
    }
}

fn crm_input(registry_name: &str, observed: Option<&str>) -> ApproveInput {
    ApproveInput {
        registry_name: Some(registry_name.into()),
        observed_status: observed.map(str::to_string),
        ..ApproveInput::default()
    }
}

fn crm_fx() -> Fx {
    Fx::new(stored(pending(VerificationItemType::Crm, 10)))
}

#[tokio::test]
async fn ac_15_br_17_crm_approval_locks_name_and_grants_doctor_badge() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications
        .expect_save_decision()
        .withf(|v, delete_at| {
            v.status == VerificationStatus::Aprovado
                && delete_at.as_ref() == Some(&(NOW + time::Duration::days(90)))
        })
        .times(1)
        .returning(|_, _| Ok(()));
    fx.profiles
        .expect_lock_full_name()
        .withf(|user| *user == UserId(Uuid::from_u128(OWNER)))
        .times(1)
        .returning(|_| Ok(()));
    let granted = fx.collect_badges();
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.kind == NotificationKind::VerificationDecided
                && n.payload.get("result") == Some("aprovado")
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().times(1).returning(|_, _, _| Ok(()));
    fx.notifier = notifier(notifications, mailer);

    fx.service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await
        .unwrap();

    assert_eq!(
        granted.lock().unwrap().as_slice(),
        [(BadgeType::Medico, None, None)]
    );
}

#[tokio::test]
async fn ac_34_br_24_approval_records_decider() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications
        .expect_save_decision()
        .withf(|v, _| v.decided_by == Some(Uuid::from_u128(STAFF)) && v.decided_at == Some(NOW))
        .times(1)
        .returning(|_, _| Ok(()));
    fx.profiles.expect_lock_full_name().returning(|_| Ok(()));
    fx.collect_badges();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_23_br_18_decision_stores_only_observed_status_and_specialties() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications
        .expect_save_decision()
        .withf(|v, _| {
            v.observed_status.as_ref().map(|s| s.as_text()) == Some("ativa")
                && v.observed_specialties == vec!["Cardiologia".to_string()]
        })
        .times(1)
        .returning(|_, _| Ok(()));
    fx.profiles.expect_lock_full_name().returning(|_| Ok(()));
    fx.collect_badges();
    let mut input = crm_input("Ana Souza", Some("ativa"));
    input.rqe_specialties = vec!["Cardiologia".into()];

    let result = fx
        .service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_17_br_19_approval_with_rqe_grants_specialist() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    fx.profiles.expect_lock_full_name().returning(|_| Ok(()));
    let granted = fx.collect_badges();
    let mut input = crm_input("Ana Souza", Some("ativa"));
    input.rqe_specialties = vec!["Cardiologia".into()];

    fx.service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await
        .unwrap();

    let granted = granted.lock().unwrap();
    assert_eq!(granted[0].0, BadgeType::Medico);
    assert_eq!(
        (granted[1].0, granted[1].1.as_deref()),
        (BadgeType::Especialista, Some("Cardiologia"))
    );
}

#[tokio::test]
async fn ac_16_br_14_non_active_crm_is_refused() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("cassada")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::NotActive)));
}

#[tokio::test]
async fn ac_19_br_15_conflict_blocks_approval() {
    let mut conflicted = pending(VerificationItemType::Crm, 10);
    conflicted.crm_conflict = true;
    let mut fx = Fx::new(stored(conflicted));
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::Conflict)));
}

#[tokio::test]
async fn ac_19_br_15_a_conflict_that_appeared_after_submission_blocks_approval() {
    let mut fx = crm_fx();
    fx.verifications
        .expect_crm_verified_elsewhere()
        .returning(|_, _, _| Ok(true));
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::Conflict)));
}

#[tokio::test]
async fn ac_20_br_16_name_mismatch_blocks_approval() {
    let mut fx = crm_fx();
    fx.no_conflict();
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Maria Lima", Some("ativa")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::NameMismatch)));
}

#[tokio::test]
async fn ac_21_br_16_accent_insensitive_name_is_accepted() {
    let mut fx = crm_fx();
    fx.profiles = MockProfileRepository::new();
    fx.profiles
        .expect_find()
        .returning(|_| Ok(Some(profile("JOSE AGUIAR"))));
    fx.profiles.expect_lock_full_name().returning(|_| Ok(()));
    fx.no_conflict();
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    fx.collect_badges();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("José Aguiar", Some("ativa")),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_37_br_25_cfm_unavailable_keeps_pending() {
    let mut fx = crm_fx();
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", None),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::SourceUnavailable)));
}

#[tokio::test]
async fn ac_18_br_19_title_approval_grants_specialist() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Especialista, OWNER)));
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    let granted = fx.collect_badges();
    let input = ApproveInput {
        specialty_title: Some("Pediatria".into()),
        ..ApproveInput::default()
    };

    fx.service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await
        .unwrap();

    assert_eq!(
        granted.lock().unwrap().as_slice(),
        [(BadgeType::Especialista, Some("Pediatria".to_string()), None)]
    );
}

#[tokio::test]
async fn ac_18_br_19_title_approval_needs_the_specialty() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Especialista, OWNER)));
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            ApproveInput::default(),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::MissingSpecialty)));
}

#[tokio::test]
async fn ac_24_br_20_residency_approval_grants_resident() {
    let mut data = stored(pending(VerificationItemType::Residencia, 11));
    data.issued_at = Some(NOW - time::Duration::days(30));
    let mut fx = Fx::new(data);
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    let granted = fx.collect_badges();

    fx.service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            ApproveInput::default(),
        )
        .await
        .unwrap();

    assert_eq!(
        granted.lock().unwrap().as_slice(),
        [(BadgeType::Residente, None, None)]
    );
}

#[tokio::test]
async fn ac_25_br_20_old_residency_declaration_is_refused_as_expired() {
    let mut data = stored(pending(VerificationItemType::Residencia, 11));
    data.issued_at = Some(NOW - time::Duration::days(120));
    let mut fx = Fx::new(data);
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            ApproveInput::default(),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::DeclarationExpired)));
}

#[tokio::test]
async fn ac_26_br_21_master_approval_grants_master() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Pos, 12)));
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    let granted = fx.collect_badges();
    let input = ApproveInput {
        health_area: Some(true),
        ..ApproveInput::default()
    };

    fx.service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await
        .unwrap();

    assert_eq!(
        granted.lock().unwrap().as_slice(),
        [(BadgeType::Mestre, None, None)]
    );
}

#[tokio::test]
async fn ac_26_br_21_doctorate_approval_grants_doctor() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Pos, 12)));
    fx.postgraduates = MockPostgraduateRepository::new();
    fx.postgraduates.expect_list().returning(|_| {
        Ok(vec![postgraduate(
            ProgramStatus::Concluida,
            PostgraduateKind::Doutorado,
        )])
    });
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    let granted = fx.collect_badges();
    let input = ApproveInput {
        health_area: Some(true),
        ..ApproveInput::default()
    };

    fx.service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await
        .unwrap();

    assert_eq!(granted.lock().unwrap()[0].0, BadgeType::Doutor);
}

#[tokio::test]
async fn ac_27_br_21_postgraduate_outside_health_is_refused() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Pos, 12)));
    fx.verifications.expect_save_decision().never();
    let input = ApproveInput {
        health_area: Some(false),
        ..ApproveInput::default()
    };

    let result = fx
        .service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await;

    assert!(matches!(result, Err(DecisionError::NotEligible)));
}

#[tokio::test]
async fn ac_27_br_21_postgraduate_in_progress_is_refused() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Pos, 12)));
    fx.postgraduates = MockPostgraduateRepository::new();
    fx.postgraduates.expect_list().returning(|_| {
        Ok(vec![postgraduate(
            ProgramStatus::EmCurso,
            PostgraduateKind::Mestrado,
        )])
    });
    fx.verifications.expect_save_decision().never();
    let input = ApproveInput {
        health_area: Some(true),
        ..ApproveInput::default()
    };

    let result = fx
        .service()
        .approve(&principal(true), Uuid::from_u128(5), input)
        .await;

    assert!(matches!(result, Err(DecisionError::NotEligible)));
}

#[tokio::test]
async fn br_13_manual_enrollment_proof_grants_student_badge_until_graduation_year_plus_one() {
    let mut fx = Fx::new(stored(pending(VerificationItemType::Matricula, OWNER)));
    fx.verifications
        .expect_save_decision()
        .returning(|_, _| Ok(()));
    let granted = fx.collect_badges();

    fx.service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            ApproveInput::default(),
        )
        .await
        .unwrap();

    assert_eq!(
        granted.lock().unwrap().as_slice(),
        [(
            BadgeType::Estudante,
            None,
            Some(datetime!(2027-12-31 23:59:59 UTC))
        )]
    );
}

#[tokio::test]
async fn br_07_a_decided_verification_cannot_be_approved_again() {
    let approved = pending(VerificationItemType::Crm, 10)
        .approve(Uuid::nil(), NOW)
        .unwrap();
    let mut fx = Fx::new(stored(approved));
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::AlreadyDecided)));
}

#[tokio::test]
async fn ac_35_br_24_approve_rejects_non_staff() {
    let mut fx = crm_fx();
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .approve(
            &principal(false),
            Uuid::from_u128(5),
            crm_input("Ana Souza", Some("ativa")),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}

#[tokio::test]
async fn br_07_approving_an_unknown_verification_is_not_found() {
    let mut fx = crm_fx();
    fx.verifications = MockVerificationRepository::new();
    fx.verifications.expect_find().returning(|_| Ok(None));

    let result = fx
        .service()
        .approve(
            &principal(true),
            Uuid::from_u128(5),
            ApproveInput::default(),
        )
        .await;

    assert!(matches!(result, Err(DecisionError::NotFound)));
}

#[tokio::test]
async fn ac_36_br_23_reject_records_reason_and_notifies() {
    let mut fx = crm_fx();
    fx.verifications
        .expect_save_decision()
        .withf(|v, delete_at| {
            v.status == VerificationStatus::Recusado
                && v.rejection == Some(RejectionReason::Ilegivel)
                && delete_at.is_some()
        })
        .times(1)
        .returning(|_, _| Ok(()));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.payload.get("reason") == Some("ilegivel")
                && n.payload.get("result") == Some("recusado")
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().times(1).returning(|_, _, _| Ok(()));
    fx.notifier = notifier(notifications, mailer);

    let result = fx
        .service()
        .reject(
            &principal(true),
            Uuid::from_u128(5),
            RejectionReason::Ilegivel,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_35_br_24_reject_rejects_non_staff() {
    let mut fx = crm_fx();
    fx.verifications.expect_save_decision().never();

    let result = fx
        .service()
        .reject(
            &principal(false),
            Uuid::from_u128(5),
            RejectionReason::Outro,
        )
        .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}
