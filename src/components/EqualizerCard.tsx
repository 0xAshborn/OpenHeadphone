import { useEffect, useMemo, useRef, useState } from "react";
import { Check, RotateCcw, Save, Sliders, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { CustomEqConfig, EqPresetOption } from "../types/headphone";

interface SavedEqProfile {
  id: string;
  name: string;
  gains: number[];
}

interface EqualizerCardProps {
  driverId: string;
  presets: EqPresetOption[];
  activePreset: string | null;
  customEq: CustomEqConfig | null;
  customGainsDb: number[];
  busy: boolean;
  onSelectPreset: (presetId: string) => void;
  onApplyCustomEq: (gainsDb: number[]) => void;
}

function storageKey(driverId: string) {
  return `openheadphone:eq-profiles:${driverId}`;
}

function loadSavedProfiles(driverId: string, bandCount: number): SavedEqProfile[] {
  try {
    const raw = localStorage.getItem(storageKey(driverId));
    if (!raw) return [];
    const parsed = JSON.parse(raw) as SavedEqProfile[];
    return parsed.filter((p) => Array.isArray(p.gains) && p.gains.length === bandCount);
  } catch {
    return [];
  }
}

function snapGain(value: number, minDb: number, maxDb: number, stepDb: number): number {
  const clamped = Math.max(minDb, Math.min(maxDb, value));
  const snapped = Math.round(clamped / stepDb) * stepDb;
  return Number(snapped.toFixed(2));
}

/** macOS-inspired vertical EQ fader with center-origin blue fill & white raised knob. */
function VerticalEqFader({
  label,
  hz,
  value,
  minDb,
  maxDb,
  stepDb,
  disabled,
  onChange,
}: {
  label: string;
  hz: number;
  value: number;
  minDb: number;
  maxDb: number;
  stepDb: number;
  disabled: boolean;
  onChange: (next: number) => void;
}) {
  const trackRef = useRef<HTMLDivElement>(null);
  const range = maxDb - minDb || 1;
  const pct = ((value - minDb) / range) * 100;
  const zeroPct = ((0 - minDb) / range) * 100;
  const fillBottom = Math.min(pct, zeroPct);
  const fillHeight = Math.abs(pct - zeroPct);

  const updateFromClientY = (clientY: number) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = 1 - (clientY - rect.top) / rect.height;
    const raw = minDb + ratio * range;
    onChange(snapGain(raw, minDb, maxDb, stepDb));
  };

  return (
    <div
      className="flex select-none flex-col items-center gap-1 rounded-xl border px-1 py-1.5 xl:gap-1.5 xl:px-2 xl:py-2"
      style={{
        borderColor: "var(--border-subtle)",
        backgroundColor: "var(--bg-recess)",
      }}
      title={`${hz} Hz — drag or double-click to reset to 0 dB`}
    >
      <span
        className="text-[11px] font-medium tabular-nums xl:text-xs"
        style={{
          color:
            value > 0.05
              ? "var(--accent)"
              : value < -0.05
              ? "var(--crimson-text)"
              : "var(--text-muted)",
        }}
      >
        {value > 0 ? `+${value.toFixed(1)}` : value.toFixed(1)}
      </span>

      <div
        ref={trackRef}
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label={`${hz} Hz gain`}
        aria-valuemin={minDb}
        aria-valuemax={maxDb}
        aria-valuenow={value}
        onDoubleClick={() => !disabled && onChange(0)}
        onPointerDown={(e) => {
          if (disabled) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          updateFromClientY(e.clientY);
        }}
        onPointerMove={(e) => {
          if (disabled || !e.currentTarget.hasPointerCapture(e.pointerId)) return;
          updateFromClientY(e.clientY);
        }}
        onKeyDown={(e) => {
          if (disabled) return;
          if (e.key === "ArrowUp" || e.key === "ArrowRight") {
            e.preventDefault();
            onChange(snapGain(value + stepDb, minDb, maxDb, stepDb));
          } else if (e.key === "ArrowDown" || e.key === "ArrowLeft") {
            e.preventDefault();
            onChange(snapGain(value - stepDb, minDb, maxDb, stepDb));
          } else if (e.key === "0" || e.key === "Home") {
            e.preventDefault();
            onChange(0);
          }
        }}
        className="relative flex h-[72px] w-7 cursor-ns-resize items-center justify-center focus:outline-none xl:h-24 2xl:h-28"
      >
        {/* Recessed track */}
        <div
          className="relative h-full w-[4px] rounded-full"
          style={{ backgroundColor: "var(--switch-off-bg)" }}
        >
          {/* 0 dB center notch */}
          <div
            className="pointer-events-none absolute left-1/2 h-[1px] w-3 -translate-x-1/2"
            style={{
              bottom: `${zeroPct}%`,
              backgroundColor: "var(--text-muted)",
              opacity: 0.4,
            }}
          />

          {/* Active fill bar growing from 0 dB */}
          <div
            className="pointer-events-none absolute inset-x-0 rounded-full"
            style={{
              bottom: `${fillBottom}%`,
              height: `${fillHeight}%`,
              backgroundColor: "var(--accent)",
            }}
          />
        </div>

        {/* Native macOS white circular slider thumb */}
        <div
          className="pointer-events-none absolute left-1/2 h-4 w-4 -translate-x-1/2 translate-y-1/2 rounded-full border bg-white shadow-[0_1px_3px_rgba(0,0,0,0.28)]"
          style={{
            bottom: `${pct}%`,
            borderColor: "rgba(0,0,0,0.12)",
          }}
        />
      </div>

      <span
        className="text-[11px] font-medium tabular-nums xl:text-xs"
        style={{ color: "var(--text-muted)" }}
      >
        {label}
      </span>
    </div>
  );
}

export function EqualizerCard({
  driverId,
  presets,
  activePreset,
  customEq,
  customGainsDb,
  busy,
  onSelectPreset,
  onApplyCustomEq,
}: EqualizerCardProps) {
  const isCustomActive =
    customEq?.customPresetId != null && activePreset === customEq.customPresetId;

  const [tab, setTab] = useState<"presets" | "custom">(
    isCustomActive ? "custom" : "presets"
  );
  const [draftGains, setDraftGains] = useState<number[]>(() =>
    customEq ? customEq.bands.map((_, i) => customGainsDb[i] ?? 0) : []
  );
  const [savedProfiles, setSavedProfiles] = useState<SavedEqProfile[]>([]);
  const [profileName, setProfileName] = useState("");
  const [showSaveInput, setShowSaveInput] = useState(false);
  const [draggingNode, setDraggingNode] = useState<number | null>(null);
  const curveBoxRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!customEq) return;
    setDraftGains(customEq.bands.map((_, i) => customGainsDb[i] ?? 0));
  }, [customEq, customGainsDb]);

  useEffect(() => {
    if (isCustomActive) {
      setTab("custom");
    }
  }, [isCustomActive]);

  useEffect(() => {
    if (!customEq) return;
    setSavedProfiles(loadSavedProfiles(driverId, customEq.bands.length));
  }, [driverId, customEq]);

  const hasUnsavedChanges = useMemo(() => {
    if (!customEq) return false;
    return customEq.bands.some(
      (_, i) => Math.abs((draftGains[i] ?? 0) - (customGainsDb[i] ?? 0)) > 0.01
    );
  }, [customEq, draftGains, customGainsDb]);

  const svgCurve = useMemo(() => {
    if (!customEq || customEq.bands.length === 0) return null;
    const width = 600;
    const height = 116;
    const padX = 24;
    const padY = 16;
    const range = customEq.maxDb - customEq.minDb || 1;
    const count = customEq.bands.length;

    const pts = draftGains.map((g, i) => {
      const x =
        count === 1
          ? width / 2
          : padX + (i / (count - 1)) * (width - padX * 2);
      const norm = (g - customEq.minDb) / range;
      const y = height - padY - norm * (height - padY * 2);
      return { x, y };
    });

    let line = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[i];
      const p1 = pts[i + 1];
      const midX = (p0.x + p1.x) / 2;
      line += ` C ${midX.toFixed(1)} ${p0.y.toFixed(1)}, ${midX.toFixed(1)} ${p1.y.toFixed(1)}, ${p1.x.toFixed(1)} ${p1.y.toFixed(1)}`;
    }
    const zeroY =
      height - padY - ((0 - customEq.minDb) / range) * (height - padY * 2);
    const area = `${line} L ${pts[pts.length - 1].x.toFixed(1)} ${zeroY.toFixed(1)} L ${pts[0].x.toFixed(1)} ${zeroY.toFixed(1)} Z`;

    return { width, height, padY, pts, line, area, zeroY };
  }, [customEq, draftGains]);

  if (presets.length === 0 && !customEq) return null;

  const handleSliderChange = (index: number, value: number) => {
    setDraftGains((prev) => {
      const next = [...prev];
      next[index] = value;
      return next;
    });
  };

  const updateCurveNodeFromClientY = (index: number, clientY: number) => {
    if (!customEq || !svgCurve || !curveBoxRef.current) return;
    const rect = curveBoxRef.current.getBoundingClientRect();
    const usableTop = (svgCurve.padY / svgCurve.height) * rect.height;
    const usableH = ((svgCurve.height - svgCurve.padY * 2) / svgCurve.height) * rect.height;
    const ratio = 1 - (clientY - rect.top - usableTop) / usableH;
    const raw = customEq.minDb + ratio * (customEq.maxDb - customEq.minDb);
    handleSliderChange(
      index,
      snapGain(raw, customEq.minDb, customEq.maxDb, customEq.stepDb)
    );
  };

  const handleResetFlat = () => {
    if (!customEq) return;
    const flat = customEq.bands.map(() => 0);
    setDraftGains(flat);
    onApplyCustomEq(flat);
  };

  const handleSaveProfile = () => {
    const trimmed = profileName.trim();
    if (!trimmed || !customEq) return;
    const next: SavedEqProfile[] = [
      ...savedProfiles.filter((p) => p.name.toLowerCase() !== trimmed.toLowerCase()),
      {
        id: `${Date.now()}`,
        name: trimmed,
        gains: [...draftGains],
      },
    ];
    setSavedProfiles(next);
    localStorage.setItem(storageKey(driverId), JSON.stringify(next));
    setProfileName("");
    setShowSaveInput(false);
  };

  const handleDeleteProfile = (id: string) => {
    const next = savedProfiles.filter((p) => p.id !== id);
    setSavedProfiles(next);
    localStorage.setItem(storageKey(driverId), JSON.stringify(next));
  };

  const handleLoadProfile = (profile: SavedEqProfile) => {
    setDraftGains([...profile.gains]);
    onApplyCustomEq([...profile.gains]);
  };

  const nonCustomPresets = presets.filter(
    (p) => !customEq?.customPresetId || p.id !== customEq.customPresetId
  );

  return (
    <div className="flex flex-1 flex-col">
      <section className="settings-group flex flex-1 flex-col justify-between p-3.5 xl:p-4">
        <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2 xl:mb-3">
          <div className="flex items-center gap-2.5">
            <Sliders className="h-[18px] w-[18px]" style={{ color: "var(--accent)" }} />
            <div>
              <h3
                className="text-sm font-semibold xl:text-[15px]"
                style={{ color: "var(--text-ink)" }}
              >
                Equalizer
              </h3>
              <p className="text-xs xl:text-[13px]" style={{ color: "var(--text-muted)" }}>
                Choose a sound profile or shape the frequency curve directly.
              </p>
            </div>
          </div>

          {customEq && (
            <Tabs
              value={tab}
              onValueChange={(v) => setTab(v as "presets" | "custom")}
            >
              <TabsList>
                <TabsTrigger value="presets">
                  Presets ({nonCustomPresets.length})
                </TabsTrigger>
                <TabsTrigger value="custom">
                  <span>Custom {customEq.bands.length}-Band</span>
                  {isCustomActive && (
                    <span
                      className="h-1.5 w-1.5 rounded-full"
                      style={{ backgroundColor: "var(--accent)" }}
                    />
                  )}
                </TabsTrigger>
              </TabsList>
            </Tabs>
          )}
        </div>

        {tab === "presets" || !customEq ? (
          <div className="grid flex-1 auto-rows-fr grid-cols-2 gap-2.5 sm:grid-cols-3 lg:grid-cols-4 xl:gap-3">
            {nonCustomPresets.map((preset) => {
              const active = activePreset === preset.id;
              return (
                <button
                  key={preset.id}
                  type="button"
                  onClick={() => onSelectPreset(preset.id)}
                  disabled={busy}
                  className={`flex h-full min-h-[46px] cursor-pointer items-center justify-center rounded-xl px-3 py-2.5 text-[13.5px] font-medium transition-[background-color,border-color,color,transform] duration-150 active:scale-[0.985] disabled:cursor-not-allowed disabled:opacity-50 xl:text-[15px] ${
                    active ? "" : "macos-btn"
                  }`}
                  style={
                    active
                      ? {
                          backgroundColor: "var(--accent)",
                          border: "1px solid var(--accent)",
                          color: "var(--accent-on)",
                          boxShadow: "0 1px 3px rgba(0, 122, 255, 0.28)",
                        }
                      : undefined
                  }
                >
                  {preset.label}
                </button>
              );
            })}
          </div>
        ) : (
          <div className="flex flex-1 flex-col justify-between gap-2.5 xl:gap-3">
            {/* Interactive Draggable Frequency Curve (HTML overlay dots stay 1:1 circular at any width) */}
            {svgCurve && (
              <div
                className="relative overflow-hidden rounded-xl border px-2 py-1 xl:px-3.5 xl:py-2"
                style={{
                  borderColor: "var(--border-subtle)",
                  backgroundColor: "var(--bg-recess)",
                }}
              >
                <div
                  ref={curveBoxRef}
                  className="relative h-[72px] w-full select-none xl:h-24 2xl:h-28"
                >
                  <svg
                    viewBox={`0 0 ${svgCurve.width} ${svgCurve.height}`}
                    className="h-full w-full"
                    preserveAspectRatio="none"
                  >
                    <defs>
                      <linearGradient id="eqCurveFill" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stopColor="var(--accent)" stopOpacity="0.24" />
                        <stop offset="100%" stopColor="var(--accent)" stopOpacity="0.02" />
                      </linearGradient>
                    </defs>
                    <line
                      x1="12"
                      y1={svgCurve.zeroY}
                      x2={svgCurve.width - 12}
                      y2={svgCurve.zeroY}
                      stroke="var(--border)"
                      strokeWidth="1"
                      strokeDasharray="4 4"
                      vectorEffect="non-scaling-stroke"
                    />
                    <path d={svgCurve.area} fill="url(#eqCurveFill)" />
                    <path
                      d={svgCurve.line}
                      fill="none"
                      stroke="var(--accent)"
                      strokeWidth="2.25"
                      strokeLinecap="round"
                      vectorEffect="non-scaling-stroke"
                    />
                  </svg>

                  {svgCurve.pts.map((p, idx) => {
                    const leftPct = (p.x / svgCurve.width) * 100;
                    const topPct = (p.y / svgCurve.height) * 100;
                    const active = draggingNode === idx;
                    return (
                      <div
                        key={`pt-${idx}`}
                        role="slider"
                        aria-label={`${customEq.bands[idx]?.hz ?? ""} Hz curve point`}
                        aria-valuemin={customEq.minDb}
                        aria-valuemax={customEq.maxDb}
                        aria-valuenow={draftGains[idx] ?? 0}
                        onDoubleClick={() => !busy && handleSliderChange(idx, 0)}
                        onPointerDown={(e) => {
                          if (busy) return;
                          e.currentTarget.setPointerCapture(e.pointerId);
                          setDraggingNode(idx);
                          updateCurveNodeFromClientY(idx, e.clientY);
                        }}
                        onPointerMove={(e) => {
                          if (busy || !e.currentTarget.hasPointerCapture(e.pointerId)) return;
                          updateCurveNodeFromClientY(idx, e.clientY);
                        }}
                        onPointerUp={() => setDraggingNode(null)}
                        onPointerCancel={() => setDraggingNode(null)}
                        className="absolute flex h-6 w-6 -translate-x-1/2 -translate-y-1/2 cursor-ns-resize items-center justify-center"
                        style={{
                          left: `${leftPct}%`,
                          top: `${topPct}%`,
                        }}
                      >
                        <span
                          className="pointer-events-none block rounded-full border-2 bg-white shadow-[0_1px_2px_rgba(0,0,0,0.22)] transition-transform duration-100"
                          style={{
                            width: active ? "11px" : "9px",
                            height: active ? "11px" : "9px",
                            borderColor: "var(--accent)",
                          }}
                        />
                      </div>
                    );
                  })}
                </div>
              </div>
            )}

            {/* Vertical Band Faders */}
            <div
              className="grid gap-2 xl:gap-3"
              style={{
                gridTemplateColumns: `repeat(${customEq.bands.length}, minmax(0, 1fr))`,
              }}
            >
              {customEq.bands.map((band, idx) => (
                <VerticalEqFader
                  key={band.hz}
                  hz={band.hz}
                  label={band.label}
                  value={draftGains[idx] ?? 0}
                  minDb={customEq.minDb}
                  maxDb={customEq.maxDb}
                  stepDb={customEq.stepDb}
                  disabled={busy}
                  onChange={(v) => handleSliderChange(idx, v)}
                />
              ))}
            </div>

            {/* Actions Row */}
            <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
              <div className="flex flex-wrap items-center gap-2">
                <Button
                  type="button"
                  variant={hasUnsavedChanges || !isCustomActive ? "default" : "macos"}
                  disabled={busy}
                  onClick={() => onApplyCustomEq(draftGains)}
                >
                  <Check className="h-3.5 w-3.5" />
                  {hasUnsavedChanges
                    ? "Apply to Headphones"
                    : isCustomActive
                    ? "Applied (Re-sync)"
                    : "Activate Custom EQ"}
                </Button>

                <Button
                  type="button"
                  variant="macos"
                  disabled={busy}
                  onClick={handleResetFlat}
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                  Reset Flat
                </Button>
              </div>

              {showSaveInput ? (
                <div className="flex items-center gap-1.5">
                  <input
                    type="text"
                    value={profileName}
                    onChange={(e) => setProfileName(e.target.value)}
                    onKeyDown={(e) => e.key === "Enter" && handleSaveProfile()}
                    placeholder="Profile name (e.g. Studio)"
                    className="h-8 w-44 rounded-lg border px-2.5 text-xs focus:outline-none focus:ring-2 focus:ring-[var(--ring)]"
                    style={{
                      borderColor: "var(--border-control)",
                      backgroundColor: "var(--bg-recess)",
                      color: "var(--text-ink)",
                    }}
                  />
                  <Button type="button" variant="default" size="sm" onClick={handleSaveProfile}>
                    Save
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    onClick={() => setShowSaveInput(false)}
                  >
                    Cancel
                  </Button>
                </div>
              ) : (
                <Button
                  type="button"
                  variant="macos"
                  onClick={() => setShowSaveInput(true)}
                >
                  <Save className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
                  Save Profile
                </Button>
              )}
            </div>

            {/* Local Saved Custom Profiles */}
            {savedProfiles.length > 0 && (
              <div
                className="border-t pt-3"
                style={{ borderColor: "var(--border-subtle)" }}
              >
                <span
                  className="mb-2 block text-xs font-medium"
                  style={{ color: "var(--text-muted)" }}
                >
                  Saved Profiles
                </span>
                <div className="flex flex-wrap gap-2">
                  {savedProfiles.map((prof) => (
                    <div
                      key={prof.id}
                      className="macos-btn inline-flex items-center overflow-hidden rounded-lg"
                    >
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => handleLoadProfile(prof)}
                        className="cursor-pointer px-3 py-1.5 text-xs font-medium disabled:opacity-50"
                        style={{ color: "var(--text-ink)" }}
                      >
                        {prof.name}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleDeleteProfile(prof.id)}
                        title="Delete profile"
                        className="cursor-pointer border-l px-2 py-1.5"
                        style={{
                          borderColor: "var(--border-subtle)",
                          color: "var(--text-muted)",
                        }}
                      >
                        <Trash2 className="h-3 w-3" />
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </div>
        )}
      </section>
    </div>
  );
}
