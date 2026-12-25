import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Moon, Square, Sun, X } from "lucide-react";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { isTauriRuntime } from "../services/api";

interface TitleBarProps {
  theme: "light" | "dark";
  activeDeviceLabel: string | null;
  batteryPercent: number | null;
  onToggleTheme: () => void;
}

export function TitleBar({
  theme,
  activeDeviceLabel,
  batteryPercent,
  onToggleTheme,
}: TitleBarProps) {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    const win = getCurrentWindow();
    win.isMaximized().then(setMaximized).catch(() => {});
    const unlistenPromise = win.onResized(() => {
      win.isMaximized().then(setMaximized).catch(() => {});
    });
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  const handleMinimize = () => {
    if (isTauriRuntime()) getCurrentWindow().minimize().catch(() => {});
  };

  const handleToggleMaximize = async () => {
    if (!isTauriRuntime()) return;
    const win = getCurrentWindow();
    await win.toggleMaximize().catch(() => {});
    win.isMaximized().then(setMaximized).catch(() => {});
  };

  const handleClose = () => {
    if (isTauriRuntime()) getCurrentWindow().close().catch(() => {});
  };

  return (
    <header
      data-tauri-drag-region
      className="flex h-10 shrink-0 select-none items-center justify-between border-b pl-3.5"
      style={{
        backgroundColor: "var(--bg-rail)",
        borderColor: "var(--border)",
      }}
    >
      {/* Left: Brand mark + active device summary */}
      <div data-tauri-drag-region className="flex items-center gap-2.5">
        <div
          className="flex h-6 w-6 shrink-0 items-center justify-center overflow-hidden rounded-md border"
          style={{
            backgroundColor: "var(--bg-surface)",
            borderColor: "var(--border)",
          }}
        >
          <img
            src={theme === "dark" ? "/logo-dark.png" : "/logo-light.png"}
            alt="OpenHeadphone"
            draggable={false}
            className="h-full w-full object-contain"
          />
        </div>
        <span
          data-tauri-drag-region
          className="text-[13px] font-semibold tracking-tight"
          style={{
            fontFamily: "var(--font-display)",
            color: "var(--text-ink)",
          }}
        >
          OpenHeadphone
        </span>

        {activeDeviceLabel && (
          <div
            data-tauri-drag-region
            className="ml-1 hidden items-center gap-1.5 text-xs sm:inline-flex"
            style={{ color: "var(--text-muted)" }}
          >
            <span>—</span>
            <span style={{ color: "var(--text-primary)" }}>{activeDeviceLabel}</span>
            {batteryPercent !== null && (
              <span className="tabular-nums" style={{ color: "var(--text-muted)" }}>
                · {batteryPercent}%
              </span>
            )}
          </div>
        )}
      </div>

      {/* Right: Theme switch + Native window controls */}
      <div className="flex h-full items-center">
        <Tooltip>
          <TooltipTrigger asChild>
            <button
              type="button"
              onClick={onToggleTheme}
              aria-label={theme === "light" ? "Switch to dark mode" : "Switch to light mode"}
              className="mr-1.5 flex h-7 w-7 cursor-pointer items-center justify-center rounded-md transition-colors duration-150 hover:bg-black/5 dark:hover:bg-white/10"
              style={{ color: "var(--text-muted)" }}
            >
              {theme === "light" ? (
                <Moon className="h-3.5 w-3.5" />
              ) : (
                <Sun className="h-3.5 w-3.5" />
              )}
            </button>
          </TooltipTrigger>
          <TooltipContent>
            {theme === "light" ? "Dark Mode" : "Light Mode"}
          </TooltipContent>
        </Tooltip>

        <button
          type="button"
          onClick={handleMinimize}
          aria-label="Minimize"
          className="flex h-full w-11 cursor-pointer items-center justify-center transition-colors duration-100 hover:bg-black/5 dark:hover:bg-white/10"
          style={{ color: "var(--text-muted)" }}
        >
          <Minus className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={handleToggleMaximize}
          aria-label={maximized ? "Restore" : "Maximize"}
          className="flex h-full w-11 cursor-pointer items-center justify-center transition-colors duration-100 hover:bg-black/5 dark:hover:bg-white/10"
          style={{ color: "var(--text-muted)" }}
        >
          {maximized ? <Copy className="h-3 w-3" /> : <Square className="h-3 w-3" />}
        </button>

        <Tooltip>
          <TooltipTrigger asChild>
            <button
              type="button"
              onClick={handleClose}
              aria-label="Minimize to system tray"
              className="win-close-btn flex h-full w-11 cursor-pointer items-center justify-center transition-colors duration-100"
              style={{ color: "var(--text-muted)" }}
            >
              <X className="h-4 w-4" />
            </button>
          </TooltipTrigger>
          <TooltipContent>Minimize to System Tray</TooltipContent>
        </Tooltip>
      </div>
    </header>
  );
}
