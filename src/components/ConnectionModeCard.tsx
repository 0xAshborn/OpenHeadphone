import type { ConnectionModeOption } from "../types/headphone";

interface ConnectionModeCardProps {
  modes: ConnectionModeOption[];
  activeMode: string | null;
  busy: boolean;
  onSelect: (modeId: string) => void;
}

export function ConnectionModeCard({
  modes,
  activeMode,
  busy,
  onSelect,
}: ConnectionModeCardProps) {
  if (modes.length === 0) return null;

  return (
    <section className="settings-group h-full">
      <div className="px-4 py-3.5 xl:px-5 xl:py-4">
        <span
          className="block text-sm font-semibold xl:text-[15px]"
          style={{ color: "var(--text-ink)" }}
        >
          Connection & Latency
        </span>

        <div className="mt-3 flex flex-col gap-3 xl:mt-3.5 xl:gap-3.5">
          {modes.map((mode) => {
            const active = activeMode === mode.id;
            return (
              <button
                key={mode.id}
                type="button"
                role="radio"
                aria-checked={active}
                disabled={busy}
                onClick={() => onSelect(mode.id)}
                className="flex cursor-pointer items-start gap-3 text-left transition-opacity duration-150 hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
              >
                <span
                  className="mt-0.5 flex h-[22px] w-[22px] shrink-0 items-center justify-center rounded-full border-[1.5px] transition-colors duration-150"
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

                <div className="flex flex-col leading-snug">
                  <span
                    className="text-[13.5px] xl:text-[14.5px]"
                    style={{
                      color: active ? "var(--text-ink)" : "var(--text-primary)",
                      fontWeight: active ? 600 : 500,
                    }}
                  >
                    {mode.label}
                  </span>
                  {mode.description && (
                    <span
                      className="mt-0.5 text-xs xl:text-[13px]"
                      style={{ color: "var(--text-muted)" }}
                    >
                      {mode.description}
                    </span>
                  )}
                </div>
              </button>
            );
          })}
        </div>
      </div>
    </section>
  );
}
