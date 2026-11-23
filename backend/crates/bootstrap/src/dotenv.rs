//! Leitura do arquivo `.env` sem alterar o ambiente do processo.
//! Variável de ambiente de verdade tem precedência sobre o arquivo.

use std::collections::HashMap;
use std::io::Read;

use crate::config::ConfigError;

/// Valores lidos do `.env`; o ambiente do processo é consultado primeiro em `get`.
#[derive(Debug, Default)]
pub struct Env {
    file: HashMap<String, String>,
}

impl Env {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Procura o `.env` no diretório atual e nos diretórios pais.
    /// Sem arquivo, devolve vazio; arquivo malformado é erro.
    pub fn load() -> Result<Self, ConfigError> {
        match dotenvy::dotenv_iter() {
            Ok(entries) => Self::collect(entries),
            Err(error) if error.not_found() => Ok(Self::empty()),
            Err(error) => Err(ConfigError::DotEnv(error.to_string())),
        }
    }

    pub fn from_reader(reader: impl Read) -> Result<Self, ConfigError> {
        Self::collect(dotenvy::from_read_iter(reader))
    }

    fn collect(
        entries: impl Iterator<Item = Result<(String, String), dotenvy::Error>>,
    ) -> Result<Self, ConfigError> {
        let mut file = HashMap::new();
        for entry in entries {
            let (key, value) = entry.map_err(|error| ConfigError::DotEnv(error.to_string()))?;
            file.insert(key, value);
        }
        Ok(Self { file })
    }

    /// Valor da variável: ambiente do processo primeiro, depois o `.env`.
    pub fn get(&self, key: &str) -> Option<String> {
        self.lookup_with(key, |name| std::env::var(name).ok())
    }

    /// Como `get`, com a fonte do ambiente do processo injetada (para testes).
    pub fn lookup_with(
        &self,
        key: &str,
        process: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        process(key).or_else(|| self.file.get(key).cloned())
    }
}

#[cfg(test)]
#[path = "__tests__/dotenv.test.rs"]
mod tests;
