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
async fn br_01_migrations_create_every_auth_table() {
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
            "code_attempt_log",
            "login_requests",
            "pending_signups",
            "sessions",
            "terms_acceptances",
            "users"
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
        [(1, "auth".to_string()), (2, "attempts".to_string())]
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
