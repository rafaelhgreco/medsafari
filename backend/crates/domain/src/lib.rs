//! Camada de domínio: entidades, objetos de valor e erros de domínio.
//! Não depende de outras camadas, de runtime assíncrono nem de frameworks.

pub mod entities;
pub mod errors;
pub mod value_objects;

pub use entities::*;
pub use errors::*;
pub use value_objects::*;
