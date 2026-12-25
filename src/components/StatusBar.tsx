import { Terminal } from "lucide-react";
import { Button } from "@/components/ui/button";

interface StatusBarProps {
  connectedLabel: string | null;
  statusMessage: string | null;
  logCount: number;
  consoleOpen: boolean;
  onToggleConsole: () => void;
}

export function StatusBar({
  connectedLabel,
  statusMessage,
  logCount,
  consoleOpen,
  onToggleConsole,
}: StatusBarProps) {
  return (
    <footer
      className="flex h-9 shrink-0 select-none items-center justify-between border-t px-4 text-xs"
      style={{
        backgroundColor: "var(--bg-rail)",
        borderColor: "var(--border)",
        color: "var(--text-muted)",
      }}
    >
      <div className="flex items-center gap-3 overflow-hidden">
        <span className="inline-flex shrink-0 items-center gap-2">
          <span
            className="h-2 w-2 rounded-full"
            style={{
              backgroundColor: connectedLabel ? "var(--signal)" : "var(--text-muted)",
            }}
          />
          <span style={{ color: connectedLabel ? "var(--text-primary)" : "var(--text-muted)" }}>
            {connectedLabel ?? "No active Bluetooth session"}
          </span>
        </span>

        {statusMessage && (
          <span
            className="truncate border-l pl-3 font-medium"
            style={{
              borderColor: "var(--border)",
              color: "var(--accent)",
            }}
          >
            {statusMessage}
          </span>
        )}
      </div>

      <Button
        type="button"
        variant={consoleOpen ? "default" : "macos"}
        size="sm"
        onClick={onToggleConsole}
        className="h-6 px-2.5 text-[11px]"
      >
        <Terminal className="h-3 w-3" />
        <span>Protocol Inspector</span>
        <span className="tabular-nums opacity-80">({logCount})</span>
      </Button>
    </footer>
  );
}
