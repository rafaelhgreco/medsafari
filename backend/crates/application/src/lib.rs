//! Casos de uso e portas. Depende apenas do domínio.

pub mod modules;
pub mod ports;
pub mod repositories;
pub mod shared;
pub mod usecases;

mod settings;

// Temporary: removed when the callers import from `modules::<module>` and `shared`.
pub use modules::health::*;
pub use modules::progress::*;
pub use ports::*;
pub use repositories::*;
pub use settings::AuthSettings;
pub use shared::*;
pub use usecases::*;
