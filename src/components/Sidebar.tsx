import { Bluetooth, Cpu, RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import {
  getActiveColorway,
  resolveDeviceArtwork,
} from "@/data/deviceArtwork";
import type { DiscoveredDevice, DriverInfo } from "../types/headphone";

interface SidebarProps {
  devices: DiscoveredDevice[];
  drivers: DriverInfo[];
  activeDeviceId: string | null;
  colorways: Record<string, string>;
  scanning: boolean;
  connectingId: string | null;
  showDriversView: boolean;
  onScan: () => void;
  onSelectDevice: (device: DiscoveredDevice) => void;
  onInspectUnsupported: (device: DiscoveredDevice) => void;
  onToggleDriversView: (show: boolean) => void;
}

export function Sidebar({
  devices,
  drivers,
  activeDeviceId,
  colorways,
  scanning,
  connectingId,
  showDriversView,
  onScan,
  onSelectDevice,
  onInspectUnsupported,
  onToggleDriversView,
}: SidebarProps) {
  return (
    <aside
      className="flex h-full w-64 shrink-0 flex-col border-r transition-colors duration-200 xl:w-72 2xl:w-80"
      style={{
        backgroundColor: "var(--bg-rail)",
        borderColor: "var(--border)",
      }}
    >
      {/* Scan Action */}
      <div className="px-3 pt-3.5 pb-2.5">
        <Button
          type="button"
          variant="macos"
          onClick={onScan}
          disabled={scanning}
          className="w-full"
        >
          <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
          {scanning ? "Scanning..." : "Scan Paired Devices"}
        </Button>
      </div>

      {/* Paired Devices List */}
      <div className="flex-1 overflow-y-auto px-2.5 py-1.5">
        <div className="mb-1.5 flex items-center justify-between px-2">
          <span
            className="text-xs font-medium"
            style={{ color: "var(--text-muted)" }}
          >
            Paired Devices
          </span>
          <span
            className="text-xs tabular-nums"
            style={{ color: "var(--text-muted)" }}
          >
            {devices.length}
          </span>
        </div>

        {devices.length === 0 ? (
          <div
            className="rounded-xl border border-dashed px-3 py-5 text-center text-xs leading-relaxed"
            style={{
              borderColor: "var(--border)",
              color: "var(--text-muted)",
            }}
          >
            No paired Bluetooth devices found. Pair in Windows Settings and click Scan.
          </div>
        ) : (
          <div className="flex flex-col gap-1">
            {devices.map((dev) => {
              const isActive = dev.id === activeDeviceId && !showDriversView;
              const isConnecting = dev.id === connectingId;
              const supported = Boolean(dev.driverId);
              const artwork = resolveDeviceArtwork(dev.name, dev.modelName);
              const activeCw = getActiveColorway(artwork, dev.id, colorways);

              return (
                <button
                  key={dev.id}
                  type="button"
                  onClick={() => {
                    onToggleDriversView(false);
                    if (supported) {
                      onSelectDevice(dev);
                    } else {
                      onInspectUnsupported(dev);
                    }
                  }}
                  disabled={isConnecting}
                  className="group flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-50"
                  style={{
                    backgroundColor: isActive
                      ? "var(--option-active-bg)"
                      : "transparent",
                    color: isActive
                      ? "var(--option-active-ink)"
                      : "var(--text-primary)",
                    opacity: supported || isActive ? 1 : 0.78,
                  }}
                  onMouseEnter={(e) => {
                    if (!isActive) {
                      e.currentTarget.style.backgroundColor = "var(--border-subtle)";
                    }
                  }}
                  onMouseLeave={(e) => {
                    if (!isActive) {
                      e.currentTarget.style.backgroundColor = "transparent";
                    }
                  }}
                >
                  {activeCw ? (
                    <div
                      className="flex h-11 w-11 shrink-0 items-center justify-center overflow-hidden rounded-lg"
                      style={{
                        backgroundColor: isActive
                          ? "rgba(255, 255, 255, 0.16)"
                          : "var(--bg-surface)",
                      }}
                    >
                      <img
                        key={activeCw.src}
                        src={`${activeCw.src}?v=2`}
                        alt={dev.name}
                        draggable={false}
                        className="h-full w-full object-contain"
                      />
                    </div>
                  ) : (
                    <div
                      className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg"
                      style={{
                        backgroundColor: isActive
                          ? "var(--option-active-icon-bg)"
                          : supported
                          ? "var(--accent-soft)"
                          : "var(--border-subtle)",
                        color: isActive
                          ? "var(--option-active-icon-fg)"
                          : supported
                          ? "var(--accent)"
                          : "var(--text-muted)",
                      }}
                    >
                      <Bluetooth className="h-3.5 w-3.5" />
                    </div>
                  )}

                  <div className="min-w-0 flex-1">
                    <div className="flex items-center justify-between gap-1.5">
                      <span
                        className="truncate text-[13.5px] font-semibold xl:text-[14px]"
                        style={{
                          color: isActive
                            ? "var(--option-active-ink)"
                            : "var(--text-ink)",
                        }}
                      >
                        {dev.name}
                      </span>
                      {(isActive || dev.osConnected) && (
                        <span
                          className="h-1.5 w-1.5 shrink-0 rounded-full"
                          style={{
                            backgroundColor: isActive
                              ? "#ffffff"
                              : "var(--signal)",
                          }}
                        />
                      )}
                    </div>
                    <p
                      className="truncate text-xs"
                      style={{
                        color: isActive
                          ? "var(--option-active-muted)"
                          : "var(--text-muted)",
                      }}
                    >
                      {isConnecting
                        ? supported
                          ? "Connecting..."
                          : "Inspecting SDP..."
                        : supported
                        ? `${dev.brand} · ${dev.modelName}`
                        : "Inspect SDP · Request support"}
                    </p>
                  </div>
                </button>
              );
            })}
          </div>
        )}
      </div>

      <Separator />

      {/* Footer: Installed Drivers */}
      <div className="p-2.5">
        <button
          type="button"
          onClick={() => onToggleDriversView(!showDriversView)}
          className="flex w-full cursor-pointer items-center justify-between rounded-lg px-2.5 py-2 text-[13px] font-medium transition-colors duration-150"
          style={{
            backgroundColor: showDriversView
              ? "var(--option-active-bg)"
              : "transparent",
            color: showDriversView
              ? "var(--option-active-ink)"
              : "var(--text-ink)",
          }}
          onMouseEnter={(e) => {
            if (!showDriversView) {
              e.currentTarget.style.backgroundColor = "var(--border-subtle)";
            }
          }}
          onMouseLeave={(e) => {
            if (!showDriversView) {
              e.currentTarget.style.backgroundColor = "transparent";
            }
          }}
        >
          <span className="flex items-center gap-2">
            <Cpu
              className="h-4 w-4"
              style={{
                color: showDriversView
                  ? "var(--option-active-ink)"
                  : "var(--text-muted)",
              }}
            />
            Installed Drivers
          </span>
          <span
            className="text-xs tabular-nums"
            style={{
              color: showDriversView
                ? "var(--option-active-muted)"
                : "var(--text-muted)",
            }}
          >
            {drivers.length}
          </span>
        </button>
      </div>
    </aside>
  );
}
