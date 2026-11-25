mod support;

use adapters_postgres::migrate;
use support::test_db;
use uuid::Uuid;

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|db| db.code())
        .is_some_and(|code| code == "23505")
}

async fn insert_user(pool: &sqlx::PgPool, email: &str) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, email, email_verified_at, created_at) VALUES ($1, $2, now(), now())",
    )
    .bind(id)
    .bind(email)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn insert_attempt(
    pool: &sqlx::PgPool,
    attempt_id: Uuid,
    user_id: Uuid,
    question_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO attempts (attempt_id, user_id, question_id, selected_option, is_correct, answered_at, synced_at)
         VALUES ($1, $2, $3, 'C', true, now(), now())",
    )
    .bind(attempt_id)
    .bind(user_id)
    .bind(question_id)
    .execute(pool)
    .await
    .map(|_| ())
}

#[tokio::test]
async fn br_01_migrations_create_every_table() {
    let db = test_db().await;

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables
         WHERE table_schema = 'public' AND table_name <> '_sqlx_migrations' ORDER BY table_name",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();

    assert_eq!(
        tables,
        [
            "attempts",
            "badges",
            "code_attempt_log",
            "crm_registrations",
            "data_exports",
            "email_domain_requests",
            "institutional_email_challenges",
            "login_requests",
            "medical_specialties",
            "notifications",
            "pending_signups",
            "postgraduates",
            "profiles",
            "residencies",
            "sessions",
            "terms_acceptances",
            "universities",
            "university_email_domains",
            "users",
            "verifications"
        ]
    );
}

#[tokio::test]
async fn br_01_migrate_twice_does_not_fail() {
    let db = test_db().await;

    migrate(&db.pool).await.unwrap();
}

#[tokio::test]
async fn br_05_users_email_is_unique() {
    let db = test_db().await;
    insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let second = insert_user(&db.pool, "ana@exemplo.com").await;

    assert!(is_unique_violation(&second.unwrap_err()));
}

#[tokio::test]
async fn br_16_attempt_id_is_unique() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();
    let attempt_id = Uuid::new_v4();
    insert_attempt(&db.pool, attempt_id, user, "q-1")
        .await
        .unwrap();

    let second = insert_attempt(&db.pool, attempt_id, user, "q-1").await;

    assert!(is_unique_violation(&second.unwrap_err()));
}

#[tokio::test]
async fn br_19_attempts_accept_unknown_question_id() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let result = insert_attempt(&db.pool, Uuid::new_v4(), user, "questao-que-nao-existe").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_01_applied_migrations_lists_every_file_in_order() {
    let db = test_db().await;

    let applied = adapters_postgres::applied_migrations(&db.pool)
        .await
        .unwrap();

    assert_eq!(
        applied,
        [
            (1, "auth".to_string()),
            (2, "attempts".to_string()),
            (3, "account status".to_string()),
            (4, "profiles and reference".to_string()),
            (5, "reference seed".to_string()),
            (6, "verifications and badges".to_string()),
            (7, "notifications and exports".to_string()),
        ]
    );
}

#[tokio::test]
async fn br_01_connect_lazy_does_not_touch_the_network_until_used() {
    let pool = adapters_postgres::connect_lazy("postgres://u:p@127.0.0.1:1/none").unwrap();

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        sqlx::query("SELECT 1").execute(&pool),
    )
    .await
    .expect("an unreachable database must fail within 10 seconds");

    assert!(result.is_err());
}

async fn insert_acceptance(
    pool: &sqlx::PgPool,
    user: Uuid,
    document: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO terms_acceptances (user_id, document, version, accepted_at, ip)
         VALUES ($1, $2, 'v1', now(), '203.0.113.9')",
    )
    .bind(user)
    .bind(document)
    .execute(pool)
    .await
    .map(|_| ())
}

#[tokio::test]
async fn br_35_new_users_are_active_and_not_staff() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let (status, is_staff, due): (String, bool, Option<time::OffsetDateTime>) =
        sqlx::query_as("SELECT status, is_staff, deletion_due_at FROM users WHERE id = $1")
            .bind(user)
            .fetch_one(&db.pool)
            .await
            .unwrap();

    assert_eq!((status.as_str(), is_staff, due), ("ativa", false, None));
}

#[tokio::test]
async fn ac_53_br_35_schema_rejects_unknown_account_status() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let result = sqlx::query("UPDATE users SET status = 'pausada' WHERE id = $1")
        .bind(user)
        .execute(&db.pool)
        .await;

    assert_eq!(
        result
            .unwrap_err()
            .as_database_error()
            .and_then(|e| e.code())
            .as_deref(),
        Some("23514")
    );
}

#[tokio::test]
async fn ac_46_br_29_schema_accepts_public_display_document() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let result = insert_acceptance(&db.pool, user, "exibicao_publica").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_46_br_29_schema_rejects_unknown_document() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    let result = insert_acceptance(&db.pool, user, "outro").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn ac_60_br_38_schema_keeps_acceptance_when_user_is_deleted() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();
    insert_acceptance(&db.pool, user, "termos").await.unwrap();

    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();

    let orphans: i64 =
        sqlx::query_scalar("SELECT count(*) FROM terms_acceptances WHERE user_id IS NULL")
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(orphans, 1);
}

#[tokio::test]
async fn ac_01_br_01_schema_profile_defaults_to_hidden_mode_with_a_public_id() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();

    sqlx::query("INSERT INTO profiles (user_id) VALUES ($1)")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();

    let (mode, locked, public_id): (String, bool, Uuid) = sqlx::query_as(
        "SELECT display_mode, full_name_locked, public_id FROM profiles WHERE user_id = $1",
    )
    .bind(user)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!((mode.as_str(), locked), ("oculto", false));
    assert_ne!(public_id, user);
}

#[tokio::test]
async fn ac_09_br_06_schema_allows_two_crm_registrations_for_one_user_but_not_a_duplicate() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();
    let insert = |number: &'static str, uf: &'static str| {
        let pool = db.pool.clone();
        async move {
            sqlx::query("INSERT INTO crm_registrations (user_id, number, uf) VALUES ($1, $2, $3)")
                .bind(user)
                .bind(number)
                .bind(uf)
                .execute(&pool)
                .await
        }
    };

    assert!(insert("111", "SP").await.is_ok());
    assert!(insert("222", "RJ").await.is_ok());
    assert!(is_unique_violation(&insert("111", "SP").await.unwrap_err()));
}

#[tokio::test]
async fn br_06_schema_rejects_residency_ending_before_it_starts() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();
    let specialty: Uuid = sqlx::query_scalar(
        "INSERT INTO medical_specialties (name) VALUES ('Especialidade de teste') RETURNING id",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();

    let result = sqlx::query(
        "INSERT INTO residencies (user_id, specialty_id, institution, start_year, end_year, status)
         VALUES ($1, $2, 'Hospital X', 2024, 2023, 'em_curso')",
    )
    .bind(user)
    .bind(specialty)
    .execute(&db.pool)
    .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn ac_08_br_05_schema_profile_cannot_have_listed_and_foreign_university() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "ana@exemplo.com").await.unwrap();
    let university: Uuid =
        sqlx::query_scalar("INSERT INTO universities (name, uf) VALUES ('USP', 'SP') RETURNING id")
            .fetch_one(&db.pool)
            .await
            .unwrap();

    let result = sqlx::query(
        "INSERT INTO profiles (user_id, university_id, foreign_university) VALUES ($1, $2, 'Outra')",
    )
    .bind(user)
    .bind(university)
    .execute(&db.pool)
    .await;

    assert!(result.is_err());
}

async fn insert_crm_verification(
    pool: &sqlx::PgPool,
    user: Uuid,
    status: &str,
    number: &str,
    uf: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO verifications
            (id, user_id, item_type, item_id, method, status, submitted_at, crm_number, crm_uf)
         VALUES ($1, $2, 'crm', $3, 'carteira_crm', $4, now(), $5, $6)",
    )
    .bind(Uuid::new_v4())
    .bind(user)
    .bind(Uuid::new_v4())
    .bind(status)
    .bind(number)
    .bind(uf)
    .execute(pool)
    .await
    .map(|_| ())
}

#[tokio::test]
async fn ac_19_br_15_schema_rejects_a_second_verified_crm_for_the_same_number_and_uf() {
    let db = test_db().await;
    let first = insert_user(&db.pool, "a@exemplo.com").await.unwrap();
    let second = insert_user(&db.pool, "b@exemplo.com").await.unwrap();
    insert_crm_verification(&db.pool, first, "aprovado", "12345", "SP")
        .await
        .unwrap();

    let result = insert_crm_verification(&db.pool, second, "aprovado", "12345", "SP").await;

    assert!(is_unique_violation(&result.unwrap_err()));
}

#[tokio::test]
async fn ac_19_br_15_schema_allows_pending_and_other_uf_next_to_a_verified_crm() {
    let db = test_db().await;
    let first = insert_user(&db.pool, "a@exemplo.com").await.unwrap();
    let second = insert_user(&db.pool, "b@exemplo.com").await.unwrap();
    insert_crm_verification(&db.pool, first, "aprovado", "12345", "SP")
        .await
        .unwrap();

    assert!(
        insert_crm_verification(&db.pool, second, "pendente", "12345", "SP")
            .await
            .is_ok()
    );
    assert!(
        insert_crm_verification(&db.pool, second, "aprovado", "12345", "RJ")
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn br_07_schema_rejects_unknown_verification_status() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "a@exemplo.com").await.unwrap();

    let result = insert_crm_verification(&db.pool, user, "talvez", "1", "SP").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn ac_39_br_08_schema_cascades_verifications_and_badges_on_user_delete() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "a@exemplo.com").await.unwrap();
    insert_crm_verification(&db.pool, user, "aprovado", "1", "SP")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO badges (id, user_id, type, verification_id)
         SELECT gen_random_uuid(), user_id, 'medico', id FROM verifications",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO notifications (user_id, kind) VALUES ($1, 'proof_received')")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();

    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user)
        .execute(&db.pool)
        .await
        .unwrap();

    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM verifications) + (SELECT count(*) FROM badges)
              + (SELECT count(*) FROM notifications)",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn br_05_br_12_schema_seed_has_universities_with_domains_and_specialties() {
    let db = test_db().await;

    let with_domain: i64 =
        sqlx::query_scalar("SELECT count(DISTINCT university_id) FROM university_email_domains")
            .fetch_one(&db.pool)
            .await
            .unwrap();
    let specialties: i64 = sqlx::query_scalar("SELECT count(*) FROM medical_specialties")
        .fetch_one(&db.pool)
        .await
        .unwrap();

    assert!(with_domain >= 3);
    assert!(specialties >= 5);
}

#[tokio::test]
async fn ac_63_br_41_schema_stores_exports_and_unread_notifications() {
    let db = test_db().await;
    let user = insert_user(&db.pool, "a@exemplo.com").await.unwrap();
    sqlx::query(
        "INSERT INTO data_exports (id, user_id, file_key, requested_at, expires_at)
         VALUES ($1, $2, 'export-1', now(), now() + interval '7 days')",
    )
    .bind(Uuid::new_v4())
    .bind(user)
    .execute(&db.pool)
    .await
    .unwrap();

    let (kind, unread): (String, bool) = sqlx::query_as(
        "INSERT INTO notifications (user_id, kind, payload) VALUES ($1, 'export_ready', '{\"a\":\"b\"}')
         RETURNING kind, read_at IS NULL",
    )
    .bind(user)
    .fetch_one(&db.pool)
    .await
    .unwrap();

    assert_eq!((kind.as_str(), unread), ("export_ready", true));
}
