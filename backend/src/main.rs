// `use` traz itens de outros módulos e crates para o escopo atual.
use std::sync::Arc; // Arc: ponteiro com contagem de referências, seguro entre threads. Permite compartilhar dados sem copiá-los.

use axum::{
    Json,           // converte o valor retornado em JSON e define o header Content-Type
    Router,         // o roteador: associa caminhos a handlers
    extract::State, // extrator: pega o estado compartilhado da aplicação
    routing::get,   // função que cria uma rota para o método HTTP GET
};
use serde::Serialize; // trait que permite converter structs em JSON

// -----------------------------------------------------------------------------
// 1) Contrato (trait): de onde vem a versão da aplicação.
// -----------------------------------------------------------------------------

// Trait = interface em Rust. Qualquer tipo que implemente `version` cumpre o contrato.
// `Send + Sync` são marker traits exigidos pelo Axum: o tipo pode ser enviado e
// compartilhado entre threads com segurança.
// `#[cfg_attr(test, mockall::automock)]` só age quando compilamos os testes (`cfg(test)`).
// Nesse caso, o mockall gera sozinho uma struct `MockVersionProvider`.
#[cfg_attr(test, mockall::automock)]
pub trait VersionProvider: Send + Sync {
    fn version(&self) -> String;
}

// Implementação real, usada em produção.
// Struct sem campos é chamada de "unit struct": não ocupa memória.
struct CargoVersion;

impl VersionProvider for CargoVersion {
    fn version(&self) -> String {
        // `env!` lê, em tempo de compilação, uma variável de ambiente definida pelo Cargo.
        // CARGO_PKG_VERSION vem do campo `version` do Cargo.toml.
        env!("CARGO_PKG_VERSION").to_string()
    }
}

// -----------------------------------------------------------------------------
// 2) Estado compartilhado da aplicação.
// -----------------------------------------------------------------------------

// O Axum clona o estado para cada requisição, por isso o `Clone`.
// Com `Arc`, o clone só incrementa um contador: o dado real é compartilhado.
// `dyn VersionProvider` significa "algum tipo que implementa o trait", resolvido em
// tempo de execução (dispatch dinâmico). É isso que permite trocar a implementação
// real pelo mock nos testes.
#[derive(Clone)]
struct AppState {
    version: Arc<dyn VersionProvider>,
}

// -----------------------------------------------------------------------------
// 3) Modelo da resposta.
// -----------------------------------------------------------------------------

// `#[derive(Serialize)]` gera automaticamente o código que transforma a struct em JSON.
// Cada campo vira uma chave com o mesmo nome.
#[derive(Serialize)]
struct Health {
    status: &'static str, // &'static str: literal de texto que existe durante todo o programa
    version: String,      // String: texto alocado no heap, dono do próprio conteúdo
}

// -----------------------------------------------------------------------------
// 4) Handler: a função que responde à requisição.
// -----------------------------------------------------------------------------

// `async fn` retorna um Future, que o runtime tokio executa quando necessário.
// Os parâmetros são "extratores": o Axum lê a assinatura e preenche cada argumento.
// `State(state)` pega o `AppState` injetado no roteador (desestruturação do wrapper).
// O retorno `Json<Health>` implementa `IntoResponse`, então vira HTTP 200 com corpo JSON.
async fn health(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        status: "ok",
        version: state.version.version(), // chama o método pelo trait object
    })
}

// -----------------------------------------------------------------------------
// 5) Construção do roteador.
// -----------------------------------------------------------------------------

// Recebe a dependência por parâmetro (injeção de dependência).
// Quem chama decide qual implementação usar: produção ou mock.
fn build_app(version: Arc<dyn VersionProvider>) -> Router {
    // Router::new() cria um roteador vazio.
    Router::new()
        // Associa o caminho "/api/health" ao método GET e ao handler `health`.
        .route("/api/health", get(health))
        // Injeta o estado: a partir daqui, qualquer handler pode pedir `State<AppState>`.
        .with_state(AppState { version })
}

// -----------------------------------------------------------------------------
// 6) Ponto de entrada.
// -----------------------------------------------------------------------------

// `#[tokio::main]` transforma o `main` async em uma função comum que cria o runtime tokio
// (o motor que executa código assíncrono) e roda o bloco dentro dele.
#[tokio::main]
async fn main() {
    // Em produção usamos a implementação real. `Arc::new` cria o ponteiro compartilhado.
    let app = build_app(Arc::new(CargoVersion));

    // Abre um socket TCP ouvindo só em localhost, porta 3000.
    // `.await` pausa esta tarefa até o bind terminar, sem bloquear a thread.
    // `.unwrap()` causa panic se falhar. Aceitável em estudo; em produção trataríamos o erro.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Backend rodando em http://127.0.0.1:3000");

    // Entrega o listener e o roteador ao Axum, que passa a aceitar conexões.
    // Essa chamada roda até o processo ser encerrado.
    axum::serve(listener, app).await.unwrap();
}

// -----------------------------------------------------------------------------
// 7) Testes.
// -----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*; // traz tudo acima para o módulo de teste (build_app, Arc, MockVersionProvider...)
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt; // necessário para ler o corpo da resposta
    use tower::ServiceExt; // traz `oneshot`: envia uma requisição direto ao roteador, sem rede

    #[tokio::test] // versão assíncrona de #[test]: cria um runtime tokio para o teste
    async fn health_retorna_200_com_status_ok_e_versao_do_mock() {
        // Arrange: prepara o mock
        let mut mock = MockVersionProvider::new();
        mock.expect_version()
            .times(1) // espera exatamente 1 chamada; o mockall verifica ao final
            .returning(|| "1.2.3".to_string()); // valor que o mock devolve

        let app = build_app(Arc::new(mock));

        // Act: monta uma requisição GET e envia ao roteador
        let request = Request::builder()
            .uri("/api/health")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();

        // Assert: status HTTP
        assert_eq!(response.status(), StatusCode::OK);

        // Assert: corpo JSON
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["version"], "1.2.3");
    }

    #[test]
    fn cargo_version_le_a_versao_do_cargo_toml() {
        assert_eq!(CargoVersion.version(), env!("CARGO_PKG_VERSION"));
    }
}
