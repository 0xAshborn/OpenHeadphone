use serde::{Deserialize, Serialize};

/// Transport mechanism used by a headphone driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    /// Bluetooth Classic RFCOMM / Serial Port Profile (SPP).
    Rfcomm,
    /// Bluetooth Low Energy GATT.
    BleGatt,
}

/// Discovered paired Bluetooth device (or simulated device).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDevice {
    /// OS-specific device identifier (e.g. WinRT DeviceId or Bluetooth MAC address).
    pub id: String,
    /// Human-readable Bluetooth name (e.g. "1MORE SonoFlow").
    pub name: String,
    /// Matched driver ID if supported by OpenHeadphone.
    pub driver_id: Option<String>,
    /// Friendly model name reported by the matched driver.
    pub model_name: Option<String>,
    /// Brand name reported by the matched driver.
    pub brand: Option<String>,
    /// Whether the OS currently considers the device connected.
    pub os_connected: bool,
}

/// Noise control mode descriptor declared by a driver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoiseModeOption {
    /// Stable mode key (e.g. "off", "anc_strong", "transparency").
    pub id: String,
    /// Display label in the UI.
    pub label: String,
    /// Optional short description.
    pub description: Option<String>,
}

/// Connection / latency / codec mode descriptor declared by a driver
/// (e.g. Stable Connection, Gaming Low Latency, LDAC Sound Quality).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionModeOption {
    /// Stable mode key (e.g. "standard", "low_latency", "ldac").
    pub id: String,
    /// Display label in the UI.
    pub label: String,
    /// Optional short description.
    pub description: Option<String>,
}

/// Single frequency band in a custom graphic equalizer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqBandSpec {
    /// Center frequency in Hz (e.g. 100, 1232, 14500).
    pub hz: u16,
    /// Short display label (e.g. "100 Hz", "1.2k", "14.5k").
    pub label: String,
}

/// Custom multi-band equalizer configuration declared by a driver.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEqConfig {
    pub bands: Vec<EqBandSpec>,
    pub min_db: f32,
    pub max_db: f32,
    pub step_db: f32,
    /// Preset ID that activates custom EQ on the device (e.g. "12" for 1MORE 0x0C).
    pub custom_preset_id: Option<String>,
}

/// Equalizer preset descriptor declared by a driver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqPresetOption {
    /// Stable preset key or numeric ID string (e.g. "0", "studio").
    pub id: String,
    /// Display label in the UI.
    pub label: String,
}

/// Boolean feature toggle descriptor declared by a driver (e.g. Dual Device, LDAC, DSEE).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureToggleOption {
    /// Stable feature key (e.g. "dual_device", "ldac", "dsee_extreme").
    pub id: String,
    /// Display label in the UI.
    pub label: String,
    /// Helpful explanation shown below the toggle.
    pub description: String,
    /// Whether toggling this feature causes the headphones to reboot/reconnect.
    pub triggers_reboot: bool,
}

/// Capabilities declared by a headphone driver.
/// The UI renders controls dynamically based on this struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCapabilities {
    pub driver_id: String,
    pub brand: String,
    pub model_name: String,
    pub transport: TransportKind,
    pub verified: bool,
    pub supports_battery: bool,
    pub supports_firmware_version: bool,
    pub noise_modes: Vec<NoiseModeOption>,
    pub connection_modes: Vec<ConnectionModeOption>,
    pub eq_presets: Vec<EqPresetOption>,
    pub custom_eq: Option<CustomEqConfig>,
    pub features: Vec<FeatureToggleOption>,
}

/// Battery telemetry (supports both over-ear headphones and TWS earbuds).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryState {
    /// Main battery percentage (0-100) for over-ear headphones, or left earbud.
    pub primary_percent: Option<u8>,
    /// Right earbud percentage (if TWS).
    pub right_percent: Option<u8>,
    /// Charging case percentage (if TWS).
    pub case_percent: Option<u8>,
}

/// Current live state of a connected headphone session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceState {
    pub device_id: String,
    pub device_name: String,
    pub connected: bool,
    pub capabilities: DeviceCapabilities,
    pub battery: BatteryState,
    pub firmware_version: Option<String>,
    pub active_noise_mode: Option<String>,
    pub active_connection_mode: Option<String>,
    pub active_eq_preset: Option<String>,
    /// Current custom EQ gain (in dB) for each band in `capabilities.custom_eq`.
    pub custom_eq_gains_db: Vec<f32>,
    /// Map of feature_id -> enabled boolean.
    pub feature_states: std::collections::HashMap<String, bool>,
}

/// Direction of a logged protocol packet.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PacketDirection {
    Tx,
    Rx,
    Info,
}

/// Protocol inspector log entry for debugging and reverse engineering.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolLogEntry {
    pub timestamp: String,
    pub direction: PacketDirection,
    pub hex: String,
    pub summary: String,
}

/// Summary metadata of a registered driver for the "Supported Devices" drawer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverInfo {
    pub id: String,
    pub brand: String,
    pub models: Vec<String>,
    pub transport: TransportKind,
    pub verified: bool,
    pub notes: String,
}

/// Single Bluetooth RFCOMM SDP service record for community device reporting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SdpServiceInfo {
    pub uuid: String,
    pub service_name: Option<String>,
    pub rfcomm_channel: Option<u32>,
    pub is_ota: bool,
}

/// Diagnostic SDP report exported for unsupported headphones to help build new drivers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSdpReport {
    pub device_id: String,
    pub bluetooth_name: String,
    pub bluetooth_address: String,
    pub os_connected: bool,
    pub services: Vec<SdpServiceInfo>,
}

/// Formats bytes as uppercase space-separated hex, e.g. `11 01 00 4E`.
pub fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}
