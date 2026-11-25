#[path = "file_storage.port.rs"]
mod file_storage_port;

pub use file_storage_port::FileStorage;

#[cfg(any(test, feature = "mocks"))]
pub use file_storage_port::MockFileStorage;
