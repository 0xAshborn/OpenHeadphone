//! Native Windows System Tray icon, live battery tooltip, and dynamic quick-control menu.
//!
//! Menu items mirror the active headphone's declared `DeviceCapabilities`:
//! - Noise Control modes (e.g. 1MORE ANC / Transparency / Off, Sony NCASM, Soundcore)
//! - Connection / Latency modes (e.g. 1MORE Stable / Gaming / LDAC)
//! - Safe quick feature toggles (e.g. Redmi Buds Low Latency, Spatial Audio, DSEE)
//! - Sync Battery & State, Disconnect, Show/Hide Window, Quit

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::core::types::{BatteryState, DeviceState};

pub const TRAY_ID: &str = "openheadphone-tray";

const TRAY_LIGHT_RGBA: &[u8] = include_bytes!("../icons/tray-light.rgba");
const TRAY_DARK_RGBA: &[u8] = include_bytes!("../icons/tray-dark.rgba");
const TRAY_ICON_SIZE: u32 = 64;

fn make_theme_icon(is_dark: bool) -> Image<'static> {
    let bytes = if is_dark {
        TRAY_DARK_RGBA
    } else {
        TRAY_LIGHT_RGBA
    };
    Image::new(bytes, TRAY_ICON_SIZE, TRAY_ICON_SIZE)
}

/// Switches the System Tray and native taskbar/window icon to match the active UI theme.
pub fn set_theme_icon(app: &AppHandle, is_dark: bool) {
    let icon = make_theme_icon(is_dark);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(icon.clone()));
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_icon(icon);
    }
}

fn format_battery_summary(bat: &BatteryState) -> Option<String> {
    if bat.right_percent.is_some() || bat.case_percent.is_some() {
        let mut parts = Vec::new();
        if let Some(l) = bat.primary_percent {
            parts.push(format!("L {}%", l));
        }
        if let Some(r) = bat.right_percent {
            parts.push(format!("R {}%", r));
        }
        if let Some(c) = bat.case_percent {
            parts.push(format!("Case {}%", c));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    } else {
        bat.primary_percent.map(|p| format!("{}%", p))
    }
}

fn build_tooltip(state: Option<&DeviceState>) -> String {
    let Some(st) = state else {
        return "OpenHeadphone — No device connected".into();
    };

    let mut label = format!(
        "OpenHeadphone — {} {}",
        st.capabilities.brand, st.capabilities.model_name
    );
    if let Some(bat) = format_battery_summary(&st.battery) {
        label.push_str(" · ");
        label.push_str(&bat);
    }
    if let Some(active_nm) = &st.active_noise_mode {
        if let Some(opt) = st
            .capabilities
            .noise_modes
            .iter()
            .find(|m| &m.id == active_nm)
        {
            label.push_str(" · ");
            label.push_str(&opt.label);
        }
    }
    label
}

fn build_menu(app: &AppHandle, state: Option<&DeviceState>) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::new(app)?;

    if let Some(st) = state {
        // Header row: Brand Model + Battery
        let mut header = format!("{} {}", st.capabilities.brand, st.capabilities.model_name);
        if let Some(bat) = format_battery_summary(&st.battery) {
            header.push_str("  ·  ");
            header.push_str(&bat);
        }
        menu.append(&MenuItem::with_id(app, "header", header, false, None::<&str>)?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;

        // Noise Control modes
        if !st.capabilities.noise_modes.is_empty() {
            menu.append(&MenuItem::with_id(
                app,
                "lbl_noise",
                "Noise Control",
                false,
                None::<&str>,
            )?)?;
            for mode in &st.capabilities.noise_modes {
                let checked = st.active_noise_mode.as_deref() == Some(mode.id.as_str());
                let item = CheckMenuItem::with_id(
                    app,
                    format!("noise:{}", mode.id),
                    &mode.label,
                    true,
                    checked,
                    None::<&str>,
                )?;
                menu.append(&item)?;
            }
            menu.append(&PredefinedMenuItem::separator(app)?)?;
        }

        // Connection / Latency modes
        if !st.capabilities.connection_modes.is_empty() {
            menu.append(&MenuItem::with_id(
                app,
                "lbl_conn",
                "Connection Mode",
                false,
                None::<&str>,
            )?)?;
            for mode in &st.capabilities.connection_modes {
                let checked = st.active_connection_mode.as_deref() == Some(mode.id.as_str());
                let item = CheckMenuItem::with_id(
                    app,
                    format!("conn:{}", mode.id),
                    &mode.label,
                    true,
                    checked,
                    None::<&str>,
                )?;
                menu.append(&item)?;
            }
            menu.append(&PredefinedMenuItem::separator(app)?)?;
        }

        // Safe quick feature toggles (skip reboot-triggering toggles and find_earbuds buzzer)
        let quick_features: Vec<_> = st
            .capabilities
            .features
            .iter()
            .filter(|f| !f.triggers_reboot && f.id != "find_earbuds")
            .collect();

        if !quick_features.is_empty() {
            for feat in quick_features {
                let enabled = st.feature_states.get(&feat.id).copied().unwrap_or(false);
                let next_flag = if enabled { "0" } else { "1" };
                let item = CheckMenuItem::with_id(
                    app,
                    format!("feat:{}:{}", feat.id, next_flag),
                    &feat.label,
                    true,
                    enabled,
                    None::<&str>,
                )?;
                menu.append(&item)?;
            }
            menu.append(&PredefinedMenuItem::separator(app)?)?;
        }

        menu.append(&MenuItem::with_id(
            app,
            "sync",
            "Sync Battery & State",
            true,
            None::<&str>,
        )?)?;
        menu.append(&MenuItem::with_id(
            app,
            "disconnect",
            "Disconnect",
            true,
            None::<&str>,
        )?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    } else {
        menu.append(&MenuItem::with_id(
            app,
            "header",
            "OpenHeadphone — Disconnected",
            false,
            None::<&str>,
        )?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }

    menu.append(&MenuItem::with_id(
        app,
        "toggle_window",
        "Show / Hide OpenHeadphone",
        true,
        None::<&str>,
    )?)?;
    menu.append(&MenuItem::with_id(
        app,
        "quit",
        "Quit OpenHeadphone",
        true,
        None::<&str>,
    )?)?;

    Ok(menu)
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        let minimized = window.is_minimized().unwrap_or(false);
        if visible && !minimized {
            let _ = window.hide();
        } else {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Refreshes the tray tooltip, quick-control menu, and broadcasts the latest state to the UI.
pub fn sync_tray_and_emit(app: &AppHandle, state: Option<&DeviceState>) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(build_tooltip(state)));
        if let Ok(menu) = build_menu(app, state) {
            let _ = tray.set_menu(Some(menu));
        }
    }
    let _ = app.emit("device-state-changed", state);
}

/// Initializes the native System Tray icon and registers menu / click handlers.
pub fn init_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app, None)?;
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon(make_theme_icon(false))
        .tooltip(build_tooltip(None))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_string();
            let handle = app.clone();
            match id.as_str() {
                "toggle_window" => toggle_main_window(&handle),
                "quit" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::disconnect_active_internal(&handle).await;
                        handle.exit(0);
                    });
                }
                "sync" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::refresh_active_internal(&handle).await;
                    });
                }
                "disconnect" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::disconnect_active_internal(&handle).await;
                    });
                }
                _ if id.starts_with("noise:") => {
                    let mode_id = id.trim_start_matches("noise:").to_string();
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::set_noise_mode_internal(&handle, mode_id).await;
                    });
                }
                _ if id.starts_with("conn:") => {
                    let mode_id = id.trim_start_matches("conn:").to_string();
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::set_connection_mode_internal(&handle, mode_id).await;
                    });
                }
                _ if id.starts_with("feat:") => {
                    let rest = id.trim_start_matches("feat:");
                    if let Some((feat_id, flag)) = rest.rsplit_once(':') {
                        let feat_id = feat_id.to_string();
                        let enabled = flag == "1";
                        tauri::async_runtime::spawn(async move {
                            let _ = crate::set_feature_internal(&handle, feat_id, enabled).await;
                        });
                    }
                }
                _ => {}
            }
        });

    builder.build(app)?;
    Ok(())
}
