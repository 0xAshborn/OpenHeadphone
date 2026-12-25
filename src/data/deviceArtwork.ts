export interface DeviceColorway {
  id: string;
  label: string;
  swatch: string;
  src: string;
}

export interface DeviceArtwork {
  key: string;
  /** Lowercase substrings checked in order of specificity against device/model name. */
  match: string[];
  colorways: DeviceColorway[];
}

/**
 * Ordered from most specific to least specific so "SonoFlow Pro" matches before "SonoFlow",
 * "Redmi Buds 6 Pro" matches before "Redmi Buds 6", etc.
 */
const ARTWORK_CATALOG: DeviceArtwork[] = [
  // ---- 1MORE ----
  {
    key: "1more-sonoflow-pro",
    match: ["sonoflow pro", "hq51"],
    colorways: [
      { id: "black", label: "Obsidian Black", swatch: "#232428", src: "/devices/1more-sonoflow-pro-black.webp" },
      { id: "midnight", label: "Midnight Blue", swatch: "#2c3f59", src: "/devices/1more-sonoflow-pro-midnight.webp" },
      { id: "platinum", label: "Platinum", swatch: "#d9d6cf", src: "/devices/1more-sonoflow-pro-platinum.webp" },
    ],
  },
  {
    key: "1more-sonoflow-se",
    match: ["sonoflow se", "hc306", "hq30"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-sonoflow-se-black.webp" },
      { id: "blue", label: "Blue", swatch: "#36547a", src: "/devices/1more-sonoflow-se-blue.webp" },
    ],
  },
  {
    key: "1more-sonoflow-s",
    match: ["sonoflow s", "hc905s"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-sonoflow-s-black.webp" },
      { id: "white", label: "White", swatch: "#efefef", src: "/devices/1more-sonoflow-s-white.webp" },
    ],
  },
  {
    key: "1more-sonoflow-qc30",
    match: ["sonoflow qc30", "qc30"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-sonoflow-qc30-black.webp" },
      { id: "silver", label: "Silver", swatch: "#cfd2d7", src: "/devices/1more-sonoflow-qc30-silver.webp" },
    ],
  },
  {
    key: "1more-sonoflow",
    match: ["sonoflow", "hc905"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-sonoflow-black.webp" },
      { id: "blue", label: "Blue", swatch: "#2f4e76", src: "/devices/1more-sonoflow-blue.webp" },
      { id: "silver", label: "Silver", swatch: "#cfd2d7", src: "/devices/1more-sonoflow-silver.webp" },
    ],
  },
  {
    key: "1more-pistonbuds-pro-q30",
    match: ["pistonbuds pro q30", "q30", "ec305"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-pistonbuds-pro-q30-black.webp" },
      { id: "white", label: "White", swatch: "#eceae4", src: "/devices/1more-pistonbuds-pro-q30-white.webp" },
    ],
  },
  {
    key: "1more-pistonbuds-pro",
    match: ["pistonbuds pro", "ec302"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-pistonbuds-pro-black.webp" },
      { id: "white", label: "White", swatch: "#efefe9", src: "/devices/1more-pistonbuds-pro-white.webp" },
    ],
  },
  {
    key: "1more-comfobuds-mini",
    match: ["comfobuds mini", "es603"],
    colorways: [
      { id: "black", label: "Obsidian Black", swatch: "#232428", src: "/devices/1more-comfobuds-mini-black.webp" },
      { id: "mica", label: "Mica White", swatch: "#eceae4", src: "/devices/1more-comfobuds-mini-mica.webp" },
      { id: "vermilion", label: "Vermilion Red", swatch: "#c93b32", src: "/devices/1more-comfobuds-mini-vermilion.webp" },
    ],
  },
  {
    key: "1more-comfobuds-pro",
    match: ["comfobuds pro", "es901"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-comfobuds-pro-black.webp" },
      { id: "white", label: "White", swatch: "#efefef", src: "/devices/1more-comfobuds-pro-white.webp" },
      { id: "aurora", label: "Aurora Blue", swatch: "#3b6291", src: "/devices/1more-comfobuds-pro-aurora.webp" },
    ],
  },
  {
    key: "1more-aero",
    match: ["aero", "es903"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-aero-black.webp" },
      { id: "white", label: "White", swatch: "#f0f0ec", src: "/devices/1more-aero-white.webp" },
    ],
  },
  {
    key: "1more-evo",
    match: ["1more evo", "eh902"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-evo-black.webp" },
    ],
  },
  {
    key: "1more-g50",
    match: ["g50"],
    colorways: [{ id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-g50-black.webp" }],
  },
  {
    key: "1more-hq20",
    match: ["hq20"],
    colorways: [{ id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-hq20-black.webp" }],
  },
  {
    key: "1more-hq31",
    match: ["hq31"],
    colorways: [{ id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-hq31-black.webp" }],
  },
  {
    key: "1more-hq36",
    match: ["hq36"],
    colorways: [{ id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-hq36-black.webp" }],
  },
  {
    key: "1more-hq60",
    match: ["hq60"],
    colorways: [{ id: "black", label: "Black", swatch: "#232428", src: "/devices/1more-hq60-black.webp" }],
  },

  // ---- Xiaomi / Redmi Buds ----
  {
    key: "redmi-buds-3-pro",
    match: ["redmi buds 3 pro"],
    colorways: [
      { id: "black", label: "Graphite Black", swatch: "#222327", src: "/devices/redmi-buds-3-pro-black.webp" },
      { id: "gray", label: "Glacier Gray", swatch: "#c5cdd4", src: "/devices/redmi-buds-3-pro-gray.webp" },
    ],
  },
  {
    key: "redmi-buds-4-active",
    match: ["redmi buds 4 active", "m2232e1"],
    colorways: [
      { id: "black", label: "Black", swatch: "#1f2024", src: "/devices/redmi-buds-4-active-black.webp" },
    ],
  },
  {
    key: "redmi-buds-4-pro",
    match: ["redmi buds 4 pro"],
    colorways: [
      { id: "black", label: "Midnight Black", swatch: "#202226", src: "/devices/redmi-buds-4-pro-black.webp" },
      { id: "white", label: "Moon White", swatch: "#f1f2f4", src: "/devices/redmi-buds-4-pro-white.webp" },
    ],
  },
  {
    key: "redmi-buds-5-pro",
    match: ["redmi buds 5 pro"],
    colorways: [
      { id: "black", label: "Midnight Black", swatch: "#202227", src: "/devices/redmi-buds-5-pro-black.webp" },
      { id: "white", label: "Moonlight White", swatch: "#eff0f2", src: "/devices/redmi-buds-5-pro-white.webp" },
      { id: "purple", label: "Aurora Purple", swatch: "#8f83b8", src: "/devices/redmi-buds-5-pro-purple.webp" },
    ],
  },
  {
    key: "redmi-buds-5",
    match: ["redmi buds 5"],
    colorways: [
      { id: "white", label: "White", swatch: "#f2f3f5", src: "/devices/redmi-buds-5-white.webp" },
      { id: "blue", label: "Sky Blue", swatch: "#9ec4df", src: "/devices/redmi-buds-5-blue.webp" },
    ],
  },
  {
    key: "redmi-buds-6-pro",
    match: ["redmi buds 6 pro"],
    colorways: [
      { id: "black", label: "Space Black", swatch: "#212226", src: "/devices/redmi-buds-6-pro-black.webp" },
      { id: "white", label: "Glacier White", swatch: "#f0f1f3", src: "/devices/redmi-buds-6-pro-white.webp" },
      { id: "purple", label: "Lavender Purple", swatch: "#9c90c4", src: "/devices/redmi-buds-6-pro-purple.webp" },
    ],
  },
  {
    key: "redmi-buds-6-active",
    match: ["redmi buds 6 active"],
    colorways: [
      { id: "white", label: "White", swatch: "#efeff1", src: "/devices/redmi-buds-6-active-white.webp" },
      { id: "blue", label: "Blue", swatch: "#8ebce0", src: "/devices/redmi-buds-6-active-blue.webp" },
      { id: "pink", label: "Pink", swatch: "#f0c5c5", src: "/devices/redmi-buds-6-active-pink.webp" },
    ],
  },
  {
    key: "redmi-buds-6-lite",
    match: ["redmi buds 6 lite"],
    colorways: [
      { id: "white", label: "White", swatch: "#f0f1f3", src: "/devices/redmi-buds-6-lite-white.webp" },
      { id: "blue", label: "Blue", swatch: "#a6cbe5", src: "/devices/redmi-buds-6-lite-blue.webp" },
    ],
  },
  {
    key: "redmi-buds-6",
    match: ["redmi buds 6"],
    colorways: [
      { id: "white", label: "Cloud White", swatch: "#f1f2f4", src: "/devices/redmi-buds-6-white.webp" },
      { id: "green", label: "Coral Green", swatch: "#b3d9c8", src: "/devices/redmi-buds-6-green.webp" },
    ],
  },
  {
    key: "redmi-buds-8-active",
    match: ["redmi buds 8 active"],
    colorways: [
      { id: "black", label: "Black", swatch: "#202125", src: "/devices/redmi-buds-8-active-black.webp" },
      { id: "white", label: "White", swatch: "#eff0f2", src: "/devices/redmi-buds-8-active-white.webp" },
      { id: "blue", label: "Midnight Blue", swatch: "#233860", src: "/devices/redmi-buds-8-active-blue.webp" },
    ],
  },
  {
    key: "redmi-buds-8",
    match: ["redmi buds 8"],
    colorways: [
      { id: "white", label: "White", swatch: "#f0f1f3", src: "/devices/redmi-buds-8-white.webp" },
    ],
  },
];

const COLORWAY_STORAGE_KEY = "openheadphone:device-colorways";

export function resolveDeviceArtwork(
  bluetoothName?: string | null,
  modelName?: string | null
): DeviceArtwork | null {
  const haystack = `${bluetoothName ?? ""} ${modelName ?? ""}`.toLowerCase();
  for (const entry of ARTWORK_CATALOG) {
    if (entry.match.some((token) => haystack.includes(token))) {
      return entry;
    }
  }
  return null;
}

export function loadSavedColorways(): Record<string, string> {
  try {
    const raw = localStorage.getItem(COLORWAY_STORAGE_KEY);
    if (!raw) return {};
    return JSON.parse(raw) as Record<string, string>;
  } catch {
    return {};
  }
}

export function persistColorway(deviceId: string, colorwayId: string): Record<string, string> {
  const current = loadSavedColorways();
  const next = { ...current, [deviceId]: colorwayId };
  try {
    localStorage.setItem(COLORWAY_STORAGE_KEY, JSON.stringify(next));
  } catch {
    // ignore storage errors
  }
  return next;
}

export function getActiveColorway(
  artwork: DeviceArtwork | null,
  deviceId: string,
  savedMap: Record<string, string>
): DeviceColorway | null {
  if (!artwork || artwork.colorways.length === 0) return null;
  const savedId = savedMap[deviceId];
  return (
    artwork.colorways.find((c) => c.id === savedId) ?? artwork.colorways[0]
  );
}
