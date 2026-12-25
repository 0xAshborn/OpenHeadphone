pub mod core;
pub mod drivers;
pub mod tray;

use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tokio::sync::Mutex;

use crate::core::bluetooth;
use crate::core::driver::{
    make_log_entry, DriverError, DriverRegistry, HeadphoneSession, ProtocolLogger,
};
use crate::core::transport::TransportError;
use crate::core::types::{
    DeviceSdpReport, DeviceState, DiscoveredDevice, DriverInfo, PacketDirection, ProtocolLogEntry,
};

#[derive(Clone)]
struct ActiveTarget {
    device_id: String,
    device_name: String,
    driver_id: String,
}

pub struct AppState {
    registry: DriverRegistry,
    session: Mutex<Option<Box<dyn HeadphoneSession>>>,
    active_target: Mutex<Option<ActiveTarget>>,
    logs: Arc<Mutex<Vec<ProtocolLogEntry>>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            registry: drivers::build_registry(),
            session: Mutex::new(None),
            active_target: Mutex::new(None),
            logs: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn make_logger(&self, app: AppHandle) -> ProtocolLogger {
        let logs = self.logs.clone();
        #[cfg(debug_assertions)]
        let log_path = std::env::temp_dir().join("openheadphone-protocol.log");
        Arc::new(move |dir: PacketDirection, bytes: &[u8], summary: String| {
            let entry = make_log_entry(dir, bytes, summary);
            #[cfg(debug_assertions)]
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)
            {
                use std::io::Write;
                let _ = writeln!(
                    f,
                    "{} {:?} {} | {}",
                    entry.timestamp, entry.direction, entry.summary, entry.hex
                );
            }
            let _ = app.emit("protocol-log", &entry);
            let logs_clone = logs.clone();
            tauri::async_runtime::spawn(async move {
                let mut guard = logs_clone.lock().await;
                guard.push(entry);
                if guard.len() > 250 {
                    let excess = guard.len() - 250;
                    guard.drain(..excess);
                }
            });
        })
    }

    async fn open_session(
        &self,
        target: &ActiveTarget,
        app: &AppHandle,
    ) -> Result<Box<dyn HeadphoneSession>, String> {
        let driver = self
            .registry
            .get_by_id(&target.driver_id)
            .ok_or_else(|| format!("Unknown driver: {}", target.driver_id))?;

        let logger = self.make_logger(app.clone());

        // Open the channel, give the device a moment, handshake + first read,
        // and retry a few times with growing back-off if the device stays silent.
        const ATTEMPTS: u64 = 3;
        let mut last_err = String::new();

        for attempt in 1..=ATTEMPTS {
            match bluetooth::open_rfcomm(&target.device_id, driver.rfcomm_service_uuids()).await {
                Ok(transport) => {
                    logger(
                        PacketDirection::Info,
                        &[],
                        format!("Attempt {}/{}: {}", attempt, ATTEMPTS, transport.describe()),
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                    match driver
                        .connect(
                            target.device_id.clone(),
                            target.device_name.clone(),
                            transport.clone(),
                            logger.clone(),
                        )
                        .await
                    {
                        Ok(s) => return Ok(s),
                        Err(e) => {
                            let _ = transport.close().await;
                            last_err = e.to_string();
                        }
                    }
                }
                Err(e) => last_err = e.to_string(),
            }

            logger(
                PacketDirection::Info,
                &[],
                format!("Attempt {}/{} failed: {}", attempt, ATTEMPTS, last_err),
            );
            if attempt < ATTEMPTS {
                tokio::time::sleep(std::time::Duration::from_secs(2 * attempt)).await;
            }
        }

        let hint = if last_err.contains("10060") || last_err.contains("Timeout") {
            " The headphones accepted the connection but never replied. Only one host can hold the control channel: close the companion app on your phone (or turn off the phone's Bluetooth) and try again."
        } else {
            ""
        };
        Err(format!("{}{}", last_err, hint))
    }

    /// Re-establishes the RFCOMM session when the underlying socket dropped (e.g. WSA 10053/10054
    /// after LDAC/Dual-Device reboot or idle link timeout).
    async fn reconnect_active(&self, app: &AppHandle) -> Result<(), String> {
        let target = {
            let guard = self.active_target.lock().await;
            guard
                .clone()
                .ok_or_else(|| "No active device session".to_string())?
        };

        let logger = self.make_logger(app.clone());
        logger(
            PacketDirection::Info,
            &[],
            format!(
                "RFCOMM link dropped — reconnecting automatically to {}...",
                target.device_name
            ),
        );

        {
            let mut guard = self.session.lock().await;
            if let Some(existing) = guard.take() {
                let _ = existing.disconnect().await;
            }
        }

        let new_session = self.open_session(&target, app).await?;
        let mut guard = self.session.lock().await;
        *guard = Some(new_session);
        Ok(())
    }
}

fn is_connection_dropped(err: &DriverError) -> bool {
    match err {
        DriverError::Transport(TransportError::Closed) => true,
        DriverError::Transport(TransportError::WriteFailed(msg))
        | DriverError::Transport(TransportError::ReadFailed(msg)) => {
            msg.contains("10053")
                || msg.contains("10054")
                || msg.contains("10058")
                || msg.contains("closed")
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Shared internal operations (invoked by both Tauri commands and System Tray)
// ---------------------------------------------------------------------------

pub(crate) async fn disconnect_active_internal(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    {
        let mut target_guard = state.active_target.lock().await;
        *target_guard = None;
    }
    let mut guard = state.session.lock().await;
    if let Some(session) = guard.take() {
        let _ = session.disconnect().await;
    }
    drop(guard);
    tray::sync_tray_and_emit(app, None);
    Ok(())
}

pub(crate) async fn refresh_active_internal(app: &AppHandle) -> Result<DeviceState, String> {
    let state = app.state::<AppState>();
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.refresh().await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session.state().await
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(app, Some(&updated));
    Ok(updated)
}

pub(crate) async fn set_noise_mode_internal(
    app: &AppHandle,
    mode_id: String,
) -> Result<DeviceState, String> {
    let state = app.state::<AppState>();
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.set_noise_mode(&mode_id).await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session
                .set_noise_mode(&mode_id)
                .await
                .map_err(|err| err.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(app, Some(&updated));
    Ok(updated)
}

pub(crate) async fn set_connection_mode_internal(
    app: &AppHandle,
    mode_id: String,
) -> Result<DeviceState, String> {
    let state = app.state::<AppState>();
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.set_connection_mode(&mode_id).await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session
                .set_connection_mode(&mode_id)
                .await
                .map_err(|err| err.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(app, Some(&updated));
    Ok(updated)
}

pub(crate) async fn set_feature_internal(
    app: &AppHandle,
    feature_id: String,
    enabled: bool,
) -> Result<DeviceState, String> {
    let state = app.state::<AppState>();
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.set_feature(&feature_id, enabled).await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session
                .set_feature(&feature_id, enabled)
                .await
                .map_err(|err| err.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(app, Some(&updated));
    Ok(updated)
}

// ---------------------------------------------------------------------------
// Tauri IPC commands
// ---------------------------------------------------------------------------

#[tauri::command]
async fn list_drivers(state: State<'_, AppState>) -> Result<Vec<DriverInfo>, String> {
    Ok(state.registry.list_info())
}

#[tauri::command]
async fn scan_devices(state: State<'_, AppState>) -> Result<Vec<DiscoveredDevice>, String> {
    bluetooth::list_paired_devices(&state.registry)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn inspect_device(device_id: String) -> Result<DeviceSdpReport, String> {
    bluetooth::inspect_device_sdp(&device_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn connect_device(
    device_id: String,
    device_name: String,
    driver_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeviceState, String> {
    {
        let mut guard = state.session.lock().await;
        if let Some(existing) = guard.take() {
            let _ = existing.disconnect().await;
        }
    }

    let target = ActiveTarget {
        device_id,
        device_name,
        driver_id,
    };

    let session = state.open_session(&target, &app).await?;
    let device_state = session.state().await;

    {
        let mut guard = state.session.lock().await;
        *guard = Some(session);
    }
    {
        let mut target_guard = state.active_target.lock().await;
        *target_guard = Some(target);
    }

    tray::sync_tray_and_emit(&app, Some(&device_state));
    Ok(device_state)
}

#[tauri::command]
async fn disconnect_device(app: AppHandle) -> Result<(), String> {
    disconnect_active_internal(&app).await
}

#[tauri::command]
async fn refresh_device(app: AppHandle) -> Result<DeviceState, String> {
    refresh_active_internal(&app).await
}

#[tauri::command]
async fn set_noise_mode(mode_id: String, app: AppHandle) -> Result<DeviceState, String> {
    set_noise_mode_internal(&app, mode_id).await
}

#[tauri::command]
async fn set_connection_mode(mode_id: String, app: AppHandle) -> Result<DeviceState, String> {
    set_connection_mode_internal(&app, mode_id).await
}

#[tauri::command]
async fn set_eq_preset(
    preset_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeviceState, String> {
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.set_eq_preset(&preset_id).await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(&app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session
                .set_eq_preset(&preset_id)
                .await
                .map_err(|err| err.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(&app, Some(&updated));
    Ok(updated)
}

#[tauri::command]
async fn set_custom_eq(
    gains_db: Vec<f32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeviceState, String> {
    let first = {
        let guard = state.session.lock().await;
        let session = guard
            .as_ref()
            .ok_or_else(|| "No active device session".to_string())?;
        session.set_custom_eq(gains_db.clone()).await
    };

    let updated = match first {
        Ok(st) => st,
        Err(e) if is_connection_dropped(&e) => {
            state.reconnect_active(&app).await?;
            let guard = state.session.lock().await;
            let session = guard
                .as_ref()
                .ok_or_else(|| "No active device session".to_string())?;
            session
                .set_custom_eq(gains_db)
                .await
                .map_err(|err| err.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    };

    tray::sync_tray_and_emit(&app, Some(&updated));
    Ok(updated)
}

#[tauri::command]
async fn set_feature(
    feature_id: String,
    enabled: bool,
    app: AppHandle,
) -> Result<DeviceState, String> {
    set_feature_internal(&app, feature_id, enabled).await
}

#[tauri::command]
async fn get_protocol_logs(state: State<'_, AppState>) -> Result<Vec<ProtocolLogEntry>, String> {
    Ok(state.logs.lock().await.clone())
}

#[tauri::command]
async fn clear_protocol_logs(state: State<'_, AppState>) -> Result<(), String> {
    state.logs.lock().await.clear();
    Ok(())
}

#[tauri::command]
async fn set_app_theme_icon(theme: String, app: AppHandle) -> Result<(), String> {
    tray::set_theme_icon(&app, theme == "dark");
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            tray::init_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Keep Bluetooth session & quick tray controls alive in the system tray.
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_drivers,
            scan_devices,
            inspect_device,
            connect_device,
            disconnect_device,
            refresh_device,
            set_noise_mode,
            set_connection_mode,
            set_eq_preset,
            set_custom_eq,
            set_feature,
            get_protocol_logs,
            clear_protocol_logs,
            set_app_theme_icon,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenHeadphone");
}
