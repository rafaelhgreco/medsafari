use super::*;
use domain::modules::auth::AccountStatus;
use domain::modules::auth::UserId;

use crate::modules::auth::{MockIdGenerator, MockTermsPolicy, MockTokenHasher, MockUserRepository};
use crate::shared::MockClock;

use domain::modules::auth::{DocumentVersion, SessionId};

use time::{OffsetDateTime, macros::datetime};

use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn versions(termos: &str, privacidade: &str) -> TermsVersions {
    TermsVersions {
        termos: DocumentVersion::new(termos).unwrap(),
        privacidade: DocumentVersion::new(privacidade).unwrap(),
    }
}

fn accepted(termos: &str, privacidade: &str) -> AcceptedTerms {
    AcceptedTerms {
        termos: termos.to_string(),
        privacidade: privacidade.to_string(),
    }
}

#[allow(clippy::type_complexity)]
fn shared(
    users: MockUserRepository,
) -> (
    Arc<MockUserRepository>,
    Arc<MockTokenHasher>,
    Arc<MockClock>,
    Arc<MockTermsPolicy>,
    Arc<MockIdGenerator>,
) {
    let mut hasher = MockTokenHasher::new();
    hasher.expect_hash().returning(|value| format!("h:{value}"));
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    let mut terms = MockTermsPolicy::new();
    terms.expect_current().returning(|| versions("2", "2"));
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(5));
    (
        Arc::new(users),
        Arc::new(hasher),
        Arc::new(clock),
        Arc::new(terms),
        Arc::new(ids),
    )
}

fn accept_service(users: MockUserRepository) -> AcceptTerms {
    let (users, _, clock, terms, _) = shared(users);
    AcceptTerms::new(users, clock, terms)
}

fn principal() -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: true,
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

#[tokio::test]
async fn ac_27_br_14_accept_terms_records_current_versions() {
    let mut users = MockUserRepository::new();
    users
        .expect_record_acceptances()
        .withf(|id, acceptances| {
            *id == UserId(Uuid::from_u128(1))
                && acceptances.len() == 2
                && acceptances
                    .iter()
                    .all(|a| a.version.as_str() == "2" && a.accepted_at == NOW && a.ip == "9.9.9.9")
        })
        .times(1)
        .returning(|_, _| Ok(()));

    accept_service(users)
        .execute(&principal(), accepted("2", "2"), "9.9.9.9")
        .await
        .unwrap();
}

#[tokio::test]
async fn ac_27_br_13_accept_terms_rejects_old_version() {
    let result = accept_service(MockUserRepository::new())
        .execute(&principal(), accepted("2", "1"), "9.9.9.9")
        .await;

    assert!(matches!(result, Err(TermsError::VersionMismatch)));
}
