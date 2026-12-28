import { DE } from "./i18n_de.js";
import { EN } from "./i18n_en.js";
import type {
  Archetype,
  BuildingCondition,
  BuildingKind,
  CameraMode,
  DisasterKind,
  FactionId,
  HeatmapMode,
  LightingMood,
  Locale,
  ProtestMethod,
  RentTier,
  ToolMode,
} from "./types.js";

export interface ArchetypeCopy {
  readonly name: string;
  readonly firm: string;
  readonly perk: string;
  readonly tradeoff: string;
  readonly tag: string;
}

export interface BuildingCopy {
  readonly name: string;
  readonly short: string;
  readonly effect: string;
}

export interface PolicyCopy {
  readonly name: string;
  readonly flavor: string;
  readonly effect: string;
}

export interface DisasterCopy {
  readonly title: string;
  readonly summary: string;
  readonly choice0: string;
  readonly choice1: string;
}

export interface ClaimCopy {
  readonly title: string;
  readonly pitch: string;
}

export interface CopyBundle {
  readonly tagline: string;
  readonly titleKicker: string;
  readonly titleLead: string;
  readonly pickLandlord: string;
  readonly play: string;
  readonly continueRun: string;
  readonly newRun: string;
  readonly playAgain: string;
  readonly continueEndless: string;
  readonly close: string;
  readonly cancel: string;
  readonly jump: string;
  readonly locked: string;
  readonly unlocksMonth: (month: number) => string;
  readonly unlocksMega: string;
  readonly months: readonly string[];

  readonly top: {
    readonly cash: string;
    readonly perMonth: string;
    readonly avgRent: string;
    readonly referendum: string;
    readonly date: string;
    readonly heatmap: string;
    readonly camera: string;
    readonly mood: string;
    readonly settings: string;
    readonly save: string;
    readonly help: string;
    readonly fullscreen: string;
    readonly mute: string;
    readonly unmute: string;
    readonly paused: string;
  };

  readonly dock: {
    readonly inspect: string;
    readonly build: string;
    readonly merge: string;
    readonly senate: string;
    readonly demolish: string;
    readonly inspectTip: string;
    readonly buildTip: string;
    readonly mergeTip: string;
    readonly senateTip: string;
    readonly demolishTip: string;
    readonly buildHeader: string;
    readonly escHint: string;
  };

  readonly heatmaps: Record<HeatmapMode, string>;
  readonly cameras: Record<CameraMode, string>;
  readonly moods: Record<LightingMood, string>;
  readonly archetypes: Record<Archetype, ArchetypeCopy>;
  readonly buildings: Record<BuildingKind, BuildingCopy>;
  readonly rentTiers: Record<RentTier, { readonly label: string; readonly mult: string }>;
  readonly conditions: Record<BuildingCondition, string>;

  readonly inspector: {
    readonly rentPerSqm: string;
    readonly monthlyRent: string;
    readonly monthlyUpkeep: string;
    readonly hype: string;
    readonly unrest: string;
    readonly powerOn: string;
    readonly powerOff: string;
    readonly roadOn: string;
    readonly roadOff: string;
    readonly rentTier: string;
    readonly renovate: string;
    readonly renovated: string;
    readonly furnished: string;
    readonly furnishedOn: string;
    readonly furnishedHint: string;
    readonly repair: string;
    readonly eviction: string;
    readonly demolish: string;
    readonly landmarkNote: string;
    readonly upgradingNote: string;
    readonly squattedNote: string;
  };

  readonly senate: {
    readonly title: string;
    readonly subtitle: string;
    readonly tabSubsidies: string;
    readonly tabDecrees: string;
    readonly tabFactions: string;
    readonly tabInfra: string;
    readonly claim: string;
    readonly cooldown: (months: number) => string;
    readonly unavailable: string;
    readonly enact: string;
    readonly repeal: string;
    readonly active: string;
    readonly free: string;
    readonly scandal: (delta: number) => string;
    readonly monthly: string;
    readonly netWorth: string;
    readonly goal: string;
    readonly maintTitle: string;
    readonly maintSub: string;
    readonly maintLow: string;
    readonly maintNorm: string;
    readonly maintHigh: string;
    readonly factionApproval: string;
    readonly scandalMeter: string;
    readonly buildingCount: string;
    readonly superblocks: string;
    readonly totalUnits: string;
  };

  readonly factions: Record<FactionId, { readonly name: string; readonly note: string }>;
  readonly subsidies: Readonly<Record<string, PolicyCopy>>;
  readonly decrees: Readonly<Record<string, PolicyCopy>>;
  readonly disasters: Record<DisasterKind, DisasterCopy>;
  readonly protest: {
    readonly title: (count: number) => string;
    readonly subtitle: string;
    readonly methods: Record<ProtestMethod, { readonly label: string; readonly tip: string }>;
  };
  readonly court: {
    readonly title: string;
    readonly docket: string;
    readonly prompt: string;
    readonly winChance: string;
    readonly scandalImpact: string;
    readonly claims: Readonly<Record<string, ClaimCopy>>;
  };

  readonly reasons: Readonly<Record<string, string>>;
  readonly toasts: Readonly<Record<string, string>>;

  readonly newspaper: {
    readonly masthead: string;
    readonly price: string;
    readonly editionVictory: string;
    readonly editionDefeat: string;
    readonly statNetWorth: string;
    readonly statAvgRent: string;
    readonly statMonths: string;
    readonly statSuperblocks: string;
    readonly statSubsidies: string;
    readonly headlines: Readonly<Record<string, { readonly head: string; readonly sub: string }>>;
  };

  readonly settings: {
    readonly title: string;
    readonly language: string;
    readonly audio: string;
    readonly master: string;
    readonly music: string;
    readonly sfx: string;
    readonly ambience: string;
    readonly ui: string;
    readonly storage: string;
    readonly saveNow: string;
    readonly exportJson: string;
    readonly importJson: string;
    readonly savedOk: string;
    readonly importOk: string;
    readonly importFail: string;
    readonly memoryOnlyNote: string;
    readonly renderer: string;
  };

  readonly help: {
    readonly title: string;
    readonly intro: string;
    readonly goal: string;
    readonly shortcuts: readonly { readonly key: string; readonly desc: string }[];
  };

  readonly loading: {
    readonly probing: string;
    readonly webglFallback: string;
    readonly downloading: (backend: string) => string;
    readonly booting: string;
    readonly waitingFrame: string;
    readonly missingWasm: string;
    readonly contextLost: string;
  };

  readonly preview: {
    readonly cost: string;
    readonly upkeep: string;
    readonly rent: string;
    readonly mergeReady: (w: number, h: number) => string;
    readonly valid: string;
    readonly invalid: string;
  };
}

export function getCopy(locale: Locale): CopyBundle {
  return locale === "de" ? DE : EN;
}

export function escapeHtml(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export function humanizeCode(code: string): string {
  if (code.length === 0) {
    return "";
  }
  return code
    .replaceAll("_", " ")
    .replaceAll("-", " ")
    .replace(/\b\w/g, (ch) => ch.toUpperCase());
}

export function formatEur(amount: number, locale: Locale): string {
  const rounded = Math.round(amount);
  const abs = Math.abs(rounded);
  const sep = locale === "de" ? "." : ",";
  const digits = String(abs).replace(/\B(?=(\d{3})+(?!\d))/g, sep);
  const sign = rounded < 0 ? "−" : "";
  return locale === "de" ? `${sign}${digits} €` : `${sign}€${digits}`;
}

export function formatSignedEur(amount: number, locale: Locale): string {
  const rounded = Math.round(amount);
  const prefix = rounded > 0 ? "+" : "";
  return `${prefix}${formatEur(rounded, locale)}`;
}

export function formatCompactEur(amount: number, locale: Locale): string {
  const rounded = Math.round(amount);
  const abs = Math.abs(rounded);
  const sign = rounded < 0 ? "−" : "";
  if (abs >= 1_000_000) {
    const m = (abs / 1_000_000).toFixed(1).replace(/\.0$/, "");
    return locale === "de" ? `${sign}${m}M €` : `${sign}€${m}M`;
  }
  if (abs >= 1_000) {
    const k = (abs / 1_000).toFixed(1).replace(/\.0$/, "");
    return locale === "de" ? `${sign}${k}k €` : `${sign}€${k}k`;
  }
  return locale === "de" ? `${sign}${abs} €` : `${sign}€${abs}`;
}

export function formatRent(value: number, locale: Locale): string {
  const safe = Number.isFinite(value) ? value : 0;
  const fixed = safe.toFixed(2);
  const num = locale === "de" ? fixed.replace(".", ",") : fixed;
  return locale === "de" ? `${num} €/m²` : `€${num}/m²`;
}

export function formatPct(value: number): string {
  const safe = Number.isFinite(value) ? Math.round(value) : 0;
  return `${safe}%`;
}

export function formatDate(year: number, month: number, locale: Locale): string {
  const copy = getCopy(locale);
  const idx = Math.max(0, Math.min(11, Math.floor(month) - 1));
  const label = copy.months[idx] ?? "Jan";
  const yearLabel = year < 100 ? (locale === "de" ? `J${year}` : `Y${year}`) : String(year);
  return `${label} ${yearLabel}`;
}

export function lookupReason(code: string, locale: Locale): string {
  const copy = getCopy(locale);
  const direct = copy.reasons[code];
  if (direct !== undefined) {
    return direct;
  }
  return humanizeCode(code);
}

export function lookupToast(key: string, param: number, locale: Locale): string {
  const copy = getCopy(locale);
  const base = copy.toasts[key] ?? humanizeCode(key);
  if (param !== 0 && (key.includes("eur") || key.includes("subsidy") || key.includes("cash") || key.includes("payout"))) {
    return `${base} (${formatSignedEur(param, locale)})`;
  }
  return base;
}

export function lookupPolicy(
  map: Readonly<Record<string, PolicyCopy>>,
  id: string,
): PolicyCopy {
  const found = map[id];
  if (found !== undefined) {
    return found;
  }
  return { name: humanizeCode(id), flavor: "", effect: "" };
}

export function lookupClaim(id: string, locale: Locale): ClaimCopy {
  const copy = getCopy(locale);
  const found = copy.court.claims[id];
  if (found !== undefined) {
    return found;
  }
  return { title: humanizeCode(id), pitch: "" };
}

export function lookupHeadline(
  key: string,
  fallbackKind: "victory" | "defeat_expropriated" | "defeat_bankrupt",
  locale: Locale,
): { readonly head: string; readonly sub: string } {
  const map = getCopy(locale).newspaper.headlines;
  const exact = map[key];
  if (exact !== undefined) {
    return exact;
  }
  const fallback = map[fallbackKind];
  if (fallback !== undefined) {
    return fallback;
  }
  return { head: humanizeCode(key), sub: "" };
}

const BERLIN_STREETS: readonly string[] = [
  "Oranienstraße",
  "Adalbertstraße",
  "Skalitzer Allee",
  "Kottbusser Damm",
  "Wiener Straße",
  "Bergmannstraße",
  "Reichenberger Straße",
  "Mariannenplatz",
  "Paul-Lincke-Ufer",
  "Maybachufer",
  "Pannierstraße",
  "Wrangelstraße",
];

export function formatBuildingAddress(id: number, x: number, z: number, kind = ""): string {
  const hash = Math.abs(Math.imul(id | 0, 31) ^ Math.imul(x | 0, 17) ^ Math.imul(z | 0, 13));
  const street = BERLIN_STREETS[hash % BERLIN_STREETS.length] ?? "Oranienstraße";
  const num = ((Math.abs(id * 7 + x * 5 + z * 3 + kind.length * 11)) % 44) + 2;
  return `${street} ${num}`;
}

export function formatCourtAddress(buildingId: number, rawLabel: string): string {
  const match = rawLabel.match(/^(.*?)\s*\(\s*(\d+)\s*,\s*(\d+)\s*\)\s*$/);
  if (match !== null) {
    const kind = (match[1] ?? "").trim();
    const x = Number(match[2] ?? 0);
    const z = Number(match[3] ?? 0);
    return formatBuildingAddress(buildingId, x, z, kind);
  }
  const stripped = rawLabel.replace(/\s*\([^)]*\)/g, "").trim();
  return formatBuildingAddress(buildingId, 0, 0, stripped);
}

export function toolLabel(tool: ToolMode, locale: Locale): string {
  const copy = getCopy(locale);
  switch (tool) {
    case "inspect":
      return copy.dock.inspect;
    case "merge_block":
      return copy.dock.merge;
    case "demolish":
      return copy.dock.demolish;
    case "build_road":
      return copy.buildings.road.name;
    case "build_altbau":
      return copy.buildings.altbau.name;
    case "build_neubau":
      return copy.buildings.neubau.name;
    case "build_plattenbau":
      return copy.buildings.plattenbau.name;
    case "build_spaeti":
      return copy.buildings.spaeti.name;
    case "build_matcha_bistro":
      return copy.buildings.matcha_bistro.name;
    case "build_klangwerk_club":
      return copy.buildings.klangwerk_club.name;
    case "build_heizwerk":
      return copy.buildings.heizwerk.name;
    case "build_city_park":
      return copy.buildings.city_park.name;
    case "build_ubahn":
      return copy.buildings.ubahn_station.name;
    case "build_polizeiwache":
      return copy.buildings.polizeiwache.name;
    case "build_mega_tower":
      return copy.buildings.mega_tower.name;
  }
}
