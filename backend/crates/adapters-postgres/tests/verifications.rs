mod support;

use adapters_postgres::PgStore;
use application::modules::auth::{NewSession, SessionRepository};
use application::modules::profile::CrmRegistrationRepository;
use application::modules::verification::{
    EmailDomainRepository, InstitutionalEmailChallengeRepository, NewEvidence,
    SuspensionRepository, VerificationRepository,
};
use application::shared::PortError;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration};
use domain::modules::verification::{
    InstitutionalEmailChallenge, Verification, VerificationItemType, VerificationMethod,
    VerificationStatus,
};
use support::{TestDb, test_db};
use time::macros::datetime;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

async fn user(db: &TestDb, email: &str) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, email, email_verified_at, created_at) VALUES ($1, $2, now(), now())",
    )
    .bind(id)
    .bind(email)
    .execute(&db.pool)
    .await
    .unwrap();
    UserId(id)
}

async fn store() -> (PgStore, TestDb) {
    let db = test_db().await;
    (PgStore::new(db.pool.clone()), db)
}

async fn crm_for(store: &PgStore, owner: UserId, number: &str, uf: &str) -> Uuid {
    let id = Uuid::new_v4();
    CrmRegistrationRepository::insert(
        store,
        owner,
        &CrmRegistration::new(
            id,
            CrmNumber::parse(number).unwrap(),
            BrazilianUf::parse(uf).unwrap(),
        ),
    )
    .await
    .unwrap();
    id
}

fn pending(
    owner: UserId,
    item_type: VerificationItemType,
    item_id: Uuid,
    at: OffsetDateTime,
) -> Verification {
    Verification::submit(
        Uuid::new_v4(),
        owner.0,
        item_type,
        item_id,
        VerificationMethod::CarteiraCrm,
        at,
        false,
    )
}

fn evidence(key: &str) -> Option<NewEvidence> {
    Some(NewEvidence {
        file_key: key.into(),
        issued_at: Some(NOW - Duration::days(10)),
    })
}

#[tokio::test]
async fn ac_14_br_07_insert_and_list_for_user() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let crm = crm_for(&store, owner, "12345", "SP").await;
    let verification = pending(owner, VerificationItemType::Crm, crm, NOW);

    VerificationRepository::insert(&store, &verification, evidence("evidence-1"))
        .await
        .unwrap();

    let listed = store.list_for_user(owner).await.unwrap();
    assert_eq!(listed, vec![verification.clone()]);
    let found = store.find(verification.id).await.unwrap().unwrap();
    assert_eq!(found.file_key.as_deref(), Some("evidence-1"));
    assert_eq!(found.issued_at, Some(NOW - Duration::days(10)));
    assert_eq!(found.verification, verification);
}

#[tokio::test]
async fn ac_14_br_07_find_open_returns_only_pending() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let owner = user(&db, "ana@exemplo.com").await;
    let crm = crm_for(&store, owner, "12345", "SP").await;
    let verification = pending(owner, VerificationItemType::Crm, crm, NOW);
    VerificationRepository::insert(&store, &verification, evidence("e"))
        .await
        .unwrap();

    let open = VerificationRepository::find_open(&store, owner, VerificationItemType::Crm, crm)
        .await
        .unwrap();
    let decided = verification
        .clone()
        .reject(
            domain::modules::verification::RejectionReason::Ilegivel,
            staff,
            NOW,
        )
        .unwrap();
    store.save_decision(&decided, None).await.unwrap();
    let after = VerificationRepository::find_open(&store, owner, VerificationItemType::Crm, crm)
        .await
        .unwrap();

    assert_eq!(open.map(|v| v.id), Some(verification.id));
    assert_eq!(after, None);
}

#[tokio::test]
async fn ac_33_br_24_queue_is_oldest_first_and_only_pending() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let owner = user(&db, "ana@exemplo.com").await;
    let newest = pending(owner, VerificationItemType::Especialista, owner.0, NOW);
    let oldest = pending(
        owner,
        VerificationItemType::Matricula,
        owner.0,
        NOW - Duration::days(5),
    );
    let middle = pending(
        owner,
        VerificationItemType::Pos,
        Uuid::new_v4(),
        NOW - Duration::days(2),
    );
    let decided = pending(
        owner,
        VerificationItemType::Residencia,
        Uuid::new_v4(),
        NOW - Duration::days(9),
    )
    .approve(staff, NOW)
    .unwrap();
    for v in [&newest, &oldest, &middle] {
        VerificationRepository::insert(&store, v, None)
            .await
            .unwrap();
    }
    VerificationRepository::insert(&store, &decided, None)
        .await
        .unwrap();

    let queue = store.queue(10, 0).await.unwrap();

    let ids: Vec<_> = queue.iter().map(|v| v.id).collect();
    assert_eq!(ids, vec![oldest.id, middle.id, newest.id]);
    assert_eq!(store.queue(1, 1).await.unwrap()[0].id, middle.id);
}

#[tokio::test]
async fn ac_19_br_15_crm_verified_elsewhere_ignores_the_users_own_verification() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let first = user(&db, "a@exemplo.com").await;
    let second = user(&db, "b@exemplo.com").await;
    let crm = crm_for(&store, first, "12345", "SP").await;
    let verification = pending(first, VerificationItemType::Crm, crm, NOW);
    VerificationRepository::insert(&store, &verification, None)
        .await
        .unwrap();
    store
        .save_decision(&verification.approve(staff, NOW).unwrap(), None)
        .await
        .unwrap();

    let number = || CrmNumber::parse("12345").unwrap();
    let uf = || BrazilianUf::parse("SP").unwrap();

    assert!(
        !store
            .crm_verified_elsewhere(number(), uf(), first)
            .await
            .unwrap()
    );
    assert!(
        store
            .crm_verified_elsewhere(number(), uf(), second)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn ac_19_br_15_concurrent_crm_approval_leaves_one_verified() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let first = user(&db, "a@exemplo.com").await;
    let second = user(&db, "b@exemplo.com").await;
    let crm_a = crm_for(&store, first, "12345", "SP").await;
    let crm_b = crm_for(&store, second, "12345", "SP").await;
    let a = pending(first, VerificationItemType::Crm, crm_a, NOW);
    let b = pending(second, VerificationItemType::Crm, crm_b, NOW);
    VerificationRepository::insert(&store, &a, None)
        .await
        .unwrap();
    VerificationRepository::insert(&store, &b, None)
        .await
        .unwrap();
    let approve_a = a.approve(staff, NOW).unwrap();
    let approve_b = b.approve(staff, NOW).unwrap();

    let (ra, rb) = tokio::join!(
        store.save_decision(&approve_a, None),
        store.save_decision(&approve_b, None)
    );

    assert_eq!([ra.is_ok(), rb.is_ok()].iter().filter(|ok| **ok).count(), 1);
    let loser = if ra.is_err() { ra } else { rb };
    assert!(matches!(loser, Err(PortError::Conflict(_))));
    let verified: i64 =
        sqlx::query_scalar("SELECT count(*) FROM verifications WHERE status = 'aprovado'")
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(verified, 1);
}

#[tokio::test]
async fn ac_29_br_22_expired_evidence_lists_only_old_decided_files_and_clear_file_forgets_them() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let owner = user(&db, "ana@exemplo.com").await;
    let old = pending(
        owner,
        VerificationItemType::Pos,
        Uuid::new_v4(),
        NOW - Duration::days(200),
    );
    let recent = pending(
        owner,
        VerificationItemType::Residencia,
        Uuid::new_v4(),
        NOW - Duration::days(5),
    );
    let without_file = pending(
        owner,
        VerificationItemType::Matricula,
        owner.0,
        NOW - Duration::days(200),
    );
    VerificationRepository::insert(&store, &old, evidence("evidence-old"))
        .await
        .unwrap();
    VerificationRepository::insert(&store, &recent, evidence("evidence-recent"))
        .await
        .unwrap();
    VerificationRepository::insert(&store, &without_file, None)
        .await
        .unwrap();
    let decide = |v: &Verification| v.clone().approve(staff, NOW).unwrap();
    store
        .save_decision(&decide(&old), Some(NOW - Duration::days(1)))
        .await
        .unwrap();
    store
        .save_decision(&decide(&recent), Some(NOW + Duration::days(80)))
        .await
        .unwrap();
    store
        .save_decision(&decide(&without_file), Some(NOW - Duration::days(1)))
        .await
        .unwrap();

    let expired = store.expired_evidence(NOW).await.unwrap();

    assert_eq!(expired, vec![(old.id, "evidence-old".to_string())]);
    store.clear_file(old.id).await.unwrap();
    assert!(store.expired_evidence(NOW).await.unwrap().is_empty());
    let kept = store.find(old.id).await.unwrap().unwrap();
    assert_eq!(kept.file_key, None);
    assert_eq!(kept.verification.status, VerificationStatus::Aprovado);
}

#[tokio::test]
async fn ac_43_br_27_save_decision_without_a_schedule_keeps_the_current_one() {
    let (store, db) = store().await;
    let staff = user(&db, "equipe@exemplo.com").await.0;
    let owner = user(&db, "ana@exemplo.com").await;
    let verification = pending(owner, VerificationItemType::Pos, Uuid::new_v4(), NOW);
    VerificationRepository::insert(&store, &verification, evidence("e"))
        .await
        .unwrap();
    let approved = verification.approve(staff, NOW).unwrap();
    store
        .save_decision(&approved, Some(NOW + Duration::days(90)))
        .await
        .unwrap();

    let revoked = approved.revoke("motivo", NOW + Duration::days(1)).unwrap();
    store.save_decision(&revoked, None).await.unwrap();

    let delete_at: Option<OffsetDateTime> =
        sqlx::query_scalar("SELECT file_delete_at FROM verifications WHERE id = $1")
            .bind(revoked.id)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(delete_at, Some(NOW + Duration::days(90)));
    let stored = store.find(revoked.id).await.unwrap().unwrap().verification;
    assert_eq!(stored.status, VerificationStatus::Revogado);
    assert_eq!(stored.reason.as_deref(), Some("motivo"));
}

fn challenge(owner: UserId, email: &str, code_hash: &str) -> InstitutionalEmailChallenge {
    InstitutionalEmailChallenge::new(
        Uuid::new_v4(),
        owner.0,
        email.into(),
        code_hash.into(),
        NOW + Duration::minutes(15),
    )
}

#[tokio::test]
async fn ac_11_br_12_challenge_attempts_never_go_back() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let mut open = challenge(owner, "ana@usp.br", "h1");
    store.replace(&open).await.unwrap();

    open.attempts = 3;
    store.save(&open).await.unwrap();
    let mut stale = open.clone();
    stale.attempts = 1;
    store.save(&stale).await.unwrap();

    let found =
        InstitutionalEmailChallengeRepository::find_open(&store, owner, "ana@usp.br".into())
            .await
            .unwrap()
            .unwrap();
    assert_eq!(found.attempts, 3);
    assert_eq!(found.code_hash, "h1");
}

#[tokio::test]
async fn ac_10_br_12_replace_invalidates_the_previous_challenge_and_used_ones_are_closed() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    store
        .replace(&challenge(owner, "ana@usp.br", "h1"))
        .await
        .unwrap();
    let mut second = challenge(owner, "ana@usp.br", "h2");
    store.replace(&second).await.unwrap();

    let found =
        InstitutionalEmailChallengeRepository::find_open(&store, owner, "ana@usp.br".into())
            .await
            .unwrap()
            .unwrap();
    assert_eq!(found.code_hash, "h2");

    second.used_at = Some(NOW);
    store.save(&second).await.unwrap();
    assert_eq!(
        InstitutionalEmailChallengeRepository::find_open(&store, owner, "ana@usp.br".into())
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        InstitutionalEmailChallengeRepository::find_open(&store, owner, "outra@usp.br".into())
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn ac_10_br_12_university_for_domain_lookup() {
    let (store, _db) = store().await;

    let usp = store.university_for_domain("usp.br".into()).await.unwrap();
    let unknown = store
        .university_for_domain("nova.edu.br".into())
        .await
        .unwrap();

    assert!(usp.is_some());
    assert_eq!(unknown, None);
}

#[tokio::test]
async fn ac_13_br_43_domain_request_is_recorded() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;

    store
        .record_request(owner, "nova.edu.br".into(), NOW)
        .await
        .unwrap();

    let (domain, at): (String, OffsetDateTime) =
        sqlx::query_as("SELECT domain, requested_at FROM email_domain_requests WHERE user_id = $1")
            .bind(owner.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!((domain.as_str(), at), ("nova.edu.br", NOW));
}

#[tokio::test]
async fn ac_44_br_28_suspend_revokes_sessions_and_sets_status() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let other = user(&db, "bia@exemplo.com").await;
    for (who, token) in [(owner, "a"), (owner, "b"), (other, "c")] {
        SessionRepository::insert(
            &store,
            NewSession {
                id: SessionId(Uuid::new_v4()),
                user_id: who,
                token_hash: format!("h:{token}"),
                label: "Chrome".into(),
                created_at: NOW,
                expires_at: NOW + Duration::days(30),
            },
        )
        .await
        .unwrap();
    }

    store.suspend_and_revoke_sessions(owner, NOW).await.unwrap();

    let status: String = sqlx::query_scalar("SELECT status FROM users WHERE id = $1")
        .bind(owner.0)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(AccountStatus::parse(&status), Ok(AccountStatus::Suspensa));
    assert!(store.find_active("h:a", NOW).await.unwrap().is_none());
    assert!(store.find_active("h:b", NOW).await.unwrap().is_none());
    assert!(store.find_active("h:c", NOW).await.unwrap().is_some());
}

#[tokio::test]
async fn ac_13_br_43_recent_requests_group_by_domain_most_asked_first() {
    let (store, db) = store().await;
    let first = user(&db, "a@exemplo.com").await;
    let second = user(&db, "b@exemplo.com").await;
    store
        .record_request(first, "nova.edu.br".into(), NOW - Duration::days(2))
        .await
        .unwrap();
    store
        .record_request(second, "nova.edu.br".into(), NOW)
        .await
        .unwrap();
    store
        .record_request(first, "rara.edu.br".into(), NOW - Duration::days(1))
        .await
        .unwrap();

    let found = store.recent_requests(10).await.unwrap();

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].domain, "nova.edu.br");
    assert_eq!(found[0].requests, 2);
    assert_eq!(found[0].last_requested_at, NOW);
    assert_eq!(found[1].domain, "rara.edu.br");
    assert_eq!(store.recent_requests(1).await.unwrap().len(), 1);
}
