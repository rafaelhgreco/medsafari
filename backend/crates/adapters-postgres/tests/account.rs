mod support;

use adapters_postgres::PgStore;
use application::modules::account::{AccountRepository, DataExportRepository, NewExport};
use application::modules::privacy::{DisplayConsentRepository, PublicAuthorRepository};
use domain::modules::auth::{AccountStatus, DocumentVersion, UserId};
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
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

async fn count(db: &TestDb, table: &str, user: UserId) -> i64 {
    let sql = match table {
        "users" => "SELECT count(*) FROM users WHERE id = $1",
        "profiles" => "SELECT count(*) FROM profiles WHERE user_id = $1",
        "attempts" => "SELECT count(*) FROM attempts WHERE user_id = $1",
        "sessions" => "SELECT count(*) FROM sessions WHERE user_id = $1",
        "verifications" => "SELECT count(*) FROM verifications WHERE user_id = $1",
        "badges" => "SELECT count(*) FROM badges WHERE user_id = $1",
        "notifications" => "SELECT count(*) FROM notifications WHERE user_id = $1",
        "data_exports" => "SELECT count(*) FROM data_exports WHERE user_id = $1",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql)
        .bind(user.0)
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

async fn add_session(db: &TestDb, owner: UserId, token: &str) {
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, user_agent_label, created_at, last_used_at, expires_at)
         VALUES ($1, $2, $3, 'Chrome', now(), now(), now() + interval '30 days')",
    )
    .bind(Uuid::new_v4())
    .bind(owner.0)
    .bind(token)
    .execute(&db.pool)
    .await
    .unwrap();
}

async fn active_sessions(db: &TestDb, owner: UserId) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM sessions WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(owner.0)
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ac_53_br_35_set_status_updates_the_user_and_revokes_sessions_only_when_asked() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    add_session(&db, owner, "a").await;
    add_session(&db, owner, "b").await;

    store
        .set_status(owner, AccountStatus::Desativada, None, None)
        .await
        .unwrap();
    assert_eq!(active_sessions(&db, owner).await, 2);

    store
        .set_status(owner, AccountStatus::Desativada, None, Some(NOW))
        .await
        .unwrap();
    assert_eq!(active_sessions(&db, owner).await, 0);
    let status: String = sqlx::query_scalar("SELECT status FROM users WHERE id = $1")
        .bind(owner.0)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(status, "desativada");
}

#[tokio::test]
async fn ac_57_br_37_set_status_stores_the_deletion_deadline_and_reactivation_clears_it() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let due = NOW + Duration::days(30);

    store
        .set_status(owner, AccountStatus::ExclusaoAgendada, Some(due), Some(NOW))
        .await
        .unwrap();
    let (status, deadline): (String, Option<OffsetDateTime>) =
        sqlx::query_as("SELECT status, deletion_due_at FROM users WHERE id = $1")
            .bind(owner.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(
        (status.as_str(), deadline),
        ("exclusao_agendada", Some(due))
    );

    store
        .set_status(owner, AccountStatus::Ativa, None, None)
        .await
        .unwrap();
    let deadline: Option<OffsetDateTime> =
        sqlx::query_scalar("SELECT deletion_due_at FROM users WHERE id = $1")
            .bind(owner.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(deadline, None);
}

#[tokio::test]
async fn ac_57_br_37_due_for_deletion_returns_only_overdue_accounts() {
    let (store, db) = store().await;
    let overdue = user(&db, "vencida@exemplo.com").await;
    let waiting = user(&db, "espera@exemplo.com").await;
    let _active = user(&db, "ativa@exemplo.com").await;
    store
        .set_status(
            overdue,
            AccountStatus::ExclusaoAgendada,
            Some(NOW - Duration::days(1)),
            None,
        )
        .await
        .unwrap();
    store
        .set_status(
            waiting,
            AccountStatus::ExclusaoAgendada,
            Some(NOW + Duration::days(5)),
            None,
        )
        .await
        .unwrap();

    let due = store.due_for_deletion(NOW, 10).await.unwrap();

    assert_eq!(due.len(), 1);
    assert_eq!(due[0].user_id, overdue);
    assert_eq!(due[0].email.as_str(), "vencida@exemplo.com");
    assert_eq!(store.due_for_deletion(NOW, 0).await.unwrap().len(), 0);
}

async fn rich_account(db: &TestDb, store: &PgStore) -> UserId {
    let owner = user(db, "ana@exemplo.com").await;
    sqlx::query("INSERT INTO profiles (user_id, full_name) VALUES ($1, 'Ana Souza')")
        .bind(owner.0)
        .execute(&db.pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO attempts (attempt_id, user_id, question_id, selected_option, is_correct, answered_at, synced_at)
         VALUES ($1, $2, 'q', 'A', true, now(), now())",
    )
    .bind(Uuid::new_v4())
    .bind(owner.0)
    .execute(&db.pool)
    .await
    .unwrap();
    add_session(db, owner, "tok").await;
    let verification = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO verifications (id, user_id, item_type, item_id, method, status, submitted_at, file_key)
         VALUES ($1, $2, 'pos', $3, 'comprovante', 'pendente', now(), 'evidence-1')",
    )
    .bind(verification)
    .bind(owner.0)
    .bind(Uuid::new_v4())
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO badges (id, user_id, type, verification_id) VALUES ($1, $2, 'medico', $3)",
    )
    .bind(Uuid::new_v4())
    .bind(owner.0)
    .bind(verification)
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO notifications (user_id, kind) VALUES ($1, 'proof_received')")
        .bind(owner.0)
        .execute(&db.pool)
        .await
        .unwrap();
    store
        .insert(&NewExport {
            id: Uuid::new_v4(),
            user_id: owner,
            file_key: "export-1".into(),
            requested_at: NOW,
            expires_at: NOW + Duration::days(7),
        })
        .await
        .unwrap();
    for document in ["termos", "privacidade", "exibicao_publica"] {
        sqlx::query(
            "INSERT INTO terms_acceptances (user_id, document, version, accepted_at, ip)
             VALUES ($1, $2, 'v1', now(), '203.0.113.9')",
        )
        .bind(owner.0)
        .bind(document)
        .execute(&db.pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO login_requests (id, email, token_hash, code_hash, expires_at, requested_ip, created_at)
         VALUES ($1, 'ana@exemplo.com', 't', 'c', now(), '1.1.1.1', now())",
    )
    .bind(Uuid::new_v4())
    .execute(&db.pool)
    .await
    .unwrap();
    owner
}

#[tokio::test]
async fn ac_59_br_38_erase_removes_user_profile_progress_and_everything_else_personal() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;

    store.erase(owner).await.unwrap();

    for table in [
        "users",
        "profiles",
        "attempts",
        "sessions",
        "verifications",
        "badges",
        "notifications",
        "data_exports",
    ] {
        assert_eq!(count(&db, table, owner).await, 0, "{table} still has rows");
    }
    let requests: i64 =
        sqlx::query_scalar("SELECT count(*) FROM login_requests WHERE email = 'ana@exemplo.com'")
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(requests, 0);
}

#[tokio::test]
async fn ac_60_br_38_erase_keeps_acceptances_without_user_or_ip() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;

    store.erase(owner).await.unwrap();

    let rows: Vec<(Option<Uuid>, String, String)> =
        sqlx::query_as("SELECT user_id, ip, document FROM terms_acceptances ORDER BY document")
            .fetch_all(&db.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|(user, ip, _)| user.is_none() && ip.is_empty())
    );
}

#[tokio::test]
async fn ac_59_br_38_erase_twice_is_idempotent() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;

    store.erase(owner).await.unwrap();

    assert!(store.erase(owner).await.is_ok());
}

#[tokio::test]
async fn ac_59_br_38_stored_file_keys_lists_evidence_and_exports() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;

    let mut keys = store.stored_file_keys(owner).await.unwrap();

    keys.sort();
    assert_eq!(keys, ["evidence-1", "export-1"]);
}

#[tokio::test]
async fn ac_65_br_41_last_requested_at_is_returned() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    assert_eq!(store.last_requested_at(owner).await.unwrap(), None);
    for (id, at) in [(1, NOW - Duration::days(3)), (2, NOW)] {
        store
            .insert(&NewExport {
                id: Uuid::from_u128(id),
                user_id: owner,
                file_key: format!("export-{id}"),
                requested_at: at,
                expires_at: at + Duration::days(7),
            })
            .await
            .unwrap();
    }

    assert_eq!(store.last_requested_at(owner).await.unwrap(), Some(NOW));
}

#[tokio::test]
async fn ac_66_br_41_export_find_expired_and_delete() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let old = NewExport {
        id: Uuid::from_u128(1),
        user_id: owner,
        file_key: "export-old".into(),
        requested_at: NOW - Duration::days(10),
        expires_at: NOW - Duration::days(3),
    };
    let fresh = NewExport {
        id: Uuid::from_u128(2),
        user_id: owner,
        file_key: "export-fresh".into(),
        requested_at: NOW,
        expires_at: NOW + Duration::days(7),
    };
    DataExportRepository::insert(&store, &old).await.unwrap();
    DataExportRepository::insert(&store, &fresh).await.unwrap();

    let found = DataExportRepository::find(&store, fresh.id)
        .await
        .unwrap()
        .unwrap();
    let expired = store.expired(NOW).await.unwrap();
    DataExportRepository::delete(&store, old.id).await.unwrap();

    assert_eq!(
        (found.user_id, found.file_key.as_str()),
        (owner, "export-fresh")
    );
    assert_eq!(expired, vec![(old.id, "export-old".to_string())]);
    assert!(
        DataExportRepository::find(&store, old.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn ac_63_br_41_collect_excludes_evidence_files() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;

    let bytes = store.build_document(owner, NOW).await.unwrap();

    let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let object = document.as_object().unwrap();
    for key in [
        "generated_at",
        "account",
        "profile",
        "crm_registrations",
        "residencies",
        "postgraduates",
        "badges",
        "verifications",
        "terms_acceptances",
        "attempts",
    ] {
        assert!(object.contains_key(key), "missing {key}");
    }
    assert_eq!(document["account"]["email"], "ana@exemplo.com");
    assert_eq!(document["profile"]["full_name"], "Ana Souza");
    assert_eq!(document["attempts"].as_array().unwrap().len(), 1);
    assert_eq!(document["terms_acceptances"].as_array().unwrap().len(), 3);
    let text = String::from_utf8(bytes).unwrap();
    assert!(!text.contains("evidence-1"));
    assert!(!text.contains("file_key"));
}

#[tokio::test]
async fn ac_46_br_29_consent_records_the_public_display_acceptance() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;

    store
        .record(
            owner,
            DocumentVersion::new("3").unwrap(),
            "203.0.113.9".into(),
            NOW,
        )
        .await
        .unwrap();

    let (document, version, ip): (String, String, String) =
        sqlx::query_as("SELECT document, version, ip FROM terms_acceptances WHERE user_id = $1")
            .bind(owner.0)
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(
        (document.as_str(), version.as_str(), ip.as_str()),
        ("exibicao_publica", "3", "203.0.113.9")
    );
}

#[tokio::test]
async fn ac_49_br_32_set_display_mode_persists_even_without_a_profile_row() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;

    store
        .set_display_mode(owner, DisplayMode::Publico)
        .await
        .unwrap();

    let record = store.find_by_user(owner).await.unwrap().unwrap();
    assert_eq!(record.display_mode, DisplayMode::Publico);
    store
        .set_display_mode(owner, DisplayMode::Oculto)
        .await
        .unwrap();
    assert_eq!(
        store
            .find_by_user(owner)
            .await
            .unwrap()
            .unwrap()
            .display_mode,
        DisplayMode::Oculto
    );
}

#[tokio::test]
async fn ac_47_br_30_author_record_has_name_university_situation_and_unrevoked_badges() {
    let (store, db) = store().await;
    let owner = rich_account(&db, &store).await;
    sqlx::query(
        "UPDATE profiles SET situation = 'medico', display_mode = 'publico',
            university_id = (SELECT id FROM universities WHERE name LIKE '%São Paulo')
         WHERE user_id = $1",
    )
    .bind(owner.0)
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO badges (id, user_id, type, verification_id, revoked_at)
         SELECT $2, $1, 'mestre', id, now() FROM verifications WHERE user_id = $1",
    )
    .bind(owner.0)
    .bind(Uuid::new_v4())
    .execute(&db.pool)
    .await
    .unwrap();
    let public_id: Uuid = sqlx::query_scalar("SELECT public_id FROM profiles WHERE user_id = $1")
        .bind(owner.0)
        .fetch_one(&db.pool)
        .await
        .unwrap();

    let record = store.find_by_public_id(public_id).await.unwrap().unwrap();

    assert_eq!(record.user_id, owner);
    assert_eq!(record.full_name.as_deref(), Some("Ana Souza"));
    assert_eq!(
        record.university.as_deref(),
        Some("Universidade de São Paulo")
    );
    assert_eq!(record.display_mode, DisplayMode::Publico);
    assert_eq!(record.account, AuthorAccountState::Active);
    assert_eq!(record.badges.len(), 1);
}

#[tokio::test]
async fn ac_53_br_35_author_record_of_a_deactivated_account_is_inactive_and_unknown_users_are_absent()
 {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    store
        .set_status(owner, AccountStatus::Desativada, None, None)
        .await
        .unwrap();

    let record = store.find_by_user(owner).await.unwrap().unwrap();

    assert_eq!(record.account, AuthorAccountState::Inactive);
    assert_eq!(record.display_mode, DisplayMode::Oculto);
    assert!(
        store
            .find_by_user(UserId(Uuid::new_v4()))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .find_by_public_id(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
}
