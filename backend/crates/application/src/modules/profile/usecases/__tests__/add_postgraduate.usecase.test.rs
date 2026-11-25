use super::*;
use crate::modules::auth::{MockIdGenerator, Principal};
use crate::modules::profile::{MockPostgraduateRepository, ProfileAppError};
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
use std::sync::Arc;

fn input() -> AddPostgraduateInput {
    AddPostgraduateInput {
        kind: "mestrado".into(),
        area: "Cardiologia".into(),
        institution: "USP".into(),
        year: Some(2022),
        status: "concluida".into(),
    }
}

fn service(postgraduates: MockPostgraduateRepository) -> AddPostgraduate {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    AddPostgraduate::new(Arc::new(postgraduates), Arc::new(ids))
}

#[tokio::test]
async fn ac_26_br_21_adds_completed_master() {
    let mut postgraduates = MockPostgraduateRepository::new();
    postgraduates
        .expect_insert()
        .times(1)
        .returning(|_, _| Ok(()));

    let added = service(postgraduates)
        .execute(&principal(AccountStatus::Ativa), input())
        .await
        .unwrap();

    assert!(added.qualifies_for_badge());
}

#[tokio::test]
async fn ac_27_br_21_unknown_kind_or_status_is_refused() {
    for data in [
        AddPostgraduateInput {
            kind: "pos-doc".into(),
            ..input()
        },
        AddPostgraduateInput {
            status: "parada".into(),
            ..input()
        },
        AddPostgraduateInput {
            year: Some(22),
            ..input()
        },
    ] {
        let result = service(MockPostgraduateRepository::new())
            .execute(&principal(AccountStatus::Ativa), data)
            .await;

        assert!(matches!(result, Err(ProfileAppError::Invalid(_))));
    }
}
