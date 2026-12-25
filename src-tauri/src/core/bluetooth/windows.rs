use std::collections::HashSet;
use std::mem::size_of;
use std::sync::{Arc, OnceLock};
use async_trait::async_trait;
use tokio::sync::Mutex;

use windows::core::{GUID, HSTRING};
use windows::Devices::Bluetooth::Rfcomm::RfcommDeviceService;
use windows::Devices::Bluetooth::{
    BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice,
};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Storage::Streams::DataReader;
use windows::Win32::Networking::WinSock::{
    closesocket, connect, recv, send, setsockopt, socket, WSAGetLastError, WSAStartup, SOCKADDR,
    SOCKET, SOCKET_ERROR, SOCK_STREAM, SOL_SOCKET, SO_SNDTIMEO, WSADATA,
};

use crate::core::driver::DriverRegistry;
use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{DeviceSdpReport, DiscoveredDevice, SdpServiceInfo};

const AF_BTH: i32 = 32;
const BTHPROTO_RFCOMM: i32 = 3;

/// Win32 `SOCKADDR_BTH` from `<ws2bth.h>` (packed to 1-byte alignment per `pshpack1.h`).
#[repr(C, packed)]
struct SockAddrBth {
    address_family: u16,
    bt_addr: u64,
    service_class_id: GUID,
    port: u32,
}

static WSA_INIT: OnceLock<Result<(), String>> = OnceLock::new();

fn ensure_wsa() -> Result<(), TransportError> {
    let res = WSA_INIT.get_or_init(|| unsafe {
        let mut data = WSADATA::default();
        let code = WSAStartup(0x0202, &mut data);
        if code == 0 {
            Ok(())
        } else {
            Err(format!("WSAStartup failed with code {}", code))
        }
    });
    res.clone().map_err(TransportError::Unavailable)
}

/// Lists paired Classic Bluetooth devices on Windows via WinRT `DeviceInformation`.
pub async fn list_paired_devices(
    registry: &DriverRegistry,
) -> Result<Vec<DiscoveredDevice>, TransportError> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)
        .map_err(|e| TransportError::Unavailable(e.to_string()))?;

    let devices_info = DeviceInformation::FindAllAsyncAqsFilter(&selector)
        .map_err(|e| TransportError::Unavailable(e.to_string()))?
        .get()
        .map_err(|e| TransportError::Unavailable(e.to_string()))?;

    let mut results = Vec::new();
    let count = devices_info.Size().unwrap_or(0);

    for i in 0..count {
        if let Ok(info) = devices_info.GetAt(i) {
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            let name = info.Name().map(|s| s.to_string()).unwrap_or_default();
            if name.is_empty() {
                continue;
            }

            let os_connected = BluetoothDevice::FromIdAsync(&HSTRING::from(&id))
                .ok()
                .and_then(|op| op.get().ok())
                .and_then(|dev| dev.ConnectionStatus().ok())
                .map(|status| status == BluetoothConnectionStatus::Connected)
                .unwrap_or(false);

            let matched = registry.match_by_name(&name);
            let (driver_id, model_name, brand) = match matched {
                Some((driver, caps)) => (
                    Some(driver.id().to_string()),
                    Some(caps.model_name),
                    Some(caps.brand),
                ),
                None => (None, None, None),
            };

            results.push(DiscoveredDevice {
                id,
                name,
                driver_id,
                model_name,
                brand,
                os_connected,
            });
        }
    }

    Ok(results)
}

fn parse_guid(uuid_str: &str) -> Result<GUID, TransportError> {
    let clean = uuid_str.replace('-', "");
    if clean.len() != 32 {
        return Err(TransportError::ServiceNotFound(format!(
            "Invalid UUID: {}",
            uuid_str
        )));
    }
    let d1 = u32::from_str_radix(&clean[0..8], 16)
        .map_err(|_| TransportError::ServiceNotFound(uuid_str.to_string()))?;
    let d2 = u16::from_str_radix(&clean[8..12], 16)
        .map_err(|_| TransportError::ServiceNotFound(uuid_str.to_string()))?;
    let d3 = u16::from_str_radix(&clean[12..16], 16)
        .map_err(|_| TransportError::ServiceNotFound(uuid_str.to_string()))?;
    let mut d4 = [0u8; 8];
    for i in 0..8 {
        d4[i] = u8::from_str_radix(&clean[16 + i * 2..18 + i * 2], 16)
            .map_err(|_| TransportError::ServiceNotFound(uuid_str.to_string()))?;
    }
    Ok(GUID::from_values(d1, d2, d3, d4))
}

fn read_sdp_attr_bytes(service: &RfcommDeviceService, attr_id: u32) -> Option<Vec<u8>> {
    let raw_attrs = service.GetSdpRawAttributesAsync().ok()?.get().ok()?;
    let buf = raw_attrs.Lookup(attr_id).ok()?;
    let reader = DataReader::FromBuffer(&buf).ok()?;
    let len = reader.UnconsumedBufferLength().unwrap_or(0) as usize;
    if len == 0 {
        return None;
    }
    let mut bytes = vec![0u8; len];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}

/// Extracts the SDP ServiceName attribute (0x0100) if present.
fn sdp_service_name(service: &RfcommDeviceService) -> Option<String> {
    let bytes = read_sdp_attr_bytes(service, 0x0100)?;
    let printable: String = bytes
        .into_iter()
        .filter(|b| b.is_ascii_graphic() || *b == b' ')
        .map(|b| b as char)
        .collect();
    let trimmed = printable.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Extracts the RFCOMM channel number (1..=30) from SDP ProtocolDescriptorList (attribute 0x0004).
/// Looks for UUID16 `0x0003` (RFCOMM: `19 00 03`) followed by uint8 (`08 <channel>`).
fn sdp_rfcomm_channel(service: &RfcommDeviceService) -> Option<u32> {
    let bytes = read_sdp_attr_bytes(service, 0x0004)?;
    for w in bytes.windows(5) {
        if w[0] == 0x19 && w[1] == 0x00 && w[2] == 0x03 && w[3] == 0x08 {
            let ch = w[4] as u32;
            if (1..=30).contains(&ch) {
                return Some(ch);
            }
        }
    }
    None
}

/// Checks if an RFCOMM service record belongs to an OTA / firmware-update channel.
/// 1MORE SonoFlow exposes both a normal Serial Port service and an "OTA1" service on 0x1101;
/// we must NEVER open the OTA channel.
fn is_ota_service(service: &RfcommDeviceService, sdp_name: &Option<String>) -> bool {
    if let Ok(name) = service.ConnectionServiceName() {
        if name.to_string().to_uppercase().contains("OTA") {
            return true;
        }
    }
    if let Some(name) = sdp_name {
        if name.to_uppercase().contains("OTA") {
            return true;
        }
    }
    false
}

fn format_bt_addr(addr: u64) -> String {
    (0..6)
        .rev()
        .map(|i| format!("{:02X}", (addr >> (i * 8)) & 0xFF))
        .collect::<Vec<_>>()
        .join(":")
}

/// Connects to an explicit RFCOMM channel. Channel 0 (let Windows resolve by UUID) is never used:
/// on the 1MORE SonoFlow a UUID lookup for 0x1101 can resolve to the OTA firmware-update service.
fn connect_winsock_rfcomm(bt_addr: u64, channel: u32) -> Result<SOCKET, String> {
    if !(1..=30).contains(&channel) {
        return Err(format!("refusing invalid RFCOMM channel {}", channel));
    }
    unsafe {
        let sock = socket(AF_BTH, SOCK_STREAM, BTHPROTO_RFCOMM)
            .map_err(|e| format!("socket() failed: {}", e))?;

        let addr = SockAddrBth {
            address_family: AF_BTH as u16,
            bt_addr,
            service_class_id: GUID::zeroed(),
            port: channel,
        };

        let rc = connect(
            sock,
            &addr as *const SockAddrBth as *const SOCKADDR,
            size_of::<SockAddrBth>() as i32,
        );
        if rc == SOCKET_ERROR {
            let err = WSAGetLastError().0;
            closesocket(sock);
            return Err(format!("connect(ch={}) failed: WSA {}", channel, err));
        }

        // Default send timeout (3s).
        let snd_timeout_ms: u32 = 3000;
        let _ = setsockopt(
            sock,
            SOL_SOCKET,
            SO_SNDTIMEO,
            Some(&snd_timeout_ms.to_ne_bytes()),
        );

        Ok(sock)
    }
}

/// Opens a native Win32 Winsock2 `AF_BTH` RFCOMM socket to the given device and first matching UUID.
/// Uses WinRT SDP discovery first to identify safe (non-OTA) RFCOMM channels.
pub async fn open_rfcomm(
    device_id: &str,
    service_uuids: &[&str],
) -> Result<Arc<dyn ByteTransport>, TransportError> {
    ensure_wsa()?;
    let device_id = device_id.to_string();
    let parsed_uuids: Vec<(String, GUID)> = service_uuids
        .iter()
        .map(|s| parse_guid(s).map(|g| ((*s).to_string(), g)))
        .collect::<Result<Vec<_>, _>>()?;

    let (sock, description) = tokio::task::spawn_blocking(move || -> Result<(SOCKET, String), TransportError> {
        let bt_device = BluetoothDevice::FromIdAsync(&HSTRING::from(&device_id))
            .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?
            .get()
            .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?;

        let bt_addr = bt_device
            .BluetoothAddress()
            .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?;

        // Enumerate ALL RFCOMM service records (uncached) so OTA channels can be excluded even when
        // they are listed under a different service class.
        let services_result = bt_device
            .GetRfcommServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)
            .and_then(|op| op.get())
            .or_else(|_| bt_device.GetRfcommServicesAsync().and_then(|op| op.get()))
            .map_err(|e| TransportError::ServiceNotFound(e.to_string()))?;

        let services = services_result
            .Services()
            .map_err(|e| TransportError::ServiceNotFound(e.to_string()))?;

        let count = services.Size().unwrap_or(0);
        let mut inventory = Vec::new();
        let mut ota_channels: HashSet<u32> = HashSet::new();
        let mut discovered: Vec<(Option<GUID>, Option<u32>, String)> = Vec::new();

        for i in 0..count {
            let Ok(svc) = services.GetAt(i) else {
                continue;
            };
            let uuid = svc.ServiceId().and_then(|id| id.Uuid()).ok();
            let name = sdp_service_name(&svc);
            let ch = sdp_rfcomm_channel(&svc);
            let ota = is_ota_service(&svc, &name);

            inventory.push(format!(
                "{}{} ch={} uuid={}",
                if ota { "[OTA] " } else { "" },
                name.clone().unwrap_or_else(|| "?".to_string()),
                ch.map(|c| c.to_string()).unwrap_or_else(|| "?".to_string()),
                uuid.map(|u| format!("{:?}", u)).unwrap_or_else(|| "?".to_string()),
            ));

            if ota {
                if let Some(c) = ch {
                    ota_channels.insert(c);
                }
            } else {
                discovered.push((uuid, ch, name.unwrap_or_else(|| "?".to_string())));
            }
            let _ = svc.Close();
        }

        // Preserve driver UUID priority order when picking candidate channels.
        let mut candidates: Vec<(u32, String)> = Vec::new();
        for (_, target_guid) in &parsed_uuids {
            for (svc_uuid, ch, name) in &discovered {
                if svc_uuid == &Some(*target_guid) {
                    if let Some(c) = ch {
                        if !ota_channels.contains(c) && !candidates.iter().any(|(existing, _)| existing == c) {
                            candidates.push((*c, name.clone()));
                        }
                    }
                }
            }
        }
        let inventory = inventory.join(" | ");

        if candidates.is_empty() {
            let wanted: Vec<&str> = parsed_uuids.iter().map(|(s, _)| s.as_str()).collect();
            return Err(TransportError::ServiceNotFound(format!(
                "No safe (non-OTA) RFCOMM channel matched [{}] (SDP: {})",
                wanted.join(", "),
                inventory
            )));
        }

        let mut errors = Vec::new();
        for (ch, name) in candidates {
            match connect_winsock_rfcomm(bt_addr, ch) {
                Ok(s) => {
                    return Ok((
                        s,
                        format!(
                            "Opened RFCOMM channel {} ({}) on {} | SDP: {}",
                            ch,
                            name,
                            format_bt_addr(bt_addr),
                            inventory
                        ),
                    ))
                }
                Err(e) => errors.push(format!("ch={} -> {}", ch, e)),
            }
        }

        Err(TransportError::ConnectionFailed(format!(
            "Winsock RFCOMM failed ({}) | SDP: {}",
            errors.join(" | "),
            inventory
        )))
    })
    .await
    .map_err(|e| TransportError::ConnectionFailed(e.to_string()))??;

    Ok(Arc::new(WinsockRfcommTransport::start(sock, description)))
}

/// Enumerates all RFCOMM SDP services on a paired device for community driver reports.
pub async fn inspect_device_sdp(device_id: &str) -> Result<DeviceSdpReport, TransportError> {
    let device_id = device_id.to_string();
    tokio::task::spawn_blocking(move || -> Result<DeviceSdpReport, TransportError> {
        let bt_device = BluetoothDevice::FromIdAsync(&HSTRING::from(&device_id))
            .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?
            .get()
            .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?;

        let name = bt_device
            .Name()
            .map(|s| s.to_string())
            .unwrap_or_else(|_| "Unknown".to_string());
        let bt_addr = bt_device.BluetoothAddress().unwrap_or(0);
        let os_connected = bt_device
            .ConnectionStatus()
            .map(|s| s == BluetoothConnectionStatus::Connected)
            .unwrap_or(false);

        let services_result = bt_device
            .GetRfcommServicesWithCacheModeAsync(BluetoothCacheMode::Uncached)
            .and_then(|op| op.get())
            .or_else(|_| bt_device.GetRfcommServicesAsync().and_then(|op| op.get()))
            .map_err(|e| TransportError::ServiceNotFound(e.to_string()))?;

        let raw_services = services_result
            .Services()
            .map_err(|e| TransportError::ServiceNotFound(e.to_string()))?;

        let mut services = Vec::new();
        let count = raw_services.Size().unwrap_or(0);
        for i in 0..count {
            let Ok(svc) = raw_services.GetAt(i) else {
                continue;
            };
            let uuid = svc
                .ServiceId()
                .and_then(|id| id.Uuid())
                .map(|u| format!("{:?}", u))
                .unwrap_or_else(|_| "unknown".to_string());
            let service_name = sdp_service_name(&svc);
            let rfcomm_channel = sdp_rfcomm_channel(&svc);
            let is_ota = is_ota_service(&svc, &service_name);
            let _ = svc.Close();

            services.push(SdpServiceInfo {
                uuid,
                service_name,
                rfcomm_channel,
                is_ota,
            });
        }

        Ok(DeviceSdpReport {
            device_id,
            bluetooth_name: name,
            bluetooth_address: format_bt_addr(bt_addr),
            os_connected,
            services,
        })
    })
    .await
    .map_err(|e| TransportError::ConnectionFailed(e.to_string()))?
}

type RxItem = Result<Vec<u8>, TransportError>;

/// Winsock RFCOMM link with a dedicated blocking reader thread.
///
/// No `SO_RCVTIMEO` is used: Microsoft documents that after a timed-out `recv` the socket state is
/// indeterminate. Timeouts are applied to the channel instead, so late bytes are never lost.
struct WinsockRfcommTransport {
    sock: Mutex<Option<SOCKET>>,
    rx: Mutex<tokio::sync::mpsc::UnboundedReceiver<RxItem>>,
    description: String,
}

impl WinsockRfcommTransport {
    fn start(sock: SOCKET, description: String) -> Self {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<RxItem>();
        let raw = sock.0;
        std::thread::spawn(move || {
            let sock = SOCKET(raw);
            let mut buf = [0u8; 1024];
            loop {
                let n = unsafe { recv(sock, &mut buf, Default::default()) };
                let item = if n > 0 {
                    Ok(buf[..n as usize].to_vec())
                } else if n == 0 {
                    Err(TransportError::Closed)
                } else {
                    Err(TransportError::ReadFailed(format!(
                        "recv() failed: WSA {}",
                        unsafe { WSAGetLastError().0 }
                    )))
                };
                let stop = item.is_err();
                if tx.send(item).is_err() || stop {
                    break;
                }
            }
        });
        Self {
            sock: Mutex::new(Some(sock)),
            rx: Mutex::new(rx),
            description,
        }
    }
}

impl Drop for WinsockRfcommTransport {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.sock.try_lock() {
            if let Some(s) = guard.take() {
                unsafe {
                    closesocket(s);
                }
            }
        }
    }
}

#[async_trait]
impl ByteTransport for WinsockRfcommTransport {
    async fn send(&self, bytes: &[u8]) -> Result<(), TransportError> {
        let sock = {
            let guard = self.sock.lock().await;
            guard.ok_or(TransportError::Closed)?
        };
        let data = bytes.to_vec();
        tokio::task::spawn_blocking(move || unsafe {
            let mut sent = 0usize;
            while sent < data.len() {
                let n = send(sock, &data[sent..], Default::default());
                if n == SOCKET_ERROR || n <= 0 {
                    return Err(TransportError::WriteFailed(format!(
                        "send() failed: WSA {}",
                        WSAGetLastError().0
                    )));
                }
                sent += n as usize;
            }
            Ok(())
        })
        .await
        .map_err(|e| TransportError::WriteFailed(e.to_string()))?
    }

    async fn recv(&self, timeout_ms: u64) -> Result<Vec<u8>, TransportError> {
        let mut rx = self.rx.lock().await;
        match tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), rx.recv()).await {
            Ok(Some(item)) => item,
            Ok(None) => Err(TransportError::Closed),
            Err(_) => Err(TransportError::ReadFailed(
                "Timeout waiting for device reply".to_string(),
            )),
        }
    }

    async fn close(&self) -> Result<(), TransportError> {
        let mut guard = self.sock.lock().await;
        if let Some(s) = guard.take() {
            unsafe {
                closesocket(s);
            }
        }
        Ok(())
    }

    fn describe(&self) -> String {
        self.description.clone()
    }
}
