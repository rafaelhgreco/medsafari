mod support;

use adapters_postgres::PgStore;
use application::modules::auth::{
    Acceptance, Document, NewSession, NewUser, SessionRepository, TermsVersions, User,
    UserRepository,
};
use domain::modules::auth::{AccountStatus, DocumentVersion, Email, SessionId, UserId};
use support::{TestDb, test_db};
use time::{Duration, OffsetDateTime, macros::datetime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn email(raw: &str) -> Email {
    Email::parse(raw).unwrap()
}

fn version(raw: &str) -> DocumentVersion {
    DocumentVersion::new(raw).unwrap()
}

fn new_user(raw_email: &str) -> NewUser {
    NewUser {
        id: UserId(Uuid::new_v4()),
        email: email(raw_email),
        display_name: Some("Ana".to_string()),
        verified_at: NOW,
    }
}

fn acceptances(termos: &str, privacidade: &str, at: OffsetDateTime) -> Vec<Acceptance> {
    vec![
        Acceptance {
            document: Document::Terms,
            version: version(termos),
            accepted_at: at,
            ip: "1.2.3.4".to_string(),
        },
        Acceptance {
            document: Document::Privacy,
            version: version(privacidade),
            accepted_at: at,
            ip: "1.2.3.4".to_string(),
        },
    ]
}

async fn store() -> (PgStore, TestDb) {
    let db = test_db().await;
    (PgStore::new(db.pool.clone()), db)
}

async fn create(store: &PgStore, raw_email: &str) -> User {
    store
        .create_with_acceptances(new_user(raw_email), acceptances("1", "1", NOW))
        .await
        .unwrap()
}

fn new_session(user: &User, token: &str, created_at: OffsetDateTime, ttl: Duration) -> NewSession {
    NewSession {
        id: SessionId(Uuid::new_v4()),
        user_id: user.id,
        token_hash: format!("h:{token}"),
        label: "Chrome no Windows".to_string(),
        created_at,
        expires_at: created_at + ttl,
    }
}

async fn insert_session(store: &PgStore, session: NewSession) {
    SessionRepository::insert(store, session).await.unwrap();
}

async fn count(db: &TestDb, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ac_15_br_01_create_user_and_acceptances_commit_together() {
    let (store, db) = store().await;

    let user = create(&store, "ana@exemplo.com").await;

    assert_eq!(user.email.as_str(), "ana@exemplo.com");
    assert_eq!(user.display_name.as_deref(), Some("Ana"));
    assert_eq!(count(&db, "users").await, 1);
    assert_eq!(count(&db, "terms_acceptances").await, 2);
    let verified: Option<OffsetDateTime> =
        sqlx::query_scalar("SELECT email_verified_at FROM users WHERE id = $1")
            .bind(user.id.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(verified, Some(NOW));
}

#[tokio::test]
async fn ac_15_br_13_failed_acceptance_rolls_back_the_user() {
    let (store, db) = store().await;
    // Postgres recusa NUL em texto: a inserção do aceite falha depois da do usuário.
    let broken = acceptances("1", "1\0", NOW);

    let result = store
        .create_with_acceptances(new_user("ana@exemplo.com"), broken)
        .await;

    assert!(result.is_err());
    assert_eq!(count(&db, "users").await, 0);
    assert_eq!(count(&db, "terms_acceptances").await, 0);
}

#[tokio::test]
async fn ac_15_br_01_concurrent_create_for_same_email_yields_one_user() {
    let (store, db) = store().await;

    let creations = (0..8).map(|_| {
        let store = store.clone();
        tokio::spawn(async move {
            store
                .create_with_acceptances(new_user("ana@exemplo.com"), acceptances("1", "1", NOW))
                .await
                .unwrap()
        })
    });
    let mut ids = std::collections::HashSet::new();
    for handle in creations {
        ids.insert(handle.await.unwrap().id);
    }

    assert_eq!(ids.len(), 1);
    assert_eq!(count(&db, "users").await, 1);
    assert_eq!(count(&db, "terms_acceptances").await, 2);
}

#[tokio::test]
async fn ac_15_br_01_find_by_email_and_by_id_return_the_user() {
    let (store, _db) = store().await;
    let created = create(&store, "ana@exemplo.com").await;

    let by_email = store
        .find_by_email(&email("ana@exemplo.com"))
        .await
        .unwrap();
    let by_id = store.find_by_id(created.id).await.unwrap();
    let missing = store
        .find_by_email(&email("bia@exemplo.com"))
        .await
        .unwrap();

    assert_eq!(by_email, Some(created.clone()));
    assert_eq!(by_id, Some(created));
    assert_eq!(missing, None);
}

#[tokio::test]
async fn ac_27_br_14_latest_accepted_follows_the_newest_acceptance() {
    let (store, _db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    let first = store.latest_accepted(user.id).await.unwrap();

    store
        .record_acceptances(user.id, acceptances("2", "3", NOW + Duration::days(1)))
        .await
        .unwrap();
    let second = store.latest_accepted(user.id).await.unwrap();

    assert_eq!(
        first,
        Some(TermsVersions {
            termos: version("1"),
            privacidade: version("1")
        })
    );
    assert_eq!(
        second,
        Some(TermsVersions {
            termos: version("2"),
            privacidade: version("3")
        })
    );
}

#[tokio::test]
async fn ac_26_br_14_latest_accepted_is_none_without_acceptances() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    sqlx::query("DELETE FROM terms_acceptances")
        .execute(&db.pool)
        .await
        .unwrap();

    assert_eq!(store.latest_accepted(user.id).await.unwrap(), None);
}

#[tokio::test]
async fn ac_21_br_11_touch_updates_last_used_and_expiry() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    let session = new_session(&user, "tok", NOW, Duration::days(30));
    let id = session.id;
    insert_session(&store, session).await;
    let used = NOW + Duration::days(10);

    store
        .touch(id, used, used + Duration::days(30))
        .await
        .unwrap();

    let row: (OffsetDateTime, OffsetDateTime) =
        sqlx::query_as("SELECT last_used_at, expires_at FROM sessions WHERE id = $1")
            .bind(id.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(row, (used, used + Duration::days(30)));
}

#[tokio::test]
async fn ac_23_br_23_session_keeps_creation_label_and_last_use() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    insert_session(&store, new_session(&user, "tok", NOW, Duration::days(30))).await;

    let row: (String, OffsetDateTime, OffsetDateTime) = sqlx::query_as(
        "SELECT user_agent_label, created_at, last_used_at FROM sessions WHERE token_hash = 'h:tok'",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();

    assert_eq!(row, ("Chrome no Windows".to_string(), NOW, NOW));
}

#[tokio::test]
async fn ac_22_br_11_find_active_rejects_session_at_90_days() {
    let (store, _db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    insert_session(&store, new_session(&user, "tok", NOW, Duration::days(90))).await;
    let limit = NOW + Duration::days(90);

    let at_limit = store.find_active("h:tok", limit).await.unwrap();
    let before = store
        .find_active("h:tok", limit - Duration::seconds(1))
        .await
        .unwrap();

    assert_eq!(at_limit, None);
    let record = before.expect("session is still active one second before the limit");
    assert_eq!(record.user_id, user.id);
    assert_eq!(record.created_at, NOW);
}

#[tokio::test]
async fn ac_22_br_11_find_active_ignores_unknown_and_revoked_sessions() {
    let (store, _db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    let session = new_session(&user, "tok", NOW, Duration::days(30));
    let id = session.id;
    insert_session(&store, session).await;
    store.revoke(id, NOW).await.unwrap();

    assert_eq!(store.find_active("h:tok", NOW).await.unwrap(), None);
    assert_eq!(store.find_active("h:inexistente", NOW).await.unwrap(), None);
}

#[tokio::test]
async fn ac_24_br_12_revoke_keeps_other_sessions() {
    let (store, _db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    let first = new_session(&user, "a", NOW, Duration::days(30));
    let first_id = first.id;
    insert_session(&store, first).await;
    insert_session(&store, new_session(&user, "b", NOW, Duration::days(30))).await;

    store.revoke(first_id, NOW).await.unwrap();

    assert_eq!(store.find_active("h:a", NOW).await.unwrap(), None);
    assert!(store.find_active("h:b", NOW).await.unwrap().is_some());
}

#[tokio::test]
async fn ac_25_br_12_revoke_all_covers_every_session_of_user() {
    let (store, _db) = store().await;
    let ana = create(&store, "ana@exemplo.com").await;
    let bia = create(&store, "bia@exemplo.com").await;
    insert_session(&store, new_session(&ana, "a1", NOW, Duration::days(30))).await;
    insert_session(&store, new_session(&ana, "a2", NOW, Duration::days(30))).await;
    insert_session(&store, new_session(&bia, "b1", NOW, Duration::days(30))).await;

    store.revoke_all(ana.id, NOW).await.unwrap();

    assert_eq!(store.find_active("h:a1", NOW).await.unwrap(), None);
    assert_eq!(store.find_active("h:a2", NOW).await.unwrap(), None);
    assert!(store.find_active("h:b1", NOW).await.unwrap().is_some());
}

async fn set_status(db: &TestDb, user: &User, status: &str) {
    sqlx::query(
        "UPDATE users SET status = $2,
         deletion_due_at = CASE WHEN $2 = 'exclusao_agendada' THEN now() + interval '10 days' END
         WHERE id = $1",
    )
    .bind(user.id.0)
    .bind(status)
    .execute(&db.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn ac_55_br_36_find_account_status_reads_the_stored_status() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;

    assert_eq!(
        store.find_account_status(user.id).await.unwrap(),
        Some(AccountStatus::Ativa)
    );

    set_status(&db, &user, "desativada").await;

    assert_eq!(
        store.find_account_status(user.id).await.unwrap(),
        Some(AccountStatus::Desativada)
    );
    assert_eq!(
        store
            .find_account_status(UserId(Uuid::new_v4()))
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn ac_58_br_37_scheduled_deletion_is_cleared() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    set_status(&db, &user, "exclusao_agendada").await;

    store.cancel_scheduled_deletion(user.id).await.unwrap();

    let (status, due): (String, Option<OffsetDateTime>) =
        sqlx::query_as("SELECT status, deletion_due_at FROM users WHERE id = $1")
            .bind(user.id.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!((status.as_str(), due), ("ativa", None));
}

#[tokio::test]
async fn ac_58_br_37_cancel_does_not_reactivate_a_deactivated_account() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    set_status(&db, &user, "desativada").await;

    store.cancel_scheduled_deletion(user.id).await.unwrap();

    assert_eq!(
        store.find_account_status(user.id).await.unwrap(),
        Some(AccountStatus::Desativada)
    );
}

#[tokio::test]
async fn ac_55_br_36_session_record_carries_deactivated_status() {
    let (store, db) = store().await;
    let user = create(&store, "ana@exemplo.com").await;
    insert_session(&store, new_session(&user, "tok", NOW, Duration::days(30))).await;
    set_status(&db, &user, "desativada").await;

    let record = store.find_active("h:tok", NOW).await.unwrap().unwrap();

    assert_eq!(record.account_status, AccountStatus::Desativada);
    assert!(!record.is_staff);
}

#[tokio::test]
async fn br_35_session_record_carries_staff_flag() {
    let (store, db) = store().await;
    let user = create(&store, "equipe@exemplo.com").await;
    insert_session(&store, new_session(&user, "tok", NOW, Duration::days(30))).await;
    sqlx::query("UPDATE users SET is_staff = true WHERE id = $1")
        .bind(user.id.0)
        .execute(&db.pool)
        .await
        .unwrap();

    let record = store.find_active("h:tok", NOW).await.unwrap().unwrap();

    assert!(record.is_staff);
}
