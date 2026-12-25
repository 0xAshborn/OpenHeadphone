use std::sync::Arc;

use crate::core::driver::DriverRegistry;

pub mod onemore_sonoflow;
pub mod redmi_buds;
pub mod sony_xm4;
pub mod soundcore;

/// Registers all built-in headphone drivers.
/// Community contributors: add your driver module above and register it here!
pub fn build_registry() -> DriverRegistry {
    let mut registry = DriverRegistry::new();
    registry.register(Arc::new(onemore_sonoflow::OneMoreSonoFlowDriver));
    registry.register(Arc::new(redmi_buds::RedmiBudsDriver));
    registry.register(Arc::new(sony_xm4::SonyXm4Driver));
    registry.register(Arc::new(soundcore::SoundcoreDriver));
    registry
}
