use async_trait::async_trait;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("Bluetooth is unavailable on this platform or disabled: {0}")]
    Unavailable(String),
    #[error("No compatible Bluetooth service found on device: {0}")]
    ServiceNotFound(String),
    #[error("Refused to open unsafe channel (OTA / firmware update): {0}")]
    UnsafeChannel(String),
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Write failed: {0}")]
    WriteFailed(String),
    #[error("Read failed or timed out: {0}")]
    ReadFailed(String),
    #[error("Transport is closed")]
    Closed,
}

/// Platform-agnostic bidirectional byte stream to a headphone device.
///
/// Implementations:
/// - Windows: WinRT `RfcommDeviceService` + `StreamSocket` (Classic BT SPP)
/// - Linux (planned): BlueZ RFCOMM socket / `bluer`
/// - macOS (planned): IOBluetooth RFCOMM channel
/// - Simulator: In-memory mock responder for development and demos
#[async_trait]
pub trait ByteTransport: Send + Sync {
    async fn send(&self, bytes: &[u8]) -> Result<(), TransportError>;
    async fn recv(&self, timeout_ms: u64) -> Result<Vec<u8>, TransportError>;
    async fn close(&self) -> Result<(), TransportError>;

    /// Human-readable description of the opened link (channel, address, SDP inventory) for diagnostics.
    fn describe(&self) -> String {
        String::new()
    }
}
