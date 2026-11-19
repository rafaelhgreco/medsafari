//! Aplica as migrações do banco sem subir a API: `DATABASE_URL=... cargo run -p bootstrap --bin migrate`.

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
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
