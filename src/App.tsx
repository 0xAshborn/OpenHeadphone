import { useCallback, useEffect, useState } from "react";
import { AlertCircle, Bluetooth, Check, Copy, Cpu, RefreshCw } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import {
  getActiveColorway,
  loadSavedColorways,
  persistColorway,
  resolveDeviceArtwork,
} from "@/data/deviceArtwork";

import {
  clearProtocolLogs,
  connectDevice,
  disconnectDevice,
  getProtocolLogs,
  inspectDevice,
  isTauriRuntime,
  listDrivers,
  refreshDevice,
  scanDevices,
  setAppThemeIcon,
  setConnectionMode,
  setCustomEq,
  setEqPreset,
  setFeature,
  setNoiseMode,
  subscribeDeviceState,
  subscribeProtocolLogs,
} from "./services/api";
import type {
  DeviceSdpReport,
  DeviceState,
  DiscoveredDevice,
  DriverInfo,
  ProtocolLogEntry,
} from "./types/headphone";
import { Sidebar } from "./components/Sidebar";
import { TitleBar } from "./components/TitleBar";
import { StatusBar } from "./components/StatusBar";
import { DeviceHeader } from "./components/DeviceHeader";
import { NoiseControlCard } from "./components/NoiseControlCard";
import { ConnectionModeCard } from "./components/ConnectionModeCard";
import { EqualizerCard } from "./components/EqualizerCard";
import { FeaturesCard } from "./components/FeaturesCard";
import { ProtocolConsole } from "./components/ProtocolConsole";

const THEME_STORAGE_KEY = "openheadphone:theme";

function loadInitialTheme(): "light" | "dark" {
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // ignore storage errors
  }
  return "light";
}

export default function App() {
  const [theme, setTheme] = useState<"light" | "dark">(loadInitialTheme);
  const [drivers, setDrivers] = useState<DriverInfo[]>([]);
  const [devices, setDevices] = useState<DiscoveredDevice[]>([]);
  const [scanning, setScanning] = useState(false);
  const [connectingId, setConnectingId] = useState<string | null>(null);
  const [activeDevice, setActiveDevice] = useState<DeviceState | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [logs, setLogs] = useState<ProtocolLogEntry[]>([]);
  const [showDriversView, setShowDriversView] = useState(false);
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [sdpReport, setSdpReport] = useState<DeviceSdpReport | null>(null);
  const [copiedReport, setCopiedReport] = useState(false);
  const [colorways, setColorways] = useState<Record<string, string>>(loadSavedColorways);

  const handleSelectColorway = useCallback((deviceId: string, colorwayId: string) => {
    setColorways(persistColorway(deviceId, colorwayId));
  }, []);

  const flashStatus = useCallback((msg: string) => {
    setStatusMessage(msg);
    window.setTimeout(() => {
      setStatusMessage((curr) => (curr === msg ? null : curr));
    }, 3500);
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    if (theme === "dark") {
      root.classList.add("dark");
    } else {
      root.classList.remove("dark");
    }
    const favicon = document.getElementById("app-favicon") as HTMLLinkElement | null;
    if (favicon) {
      favicon.href = theme === "dark" ? "/favicon-dark.png" : "/favicon-light.png";
    }
    setAppThemeIcon(theme);
    try {
      localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // ignore storage errors
    }
  }, [theme]);

  const runScan = useCallback(async () => {
    setScanning(true);
    setError(null);
    try {
      const found = await scanDevices();
      setDevices(found);
    } catch (e) {
      setError(String(e));
    } finally {
      setScanning(false);
    }
  }, []);

  useEffect(() => {
    listDrivers().then(setDrivers).catch(console.error);
    getProtocolLogs().then(setLogs).catch(console.error);
    runScan();

    const unlisten: {
      logs?: () => void;
      state?: () => void;
      cancelled: boolean;
    } = {
      cancelled: false,
    };
    subscribeProtocolLogs((entry) => {
      setLogs((prev) => [...prev.slice(-249), entry]);
    }).then((fn) => {
      if (unlisten.cancelled) fn();
      else unlisten.logs = fn;
    });
    subscribeDeviceState((nextState) => {
      setActiveDevice(nextState);
    }).then((fn) => {
      if (unlisten.cancelled) fn();
      else unlisten.state = fn;
    });

    return () => {
      unlisten.cancelled = true;
      unlisten.logs?.();
      unlisten.state?.();
    };
  }, [runScan]);

  const handleToggleTheme = () => {
    setTheme((prev) => (prev === "light" ? "dark" : "light"));
  };

  const handleConnect = async (dev: DiscoveredDevice) => {
    setConnectingId(dev.id);
    setError(null);
    setNotice(null);
    setSdpReport(null);
    try {
      const state = await connectDevice(dev);
      setActiveDevice(state);
    } catch (e) {
      setError(String(e));
    } finally {
      setConnectingId(null);
    }
  };

  const handleInspectUnsupported = async (dev: DiscoveredDevice) => {
    setConnectingId(dev.id);
    setError(null);
    setNotice(null);
    setActiveDevice(null);
    try {
      const report = await inspectDevice(dev.id);
      setSdpReport(report);
      setCopiedReport(false);
    } catch (e) {
      setError(String(e));
    } finally {
      setConnectingId(null);
    }
  };

  const handleCopyReport = async () => {
    if (!sdpReport) return;
    try {
      await navigator.clipboard.writeText(JSON.stringify(sdpReport, null, 2));
      setCopiedReport(true);
      flashStatus("Device SDP report copied to clipboard");
      window.setTimeout(() => setCopiedReport(false), 2500);
    } catch (e) {
      setError(`Could not copy report: ${String(e)}`);
    }
  };

  const handleDisconnect = async () => {
    setBusy(true);
    setError(null);
    try {
      await disconnectDevice();
      setActiveDevice(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleRefresh = async () => {
    setBusy(true);
    setError(null);
    try {
      const updated = await refreshDevice();
      setActiveDevice(updated);
      flashStatus("Synced live state from headphones");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleNoiseMode = async (modeId: string) => {
    setBusy(true);
    setError(null);
    try {
      const updated = await setNoiseMode(modeId);
      setActiveDevice(updated);
      const label = updated.capabilities.noiseModes.find((m) => m.id === modeId)?.label ?? modeId;
      flashStatus(`Noise control set to ${label}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleConnectionMode = async (modeId: string) => {
    setBusy(true);
    setError(null);
    try {
      const updated = await setConnectionMode(modeId);
      setActiveDevice(updated);
      const label =
        updated.capabilities.connectionModes.find((m) => m.id === modeId)?.label ?? modeId;
      flashStatus(`Connection mode set to ${label}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleEqPreset = async (presetId: string) => {
    setBusy(true);
    setError(null);
    try {
      const updated = await setEqPreset(presetId);
      setActiveDevice(updated);
      const label = updated.capabilities.eqPresets.find((p) => p.id === presetId)?.label ?? presetId;
      flashStatus(`Equalizer preset set to ${label}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleCustomEq = async (gainsDb: number[]) => {
    setBusy(true);
    setError(null);
    try {
      const updated = await setCustomEq(gainsDb);
      setActiveDevice(updated);
      flashStatus("Custom EQ curve applied to headphones");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleFeature = async (featureId: string, enabled: boolean) => {
    const current = activeDevice;
    const featMeta = current?.capabilities.features.find((f) => f.id === featureId);
    const willReboot = Boolean(featMeta?.triggersReboot);

    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await setFeature(featureId, enabled);
      setActiveDevice(updated);

      if (willReboot && current) {
        const target = devices.find((d) => d.id === current.deviceId) ?? {
          id: current.deviceId,
          name: current.deviceName,
          driverId: current.capabilities.driverId,
          modelName: current.capabilities.modelName,
          brand: current.capabilities.brand,
          osConnected: true,
        };
        setNotice(
          `${featMeta?.label ?? featureId} ${enabled ? "enabled" : "disabled"}. Your headphones will restart Bluetooth (~12s) — reconnecting automatically...`
        );
        await disconnectDevice().catch(() => {});
        await new Promise((r) => setTimeout(r, 12000));
        try {
          const reconnected = await connectDevice(target);
          setActiveDevice(reconnected);
          setNotice(null);
          flashStatus("Reconnected automatically after headphone restart");
        } catch (reErr) {
          setNotice(null);
          setError(
            `Headphones restarted, but auto-reconnect failed (${String(
              reErr
            )}). Make sure they reconnected in Windows Bluetooth, then click the device in the sidebar.`
          );
        }
      } else {
        flashStatus(`${featMeta?.label ?? featureId} ${enabled ? "enabled" : "disabled"}`);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleClearLogs = async () => {
    await clearProtocolLogs().catch(() => {});
    setLogs([]);
  };

  const supportedDevices = devices.filter((d) => Boolean(d.driverId));
  const unsupportedDevices = devices.filter((d) => !d.driverId);

  return (
    <TooltipProvider delayDuration={250}>
      <div
        className="flex h-screen w-screen flex-col overflow-hidden"
        style={{
          backgroundColor: "var(--bg-canvas)",
          color: "var(--text-primary)",
        }}
      >
        <TitleBar
          theme={theme}
          activeDeviceLabel={
            activeDevice
              ? `${activeDevice.capabilities.brand} ${activeDevice.capabilities.modelName}`
              : null
          }
          batteryPercent={activeDevice?.battery.primaryPercent ?? null}
          onToggleTheme={handleToggleTheme}
        />

        <div className="flex flex-1 overflow-hidden">
          <Sidebar
            devices={devices}
            drivers={drivers}
            activeDeviceId={activeDevice?.deviceId ?? sdpReport?.deviceId ?? null}
            colorways={colorways}
            scanning={scanning}
            connectingId={connectingId}
            showDriversView={showDriversView}
            onScan={runScan}
            onSelectDevice={handleConnect}
            onInspectUnsupported={handleInspectUnsupported}
            onToggleDriversView={setShowDriversView}
          />

          <div className="flex flex-1 flex-col overflow-hidden">
            <main className="flex flex-1 flex-col overflow-y-auto px-6 py-5 xl:px-9 xl:py-6 2xl:px-12 2xl:py-7">
              <div className="mx-auto flex w-full max-w-[1440px] flex-1 flex-col">
                {!isTauriRuntime() && (
                  <div
                    className="mb-3 flex items-center gap-2 rounded-xl border px-3.5 py-2.5 text-xs"
                    style={{
                      borderColor: "var(--crimson-border)",
                      backgroundColor: "var(--crimson-soft)",
                      color: "var(--crimson-text)",
                    }}
                  >
                    <AlertCircle className="h-3.5 w-3.5 shrink-0" />
                    <span>
                      Launch as the native desktop app with{" "}
                      <code className="font-mono">.\dev.ps1</code> or{" "}
                      <code className="font-mono">pnpm tauri dev</code> for Windows Bluetooth
                      RFCOMM access.
                    </span>
                  </div>
                )}

                {notice && (
                  <div
                    className="mb-3 flex items-center gap-2 rounded-xl border px-3.5 py-2.5 text-xs"
                    style={{
                      borderColor: "var(--accent-border)",
                      backgroundColor: "var(--accent-soft)",
                      color: "var(--text-ink)",
                    }}
                  >
                    <AlertCircle
                      className="h-3.5 w-3.5 shrink-0"
                      style={{ color: "var(--accent)" }}
                    />
                    <span>{notice}</span>
                  </div>
                )}

                {error && (
                  <div
                    className="mb-3 flex items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-xs"
                    style={{
                      borderColor: "var(--crimson-border)",
                      backgroundColor: "var(--crimson-soft)",
                      color: "var(--crimson-text)",
                    }}
                  >
                    <div className="flex items-center gap-2">
                      <AlertCircle className="h-3.5 w-3.5 shrink-0" />
                      <span>{error}</span>
                    </div>
                    <button
                      type="button"
                      onClick={() => setError(null)}
                      className="cursor-pointer font-medium underline"
                    >
                      Dismiss
                    </button>
                  </div>
                )}

                {showDriversView ? (
                  <div className="flex flex-col gap-4">
                    <div>
                      <h1
                        className="text-2xl font-semibold tracking-tight"
                        style={{ color: "var(--text-ink)" }}
                      >
                        Installed Drivers
                      </h1>
                      <p className="mt-0.5 text-[13px]" style={{ color: "var(--text-muted)" }}>
                        Modular Rust drivers for Bluetooth headphone protocols.
                      </p>
                    </div>

                    <div className="settings-group">
                      {drivers.map((drv) => (
                        <div
                          key={drv.id}
                          className="settings-row flex-col items-stretch gap-2 py-3.5"
                        >
                          <div className="flex items-center justify-between gap-2">
                            <div className="flex items-center gap-2">
                              <Cpu className="h-4 w-4" style={{ color: "var(--accent)" }} />
                              <span
                                className="text-[14px] font-semibold"
                                style={{ color: "var(--text-ink)" }}
                              >
                                {drv.brand}
                              </span>
                            </div>
                            <div className="flex items-center gap-3 text-xs">
                              <span
                                className="uppercase"
                                style={{ color: "var(--text-muted)" }}
                              >
                                {drv.transport}
                              </span>
                              <span
                                className="font-medium"
                                style={{
                                  color: drv.verified
                                    ? "var(--signal)"
                                    : "var(--text-muted)",
                                }}
                              >
                                {drv.verified ? "Hardware Verified" : "Community"}
                              </span>
                            </div>
                          </div>
                          <p
                            className="text-xs leading-relaxed"
                            style={{ color: "var(--text-primary)" }}
                          >
                            {drv.models.join(" · ")}
                          </p>
                          <p
                            className="text-xs leading-relaxed"
                            style={{ color: "var(--text-muted)" }}
                          >
                            {drv.notes}
                          </p>
                        </div>
                      ))}
                    </div>
                  </div>
                ) : activeDevice ? (
                  <div className="flex flex-1 flex-col gap-3.5 xl:gap-5">
                    <DeviceHeader
                      device={activeDevice}
                      theme={theme}
                      colorways={colorways}
                      busy={busy}
                      onSelectColorway={handleSelectColorway}
                      onRefresh={handleRefresh}
                      onDisconnect={handleDisconnect}
                    />
                    {(activeDevice.capabilities.noiseModes.length > 0 ||
                      activeDevice.capabilities.connectionModes.length > 0) && (
                      <div className="grid grid-cols-1 gap-3.5 md:grid-cols-2 xl:gap-5">
                        <NoiseControlCard
                          modes={activeDevice.capabilities.noiseModes}
                          activeMode={activeDevice.activeNoiseMode}
                          busy={busy}
                          onSelect={handleNoiseMode}
                        />
                        <ConnectionModeCard
                          modes={activeDevice.capabilities.connectionModes}
                          activeMode={activeDevice.activeConnectionMode}
                          busy={busy}
                          onSelect={handleConnectionMode}
                        />
                      </div>
                    )}
                    <EqualizerCard
                      driverId={activeDevice.capabilities.driverId}
                      presets={activeDevice.capabilities.eqPresets}
                      activePreset={activeDevice.activeEqPreset}
                      customEq={activeDevice.capabilities.customEq}
                      customGainsDb={activeDevice.customEqGainsDb}
                      busy={busy}
                      onSelectPreset={handleEqPreset}
                      onApplyCustomEq={handleCustomEq}
                    />
                    <FeaturesCard
                      features={activeDevice.capabilities.features}
                      featureStates={activeDevice.featureStates}
                      busy={busy}
                      onToggle={handleFeature}
                    />
                  </div>
                ) : sdpReport ? (
                  <div className="flex flex-col gap-4">
                    <div className="settings-group flex flex-wrap items-center justify-between gap-3 px-5 py-4 xl:px-6">
                      <div>
                        <h2
                          className="text-lg font-semibold"
                          style={{ color: "var(--text-ink)" }}
                        >
                          {sdpReport.bluetoothName}
                        </h2>
                        <p
                          className="text-[13px] tabular-nums"
                          style={{ color: "var(--text-muted)" }}
                        >
                          Unsupported model · {sdpReport.bluetoothAddress} ·{" "}
                          {sdpReport.osConnected ? "Connected to Windows" : "Paired"}
                        </p>
                      </div>
                      <Button type="button" variant="default" onClick={handleCopyReport}>
                        {copiedReport ? (
                          <Check className="h-3.5 w-3.5" />
                        ) : (
                          <Copy className="h-3.5 w-3.5" />
                        )}
                        {copiedReport ? "Copied JSON Report" : "Copy Device Report (JSON)"}
                      </Button>
                    </div>

                    <div className="settings-group">
                      <div className="settings-row">
                        <span
                          className="text-[13px] font-medium"
                          style={{ color: "var(--text-ink)" }}
                        >
                          Discovered RFCOMM Services ({sdpReport.services.length})
                        </span>
                        <span className="text-xs" style={{ color: "var(--text-muted)" }}>
                          Paste this JSON in a GitHub Issue to request or contribute a driver
                        </span>
                      </div>
                      {sdpReport.services.length === 0 ? (
                        <div
                          className="settings-divider px-4 py-5 text-center text-xs"
                          style={{ color: "var(--text-muted)" }}
                        >
                          No RFCOMM services reported (device may be powered off or BLE-only).
                        </div>
                      ) : (
                        sdpReport.services.map((svc, idx) => (
                          <div key={idx} className="settings-row">
                            <div className="flex flex-col">
                              <span
                                className="text-[13px] font-medium"
                                style={{ color: "var(--text-ink)" }}
                              >
                                {svc.serviceName ?? "Unnamed RFCOMM service"}
                                {svc.isOta && (
                                  <span
                                    className="ml-2 text-xs font-medium"
                                    style={{ color: "var(--crimson-text)" }}
                                  >
                                    (OTA blocked)
                                  </span>
                                )}
                              </span>
                              <span
                                className="font-mono text-xs"
                                style={{ color: "var(--text-muted)" }}
                              >
                                {svc.uuid}
                              </span>
                            </div>
                            <span
                              className="font-mono text-xs tabular-nums"
                              style={{ color: "var(--text-primary)" }}
                            >
                              ch {svc.rfcommChannel ?? "—"}
                            </span>
                          </div>
                        ))
                      )}
                    </div>
                  </div>
                ) : (
                  /* macOS System Settings -> Bluetooth home layout */
                  <div className="flex flex-1 flex-col gap-5">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                      <div>
                        <h1
                          className="text-2xl font-semibold tracking-tight xl:text-[28px]"
                          style={{ color: "var(--text-ink)" }}
                        >
                          Bluetooth
                        </h1>
                        <p className="mt-0.5 text-[13px]" style={{ color: "var(--text-muted)" }}>
                          Configure paired headphones directly on Windows without a phone app.
                        </p>
                      </div>
                      <Button
                        type="button"
                        variant="macos"
                        onClick={runScan}
                        disabled={scanning}
                      >
                        <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
                        {scanning ? "Scanning..." : "Refresh"}
                      </Button>
                    </div>

                    {/* Audio Devices section (matching macOS Bluetooth Settings card style) */}
                    <div>
                      <h2 className="settings-section-title">Audio Devices</h2>
                      {supportedDevices.length === 0 ? (
                        <div className="settings-group flex flex-col items-center justify-center px-6 py-10 text-center">
                          <div
                            className="flex h-28 w-28 items-center justify-center overflow-hidden rounded-[26px] border p-1.5 shadow-sm xl:h-32 xl:w-32"
                            style={{
                              backgroundColor: "var(--bg-recess)",
                              borderColor: "var(--border)",
                            }}
                          >
                            <img
                              src={theme === "dark" ? "/logo-dark.png" : "/logo-light.png"}
                              alt="OpenHeadphone"
                              draggable={false}
                              className="h-full w-full rounded-[20px] object-contain"
                            />
                          </div>
                          <h3
                            className="mt-4 text-base font-semibold"
                            style={{ color: "var(--text-ink)" }}
                          >
                            No Supported Headphones Found
                          </h3>
                          <p
                            className="mt-1 max-w-md text-[13px]"
                            style={{ color: "var(--text-muted)" }}
                          >
                            Pair your 1MORE, Redmi Buds, Sony, or Soundcore headphones in Windows
                            Bluetooth Settings, then click Refresh.
                          </p>
                        </div>
                      ) : (
                        <div className="settings-group">
                          <div className="grid grid-cols-1 divide-y divide-[var(--border-subtle)] md:grid-cols-2 md:divide-x md:divide-y-0">
                            {supportedDevices.map((dev) => {
                              const isConnecting = dev.id === connectingId;
                              const artwork = resolveDeviceArtwork(dev.name, dev.modelName);
                              const activeCw = getActiveColorway(artwork, dev.id, colorways);
                              const imgSrc =
                                activeCw?.src ??
                                (theme === "dark" ? "/logo-dark.png" : "/logo-light.png");

                              return (
                                <div
                                  key={dev.id}
                                  className="flex items-center gap-6 px-6 py-5"
                                >
                                  <div className="flex h-32 w-32 shrink-0 items-center justify-center xl:h-36 xl:w-36">
                                    <img
                                      src={imgSrc}
                                      alt={dev.name}
                                      draggable={false}
                                      className={`h-full w-full object-contain ${
                                        activeCw
                                          ? "drop-shadow-[0_6px_14px_rgba(0,0,0,0.22)]"
                                          : "rounded-2xl"
                                      }`}
                                    />
                                  </div>

                                  <div className="flex min-w-0 flex-1 flex-col items-start gap-2">
                                    <div className="min-w-0">
                                      <div
                                        className="truncate text-[15px] font-semibold"
                                        style={{ color: "var(--text-ink)" }}
                                      >
                                        {dev.name}
                                      </div>
                                      <div
                                        className="text-[13px]"
                                        style={{ color: "var(--text-muted)" }}
                                      >
                                        {dev.osConnected ? "Connected" : "Not Connected"} ·{" "}
                                        {dev.brand}
                                      </div>
                                    </div>

                                    {artwork && artwork.colorways.length > 1 && (
                                      <div
                                        className="flex items-center gap-1.5"
                                        role="radiogroup"
                                        aria-label={`${dev.name} colorway`}
                                      >
                                        {artwork.colorways.map((cw) => {
                                          const selected = cw.id === activeCw?.id;
                                          return (
                                            <Tooltip key={cw.id}>
                                              <TooltipTrigger asChild>
                                                <button
                                                  type="button"
                                                  role="radio"
                                                  aria-checked={selected}
                                                  aria-label={cw.label}
                                                  onClick={() => handleSelectColorway(dev.id, cw.id)}
                                                  className="h-3.5 w-3.5 cursor-pointer rounded-full transition-transform duration-150 hover:scale-110"
                                                  style={{
                                                    backgroundColor: cw.swatch,
                                                    boxShadow: selected
                                                      ? "0 0 0 1.5px var(--bg-surface), 0 0 0 3px var(--accent)"
                                                      : "0 0 0 1px var(--border-control)",
                                                  }}
                                                />
                                              </TooltipTrigger>
                                              <TooltipContent>{cw.label}</TooltipContent>
                                            </Tooltip>
                                          );
                                        })}
                                      </div>
                                    )}

                                    <Button
                                      type="button"
                                      variant="macos"
                                      disabled={isConnecting}
                                      onClick={() => handleConnect(dev)}
                                      className="mt-0.5 min-w-[116px]"
                                    >
                                      {isConnecting ? "Connecting..." : "Connect"}
                                    </Button>
                                  </div>
                                </div>
                              );
                            })}
                          </div>
                        </div>
                      )}
                    </div>

                    {unsupportedDevices.length > 0 && (
                      <>
                        <Separator />
                        <div>
                          <h2 className="settings-section-title">Other Paired Devices</h2>
                          <div className="settings-group">
                            {unsupportedDevices.map((dev) => {
                              const isInspecting = dev.id === connectingId;
                              return (
                                <div key={dev.id} className="settings-row py-3">
                                  <div className="flex min-w-0 items-center gap-3">
                                    <div
                                      className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl"
                                      style={{
                                        backgroundColor: "var(--bg-recess)",
                                        color: "var(--text-muted)",
                                      }}
                                    >
                                      <Bluetooth className="h-4 w-4" />
                                    </div>
                                    <div className="min-w-0">
                                      <div
                                        className="truncate text-[13px] font-medium"
                                        style={{ color: "var(--text-ink)" }}
                                      >
                                        {dev.name}
                                      </div>
                                      <div
                                        className="text-xs"
                                        style={{ color: "var(--text-muted)" }}
                                      >
                                        {dev.osConnected ? "Connected" : "Paired"} · No driver yet
                                      </div>
                                    </div>
                                  </div>
                                  <Button
                                    type="button"
                                    variant="macos"
                                    size="sm"
                                    disabled={isInspecting}
                                    onClick={() => handleInspectUnsupported(dev)}
                                  >
                                    {isInspecting ? "Inspecting..." : "Inspect SDP"}
                                  </Button>
                                </div>
                              );
                            })}
                          </div>
                        </div>
                      </>
                    )}
                  </div>
                )}
              </div>
            </main>

            {consoleOpen && (
              <ProtocolConsole
                logs={logs}
                onClear={handleClearLogs}
                onClose={() => setConsoleOpen(false)}
              />
            )}
          </div>
        </div>

        <StatusBar
          connectedLabel={
            activeDevice
              ? `Connected · ${activeDevice.capabilities.brand} ${activeDevice.capabilities.modelName} (${activeDevice.capabilities.transport.toUpperCase()})`
              : null
          }
          statusMessage={statusMessage}
          logCount={logs.length}
          consoleOpen={consoleOpen}
          onToggleConsole={() => setConsoleOpen((prev) => !prev)}
        />
      </div>
    </TooltipProvider>
  );
}
