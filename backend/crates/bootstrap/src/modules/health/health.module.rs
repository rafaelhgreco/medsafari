use std::sync::Arc;

use application::modules::health::GetHealth;

use crate::modules::health::providers::CargoVersion;

/// Fiação do módulo `health`: o caso de uso com a versão lida do Cargo.
pub(crate) fn health_use_case() -> Arc<GetHealth> {
    Arc::new(GetHealth::new(Arc::new(CargoVersion)))
}
