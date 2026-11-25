use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::{
    MockProfileRepository, MockUniversityRepository, ProfileAppError, StoredProfile,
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
use domain::modules::profile::{FullName, Profile, Situation};
use std::sync::Arc;

fn input() -> UpdateProfileInput {
    UpdateProfileInput {
        full_name: Some("Ana Souza".into()),
        situation: Some("estudante".into()),
        preparing_residency: false,
        university_id: Some(Uuid::from_u128(7)),
        foreign_university: None,
        admission_year: Some(2022),
        graduation_year: Some(2028),
        bio: None,
        lattes_url: None,
    }
}

fn service(
    profiles: MockProfileRepository,
    universities: MockUniversityRepository,
) -> UpdateProfile {
    UpdateProfile::new(Arc::new(profiles), Arc::new(universities))
}

fn known_university() -> MockUniversityRepository {
    let mut universities = MockUniversityRepository::new();
    universities.expect_exists().returning(|_| Ok(true));
    universities
}

fn no_profile_yet() -> MockProfileRepository {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| Ok(None));
    profiles.expect_save().returning(|_, _| Ok(()));
    profiles
}

#[tokio::test]
async fn ac_02_br_02_update_saves_and_reports_complete() {
    let summary = service(no_profile_yet(), known_university())
        .execute(&principal(AccountStatus::Ativa), input())
        .await
        .unwrap();

    assert!(summary.complete);
    assert_eq!(summary.profile.situation, Some(Situation::Estudante));
}

#[tokio::test]
async fn ac_22_br_17_locked_name_cannot_change() {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                full_name: Some(FullName::parse("Maria Lima").unwrap()),
                ..Profile::default()
            },
            full_name_locked: true,
        }))
    });
    profiles.expect_save().never();

    let result = service(profiles, known_university())
        .execute(&principal(AccountStatus::Ativa), input())
        .await;

    assert!(matches!(result, Err(ProfileAppError::NameLocked)));
}

#[tokio::test]
async fn ac_22_br_17_locked_name_may_be_resent_unchanged() {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                full_name: Some(FullName::parse("Ana Souza").unwrap()),
                ..Profile::default()
            },
            full_name_locked: true,
        }))
    });
    profiles.expect_save().returning(|_, _| Ok(()));

    let result = service(profiles, known_university())
        .execute(&principal(AccountStatus::Ativa), input())
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_08_br_05_foreign_university_saves_free_text() {
    let mut data = input();
    data.university_id = None;
    data.foreign_university = Some("Universidad de Buenos Aires".into());

    let summary = service(no_profile_yet(), MockUniversityRepository::new())
        .execute(&principal(AccountStatus::Ativa), data)
        .await
        .unwrap();

    assert!(summary.complete);
}

#[tokio::test]
async fn br_05_unknown_listed_university_is_refused() {
    let mut universities = MockUniversityRepository::new();
    universities.expect_exists().returning(|_| Ok(false));
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| Ok(None));

    let result = service(profiles, universities)
        .execute(&principal(AccountStatus::Ativa), input())
        .await;

    assert!(matches!(result, Err(ProfileAppError::UnknownReference)));
}

#[tokio::test]
async fn br_05_listed_and_foreign_university_together_are_refused() {
    let mut data = input();
    data.foreign_university = Some("Outra".into());

    let result = service(
        MockProfileRepository::new(),
        MockUniversityRepository::new(),
    )
    .execute(&principal(AccountStatus::Ativa), data)
    .await;

    assert!(matches!(
        result,
        Err(ProfileAppError::ConflictingUniversity)
    ));
}

#[tokio::test]
async fn ac_06_br_04_update_rejects_oversized_fields() {
    for data in [
        UpdateProfileInput {
            full_name: Some("a".repeat(121)),
            ..input()
        },
        UpdateProfileInput {
            bio: Some("a".repeat(501)),
            ..input()
        },
        UpdateProfileInput {
            lattes_url: Some("https://exemplo.com/cv".into()),
            ..input()
        },
    ] {
        let result = service(
            MockProfileRepository::new(),
            MockUniversityRepository::new(),
        )
        .execute(&principal(AccountStatus::Ativa), data)
        .await;

        assert!(matches!(result, Err(ProfileAppError::Invalid(_))));
    }
}

#[tokio::test]
async fn ac_04_br_03_update_rejects_unknown_situation() {
    let data = UpdateProfileInput {
        situation: Some("aposentado".into()),
        ..input()
    };

    let result = service(
        MockProfileRepository::new(),
        MockUniversityRepository::new(),
    )
    .execute(&principal(AccountStatus::Ativa), data)
    .await;

    assert!(matches!(result, Err(ProfileAppError::Invalid(_))));
}

#[tokio::test]
async fn br_35_update_rejects_deactivated_account() {
    let result = service(
        MockProfileRepository::new(),
        MockUniversityRepository::new(),
    )
    .execute(&principal(AccountStatus::Desativada), input())
    .await;

    assert!(matches!(result, Err(ProfileAppError::Access(_))));
}
