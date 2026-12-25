use std::sync::Arc;

use crate::core::driver::DriverRegistry;
use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{DeviceSdpReport, DiscoveredDevice};

#[cfg(target_os = "windows")]
mod windows;

/// Lists paired Classic Bluetooth devices from the OS and matches them against registered drivers.
pub async fn list_paired_devices(registry: &DriverRegistry) -> Result<Vec<DiscoveredDevice>, TransportError> {
    #[cfg(target_os = "windows")]
    {
        windows::list_paired_devices(registry).await
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = registry;
        Ok(Vec::new())
    }
}

/// Opens a Classic Bluetooth RFCOMM transport matching the first available safe (non-OTA) UUID
/// from `service_uuids`.
pub async fn open_rfcomm(
    device_id: &str,
    service_uuids: &[&str],
) -> Result<Arc<dyn ByteTransport>, TransportError> {
    #[cfg(target_os = "windows")]
    {
        windows::open_rfcomm(device_id, service_uuids).await
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (device_id, service_uuids);
        Err(TransportError::Unavailable(
            "Native RFCOMM backend is currently implemented for Windows; Linux/macOS coming soon."
                .to_string(),
        ))
    }
}

/// Inspects all Classic Bluetooth RFCOMM SDP records for any paired device (used to export
/// community driver reports for unsupported headphones).
pub async fn inspect_device_sdp(device_id: &str) -> Result<DeviceSdpReport, TransportError> {
    #[cfg(target_os = "windows")]
    {
        windows::inspect_device_sdp(device_id).await
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = device_id;
        Err(TransportError::Unavailable(
            "Native SDP inspector is currently implemented for Windows.".to_string(),
        ))
    }
}
