#[path = "clock.port.rs"]
mod clock_port;

pub use clock_port::Clock;
#[cfg(any(test, feature = "mocks"))]
pub use clock_port::MockClock;
