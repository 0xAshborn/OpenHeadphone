export type TransportKind = "rfcomm" | "ble_gatt";

export interface DiscoveredDevice {
  id: string;
  name: string;
  driverId: string | null;
  modelName: string | null;
  brand: string | null;
  osConnected: boolean;
}

export interface NoiseModeOption {
  id: string;
  label: string;
  description: string | null;
}

export interface ConnectionModeOption {
  id: string;
  label: string;
  description: string | null;
}

export interface EqBandSpec {
  hz: number;
  label: string;
}

export interface CustomEqConfig {
  bands: EqBandSpec[];
  minDb: number;
  maxDb: number;
  stepDb: number;
  customPresetId: string | null;
}

export interface EqPresetOption {
  id: string;
  label: string;
}

export interface FeatureToggleOption {
  id: string;
  label: string;
  description: string;
  triggersReboot: boolean;
}

export interface DeviceCapabilities {
  driverId: string;
  brand: string;
  modelName: string;
  transport: TransportKind;
  verified: boolean;
  supportsBattery: boolean;
  supportsFirmwareVersion: boolean;
  noiseModes: NoiseModeOption[];
  connectionModes: ConnectionModeOption[];
  eqPresets: EqPresetOption[];
  customEq: CustomEqConfig | null;
  features: FeatureToggleOption[];
}

export interface BatteryState {
  primaryPercent: number | null;
  rightPercent: number | null;
  casePercent: number | null;
}

export interface DeviceState {
  deviceId: string;
  deviceName: string;
  connected: boolean;
  capabilities: DeviceCapabilities;
  battery: BatteryState;
  firmwareVersion: string | null;
  activeNoiseMode: string | null;
  activeConnectionMode: string | null;
  activeEqPreset: string | null;
  customEqGainsDb: number[];
  featureStates: Record<string, boolean>;
}

export type PacketDirection = "tx" | "rx" | "info";

export interface ProtocolLogEntry {
  timestamp: string;
  direction: PacketDirection;
  hex: string;
  summary: string;
}

export interface DriverInfo {
  id: string;
  brand: string;
  models: string[];
  transport: TransportKind;
  verified: boolean;
  notes: string;
}

export interface SdpServiceInfo {
  uuid: string;
  serviceName: string | null;
  rfcommChannel: number | null;
  isOta: boolean;
}

export interface DeviceSdpReport {
  deviceId: string;
  bluetoothName: string;
  bluetoothAddress: string;
  osConnected: boolean;
  services: SdpServiceInfo[];
}
