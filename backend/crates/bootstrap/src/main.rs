use bootstrap::{LISTEN_ADDR, build_router};

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind(LISTEN_ADDR)
        .await
        .expect("failed to bind the listen address");

    println!("Backend rodando em http://{LISTEN_ADDR}");

    axum::serve(listener, build_router())
        .await
        .expect("server error");
}
