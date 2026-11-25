// `sqlx::migrate!` embute os arquivos em tempo de compilação; sem isto, uma migração nova
// não recompila o crate e os testes rodam com o esquema antigo.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
