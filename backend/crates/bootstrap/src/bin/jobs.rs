//! Roda uma rotina agendada e termina: `jobs <purge-evidence|execute-deletions|expire-badges|
//! warn-badges|purge-exports>`. Pensado para cron ou systemd; cada rotina é idempotente.

use std::process::ExitCode;

use bootstrap::{Config, Job, build_jobs};

fn usage() -> String {
    let names: Vec<&str> = Job::ALL.iter().map(Job::name).collect();
    format!("uso: jobs <{}>", names.join("|"))
}

#[tokio::main]
async fn main() -> ExitCode {
    let Some(job) = std::env::args().nth(1).as_deref().and_then(Job::parse) else {
        eprintln!("{}", usage());
        return ExitCode::from(2);
    };
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("configuração inválida: {error}");
            return ExitCode::FAILURE;
        }
    };
    let pool = match adapters_postgres::connect(&config.database_url).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("falha ao conectar no banco: {error}");
            return ExitCode::FAILURE;
        }
    };
    match build_jobs(&config, pool).run(job).await {
        Ok(processed) => {
            println!("{}: {processed} item(ns) tratado(s)", job.name());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: falhou: {error}", job.name());
            ExitCode::FAILURE
        }
    }
}
