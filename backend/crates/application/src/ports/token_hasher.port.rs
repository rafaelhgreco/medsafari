#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait TokenHasher: Send + Sync {
    fn hash(&self, value: &str) -> String;
    /// Comparação em tempo constante entre um valor e um hash guardado.
    fn matches(&self, value: &str, hash: &str) -> bool;
}
