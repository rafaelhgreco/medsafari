//! Camada de domínio: entidades, objetos de valor e erros de domínio.
//! Não depende de outras camadas, de runtime assíncrono nem de frameworks.

pub mod entities;
pub mod errors;
pub mod modules;
pub mod value_objects;

pub use entities::*;
// Temporary: removed when the callers import from `modules::<module>`.
pub use errors::*;
pub use modules::health::*;
pub use value_objects::*;
