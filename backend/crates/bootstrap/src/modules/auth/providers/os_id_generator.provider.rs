use application::modules::auth::IdGenerator;
use uuid::Uuid;

pub struct OsIdGenerator;

impl IdGenerator for OsIdGenerator {
    fn uuid(&self) -> Uuid {
        Uuid::new_v4()
    }
}

#[cfg(test)]
#[path = "__tests__/os_id_generator.provider.test.rs"]
mod tests;
