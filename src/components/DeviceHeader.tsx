import { RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import {
  getActiveColorway,
  resolveDeviceArtwork,
} from "@/data/deviceArtwork";
import type { DeviceState } from "../types/headphone";

interface DeviceHeaderProps {
  device: DeviceState;
  theme: "light" | "dark";
  colorways: Record<string, string>;
  busy: boolean;
  onSelectColorway: (deviceId: string, colorwayId: string) => void;
  onRefresh: () => void;
  onDisconnect: () => void;
}

/**
 * macOS-style horizontal capsule battery indicator.
 */
function MacBatteryIndicator({
  label,
  percent,
}: {
  label?: string;
  percent: number | null;
}) {
  const clamped = percent === null ? 0 : Math.max(0, Math.min(100, percent));
  const fillColor =
    percent === null
      ? "var(--border)"
      : percent <= 20
      ? "var(--crimson)"
      : "var(--text-ink)";

  return (
    <div className="inline-flex items-center gap-1.5">
      {label && (
        <span
          className="text-xs font-medium"
          style={{ color: "var(--text-muted)" }}
        >
          {label}
        </span>
      )}
      <div className="inline-flex items-center">
        <div
          className="relative flex h-[13px] w-[24px] items-center rounded-[3.5px] border p-[1.5px]"
          style={{ borderColor: "var(--text-muted)" }}
        >
          <div
            className="h-full rounded-[1.5px] transition-[width] duration-300"
            style={{
              width: `${clamped}%`,
              backgroundColor: fillColor,
            }}
          />
        </div>
        <div
          className="ml-[1px] h-[5px] w-[2px] rounded-r-[1px]"
          style={{ backgroundColor: "var(--text-muted)" }}
        />
      </div>
      <span
        className="text-[13.5px] font-semibold tabular-nums xl:text-sm"
        style={{ color: "var(--text-ink)" }}
      >
        {percent !== null ? `${percent}%` : "—"}
      </span>
    </div>
  );
}

export function DeviceHeader({
  device,
  theme,
  colorways,
  busy,
  onSelectColorway,
  onRefresh,
  onDisconnect,
}: DeviceHeaderProps) {
  const isTws =
    device.battery.rightPercent !== null || device.battery.casePercent !== null;
  const artwork = resolveDeviceArtwork(
    device.deviceName,
    device.capabilities.modelName
  );
  const activeColorway = getActiveColorway(artwork, device.deviceId, colorways);
  const imageSrc =
    activeColorway?.src ?? (theme === "dark" ? "/logo-dark.png" : "/logo-light.png");

  return (
    <section className="settings-group flex flex-wrap items-center justify-between gap-4 px-5 py-3 xl:px-6 xl:py-3.5">
      <div className="flex items-center gap-4 xl:gap-6">
        {/* Realistic 3D product render (floating cleanly like macOS Bluetooth Settings) */}
        <div className="relative flex h-24 w-24 shrink-0 items-center justify-center xl:h-30 xl:w-30">
          <img
            src={imageSrc}
            alt={`${device.capabilities.brand} ${device.capabilities.modelName}`}
            draggable={false}
            className={`h-full w-full object-contain ${
              activeColorway
                ? "drop-shadow-[0_6px_14px_rgba(0,0,0,0.22)]"
                : "rounded-2xl"
            }`}
          />
        </div>

        <div className="flex flex-col gap-1.5">
          <h2
            className="text-xl font-semibold tracking-tight xl:text-2xl"
            style={{ color: "var(--text-ink)" }}
          >
            {device.capabilities.brand} {device.capabilities.modelName}
          </h2>

          <div
            className="flex flex-wrap items-center gap-2 text-[13px] xl:text-sm"
            style={{ color: "var(--text-muted)" }}
          >
            <span style={{ color: "var(--text-primary)" }}>Connected</span>
            {device.capabilities.supportsFirmwareVersion && (
              <>
                <span>·</span>
                <span className="tabular-nums">
                  Firmware {device.firmwareVersion ?? "—"}
                </span>
              </>
            )}
            <span>·</span>
            <span className="uppercase">{device.capabilities.transport}</span>
          </div>

          <div className="mt-0.5 flex flex-wrap items-center gap-4">
            {device.capabilities.supportsBattery && (
              <div className="flex flex-wrap items-center gap-3.5">
                {isTws ? (
                  <>
                    <MacBatteryIndicator label="L" percent={device.battery.primaryPercent} />
                    <MacBatteryIndicator label="R" percent={device.battery.rightPercent} />
                    {device.battery.casePercent !== null && (
                      <MacBatteryIndicator label="Case" percent={device.battery.casePercent} />
                    )}
                  </>
                ) : (
                  <MacBatteryIndicator percent={device.battery.primaryPercent} />
                )}
              </div>
            )}

            {/* Apple-style colorway swatches when the model has multiple finishes */}
            {artwork && artwork.colorways.length > 1 && (
              <div
                className="flex items-center gap-1.5 border-l pl-3.5"
                style={{ borderColor: "var(--border-subtle)" }}
                role="radiogroup"
                aria-label="Headphone colorway"
              >
                {artwork.colorways.map((cw) => {
                  const selected = cw.id === activeColorway?.id;
                  return (
                    <Tooltip key={cw.id}>
                      <TooltipTrigger asChild>
                        <button
                          type="button"
                          role="radio"
                          aria-checked={selected}
                          aria-label={cw.label}
                          onClick={() => onSelectColorway(device.deviceId, cw.id)}
                          className="flex h-[18px] w-[18px] cursor-pointer items-center justify-center rounded-full transition-transform duration-150 hover:scale-110"
                          style={{
                            boxShadow: selected
                              ? "0 0 0 1.5px var(--bg-surface), 0 0 0 3px var(--accent)"
                              : "0 0 0 1px var(--border-control)",
                            backgroundColor: cw.swatch,
                          }}
                        />
                      </TooltipTrigger>
                      <TooltipContent>{cw.label}</TooltipContent>
                    </Tooltip>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </div>

      {/* macOS action buttons */}
      <div className="flex items-center gap-2">
        <Button
          type="button"
          variant="macos"
          onClick={onRefresh}
          disabled={busy}
        >
          <RefreshCw className={`h-3.5 w-3.5 ${busy ? "animate-spin" : ""}`} />
          Sync
        </Button>
        <Button
          type="button"
          variant="macos"
          onClick={onDisconnect}
          disabled={busy}
        >
          Disconnect
        </Button>
      </div>
    </section>
  );
}
