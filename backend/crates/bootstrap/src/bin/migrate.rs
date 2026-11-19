//! Aplica as migrações do banco sem subir a API: `cargo run -p bootstrap --bin migrate`.
//! Lê `DATABASE_URL` do ambiente ou do `.env`.

use bootstrap::Env;

#[tokio::main]
async fn main() {
    let env = Env::load().expect("invalid .env file");
    let url = env
        .get("DATABASE_URL")
        .expect("DATABASE_URL must be set (environment or .env)");
    let pool = adapters_postgres::connect(&url)
        .await
        .expect("failed to connect to the database");
    adapters_postgres::migrate(&pool)
        .await
        .expect("failed to apply database migrations");

    let applied = adapters_postgres::applied_migrations(&pool)
        .await
        .expect("failed to list applied migrations");
    for (version, description) in applied {
        println!("{version:04} {description}");
    }
}
