mod errors;
mod ports;

pub use errors::PortError;
pub use ports::Clock;
#[cfg(any(test, feature = "mocks"))]
pub use ports::MockClock;
