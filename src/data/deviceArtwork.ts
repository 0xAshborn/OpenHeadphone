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
    match: ["pistonbuds pro q30", "1more q30", "ec305"],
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
      { id: "white", label: "White", swatch: "#f0f1f3", src: "/devices/redmi-buds-4-active-white.webp" },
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

  // ---- Anker / Soundcore ----
  {
    key: "soundcore-space-q45",
    match: ["space q45", "soundcore q45"],
    colorways: [
      { id: "black", label: "Black", swatch: "#222429", src: "/devices/soundcore-space-q45-black.webp" },
      { id: "white", label: "White", swatch: "#ebeae5", src: "/devices/soundcore-space-q45-white.webp" },
      { id: "blue", label: "Blue", swatch: "#273852", src: "/devices/soundcore-space-q45-blue.webp" },
    ],
  },
  {
    key: "soundcore-space-one",
    match: ["space one"],
    colorways: [
      { id: "black", label: "Jet Black", swatch: "#222428", src: "/devices/soundcore-space-one-black.webp" },
      { id: "latte-cream", label: "Latte Cream", swatch: "#dfd5c6", src: "/devices/soundcore-space-one-latte-cream.webp" },
      { id: "sky-blue", label: "Sky Blue", swatch: "#9ebcd3", src: "/devices/soundcore-space-one-sky-blue.webp" },
    ],
  },
  {
    key: "soundcore-life-q35",
    match: ["life q35", "soundcore q35"],
    colorways: [
      { id: "navy", label: "Navy Blue", swatch: "#283956", src: "/devices/soundcore-life-q35-navy.webp" },
      { id: "pink", label: "Pink", swatch: "#e4bcc0", src: "/devices/soundcore-life-q35-pink.webp" },
    ],
  },
  {
    key: "soundcore-life-q30",
    match: ["life q30", "soundcore q30"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/soundcore-life-q30-black.webp" },
      { id: "navy", label: "Navy Blue", swatch: "#273955", src: "/devices/soundcore-life-q30-navy.webp" },
      { id: "pink", label: "Sakura Pink", swatch: "#e7bcc0", src: "/devices/soundcore-life-q30-pink.webp" },
    ],
  },
  {
    key: "soundcore-q20i",
    match: ["q20i"],
    colorways: [
      { id: "black", label: "Black", swatch: "#222428", src: "/devices/soundcore-q20i-black.webp" },
      { id: "white", label: "White", swatch: "#eae8e2", src: "/devices/soundcore-q20i-white.webp" },
      { id: "blue", label: "Blue", swatch: "#273954", src: "/devices/soundcore-q20i-blue.webp" },
    ],
  },
  {
    key: "soundcore-liberty-4-nc",
    match: ["liberty 4 nc"],
    colorways: [
      { id: "navy", label: "Navy Blue", swatch: "#253756", src: "/devices/soundcore-liberty-4-nc-navy.webp" },
      { id: "clear-white", label: "Clear White", swatch: "#eff0f2", src: "/devices/soundcore-liberty-4-nc-clear-white.webp" },
      { id: "light-blue", label: "Light Blue", swatch: "#96b8d5", src: "/devices/soundcore-liberty-4-nc-light-blue.webp" },
      { id: "pastel-pink", label: "Pastel Pink", swatch: "#e5b5b8", src: "/devices/soundcore-liberty-4-nc-pastel-pink.webp" },
    ],
  },
  {
    key: "soundcore-liberty-4",
    match: ["liberty 4"],
    colorways: [
      { id: "cloud-white", label: "Cloud White", swatch: "#eeede8", src: "/devices/soundcore-liberty-4-cloud-white.webp" },
      { id: "sky-blue", label: "Sky Blue", swatch: "#7ca8cc", src: "/devices/soundcore-liberty-4-sky-blue.webp" },
    ],
  },
  {
    key: "soundcore-liberty-3-pro",
    match: ["liberty 3 pro"],
    colorways: [
      { id: "black", label: "Midnight Black", swatch: "#222428", src: "/devices/soundcore-liberty-3-pro-black.webp" },
      { id: "frost", label: "Frost White", swatch: "#eceae4", src: "/devices/soundcore-liberty-3-pro-frost.webp" },
      { id: "fog", label: "Fog Gray", swatch: "#b3b6bc", src: "/devices/soundcore-liberty-3-pro-fog.webp" },
      { id: "dusk", label: "Dusk Purple", swatch: "#4d4666", src: "/devices/soundcore-liberty-3-pro-dusk.webp" },
    ],
  },
  {
    key: "soundcore-space-a40",
    match: ["space a40"],
    colorways: [
      { id: "black", label: "Black", swatch: "#23252a", src: "/devices/soundcore-space-a40-black.webp" },
      { id: "white", label: "White", swatch: "#f0f0ee", src: "/devices/soundcore-space-a40-white.webp" },
      { id: "navy", label: "Navy Blue", swatch: "#283a59", src: "/devices/soundcore-space-a40-navy.webp" },
    ],
  },

  // ---- Sony ----
  {
    key: "sony-wh-1000xm6",
    match: ["wh-1000xm6", "wh1000xm6"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wh-1000xm6-black.webp" },
      { id: "silver", label: "Platinum Silver", swatch: "#cfc9be", src: "/devices/sony-wh-1000xm6-silver.webp" },
      { id: "midnight-blue", label: "Midnight Blue", swatch: "#2d415c", src: "/devices/sony-wh-1000xm6-midnight-blue.webp" },
    ],
  },
  {
    key: "sony-wh-1000xm5",
    match: ["wh-1000xm5", "wh1000xm5"],
    colorways: [
      { id: "black", label: "Black", swatch: "#222327", src: "/devices/sony-wh-1000xm5-black.webp" },
      { id: "platinum-silver", label: "Platinum Silver", swatch: "#d5cfc3", src: "/devices/sony-wh-1000xm5-platinum-silver.webp" },
      { id: "midnight-blue", label: "Midnight Blue", swatch: "#2c415e", src: "/devices/sony-wh-1000xm5-midnight-blue.webp" },
      { id: "smoky-pink", label: "Smoky Pink", swatch: "#c9a6a9", src: "/devices/sony-wh-1000xm5-smoky-pink.webp" },
    ],
  },
  {
    key: "sony-wh-1000xm4",
    match: ["wh-1000xm4", "wh1000xm4"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wh-1000xm4-black.webp" },
      { id: "silver", label: "Silver", swatch: "#d2cabd", src: "/devices/sony-wh-1000xm4-silver.webp" },
      { id: "midnight-blue", label: "Midnight Blue", swatch: "#2c3e59", src: "/devices/sony-wh-1000xm4-midnight-blue.webp" },
    ],
  },
  {
    key: "sony-wh-1000xm3",
    match: ["wh-1000xm3", "wh1000xm3"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wh-1000xm3-black.webp" },
      { id: "silver", label: "Silver", swatch: "#d1c8ba", src: "/devices/sony-wh-1000xm3-silver.webp" },
    ],
  },
  {
    key: "sony-wf-1000xm5",
    match: ["wf-1000xm5", "wf1000xm5"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wf-1000xm5-black.webp" },
      { id: "platinum-silver", label: "Platinum Silver", swatch: "#d2cdc2", src: "/devices/sony-wf-1000xm5-platinum-silver.webp" },
      { id: "smoky-pink", label: "Smoky Pink", swatch: "#bfa0a2", src: "/devices/sony-wf-1000xm5-smoky-pink.webp" },
    ],
  },
  {
    key: "sony-wf-1000xm4",
    match: ["wf-1000xm4", "wf1000xm4"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wf-1000xm4-black.webp" },
      { id: "silver", label: "Silver", swatch: "#d5cfc3", src: "/devices/sony-wf-1000xm4-silver.webp" },
    ],
  },
  {
    key: "sony-ult-wear",
    match: ["ult wear"],
    colorways: [
      { id: "black", label: "Black", swatch: "#242529", src: "/devices/sony-ult-wear-black.webp" },
      { id: "off-white", label: "Off-White", swatch: "#e3dfd5", src: "/devices/sony-ult-wear-off-white.webp" },
      { id: "forest-gray", label: "Forest Gray", swatch: "#4c5c50", src: "/devices/sony-ult-wear-forest-gray.webp" },
    ],
  },
  {
    key: "sony-wh-xb910n",
    match: ["wh-xb910n", "whxb910n"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wh-xb910n-black.webp" },
      { id: "blue", label: "Blue", swatch: "#2d415a", src: "/devices/sony-wh-xb910n-blue.webp" },
    ],
  },
  {
    key: "sony-wh-ch720n",
    match: ["wh-ch720n", "whch720n"],
    colorways: [
      { id: "black", label: "Black", swatch: "#232428", src: "/devices/sony-wh-ch720n-black.webp" },
      { id: "white", label: "White", swatch: "#e8eaec", src: "/devices/sony-wh-ch720n-white.webp" },
      { id: "blue", label: "Blue", swatch: "#2d425c", src: "/devices/sony-wh-ch720n-blue.webp" },
    ],
  },
  {
    key: "sony-linkbuds-s",
    match: ["linkbuds s"],
    colorways: [
      { id: "ecru", label: "Ecru", swatch: "#dcd6c7", src: "/devices/sony-linkbuds-s-ecru.webp" },
      { id: "white", label: "White", swatch: "#efefe9", src: "/devices/sony-linkbuds-s-white.webp" },
      { id: "earth-blue", label: "Earth Blue", swatch: "#5a7ea3", src: "/devices/sony-linkbuds-s-earth-blue.webp" },
      { id: "violet", label: "Violet", swatch: "#c1b6cf", src: "/devices/sony-linkbuds-s-violet.webp" },
    ],
  },
];

const COLORWAY_STORAGE_KEY = "openheadphone:device-colorways";

export function resolveDeviceArtwork(
  bluetoothName?: string | null,
  modelName?: string | null
): DeviceArtwork | null {
  const fields = [bluetoothName, modelName]
    .filter((v): v is string => Boolean(v))
    .map((v) => v.trim().toLowerCase());
  for (const entry of ARTWORK_CATALOG) {
    if (entry.match.some((token) => fields.some((f) => f.includes(token)))) {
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
