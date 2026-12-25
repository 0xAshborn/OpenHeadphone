use std::sync::Arc;
use async_trait::async_trait;
use thiserror::Error;

use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{
    DeviceCapabilities, DeviceState, DriverInfo, PacketDirection, ProtocolLogEntry,
};

#[derive(Debug, Error)]
pub enum DriverError {
    #[error("Transport error: {0}")]
    Transport(#[from] TransportError),
    #[error("Protocol error: {0}")]
    Protocol(String),
    #[error("Forbidden command blocked for safety: {0}")]
    ForbiddenCommand(String),
    #[error("Unsupported option: {0}")]
    Unsupported(String),
    #[error("Device rejected command: {0}")]
    Rejected(String),
    #[error("No active device session")]
    NotConnected,
}

/// Logger callback used by drivers to emit TX/RX frames to the Protocol Inspector UI.
pub type ProtocolLogger = Arc<dyn Fn(PacketDirection, &[u8], String) + Send + Sync>;

/// Live session with a connected headphone, created by a `HeadphoneDriver`.
#[async_trait]
pub trait HeadphoneSession: Send + Sync {
    /// Returns the latest known device state.
    async fn state(&self) -> DeviceState;

    /// Queries the device for fresh battery, firmware, noise mode, EQ, and feature states.
    async fn refresh(&self) -> Result<DeviceState, DriverError>;

    /// Switches the active noise control mode (e.g. "off", "anc_strong", "transparency").
    async fn set_noise_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError>;

    /// Switches the active connection / latency mode (e.g. "standard", "low_latency", "ldac").
    async fn set_connection_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError>;

    /// Switches the active equalizer preset.
    async fn set_eq_preset(&self, preset_id: &str) -> Result<DeviceState, DriverError>;

    /// Applies custom graphic equalizer gains (in dB, one per declared band).
    async fn set_custom_eq(&self, gains_db: Vec<f32>) -> Result<DeviceState, DriverError>;

    /// Toggles a boolean feature (e.g. "dual_device", "ldac", "dsee_extreme").
    async fn set_feature(&self, feature_id: &str, enabled: bool) -> Result<DeviceState, DriverError>;

    /// Gracefully closes the underlying transport.
    async fn disconnect(&self) -> Result<(), DriverError>;
}

/// Core trait implemented by every headphone brand/model driver in OpenHeadphone.
///
/// To add support for a new headphone model:
/// 1. Create a module under `src-tauri/src/drivers/<brand>_<model>/`.
/// 2. Implement `HeadphoneDriver` and `HeadphoneSession`.
/// 3. Register it in `src-tauri/src/drivers/mod.rs`.
#[async_trait]
pub trait HeadphoneDriver: Send + Sync {
    /// Unique stable driver identifier (e.g. "1more-sonoflow", "sony-wh1000xm4").
    fn id(&self) -> &'static str;

    /// Metadata shown in the Supported Devices catalog.
    fn info(&self) -> DriverInfo;

    /// Returns `Some(capabilities)` if this driver recognizes the given Bluetooth device name.
    fn match_device(&self, bluetooth_name: &str) -> Option<DeviceCapabilities>;

    /// Ordered list of RFCOMM Service UUIDs to try when connecting to this brand's devices
    /// (defaults to standard SPP `0x1101`).
    fn rfcomm_service_uuids(&self) -> &'static [&'static str] {
        &["00001101-0000-1000-8000-00805f9b34fb"]
    }

    /// Creates a live session over a real OS Bluetooth transport.
    async fn connect(
        &self,
        device_id: String,
        device_name: String,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Result<Box<dyn HeadphoneSession>, DriverError>;
}

/// Registry of all available headphone drivers.
pub struct DriverRegistry {
    drivers: Vec<Arc<dyn HeadphoneDriver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        Self {
            drivers: Vec::new(),
        }
    }

    pub fn register(&mut self, driver: Arc<dyn HeadphoneDriver>) {
        self.drivers.push(driver);
    }

    pub fn list_info(&self) -> Vec<DriverInfo> {
        self.drivers.iter().map(|d| d.info()).collect()
    }

    pub fn get_by_id(&self, driver_id: &str) -> Option<Arc<dyn HeadphoneDriver>> {
        self.drivers.iter().find(|d| d.id() == driver_id).cloned()
    }

    pub fn match_by_name(
        &self,
        bluetooth_name: &str,
    ) -> Option<(Arc<dyn HeadphoneDriver>, DeviceCapabilities)> {
        for driver in &self.drivers {
            if let Some(caps) = driver.match_device(bluetooth_name) {
                return Some((driver.clone(), caps));
            }
        }
        None
    }
}

/// Helper to build a timestamped `ProtocolLogEntry`.
pub fn make_log_entry(
    direction: PacketDirection,
    bytes: &[u8],
    summary: String,
) -> ProtocolLogEntry {
    ProtocolLogEntry {
        timestamp: chrono::Local::now().format("%H:%M:%S%.3f").to_string(),
        direction,
        hex: crate::core::types::format_hex(bytes),
        summary,
    }
}
