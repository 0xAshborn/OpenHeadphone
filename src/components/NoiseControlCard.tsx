import { ChevronsUpDown, Ear, Shield, VolumeX } from "lucide-react";
import type { NoiseModeOption } from "../types/headphone";

interface NoiseControlCardProps {
  modes: NoiseModeOption[];
  activeMode: string | null;
  busy: boolean;
  onSelect: (modeId: string) => void;
}

function modeIcon(id: string, className = "h-4 w-4") {
  if (id.includes("anc")) return <Shield className={className} />;
  if (id.includes("trans") || id.includes("ambient"))
    return <Ear className={className} />;
  return <VolumeX className={className} />;
}

export function NoiseControlCard({
  modes,
  activeMode,
  busy,
  onSelect,
}: NoiseControlCardProps) {
  if (modes.length === 0) return null;

  const currentMode = modes.find((m) => m.id === activeMode) ?? modes[0];

  return (
    <section className="settings-group flex h-full flex-col justify-between">
      {/* Row 1: Inline macOS dropdown row */}
      <div className="settings-row">
        <span
          className="text-sm font-semibold xl:text-[15px]"
          style={{ color: "var(--text-ink)" }}
        >
          Noise Control
        </span>

        <div className="settings-select-wrap">
          <span
            className="pointer-events-none mr-1 flex items-center"
            style={{ color: "var(--text-primary)" }}
          >
            {modeIcon(currentMode.id, "h-4 w-4")}
          </span>
          <select
            aria-label="Noise Control"
            value={activeMode ?? currentMode.id}
            disabled={busy}
            onChange={(e) => onSelect(e.target.value)}
            className="settings-select text-[13px] xl:text-sm"
          >
            {modes.map((mode) => (
              <option key={mode.id} value={mode.id}>
                {mode.label}
              </option>
            ))}
          </select>
          <ChevronsUpDown
            className="pointer-events-none absolute right-1.5 h-3.5 w-3.5"
            style={{ color: "var(--text-muted)" }}
          />
        </div>
      </div>

      {/* Row 2: macOS radio selector row */}
      <div className="settings-divider flex flex-1 items-center px-4 py-4 xl:px-6 xl:py-5">
        <div
          className="grid w-full gap-2 xl:gap-4"
          style={{
            gridTemplateColumns: `repeat(${modes.length}, minmax(0, 1fr))`,
          }}
        >
          {modes.map((mode) => {
            const active = activeMode === mode.id;
            return (
              <button
                key={mode.id}
                type="button"
                role="radio"
                aria-checked={active}
                onClick={() => onSelect(mode.id)}
                disabled={busy}
                className="group flex cursor-pointer flex-col items-center gap-2 rounded-xl py-2 transition-opacity duration-150 hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
              >
                <span
                  style={{
                    color: active ? "var(--accent)" : "var(--text-muted)",
                  }}
                >
                  {modeIcon(mode.id, "h-6 w-6")}
                </span>
                <span
                  className="text-[13px] font-medium xl:text-[14px]"
                  style={{
                    color: active ? "var(--text-ink)" : "var(--text-primary)",
                  }}
                >
                  {mode.label}
                </span>
                <span
                  className="mt-0.5 flex h-[22px] w-[22px] items-center justify-center rounded-full border-[1.5px] transition-colors duration-150"
                  style={{
                    backgroundColor: active
                      ? "var(--accent)"
                      : "var(--bg-control)",
                    borderColor: active
                      ? "var(--accent)"
                      : "var(--text-muted)",
                  }}
                >
                  {active && (
                    <span className="h-2 w-2 rounded-full bg-white" />
                  )}
                </span>
              </button>
            );
          })}
        </div>
      </div>
    </section>
  );
}
