use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::{
    MockCrmRegistrationRepository, MockPostgraduateRepository, MockProfileRepository,
    MockResidencyRepository, ProfileAppError, StoredProfile,
};
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use uuid::Uuid;

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}
use domain::modules::profile::{
    AcademicYear, CrmRegistration, FullName, Profile, Situation, UniversityRef,
};

fn service(profiles: MockProfileRepository) -> GetProfile {
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_list().returning(|_| Ok(vec![]));
    let mut residencies = MockResidencyRepository::new();
    residencies.expect_list().returning(|_| Ok(vec![]));
    let mut postgraduates = MockPostgraduateRepository::new();
    postgraduates.expect_list().returning(|_| Ok(vec![]));
    GetProfile::new(
        std::sync::Arc::new(profiles),
        std::sync::Arc::new(crms),
        std::sync::Arc::new(residencies),
        std::sync::Arc::new(postgraduates),
    )
}

#[tokio::test]
async fn ac_01_br_01_profile_is_optional_for_empty_profile() {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| Ok(None));

    let view = service(profiles)
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(view.profile, Profile::default());
    assert!(!view.complete);
    assert!(!view.full_name_locked);
}

#[tokio::test]
async fn ac_02_br_02_get_profile_reports_complete() {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                full_name: Some(FullName::parse("Ana Souza").unwrap()),
                situation: Some(Situation::Estudante),
                university: Some(UniversityRef::Listed(Uuid::nil())),
                graduation_year: Some(AcademicYear::parse(2028).unwrap()),
                ..Profile::default()
            },
            full_name_locked: true,
        }))
    });

    let view = service(profiles)
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert!(view.complete);
    assert!(view.full_name_locked);
}

#[tokio::test]
async fn ac_09_br_06_get_profile_lists_every_crm_registration() {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| Ok(None));
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_list().returning(|_| {
        Ok(vec![
            CrmRegistration::new(
                Uuid::from_u128(1),
                domain::modules::profile::CrmNumber::parse("111").unwrap(),
                domain::modules::profile::BrazilianUf::parse("SP").unwrap(),
            ),
            CrmRegistration::new(
                Uuid::from_u128(2),
                domain::modules::profile::CrmNumber::parse("222").unwrap(),
                domain::modules::profile::BrazilianUf::parse("RJ").unwrap(),
            ),
        ])
    });
    let mut residencies = MockResidencyRepository::new();
    residencies.expect_list().returning(|_| Ok(vec![]));
    let mut postgraduates = MockPostgraduateRepository::new();
    postgraduates.expect_list().returning(|_| Ok(vec![]));
    let service = GetProfile::new(
        std::sync::Arc::new(profiles),
        std::sync::Arc::new(crms),
        std::sync::Arc::new(residencies),
        std::sync::Arc::new(postgraduates),
    );

    let view = service
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(view.crm_registrations.len(), 2);
}

#[tokio::test]
async fn br_35_get_profile_rejects_deactivated_account() {
    let result = service(MockProfileRepository::new())
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(ProfileAppError::Access(_))));
}
