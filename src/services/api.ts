import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  DeviceSdpReport,
  DeviceState,
  DiscoveredDevice,
  DriverInfo,
  ProtocolLogEntry,
} from "../types/headphone";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function requireTauri(): void {
  if (!isTauriRuntime()) {
    throw new Error(
      "OpenHeadphone must run as the native desktop app (pnpm tauri dev) to access Bluetooth."
    );
  }
}

export async function listDrivers(): Promise<DriverInfo[]> {
  requireTauri();
  return invoke<DriverInfo[]>("list_drivers");
}

export async function scanDevices(): Promise<DiscoveredDevice[]> {
  requireTauri();
  return invoke<DiscoveredDevice[]>("scan_devices");
}

export async function inspectDevice(deviceId: string): Promise<DeviceSdpReport> {
  requireTauri();
  return invoke<DeviceSdpReport>("inspect_device", { deviceId });
}

export async function connectDevice(device: DiscoveredDevice): Promise<DeviceState> {
  requireTauri();
  if (!device.driverId) {
    throw new Error("No driver available for this device.");
  }
  return invoke<DeviceState>("connect_device", {
    deviceId: device.id,
    deviceName: device.name,
    driverId: device.driverId,
  });
}

export async function disconnectDevice(): Promise<void> {
  requireTauri();
  return invoke("disconnect_device");
}

export async function refreshDevice(): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("refresh_device");
}

export async function setNoiseMode(modeId: string): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("set_noise_mode", { modeId });
}

export async function setConnectionMode(modeId: string): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("set_connection_mode", { modeId });
}

export async function setEqPreset(presetId: string): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("set_eq_preset", { presetId });
}

export async function setCustomEq(gainsDb: number[]): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("set_custom_eq", { gainsDb });
}

export async function setFeature(featureId: string, enabled: boolean): Promise<DeviceState> {
  requireTauri();
  return invoke<DeviceState>("set_feature", { featureId, enabled });
}

export async function getProtocolLogs(): Promise<ProtocolLogEntry[]> {
  requireTauri();
  return invoke<ProtocolLogEntry[]>("get_protocol_logs");
}

export async function clearProtocolLogs(): Promise<void> {
  requireTauri();
  return invoke("clear_protocol_logs");
}

export async function setAppThemeIcon(theme: "light" | "dark"): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_app_theme_icon", { theme }).catch(() => {});
}

export async function subscribeProtocolLogs(
  onEntry: (entry: ProtocolLogEntry) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ProtocolLogEntry>("protocol-log", (event) => onEntry(event.payload));
}

export async function subscribeDeviceState(
  onState: (state: DeviceState | null) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<DeviceState | null>("device-state-changed", (event) =>
    onState(event.payload ?? null)
  );
}
