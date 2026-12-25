import { Terminal, Trash2, X } from "lucide-react";
import type { ProtocolLogEntry } from "../types/headphone";

interface ProtocolConsoleProps {
  logs: ProtocolLogEntry[];
  onClear: () => void;
  onClose?: () => void;
}

export function ProtocolConsole({ logs, onClear, onClose }: ProtocolConsoleProps) {
  return (
    <section
      className="flex shrink-0 flex-col border-t"
      style={{
        borderColor: "var(--border)",
        backgroundColor: "var(--bg-surface)",
      }}
    >
      <div
        className="flex items-center justify-between border-b px-4 py-2"
        style={{ borderColor: "var(--border-subtle)" }}
      >
        <div className="flex items-center gap-2 text-xs font-medium" style={{ color: "var(--text-ink)" }}>
          <Terminal className="h-3.5 w-3.5" style={{ color: "var(--signal)" }} />
          <span>Protocol Inspector (TX / RX Hex)</span>
          <span className="tabular-nums text-[11px]" style={{ color: "var(--text-muted)" }}>
            ({logs.length} frames)
          </span>
        </div>

        <div className="flex items-center gap-2">
          {logs.length > 0 && (
            <button
              type="button"
              onClick={onClear}
              className="inline-flex items-center gap-1 rounded px-2 py-0.5 text-[11px] transition-opacity hover:opacity-80"
              style={{ color: "var(--text-muted)" }}
            >
              <Trash2 className="h-3 w-3" />
              Clear
            </button>
          )}
          {onClose && (
            <button
              type="button"
              onClick={onClose}
              aria-label="Close protocol inspector"
              className="rounded p-1 transition-opacity hover:opacity-80"
              style={{ color: "var(--text-muted)" }}
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      <div
        className="max-h-40 overflow-y-auto px-4 py-2 font-mono text-[11px]"
        style={{ backgroundColor: "var(--bg-recess)" }}
      >
        {logs.length === 0 ? (
          <div className="py-3 text-center" style={{ color: "var(--text-muted)" }}>
            Connect a headphone to inspect live Bluetooth protocol frames.
          </div>
        ) : (
          <div className="flex flex-col gap-1">
            {logs.map((entry, idx) => (
              <div
                key={idx}
                className="flex flex-wrap items-baseline gap-2 leading-relaxed"
              >
                <span style={{ color: "var(--text-muted)" }}>{entry.timestamp}</span>
                <span
                  className="rounded px-1.5 py-0.5 text-[10px] font-bold uppercase"
                  style={{
                    backgroundColor:
                      entry.direction === "tx"
                        ? "var(--crimson-soft)"
                        : entry.direction === "rx"
                        ? "var(--signal-soft)"
                        : "var(--bg-surface)",
                    color:
                      entry.direction === "tx"
                        ? "var(--crimson-text)"
                        : entry.direction === "rx"
                        ? "var(--signal)"
                        : "var(--text-muted)",
                  }}
                >
                  {entry.direction}
                </span>
                <span style={{ color: "var(--text-ink)" }}>{entry.summary}</span>
                {entry.hex && (
                  <span className="break-all" style={{ color: "var(--text-muted)" }}>
                    {entry.hex}
                  </span>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
