use std::path::PathBuf;

use application::modules::verification::FileStorage;
use application::shared::PortError;
use async_trait::async_trait;
use tokio::io::AsyncWriteExt;

const MAX_KEY_LEN: usize = 128;

/// Armazenamento privado em disco: pasta só do dono (0700), arquivos só do dono (0600) e
/// chaves opacas geradas pelo servidor, nunca um caminho vindo do cliente.
pub struct LocalFileStorage {
    root: PathBuf,
}

impl LocalFileStorage {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Só letras, dígitos, `-` e `_`: sem `/`, `.` nem espaço, então a chave nunca sai da pasta.
    fn path_for(&self, key: &str) -> Result<PathBuf, PortError> {
        let valid = !key.is_empty()
            && key.len() <= MAX_KEY_LEN
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if valid {
            Ok(self.root.join(key))
        } else {
            Err(PortError::Infra("invalid storage key".to_string()))
        }
    }
}

fn io(error: std::io::Error) -> PortError {
    PortError::Infra(format!("storage failure: {error}"))
}

#[async_trait]
impl FileStorage for LocalFileStorage {
    async fn put(
        &self,
        key: String,
        bytes: Vec<u8>,
        _content_type: String,
    ) -> Result<(), PortError> {
        let path = self.path_for(&key)?;
        tokio::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.root)
            .await
            .map_err(io)?;
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .await
            .map_err(io)?;
        file.write_all(&bytes).await.map_err(io)?;
        file.flush().await.map_err(io)
    }

    async fn get(&self, key: String) -> Result<Option<Vec<u8>>, PortError> {
        let path = self.path_for(&key)?;
        match tokio::fs::read(path).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io(error)),
        }
    }

    async fn delete(&self, key: String) -> Result<(), PortError> {
        let path = self.path_for(&key)?;
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io(error)),
        }
    }
}
