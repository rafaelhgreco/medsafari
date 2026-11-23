use std::net::SocketAddr;

use bootstrap::{Config, build_router};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // Lê o `.env` (se existir) e o ambiente; o ambiente do processo tem precedência.
    let config = Config::from_env().expect("invalid configuration");
    let pool = adapters_postgres::connect(&config.database_url)
        .await
        .expect("failed to connect to the database");
    adapters_postgres::migrate(&pool)
        .await
        .expect("failed to apply database migrations");

    let listener = tokio::net::TcpListener::bind(config.listen_addr)
        .await
        .expect("failed to bind the listen address");

    println!("Backend rodando em http://{}", config.listen_addr);

    // `ConnectInfo` entrega o IP do cliente aos limites por IP.
    axum::serve(
        listener,
        build_router(&config, pool).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}
