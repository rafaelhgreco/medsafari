use application::IdGenerator;
use uuid::Uuid;

pub struct OsIdGenerator;

impl IdGenerator for OsIdGenerator {
    fn uuid(&self) -> Uuid {
        Uuid::new_v4()
    }
}
