use super::*;
use crate::modules::auth::{MockIdGenerator, MockUserRepository, Principal, User};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::profile::{
    MockCrmRegistrationRepository, MockPostgraduateRepository, MockResidencyRepository,
};
use crate::modules::verification::{
    MockFileStorage, MockVerificationRepository, VerificationAppError,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::{
    AcademicYear, BrazilianUf, CrmNumber, CrmRegistration, InstitutionText, Postgraduate,
    PostgraduateKind, ProgramStatus, Residency,
};
use domain::modules::verification::{
    Verification, VerificationItemType, VerificationMethod, VerificationStatus,
};
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
const PDF: &[u8] = b"%PDF-1.7 comprovante";

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

fn account_user() -> User {
    User {
        id: UserId(Uuid::from_u128(1)),
        email: Email::parse("ana@exemplo.com").unwrap(),
        display_name: None,
    }
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users
        .expect_find_by_id()
        .returning(|_| Ok(Some(account_user())));
    Arc::new(users)
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn ids() -> Arc<MockIdGenerator> {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    Arc::new(ids)
}

fn dispatch(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DispatchNotification> {
    Arc::new(DispatchNotification::new(
        Arc::new(notifications),
        Arc::new(mailer),
        clock(),
    ))
}

fn silent_dispatch() -> Arc<DispatchNotification> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    dispatch(notifications, mailer)
}

struct Setup {
    verifications: MockVerificationRepository,
    crms: MockCrmRegistrationRepository,
    residencies: MockResidencyRepository,
    postgraduates: MockPostgraduateRepository,
    storage: MockFileStorage,
    dispatch: Arc<DispatchNotification>,
}

impl Setup {
    fn new() -> Self {
        let mut verifications = MockVerificationRepository::new();
        verifications
            .expect_find_open()
            .returning(|_, _, _| Ok(None));
        let mut crms = MockCrmRegistrationRepository::new();
        crms.expect_list().returning(|_| Ok(vec![crm()]));
        let mut residencies = MockResidencyRepository::new();
        residencies
            .expect_list()
            .returning(|_| Ok(vec![residency()]));
        let mut postgraduates = MockPostgraduateRepository::new();
        postgraduates
            .expect_list()
            .returning(|_| Ok(vec![postgraduate()]));
        Self {
            verifications,
            crms,
            residencies,
            postgraduates,
            storage: MockFileStorage::new(),
            dispatch: silent_dispatch(),
        }
    }

    fn service(self) -> SubmitVerification {
        SubmitVerification::new(
            Arc::new(self.verifications),
            Arc::new(self.crms),
            Arc::new(self.residencies),
            Arc::new(self.postgraduates),
            Arc::new(self.storage),
            ids(),
            users(),
            self.dispatch,
            clock(),
        )
    }
}

fn crm() -> CrmRegistration {
    CrmRegistration::new(
        Uuid::from_u128(10),
        CrmNumber::parse("12345").unwrap(),
        BrazilianUf::parse("SP").unwrap(),
    )
}

fn residency() -> Residency {
    Residency::new(
        Uuid::from_u128(11),
        Uuid::nil(),
        InstitutionText::parse("Hospital X").unwrap(),
        AcademicYear::parse(2024).unwrap(),
        None,
        ProgramStatus::EmCurso,
    )
    .unwrap()
}

fn postgraduate() -> Postgraduate {
    Postgraduate {
        id: Uuid::from_u128(12),
        kind: PostgraduateKind::Mestrado,
        area: InstitutionText::parse("Cardiologia").unwrap(),
        institution: InstitutionText::parse("USP").unwrap(),
        year: Some(AcademicYear::parse(2022).unwrap()),
        status: ProgramStatus::Concluida,
    }
}

fn input(item_type: VerificationItemType, item_id: u128) -> SubmitInput {
    SubmitInput {
        item_type,
        item_id: Uuid::from_u128(item_id),
        bytes: PDF.to_vec(),
        content_type: "application/pdf".into(),
        issued_at: None,
    }
}

fn expect_stored(setup: &mut Setup, check: fn(&Verification) -> bool) {
    setup
        .storage
        .expect_put()
        .withf(|key, _, content_type| {
            key == "evidence-0000002a-0000-0000-0000-000000000000"
                || key.starts_with("evidence-") && content_type == "application/pdf"
        })
        .times(1)
        .returning(|_, _, _| Ok(()));
    setup
        .verifications
        .expect_insert()
        .withf(move |verification, evidence| check(verification) && evidence.is_some())
        .times(1)
        .returning(|_, _| Ok(()));
}

#[tokio::test]
async fn ac_28_br_22_submit_rejects_invalid_file() {
    let mut setup = Setup::new();
    setup.storage.expect_put().never();
    let mut data = input(VerificationItemType::Crm, 10);
    data.bytes = b"PK\x03\x04docx".to_vec();
    data.content_type =
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document".into();

    let result = setup
        .service()
        .execute(&principal(AccountStatus::Ativa), data)
        .await;

    assert!(matches!(result, Err(VerificationAppError::Invalid(_))));
}

#[tokio::test]
async fn ac_14_br_07_submit_creates_pending_and_notifies() {
    let mut setup = Setup::new();
    expect_stored(&mut setup, |v| {
        v.status == VerificationStatus::Pendente
            && !v.crm_conflict
            && v.item_type == VerificationItemType::Crm
            && v.method == VerificationMethod::CarteiraCrm
            && v.id == Uuid::from_u128(42)
    });
    setup
        .verifications
        .expect_crm_verified_elsewhere()
        .returning(|_, _, _| Ok(false));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| n.kind == NotificationKind::ProofReceived)
        .times(1)
        .returning(|_| Ok(()));
    setup.dispatch = dispatch(notifications, MockAccountMailer::new());

    let id = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Crm, 10),
        )
        .await
        .unwrap();

    assert_eq!(id, Uuid::from_u128(42));
}

#[tokio::test]
async fn ac_19_br_15_submit_marks_conflict_when_crm_verified_elsewhere() {
    let mut setup = Setup::new();
    expect_stored(&mut setup, |v| v.crm_conflict);
    setup
        .verifications
        .expect_crm_verified_elsewhere()
        .withf(|number, uf, except| {
            number.as_str() == "12345"
                && uf.as_str() == "SP"
                && *except == UserId(Uuid::from_u128(1))
        })
        .returning(|_, _, _| Ok(true));

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Crm, 10),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_07_submit_for_an_item_the_user_does_not_own_is_refused() {
    let setup = Setup::new();

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Crm, 999),
        )
        .await;

    assert!(matches!(result, Err(VerificationAppError::UnknownItem)));
}

#[tokio::test]
async fn br_07_submit_while_the_item_is_already_pending_is_refused() {
    let mut setup = Setup::new();
    setup.verifications = MockVerificationRepository::new();
    setup.verifications.expect_find_open().returning(|_, _, _| {
        Ok(Some(Verification::submit(
            Uuid::from_u128(5),
            Uuid::from_u128(1),
            VerificationItemType::Crm,
            Uuid::from_u128(10),
            VerificationMethod::CarteiraCrm,
            NOW,
            false,
        )))
    });

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Crm, 10),
        )
        .await;

    assert!(matches!(result, Err(VerificationAppError::AlreadyPending)));
}

#[tokio::test]
async fn ac_24_br_20_residency_submission_is_pending() {
    let mut setup = Setup::new();
    expect_stored(&mut setup, |v| {
        v.item_type == VerificationItemType::Residencia
            && v.method == VerificationMethod::Comprovante
    });
    let mut data = input(VerificationItemType::Residencia, 11);
    data.issued_at = Some(datetime!(2026-11-01 00:00 UTC));

    let result = setup
        .service()
        .execute(&principal(AccountStatus::Ativa), data)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_24_br_20_residency_submission_needs_the_declaration_date() {
    let setup = Setup::new();

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Residencia, 11),
        )
        .await;

    assert!(matches!(
        result,
        Err(VerificationAppError::IssuedAtRequired)
    ));
}

#[tokio::test]
async fn ac_26_br_21_postgraduate_submission_is_pending() {
    let mut setup = Setup::new();
    expect_stored(&mut setup, |v| v.item_type == VerificationItemType::Pos);

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Pos, 12),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_11_br_11_student_enrollment_proof_uses_the_user_id_as_item() {
    let mut setup = Setup::new();
    expect_stored(&mut setup, |v| {
        v.item_type == VerificationItemType::Matricula && v.item_id == Uuid::from_u128(1)
    });

    let result = setup
        .service()
        .execute(
            &principal(AccountStatus::Ativa),
            input(VerificationItemType::Matricula, 1),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_35_submit_rejects_deactivated_account() {
    let result = Setup::new()
        .service()
        .execute(
            &principal(AccountStatus::Desativada),
            input(VerificationItemType::Crm, 10),
        )
        .await;

    assert!(matches!(result, Err(VerificationAppError::Access(_))));
}
