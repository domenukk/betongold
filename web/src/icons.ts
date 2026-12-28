import type { BuildingKind, FactionId, LightingMood, ToolMode } from "./types.js";

function svg(body: string, cls = "ico"): string {
  return `<svg class="${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="square" stroke-linejoin="miter" aria-hidden="true">${body}</svg>`;
}

export const ICONS = {
  // Primary tools
  inspect: () => svg(`<path d="M5 4l13 6.5-5.8 1.7L10 18.5 5 4z"/>`),
  build: () => svg(`<path d="M4 20h16M6 20V8l6-4 6 4v12M10 12h4v8h-4z"/>`),
  merge: () =>
    svg(
      `<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><path d="M10 6.5h4M10 17.5h4M6.5 10v4M17.5 10v4"/>`,
    ),
  senate: () =>
    svg(
      `<path d="M3 20h18M4 10h16M12 3l8 5H4l8-5zM6 10v10M10 10v10M14 10v10M18 10v10"/>`,
    ),
  demolish: () =>
    svg(
      `<path d="M4 20h16M7 20l4-10h6M16 10l3 3M14 4l4 4-3 3-4-4 3-3zM6 13l-2 2M10 16l-2 2"/>`,
    ),

  // Buildings
  road: () => svg(`<path d="M7 3L4 21M17 3l3 18M12 4v3M12 10.5v3M12 17v3"/>`),
  altbau: () =>
    svg(
      `<path d="M4 20h16M5 20V9l7-5 7 5v11M9 12h1.5M13.5 12H15M9 15.5h1.5M13.5 15.5H15M11 20v-2.5h2V20"/>`,
    ),
  neubau: () =>
    svg(
      `<path d="M3 20h18M5 20V6h14v14M4 6h16M7 10h10M7 14h10M5 10.2h2M17 10.2h2M5 14.2h2M17 14.2h2M10 20v-3h4v3"/>`,
    ),
  plattenbau: () =>
    svg(
      `<path d="M3 20h18M5 20V5h14v15M5 10h14M5 15h14M10 5v15M14 5v15M12 5V3"/>`,
    ),
  spaeti: () =>
    svg(
      `<path d="M4 20h16M5 20v-9M19 20v-9M3.5 11L5 6h14l1.5 5H3.5zM8.5 11v9M12.5 14h4v3h-4zM9 6v5M15 6v5"/>`,
    ),
  matcha_bistro: () =>
    svg(
      `<path d="M4 11h12v4a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5v-4zM16 12.5h2.5a2 2 0 0 1 0 4H16M8 7c0-1.5 1.5-1.5 1.5-3M12.5 7c0-1.5 1.5-1.5 1.5-3"/>`,
    ),
  klangwerk_club: () =>
    svg(
      `<path d="M4 20h16M5 20V9h14v11M8 9V5h3v4M9 14v3M12 12v5M15 15v2"/>`,
    ),
  heizwerk: () =>
    svg(
      `<path d="M3 20h18M4 20v-8l5 3v-3l5 3v5M15 15V5h2.5v10M19 15V8h2v7"/>`,
    ),
  polizeiwache: () =>
    svg(
      `<path d="M12 3l7 3v5c0 4.8-3 8.1-7 10-4-1.9-7-5.2-7-10V6l7-3zM12 8v5M9.5 10.5h5"/>`,
    ),
  mega_tower: () =>
    svg(
      `<path d="M4 20h16M6 20v-7h12v7M8 13V8h8v5M10 8V5h4v3M12 5V2M10 16h4"/>`,
    ),
  superblock: () =>
    svg(
      `<path d="M3 20h18M4 20V8h7v12M13 20V6h7v14M7 12h1.5M16 10h1.5M16 14h1.5M11 11h2"/>`,
    ),
  rathaus: () =>
    svg(
      `<path d="M3 20h18M4 20v-8h16v8M9 12V6h6v6M12 6V3M12 9h.01M8 16h2v4H8zM14 16h2v4h-2z"/>`,
    ),
  city_park: () =>
    `<svg class="ico ico-park" viewBox="0 0 24 24" fill="none" aria-hidden="true"><circle cx="8.5" cy="9.2" r="4.6" fill="#4D7C5D" stroke="currentColor" stroke-width="1.6"/><path d="M8.5 13.8V20M13 15.6h7.2M13.8 13.2h5.6M14.6 15.6V20M18.6 15.6V20M3.5 20h17" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>`,
  ubahn_station: () =>
    `<svg class="ico ico-ubahn" viewBox="0 0 24 24" fill="none" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="3" fill="#2457a6" stroke="var(--ink)" stroke-width="1.2"/><path d="M8.2 7.2v5.8a3.8 3.8 0 0 0 7.6 0V7.2" stroke="#F4EFE6" stroke-width="2.9" stroke-linecap="square"/></svg>`,

  // Speed
  pause: () => svg(`<path d="M8 5v14M16 5v14" stroke-width="2.4"/>`),
  play: () => svg(`<path d="M7 5l12 7-12 7V5z" fill="currentColor" stroke="none"/>`),
  fast: () =>
    svg(
      `<path d="M4 6l8 6-8 6V6zM12 6l8 6-8 6V6z" fill="currentColor" stroke="none"/>`,
    ),
  fastest: () =>
    svg(
      `<path d="M2.5 6.5L9 12l-6.5 5.5v-11zM9.2 6.5L15.7 12l-6.5 5.5v-11zM16 6.5L22 12l-6 5.5v-11z" fill="currentColor" stroke="none"/>`,
    ),

  // Top bar utility toggles
  heatmap: () =>
    svg(
      `<path d="M12 3l9 5-9 5-9-5 9-5zM3 13l9 5 9-5M3 17l9 5 9-5"/>`,
    ),
  camera: () =>
    svg(
      `<path d="M3 8h4l2-3h6l2 3h4v11H3V8z"/><circle cx="12" cy="13.5" r="3.2"/>`,
    ),
  mood_midday: () =>
    svg(
      `<circle cx="12" cy="12" r="4"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1"/>`,
    ),
  mood_golden: () =>
    svg(
      `<path d="M3 17h18M7 17a5 5 0 0 1 10 0M12 5v4M5.6 10.6l2.2 2.2M18.4 10.6l-2.2 2.2"/>`,
    ),
  mood_night: () =>
    svg(`<path d="M19 14.5A7.5 7.5 0 0 1 9.5 5a7.5 7.5 0 1 0 9.5 9.5z"/>`),
  mood_rain: () =>
    svg(
      `<path d="M6 15a4 4 0 0 1 .5-7.97A5.5 5.5 0 0 1 17.2 8.2 3.5 3.5 0 0 1 18 15H6zM8 18l-1 3M12 18l-1 3M16 18l-1 3"/>`,
    ),
  audio_on: () =>
    svg(
      `<path d="M4 9h4l5-4v14l-5-4H4V9zM16.5 8.5a4.5 4.5 0 0 1 0 7M19.2 6a8 8 0 0 1 0 12"/>`,
    ),
  audio_off: () =>
    svg(`<path d="M4 9h4l5-4v14l-5-4H4V9zM16 9l5 6M21 9l-5 6"/>`),
  menu: () =>
    svg(`<path d="M4 6h16M4 12h16M4 18h16"/>`),
  settings: () =>
    svg(
      `<path d="M4 6h16M4 12h16M4 18h16"/><rect x="7" y="4" width="3" height="4" fill="currentColor"/><rect x="14" y="10" width="3" height="4" fill="currentColor"/><rect x="9" y="16" width="3" height="4" fill="currentColor"/>`,
    ),
  save: () =>
    svg(
      `<path d="M5 3h11l3 3v15H5V3zM8 3v5h7V3M8 21v-7h8v7"/>`,
    ),
  help: () =>
    svg(
      `<circle cx="12" cy="12" r="9"/><path d="M9.5 9.2a2.5 2.5 0 0 1 4.8.8c0 1.8-2.3 2.1-2.3 3.7M12 17h.01"/>`,
    ),
  fullscreen: () =>
    svg(
      `<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>`,
    ),
  fullscreen_exit: () =>
    svg(
      `<path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5"/>`,
    ),

  // Status & actions
  close: () => svg(`<path d="M6 6l12 12M18 6L6 18"/>`),
  lock: () =>
    svg(`<rect x="5" y="11" width="14" height="9"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>`),
  warning: () =>
    svg(`<path d="M12 3l9.5 17h-19L12 3zM12 10v4.5M12 17.5h.01"/>`),
  check: () => svg(`<path d="M5 12.5l4.5 4.5L19 7.5"/>`),
  bolt: () => svg(`<path d="M13 2L5 13h6l-1 9 9-12h-6l0-8z"/>`),
  gavel: () =>
    svg(
      `<path d="M4 20h10M11 6l7 7M8.5 8.5l4-4 3.5 3.5-4 4-3.5-3.5zM13.5 13.5l4-4 3 3-4 4-3-3zM6 17l5.5-5.5"/>`,
    ),
  megaphone: () =>
    svg(
      `<path d="M4 10v4h3l8 4V6l-8 4H4zM7 14l1.5 5M19 9a4 4 0 0 1 0 6"/>`,
    ),
  sparkle: () =>
    svg(
      `<path d="M12 3l1.8 6.2L20 11l-6.2 1.8L12 19l-1.8-6.2L4 11l6.2-1.8L12 3z"/>`,
    ),
  wrench: () =>
    svg(
      `<path d="M14.5 5.5a4 4 0 0 0-4.9 5.5L4 16.6 7.4 20l5.6-5.6a4 4 0 0 0 5.5-4.9l-2.8 2.8-2.8-2.8 2.6-4z"/>`,
    ),
  couch: () =>
    svg(
      `<path d="M4 12V8h16v4M2.5 12h3v5h-3zM18.5 12h3v5h-3zM5.5 13h13v4h-13zM5 17v3M19 17v3"/>`,
    ),
  trash: () =>
    svg(
      `<path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13M10 11v6M14 11v6"/>`,
    ),
  target: () =>
    svg(
      `<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="2"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>`,
    ),
  coin: () =>
    svg(
      `<circle cx="12" cy="12" r="8"/><path d="M14.5 9a3.5 3.5 0 0 0-5.2 1.5H14M9 13.5h4.5a3.5 3.5 0 0 1-4.2 1.5M10 10.5v3"/>`,
    ),
  stamp: () =>
    svg(
      `<path d="M4 19h16M5 15h14v4H5zM10 15V9.5a2 2 0 1 1 4 0V15M9 7a3 3 0 0 1 6 0"/>`,
    ),
  water: () =>
    svg(`<path d="M12 3s6 6.8 6 11a6 6 0 0 1-12 0c0-4.2 6-11 6-11z"/>`),
  lizard: () =>
    svg(
      `<path d="M4 18c2-4 5-6 8-6s4-3 5-6M9 13l-2-3M14 11l3 1M8 15l2 3M17 6l2-1M17 6l1 2"/>`,
    ),
  flag: () => svg(`<path d="M6 20V4h11l-2 4 2 4H6"/>`),
  crane: () =>
    svg(`<path d="M6 20V4M3 6h18M17 6v5M15 11h4l-2 3-2-3zM6 9l5-3"/>`),
  undo: () =>
    svg(`<path d="M9 14L4 9l5-5M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>`),
  suitcase: () =>
    svg(`<rect x="4" y="8" width="16" height="12"/><path d="M9 8V5h6v3M9 8v12M15 8v12"/>`),
  flame: () =>
    svg(`<path d="M12 3c2 3.2 6 5.4 6 10a6 6 0 1 1-12 0c0-2.4 1.1-4.3 2.5-5.8.2 1.8 1.2 2.8 2.2 2.8.8-2.2.8-4.5 1.3-7z"/>`),
  vault: () =>
    svg(`<rect x="3" y="4" width="18" height="16"/><circle cx="12" cy="12" r="4"/><path d="M12 8v8M8 12h8M6 20v1.5M18 20v1.5"/>`),
  plane: () =>
    svg(`<path d="M3 11.5L21 4l-6 16-3-6.5L3 11.5z"/>`),
  crown: () =>
    svg(`<path d="M3 18h18l-1.5-9-4.5 4L12 6l-3 7-4.5-4L3 18z"/>`),
  sabotage: () =>
    svg(`<path d="M12 3l2 4 4.5-.5-2 4 2.5 3.5-4.5.5L12 20l-2.5-4.5-4.5-.5L7.5 11.5l-2-4L10 7l2-4z"/>`),
  news: () =>
    svg(`<rect x="3" y="4" width="18" height="16"/><path d="M7 8h10M7 12h5M7 16h5M15 12h2v4h-2z"/>`),

  // Factions
  faction_tenants: () =>
    svg(
      `<circle cx="9" cy="8" r="2.5"/><path d="M4 19v-2a4 4 0 0 1 8 0v2"/><circle cx="16.5" cy="9" r="2"/><path d="M14 19v-1.8a3.2 3.2 0 0 1 6 0V19"/>`,
    ),
  faction_senate: () =>
    svg(
      `<path d="M4 20h16M5 10h14M12 3l7 5H5l7-5zM8 10v10M12 10v10M16 10v10"/>`,
    ),
  faction_investors: () =>
    svg(`<path d="M4 19h16M5 15l4-4 4 3 6-7M15 7h4v4"/>`),
  faction_creatives: () =>
    svg(
      `<circle cx="12" cy="12" r="8"/><circle cx="9" cy="10" r="1" fill="currentColor"/><circle cx="15" cy="10" r="1" fill="currentColor"/><circle cx="10" cy="14.5" r="1" fill="currentColor"/><path d="M15.5 14a1.5 1.5 0 0 0 1.5 1.5"/>`,
    ),
} as const;

export function buildingIcon(kind: BuildingKind): string {
  switch (kind) {
    case "road":
      return ICONS.road();
    case "altbau":
      return ICONS.altbau();
    case "neubau":
      return ICONS.neubau();
    case "plattenbau":
      return ICONS.plattenbau();
    case "superblock_2x1":
    case "superblock_2x2":
      return ICONS.superblock();
    case "spaeti":
      return ICONS.spaeti();
    case "matcha_bistro":
      return ICONS.matcha_bistro();
    case "klangwerk_club":
      return ICONS.klangwerk_club();
    case "heizwerk":
      return ICONS.heizwerk();
    case "polizeiwache":
      return ICONS.polizeiwache();
    case "mega_tower":
      return ICONS.mega_tower();
    case "rathaus":
      return ICONS.rathaus();
    case "city_park":
      return ICONS.city_park();
    case "ubahn_station":
      return ICONS.ubahn_station();
  }
}

export function toolIcon(tool: ToolMode): string {
  switch (tool) {
    case "inspect":
      return ICONS.inspect();
    case "build_road":
      return ICONS.road();
    case "build_altbau":
      return ICONS.altbau();
    case "build_neubau":
      return ICONS.neubau();
    case "build_plattenbau":
      return ICONS.plattenbau();
    case "build_spaeti":
      return ICONS.spaeti();
    case "build_matcha_bistro":
      return ICONS.matcha_bistro();
    case "build_klangwerk_club":
      return ICONS.klangwerk_club();
    case "build_heizwerk":
      return ICONS.heizwerk();
    case "build_city_park":
      return ICONS.city_park();
    case "build_ubahn":
      return ICONS.ubahn_station();
    case "build_polizeiwache":
      return ICONS.polizeiwache();
    case "build_mega_tower":
      return ICONS.mega_tower();
    case "merge_block":
      return ICONS.merge();
    case "demolish":
      return ICONS.demolish();
  }
}

export function moodIcon(mood: LightingMood): string {
  switch (mood) {
    case "midday":
      return ICONS.mood_midday();
    case "golden":
      return ICONS.mood_golden();
    case "night":
      return ICONS.mood_night();
    case "rain":
      return ICONS.mood_rain();
  }
}

export function factionIcon(id: FactionId): string {
  switch (id) {
    case "tenants":
      return ICONS.faction_tenants();
    case "senate":
      return ICONS.faction_senate();
    case "investors":
      return ICONS.faction_investors();
    case "creatives":
      return ICONS.faction_creatives();
  }
}

export function pinIcon(kind: string): string {
  const norm = kind.toLowerCase();
  if (norm.includes("squat")) return ICONS.flag();
  if (norm.includes("pipe") || norm.includes("burst")) return ICONS.water();
  if (norm.includes("lizard")) return ICONS.lizard();
  if (norm.includes("protest") || norm.includes("rally")) return ICONS.megaphone();
  if (norm.includes("upgrad") || norm.includes("crane")) return ICONS.crane();
  return ICONS.warning();
}
