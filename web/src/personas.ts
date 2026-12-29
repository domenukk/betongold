// Layered vector SVG Landlord Personas, witty Berlin backstories, inline SVG avatar customizer,
// and Title-Screen multi-slot save/resume cards.

import { scenarioDisplayName } from "./hud_depth.js";
import { escapeHtml, formatCompactEur } from "./i18n.js";
import { svgCrown, svgSparkle } from "./icons_v2.js";
import { svgLoad, svgSave } from "./icons_v3.js";
import type { Archetype, Locale, PlayerPersona, PersonaPresetId, SaveSlotMeta } from "./types.js";

export const PERSONA_PRESET_ORDER: readonly PersonaPresetId[] = [
  "justus",
  "gisela",
  "soeren",
  "kalle",
  "dagobert",
  "mila",
];

interface AccentSwatch {
  readonly bg: string;
  readonly ring: string;
  readonly badge: string;
  readonly labelEn: string;
  readonly labelDe: string;
}

const ACCENT_SWATCHES: readonly AccentSwatch[] = [
  { bg: "#f5e3a4", ring: "#eab91c", badge: "#1d1f21", labelEn: "BVG Gold", labelDe: "BVG-Gold" },
  { bg: "#f1cfc2", ring: "#c85a3b", badge: "#3c1d16", labelEn: "Terracotta", labelDe: "Terrakotta" },
  { bg: "#c9e2df", ring: "#3a7a78", badge: "#163534", labelEn: "Spree Teal", labelDe: "Spree-Petrol" },
  { bg: "#e3cfe0", ring: "#7d4a6e", badge: "#30192a", labelEn: "Velvet", labelDe: "Samt-Pflaume" },
  { bg: "#cbd7ea", ring: "#2f4c73", badge: "#152338", labelEn: "Navy", labelDe: "Charlotten-Blau" },
  { bg: "#d4e3ce", ring: "#5b7d5a", badge: "#1e2e1e", labelEn: "Linden", labelDe: "Linden-Salbei" },
];

const SKIN_PALETTES: readonly { readonly base: string; readonly shade: string; readonly blush: string }[] = [
  { base: "#f3c9a6", shade: "#d9a279", blush: "#e79982" },
  { base: "#ecc29d", shade: "#cf9970", blush: "#e0927c" },
  { base: "#dfb088", shade: "#bf885d", blush: "#d1806b" },
  { base: "#d39c74", shade: "#b2764d", blush: "#c4745d" },
  { base: "#f1c4a2", shade: "#d49b74", blush: "#e49480" },
  { base: "#c28862", shade: "#9c6340", blush: "#b36652" },
];

const BACKSTORIES: readonly { readonly en: string; readonly de: string }[] = [
  {
    en: "Moved from Munich in 2024; calls every 19 m² basement a 'curated micro-sanctuary.'",
    de: "2024 aus München zugezogen; nennt jeden 19-m²-Keller ein ‚kuratiertes Mikro-Refugium‘.",
  },
  {
    en: "Inherited four Altbauten and the last working direct fax line into the Bauamt.",
    de: "Erbte vier Altbauten und die letzte funktionierende Durchwahl-Faxnummer im Bauamt.",
  },
  {
    en: "Swears the 40% rent hike strictly funds 'mindful courtyard lime-plastering.'",
    de: "Schwört, die 40 % Mieterhöhung finanziere rein ‚achtsame Kalkputz-Höfe‘.",
  },
  {
    en: "Still believes €5.50/m² warm works if everyone shares one boiler wrench.",
    de: "Glaubt fest an 5,50 €/m² warm, solange sich alle einen Heizungsschlüssel teilen.",
  },
  {
    en: "Collects Gründerzeit corner blocks the way lesser heirs collect Sylt cottages.",
    de: "Sammelt Gründerzeit-Eckhäuser wie andere Erben Reetdachhäuser auf Sylt.",
  },
  {
    en: "Turned an illegal boiler-room rave into a tax-free 'cultural noise buffer.'",
    de: "Machte aus einem Heizungskeller-Rave einen steuerfreien ‚Kultur-Lärmschutzpuffer‘.",
  },
  {
    en: "Lists a folding birch stool on page 47 to dodge the rent cap by €14/m².",
    de: "Vermietet einen Birken-Klapphocker mit, um den Mietendeckel um 14 €/m² zu umgehen.",
  },
  {
    en: "Replaced the courtyard bike shed with an artisanal dog-wash concierge.",
    de: "Ersetzte den Fahrradständer im Hof durch einen Bio-Hundewasch-Concierge.",
  },
  {
    en: "Owns seventeen shell GmbHs registered to the same Charlottenburg mailbox.",
    de: "Besitzt siebzehn Mantel-GmbHs am selben Charlottenburger Briefkasten.",
  },
  {
    en: "Once evicted a string quartet for 'unapproved acoustic gentrification.'",
    de: "Kündigte einst einem Streichquartett wegen ‚ungenehmigter Akustik-Gentrifizierung‘.",
  },
  {
    en: "Brings organic spelt biscuits to tenant hearings before serving the hike.",
    de: "Bringt Dinkelkekse zur Mieterversammlung mit — direkt vor der Mieterhöhung.",
  },
  {
    en: "Dreams of paving Tempelhofer Feld into Europe's largest oat-latte cul-de-sac.",
    de: "Träumt davon, das Tempelhofer Feld zur größten Hafer-Latte-Siedlung Europas zu machen.",
  },
];

interface PersonaPresetDef {
  readonly id: PersonaPresetId;
  readonly defaultArchetype: Archetype;
  readonly persona: PlayerPersona;
}

export const PERSONA_PRESETS: readonly PersonaPresetDef[] = [
  {
    id: "justus",
    defaultArchetype: "rent_shark",
    persona: {
      presetId: "justus",
      name: "Justus von Kiez",
      hairIdx: 0,
      glassesIdx: 0,
      outfitIdx: 0,
      propIdx: 0,
      accentIdx: 0,
      backstoryIdx: 0,
    },
  },
  {
    id: "gisela",
    defaultArchetype: "subsidy_baron",
    persona: {
      presetId: "gisela",
      name: "Gisela Stempel-Kusch",
      hairIdx: 1,
      glassesIdx: 1,
      outfitIdx: 1,
      propIdx: 1,
      accentIdx: 4,
      backstoryIdx: 1,
    },
  },
  {
    id: "soeren",
    defaultArchetype: "hipster_flipper",
    persona: {
      presetId: "soeren",
      name: "Sören Hafer-Loft",
      hairIdx: 2,
      glassesIdx: 2,
      outfitIdx: 2,
      propIdx: 2,
      accentIdx: 5,
      backstoryIdx: 2,
    },
  },
  {
    id: "kalle",
    defaultArchetype: "honest_coop",
    persona: {
      presetId: "kalle",
      name: "Kalle Solidar",
      hairIdx: 3,
      glassesIdx: 5,
      outfitIdx: 3,
      propIdx: 3,
      accentIdx: 1,
      backstoryIdx: 3,
    },
  },
  {
    id: "dagobert",
    defaultArchetype: "rent_shark",
    persona: {
      presetId: "dagobert",
      name: "Freiherr von Zins",
      hairIdx: 4,
      glassesIdx: 3,
      outfitIdx: 4,
      propIdx: 4,
      accentIdx: 3,
      backstoryIdx: 4,
    },
  },
  {
    id: "mila",
    defaultArchetype: "hipster_flipper",
    persona: {
      presetId: "mila",
      name: "DJ Kaution",
      hairIdx: 5,
      glassesIdx: 4,
      outfitIdx: 0,
      propIdx: 5,
      accentIdx: 2,
      backstoryIdx: 5,
    },
  },
];

const RANDOM_FIRST: readonly string[] = [
  "Justus",
  "Gisela",
  "Sören",
  "Kalle",
  "Dagobert",
  "Mila",
  "Maximilian",
  "Cordula",
  "Torben",
  "Sibylle",
  "Bastian",
  "Ann-Kathrin",
];

const RANDOM_LAST: readonly string[] = [
  "von Kaltmiete",
  "Quadrat-Baron",
  "Hafer-Rendite",
  "Stempel-Fuchs",
  "Eigenbedarf",
  "Penthouse-Pohl",
  "Dachgeschoss",
  "von Zinseszins",
  "Mietspiegel",
  "Loft-König",
];

export function defaultPersona(): PlayerPersona {
  return { ...PERSONA_PRESETS[0]!.persona };
}

export function getPresetPersona(id: PersonaPresetId): PersonaPresetDef {
  return PERSONA_PRESETS.find((p) => p.id === id) ?? PERSONA_PRESETS[0]!;
}

export function getPersonaBackstory(persona: PlayerPersona, locale: Locale): string {
  const entry = BACKSTORIES[Math.abs(persona.backstoryIdx) % BACKSTORIES.length] ?? BACKSTORIES[0]!;
  return locale === "de" ? entry.de : entry.en;
}

export function normalizePersona(raw: unknown): PlayerPersona {
  if (typeof raw !== "object" || raw === null) return defaultPersona();
  const r = raw as Record<string, unknown>;
  const presetRaw = r["presetId"];
  const presetId: PersonaPresetId | "custom" =
    presetRaw === "justus" ||
    presetRaw === "gisela" ||
    presetRaw === "soeren" ||
    presetRaw === "kalle" ||
    presetRaw === "dagobert" ||
    presetRaw === "mila" ||
    presetRaw === "custom"
      ? presetRaw
      : "justus";
  const rawName = typeof r["name"] === "string" ? r["name"].trim().slice(0, 28) : "";
  const clampIdx = (v: unknown, mod: number, fb: number): number =>
    typeof v === "number" && Number.isFinite(v) ? ((Math.round(v) % mod) + mod) % mod : fb;
  return {
    presetId,
    name: rawName.length > 0 ? rawName : "Justus von Kiez",
    hairIdx: clampIdx(r["hairIdx"], 6, 0),
    glassesIdx: clampIdx(r["glassesIdx"], 6, 0),
    outfitIdx: clampIdx(r["outfitIdx"], 5, 0),
    propIdx: clampIdx(r["propIdx"], 6, 0),
    accentIdx: clampIdx(r["accentIdx"], 6, 0),
    backstoryIdx: clampIdx(r["backstoryIdx"], BACKSTORIES.length, 0),
  };
}

export type PersonaTrait = "hair" | "glasses" | "outfit" | "prop" | "accent" | "backstory";

export function isPersonaPresetId(raw: string | undefined): raw is PersonaPresetId {
  return PERSONA_PRESET_ORDER.includes(raw as PersonaPresetId);
}

export function personaRenderKey(p: PlayerPersona): string {
  return `${p.presetId}|${p.name}|${p.hairIdx},${p.glassesIdx},${p.outfitIdx},${p.propIdx},${p.accentIdx},${p.backstoryIdx}`;
}

export function cyclePersonaTrait(p: PlayerPersona, trait: PersonaTrait): PlayerPersona {
  switch (trait) {
    case "hair":
      return { ...p, presetId: "custom", hairIdx: (p.hairIdx + 1) % 6 };
    case "glasses":
      return { ...p, presetId: "custom", glassesIdx: (p.glassesIdx + 1) % 6 };
    case "outfit":
      return { ...p, presetId: "custom", outfitIdx: (p.outfitIdx + 1) % 5 };
    case "prop":
      return { ...p, presetId: "custom", propIdx: (p.propIdx + 1) % 6 };
    case "accent":
      return { ...p, presetId: "custom", accentIdx: (p.accentIdx + 1) % ACCENT_SWATCHES.length };
    case "backstory":
      return { ...p, backstoryIdx: (p.backstoryIdx + 1) % BACKSTORIES.length };
  }
}

export function rollRandomPersona(seedHint: number): PlayerPersona {
  const mix = (n: number): number => Math.abs((Math.imul(seedHint ^ n, 2654435761) >>> 8) & 0xffff);
  const fRaw = RANDOM_FIRST[mix(11) % RANDOM_FIRST.length] ?? "Justus";
  const first = fRaw.charAt(0).toUpperCase() + fRaw.slice(1);
  const last = RANDOM_LAST[mix(29) % RANDOM_LAST.length] ?? "von Kiez";
  return {
    presetId: "custom",
    name: `${first} ${last}`.slice(0, 28),
    hairIdx: mix(43) % 6,
    glassesIdx: mix(61) % 6,
    outfitIdx: mix(79) % 5,
    propIdx: mix(97) % 6,
    accentIdx: mix(113) % 6,
    backstoryIdx: mix(131) % BACKSTORIES.length,
  };
}

function renderOutfitSvg(idx: number): string {
  switch (idx % 5) {
    case 0: // Munich investor wool overcoat + black cashmere turtleneck + gold pin
      return `
        <path d="M12 96 C15 72 30 66 48 66 C66 66 81 72 84 96 Z" fill="#2c3036"/>
        <path d="M35 66 L48 96 L61 66 Z" fill="#181a1d"/>
        <path d="M29 68 L39 95 L32 95 L23 73 Z" fill="#3a4048"/>
        <path d="M67 68 L57 95 L64 95 L73 73 Z" fill="#3a4048"/>
        <rect x="39" y="60" width="18" height="12" rx="4" fill="#181a1d"/>
        <path d="M39 65 H57" stroke="#2f3338" stroke-width="1.2"/>
        <circle cx="62" cy="79" r="2.1" fill="#eab91c"/>`;
    case 1: // Charlottenburg navy blazer + silk blouse + layered pearls
      return `
        <path d="M12 96 C16 71 31 66 48 66 C65 66 80 71 84 96 Z" fill="#24354c"/>
        <path d="M36 66 L48 89 L60 66 Z" fill="#faf5eb"/>
        <path d="M32 67 L45 92 L37 92 L26 73 Z" fill="#304664"/>
        <path d="M64 67 L51 92 L59 92 L70 73 Z" fill="#304664"/>
        <path d="M37 68 Q48 77 59 68" stroke="#e8decb" stroke-width="1.2" fill="none"/>
        <g fill="#fffdf7" stroke="#d9ccb4" stroke-width="0.6">
          <circle cx="39" cy="69.5" r="2.2"/><circle cx="43.5" cy="72" r="2.2"/>
          <circle cx="48" cy="73" r="2.3"/><circle cx="52.5" cy="72" r="2.2"/><circle cx="57" cy="69.5" r="2.2"/>
        </g>`;
    case 2: // Mitte architect oat-linen overshirt + olive scarf + crossbody strap
      return `
        <path d="M12 96 C15 71 31 66 48 66 C65 66 81 71 84 96 Z" fill="#d2c1a6"/>
        <path d="M40 66 L48 92 L56 66 Z" fill="#3c4b3f"/>
        <path d="M34 65 Q48 75 62 65 L65 74 Q48 83 31 74 Z" fill="#4f6452"/>
        <path d="M35 72 Q48 79 61 72" stroke="#6d836f" stroke-width="1.4" fill="none"/>
        <path d="M24 72 L40 96 L46 96 L30 70 Z" fill="#6b4b35"/>`;
    case 3: // Kreuzberg co-op chore jacket + terracotta knit scarf + enamel badge
      return `
        <path d="M12 96 C15 71 31 66 48 66 C65 66 81 71 84 96 Z" fill="#3d5463"/>
        <path d="M36 66 L48 86 L60 66 Z" fill="#ebe3d5"/>
        <path d="M33 65 Q48 76 63 65 L66 75 Q48 84 30 75 Z" fill="#c85a3b"/>
        <path d="M34 71 Q48 78 62 71" stroke="#eab91c" stroke-width="1.6" stroke-dasharray="4 3" fill="none"/>
        <circle cx="66" cy="83" r="3" fill="#eab91c" stroke="#1d1f21" stroke-width="1"/>`;
    default: // Gruenderzeit aristocrat pinstripe coat + wing collar + gold/crimson cravat
      return `
        <path d="M12 96 C15 71 31 66 48 66 C65 66 81 71 84 96 Z" fill="#1d2026"/>
        <path d="M24 73 V96 M32 70 V96 M64 70 V96 M72 73 V96" stroke="#353b46" stroke-width="1"/>
        <path d="M38 66 L48 90 L58 66 Z" fill="#faf4e8"/>
        <path d="M38 66 L44 72 L48 68 L52 72 L58 66" fill="#ffffff" stroke="#d5cab8" stroke-width="0.9"/>
        <path d="M44 71 L52 71 L51 87 L48 90 L45 87 Z" fill="#9e2f38"/>
        <path d="M46 73 L50 73 L49.4 85 L46.6 85 Z" fill="#eab91c"/>
        <circle cx="48" cy="75.5" r="1.8" fill="#fff6d6" stroke="#b9830c" stroke-width="0.8"/>`;
  }
}

function renderFaceExpressionSvg(
  hairIdx: number,
  glassesIdx: number,
  skinShade: string,
  skinBlush: string,
): string {
  const mode = (hairIdx + glassesIdx) % 4;
  // Rosy editorial cheek warmth + contoured nose
  const cheeks = `<ellipse cx="34.5" cy="50.5" rx="4.2" ry="2.4" fill="${skinBlush}" fill-opacity="0.34"/><ellipse cx="61.5" cy="50.5" rx="4.2" ry="2.4" fill="${skinBlush}" fill-opacity="0.34"/>`;
  const nose = `<path d="M48 41.5 L46.3 49.5 Q48 51.2 50.2 49.8" stroke="${skinShade}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M46.5 50.8 Q48.2 52.3 50.3 50.8" stroke="${skinShade}" stroke-opacity="0.55" stroke-width="1.1" fill="none"/>`;
  // Expressive almond eyes with catchlights
  const eyes = `
    <g>
      <ellipse cx="39.5" cy="44.2" rx="3.4" ry="2.5" fill="#fffdf9"/>
      <ellipse cx="56.5" cy="44.2" rx="3.4" ry="2.5" fill="#fffdf9"/>
      <circle cx="40.0" cy="44.3" r="1.85" fill="#231c18"/>
      <circle cx="57.0" cy="44.3" r="1.85" fill="#231c18"/>
      <circle cx="40.6" cy="43.5" r="0.65" fill="#ffffff"/>
      <circle cx="57.6" cy="43.5" r="0.65" fill="#ffffff"/>
      <path d="M35.8 43.2 Q39.5 40.6 43.2 43.2" stroke="#1f1a17" stroke-width="1.5" stroke-linecap="round" fill="none"/>
      <path d="M52.8 43.2 Q56.5 40.6 60.2 43.2" stroke="#1f1a17" stroke-width="1.5" stroke-linecap="round" fill="none"/>
    </g>`;
  // Distinct eyebrow + mouth character
  if (mode === 0) {
    // Confident Munich shark smirk + arched brow
    return `${cheeks}${eyes}
      <path d="M35.2 38.8 Q39.5 36.2 43.6 38.4" stroke="#2c221b" stroke-width="1.9" stroke-linecap="round" fill="none"/>
      <path d="M52.4 39.2 Q56.5 37.8 60.8 39.4" stroke="#2c221b" stroke-width="1.9" stroke-linecap="round" fill="none"/>
      ${nose}
      <path d="M42.2 55.2 Q48.8 58.2 54.8 53.6" stroke="#7c4234" stroke-width="2" stroke-linecap="round" fill="none"/>`;
  }
  if (mode === 1) {
    // Poised Charlottenburg smile + subtle lip tint
    return `${cheeks}${eyes}
      <path d="M35.4 39.2 Q39.5 37.2 43.4 39" stroke="#5b4333" stroke-width="1.6" stroke-linecap="round" fill="none"/>
      <path d="M52.6 39 Q56.5 37.2 60.6 39.2" stroke="#5b4333" stroke-width="1.6" stroke-linecap="round" fill="none"/>
      ${nose}
      <path d="M42.4 55.2 Q48 59.2 53.6 55.2" stroke="#a64345" stroke-width="2.1" stroke-linecap="round" fill="none"/>`;
  }
  if (mode === 2) {
    // Warm Berlin grin
    return `${cheeks}${eyes}
      <path d="M35.2 38.8 Q39.5 36.8 43.5 38.8" stroke="#3b2c22" stroke-width="1.9" stroke-linecap="round" fill="none"/>
      <path d="M52.5 38.8 Q56.5 36.8 60.8 38.8" stroke="#3b2c22" stroke-width="1.9" stroke-linecap="round" fill="none"/>
      ${nose}
      <path d="M41.5 54.4 Q48 60.2 54.5 54.4 Z" fill="#fffdf8" stroke="#7c4234" stroke-width="1.4" stroke-linejoin="round"/>`;
  }
  // Cool skeptical Berlin stare
  return `${cheeks}${eyes}
    <path d="M35.2 39.4 L43.4 38.2" stroke="#231c18" stroke-width="1.9" stroke-linecap="round"/>
    <path d="M52.6 38.2 L60.8 39.4" stroke="#231c18" stroke-width="1.9" stroke-linecap="round"/>
    ${nose}
    <path d="M43 55.6 Q48 56.8 53.5 54.8" stroke="#7c4234" stroke-width="1.9" stroke-linecap="round" fill="none"/>`;
}

function renderHairOrHatSvg(idx: number): string {
  switch (idx % 6) {
    case 0: // Swept Munich investor quiff + silver temple highlight
      return `
        <path d="M27 42 C25 22 37 14 51 15 C64 16 70 26 68 42 C65 31 58 26 45 27 C35 28 31 33 27 42 Z" fill="#2a2019"/>
        <path d="M34 21 C44 17 55 18 62 24" stroke="#5a473a" stroke-width="2" stroke-linecap="round" fill="none"/>
        <path d="M28 34 C29 31 31 29 33 29" stroke="#b9b2a8" stroke-width="1.8" stroke-linecap="round" fill="none"/>`;
    case 1: // Charlottenburg architectural bob + side sweep + gold drop earrings
      return `
        <path d="M24 56 C21 30 30 15 48 15 C66 15 75 30 72 56 C68 42 65 30 48 28 C32 30 28 42 24 56 Z" fill="#7c563b"/>
        <path d="M30 27 C40 20 56 20 65 28" stroke="#a37756" stroke-width="2" stroke-linecap="round" fill="none"/>
        <circle cx="28" cy="52" r="2.5" fill="#f0c75e" stroke="#a67a16" stroke-width="0.8"/>
        <circle cx="68" cy="52" r="2.5" fill="#f0c75e" stroke="#a67a16" stroke-width="0.8"/>`;
    case 2: // Mitte architect top-knot + undercut + groomed beard
      return `
        <circle cx="48" cy="14" r="7" fill="#362820"/>
        <path d="M43 16 Q48 13 53 16" stroke="#5b4538" stroke-width="1.4" fill="none"/>
        <path d="M28 39 C29 22 38 17 48 17 C58 17 67 22 68 39 C61 30 35 30 28 39 Z" fill="#362820"/>
        <path d="M31 50 C32 61 40 66 48 66 C56 66 64 61 65 50 C61 57 55 60 48 60 C41 60 35 57 31 50 Z" fill="#362820" fill-opacity="0.82"/>`;
    case 3: // Berlin corduroy workman cap + BVG-gold band + friendly moustache
      return `
        <path d="M26 35 C27 19 38 14 48 14 C59 14 69 19 70 35 Z" fill="#1e2d42"/>
        <path d="M27 31 Q48 27 69 31 L69 35 Q48 31 27 35 Z" fill="#eab91c"/>
        <path d="M22 35 Q48 30 75 36 L72 39.5 Q48 34.5 24 38.5 Z" fill="#162131"/>
        <path d="M39.5 53.5 Q44 50 48 52.8 Q52 50 56.5 53.5" stroke="#4d3829" stroke-width="3.2" stroke-linecap="round" fill="none"/>`;
    case 4: // Aristocrat satin top-hat + crimson/gold ribbon + silver sideburns
      return `
        <path d="M29 37 V47 C27 46 27 40 29 37 Z M67 37 V47 C69 46 69 40 67 37 Z" fill="#c7c0b4"/>
        <rect x="31" y="6" width="34" height="24" rx="3" fill="#1a1c20"/>
        <rect x="35" y="9" width="5" height="17" rx="2" fill="#ffffff" fill-opacity="0.12"/>
        <rect x="31" y="24" width="34" height="4.5" fill="#9e2f38"/>
        <rect x="31" y="27.2" width="34" height="1.5" fill="#eab91c"/>
        <rect x="21" y="28.5" width="54" height="4.5" rx="2.2" fill="#1a1c20"/>`;
    default: // Oxblood techno knit beanie + dark fringe + gold hoops
      return `
        <path d="M28 38 C32 30 42 29 48 34 C54 29 64 30 68 38 C64 34 55 34 48 37 C41 34 32 34 28 38 Z" fill="#1d1a1d"/>
        <path d="M26 35 C27 17 37 12 48 12 C59 12 69 17 70 35 Z" fill="#8f2936"/>
        <path d="M36 15 V30 M44 13 V30 M52 13 V30 M60 15 V30" stroke="#6c1c27" stroke-width="1.3" stroke-opacity="0.65"/>
        <rect x="25" y="29" width="46" height="7" rx="3.2" fill="#6f1d27"/>
        <circle cx="28" cy="52" r="3" fill="none" stroke="#eab91c" stroke-width="1.6"/>
        <circle cx="68" cy="52" r="3" fill="none" stroke="#eab91c" stroke-width="1.6"/>`;
  }
}

function renderGlassesSvg(idx: number): string {
  switch (idx % 6) {
    case 0: // Gold investor aviators with lens gleam
      return `
        <g stroke="#c69214" stroke-width="1.8">
          <path d="M31 41 H45 L44 48.5 Q38 51.5 32 48 Z" fill="#17242e" fill-opacity="0.82"/>
          <path d="M51 41 H65 L64 48 Q58 51.5 52 48.5 Z" fill="#17242e" fill-opacity="0.82"/>
          <line x1="45" y1="42.5" x2="51" y2="42.5"/>
          <line x1="34" y1="47.2" x2="39" y2="42.2" stroke="#ffffff" stroke-opacity="0.45" stroke-width="1.3"/>
          <line x1="54" y1="47.2" x2="59" y2="42.2" stroke="#ffffff" stroke-opacity="0.45" stroke-width="1.3"/>
        </g>`;
    case 1: // Tortoiseshell half-moon Bauamt spectacles
      return `
        <g stroke="#5b3522" stroke-width="1.9" fill="#ffffff" fill-opacity="0.28">
          <path d="M33 44 H45 A6 5.5 0 0 1 33 44 Z"/>
          <path d="M51 44 H63 A6 5.5 0 0 1 51 44 Z"/>
          <line x1="45" y1="44" x2="51" y2="44"/>
        </g>`;
    case 2: // Bold Le Corbusier round architect frames
      return `
        <g stroke="#1b1d20" stroke-width="2.7" fill="#ffffff" fill-opacity="0.14">
          <circle cx="39.5" cy="44.2" r="6.2"/>
          <circle cx="56.5" cy="44.2" r="6.2"/>
          <line x1="45.7" y1="44.2" x2="50.3" y2="44.2"/>
        </g>`;
    case 3: // Polished brass monocle + fine chain
      return `
        <g fill="none">
          <circle cx="56.5" cy="44.2" r="6.5" fill="#fffaf0" fill-opacity="0.18" stroke="#d8a017" stroke-width="2.2"/>
          <path d="M62.5 46 Q67 57 62 71" stroke="#d8a017" stroke-width="1.3" stroke-dasharray="1.8 1.6"/>
        </g>`;
    case 4: // Sleek Berlin club wrap visor shades
      return `
        <path d="M30 40.5 H66 L63.5 48.5 H51.5 L48 45 L44.5 48.5 H32.5 Z" fill="#13161a" stroke="#eab91c" stroke-width="1.3"/>
        <line x1="35" y1="42.5" x2="43" y2="42.5" stroke="#ffffff" stroke-opacity="0.38" stroke-width="1.3" stroke-linecap="round"/>`;
    default: // Bare expressive eyes (subtle upper shadow)
      return "";
  }
}

function renderPropBadgeSvg(idx: number, badgeBg: string): string {
  let glyph = "";
  switch (idx % 6) {
    case 0: // Espresso demitasse + steam
      glyph = `<path d="M70 72 H81 V78 A5 5 0 0 1 76 83 H75 A5 5 0 0 1 70 78 Z" fill="#faf5eb"/><path d="M81 74 H83.5 A2.2 2.2 0 0 1 83.5 78.5 H81" stroke="#faf5eb" stroke-width="1.6" fill="none"/><path d="M74 69 Q75.5 67 74 65 M77.5 69 Q79 67 77.5 65" stroke="#f5d576" stroke-width="1.3" stroke-linecap="round" fill="none"/>`;
      break;
    case 1: // Red Bauamt stamp document
      glyph = `<rect x="70" y="68" width="12.5" height="14" rx="1.8" fill="#faf5eb"/><line x1="72.5" y1="72.5" x2="80" y2="72.5" stroke="#c23b2b" stroke-width="2"/><line x1="72.5" y1="76.5" x2="78.5" y2="76.5" stroke="#1d1f21" stroke-width="1.5"/><line x1="72.5" y1="79.5" x2="77" y2="79.5" stroke="#1d1f21" stroke-width="1.3"/>`;
      break;
    case 2: // Matcha oat-latte cup + straw
      glyph = `<line x1="78" y1="66" x2="76" y2="72" stroke="#eab91c" stroke-width="1.8" stroke-linecap="round"/><path d="M71 71.5 H81.5 L80 83 H72.5 Z" fill="#e9dfc9"/><path d="M72 75 H80.5 L79.7 81.5 H72.8 Z" fill="#6b9368"/>`;
      break;
    case 3: // Co-op steel wrench
      glyph = `<path d="M71 82 L79 74 M78 69 A3.8 3.8 0 1 0 81.5 72.5 L78.5 72 Z" stroke="#faf5eb" stroke-width="2.2" stroke-linecap="round" fill="none"/>`;
      break;
    case 4: // Antique golden Altbau key
      glyph = `<circle cx="73.5" cy="72.5" r="3.5" stroke="#eab91c" stroke-width="2.2" fill="none"/><path d="M76.5 75.5 L82.5 81.5 M80 79 L78.2 80.8" stroke="#eab91c" stroke-width="2.2" stroke-linecap="round"/>`;
      break;
    default: // Chilled champagne coupe
      glyph = `<path d="M71.5 69 H81.5 Q81 76.5 76.5 76.5 Q72 76.5 71.5 69 Z" fill="#f7da78"/><line x1="76.5" y1="76.5" x2="76.5" y2="82.5" stroke="#faf5eb" stroke-width="1.7"/><line x1="73" y1="82.5" x2="80" y2="82.5" stroke="#faf5eb" stroke-width="1.7" stroke-linecap="round"/>`;
      break;
  }
  return `<circle cx="76.5" cy="75.5" r="13.5" fill="${badgeBg}" stroke="#fffaf0" stroke-width="2.2"/>${glyph}`;
}

let nextPersonaClipSeq = 0;

export function renderPersonaSvg(
  persona: PlayerPersona,
  size: "xs" | "sm" | "md" | "lg" = "lg",
): string {
  const sw = ACCENT_SWATCHES[Math.abs(persona.accentIdx) % ACCENT_SWATCHES.length] ?? ACCENT_SWATCHES[0]!;
  const skin =
    SKIN_PALETTES[Math.abs(persona.hairIdx + persona.outfitIdx) % SKIN_PALETTES.length] ??
    SKIN_PALETTES[0]!;
  const showProp = size !== "xs";
  nextPersonaClipSeq += 1;
  const clipId = `bg-pclip-${nextPersonaClipSeq}`;
  const gradId = `bg-pgrad-${nextPersonaClipSeq}`;
  const bodyClip = `clip-path="url(#${clipId})"`;
  return `<span class="persona-avatar persona-${size}" title="${escapeHtml(persona.name)}">
    <svg class="persona-svg" viewBox="0 0 96 96" role="img" aria-label="${escapeHtml(persona.name)}">
      <defs>
        <clipPath id="${clipId}"><circle cx="48" cy="48" r="44.2"/></clipPath>
        <radialGradient id="${gradId}" cx="38%" cy="28%" r="72%">
          <stop offset="0%" stop-color="#fffdf8" stop-opacity="0.52"/>
          <stop offset="100%" stop-color="${sw.ring}" stop-opacity="0.18"/>
        </radialGradient>
      </defs>
      <circle cx="48" cy="48" r="45.5" fill="${sw.bg}"/>
      <g ${bodyClip}>
        <circle cx="48" cy="48" r="45.5" fill="url(#${gradId})"/>
        <!-- Subtle Berlin architectural backdrop: Fernsehturm & Altbau roofline -->
        <g fill="${sw.ring}" fill-opacity="0.15">
          <rect x="6" y="56" width="16" height="24"/>
          <polygon points="6,56 14,50 22,56"/>
          <rect x="74" y="52" width="18" height="28"/>
          <rect x="70" y="16" width="1.6" height="38"/>
          <circle cx="70.8" cy="28" r="4.2"/>
        </g>
        ${renderOutfitSvg(persona.outfitIdx)}
        <!-- Neck & chin cast shadow -->
        <path d="M41.5 56 H54.5 V69 Q48 73 41.5 69 Z" fill="${skin.base}"/>
        <path d="M41.5 57 Q48 63 54.5 57 V62 Q48 66 41.5 62 Z" fill="${skin.shade}" fill-opacity="0.55"/>
        <!-- Ears with inner contour -->
        <ellipse cx="29.5" cy="46.5" rx="3.8" ry="5.2" fill="${skin.base}"/>
        <path d="M29.2 44.5 Q27.8 46.5 29.5 48.5" stroke="${skin.shade}" stroke-width="1.2" fill="none"/>
        <ellipse cx="66.5" cy="46.5" rx="3.8" ry="5.2" fill="${skin.base}"/>
        <path d="M66.8 44.5 Q68.2 46.5 66.5 48.5" stroke="${skin.shade}" stroke-width="1.2" fill="none"/>
        <!-- Sculpted tapered head + subtle cheek/jaw plane -->
        <path d="M30 37 C30 24 38 20 48 20 C58 20 66 24 66 37 C66 49 62 59 53.5 62.2 C50.5 63.4 45.5 63.4 42.5 62.2 C34 59 30 49 30 37 Z" fill="${skin.base}"/>
        <path d="M58 26 C64 31 65 44 61 54 C58 59 53 62 48 62.6 C55 61 61 54 62 41 C62.5 34 61 29 58 26 Z" fill="${skin.shade}" fill-opacity="0.22"/>
        ${renderFaceExpressionSvg(persona.hairIdx, persona.glassesIdx, skin.shade, skin.blush)}
        ${renderHairOrHatSvg(persona.hairIdx)}
        ${renderGlassesSvg(persona.glassesIdx)}
      </g>
      <circle cx="48" cy="48" r="44.8" fill="none" stroke="${sw.ring}" stroke-width="2.6"/>
      ${showProp ? renderPropBadgeSvg(persona.propIdx, sw.badge) : ""}
    </svg>
  </span>`;
}

export function applyPersonaNameToDom(titleEl: HTMLElement, raw: string, prev: PlayerPersona): PlayerPersona {
  const cleaned = raw.slice(0, 28);
  const display = cleaned.trim().length > 0 ? cleaned.trim() : prev.name;
  const nameEl = titleEl.querySelector<HTMLElement>(".title-character-name");
  if (nameEl !== null) nameEl.textContent = display;
  const heroWrap = titleEl.querySelector<HTMLElement>(".title-hero .persona-avatar");
  if (heroWrap !== null) heroWrap.title = display;
  const heroSvg = titleEl.querySelector<SVGElement>(".title-hero .persona-svg");
  if (heroSvg !== null) heroSvg.setAttribute("aria-label", display);
  return { ...prev, presetId: "custom", name: display };
}

export function renderTitlePersonaStudioHtml(
  persona: PlayerPersona,
  editorOpen: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const backstory = getPersonaBackstory(persona, locale);
  const presetBtns = PERSONA_PRESET_ORDER.map((id) => {
    const def = getPresetPersona(id);
    const active = persona.presetId === id;
    return `<button type="button" class="persona-preset-pill${active ? " is-selected" : ""}" data-action="select-persona-preset" data-preset="${id}" aria-pressed="${active}" aria-label="${escapeHtml(def.persona.name)}" title="${escapeHtml(def.persona.name)}">${renderPersonaSvg(def.persona, "xs")}</button>`;
  }).join("");

  const sw = ACCENT_SWATCHES[Math.abs(persona.accentIdx) % ACCENT_SWATCHES.length] ?? ACCENT_SWATCHES[0]!;
  const editorDrawer = editorOpen
    ? `<div class="persona-editor-drawer">
        <div class="persona-name-row">
          <input type="text" id="persona-name-input" class="persona-name-input" maxlength="28" value="${escapeHtml(persona.name)}" aria-label="${escapeHtml(de ? "Vermieter-Name" : "Landlord name")}" placeholder="${escapeHtml(de ? "Name eingeben…" : "Enter landlord name…")}" />
          <button type="button" class="persona-mini-btn" data-action="cycle-persona-trait" data-trait="backstory" title="${escapeHtml(de ? "Neue Hintergrundgeschichte" : "Cycle backstory")}">${svgSparkle()}<span>${escapeHtml(de ? "Story" : "Story")}</span></button>
        </div>
        <div class="persona-trait-strip" role="group" aria-label="${escapeHtml(de ? "SVG-Baukasten" : "SVG Avatar Layers")}">
          <button type="button" class="persona-trait-btn" data-action="cycle-persona-trait" data-trait="hair">${escapeHtml(de ? "Kopf" : "Head")} ${persona.hairIdx + 1}/6</button>
          <button type="button" class="persona-trait-btn" data-action="cycle-persona-trait" data-trait="glasses">${escapeHtml(de ? "Brille" : "Eyes")} ${persona.glassesIdx + 1}/6</button>
          <button type="button" class="persona-trait-btn" data-action="cycle-persona-trait" data-trait="outfit">${escapeHtml(de ? "Stil" : "Suit")} ${persona.outfitIdx + 1}/5</button>
          <button type="button" class="persona-trait-btn" data-action="cycle-persona-trait" data-trait="prop">${escapeHtml(de ? "Extra" : "Prop")} ${persona.propIdx + 1}/6</button>
          <button type="button" class="persona-trait-btn" data-action="cycle-persona-trait" data-trait="accent">${escapeHtml(de ? sw.labelDe : sw.labelEn)}</button>
        </div>
      </div>`
    : "";

  return `
    <div class="title-character-card">
      <div class="title-character-top">
        <span class="title-persona-kicker">${escapeHtml(de ? "Vermieter-Avatar (kosmetisch)" : "Landlord Avatar (cosmetic)")}</span>
        <div class="persona-preset-row" role="group" aria-label="${escapeHtml(de ? "Figuren" : "Personas")}">
          ${presetBtns}
          <button type="button" class="persona-tool-btn" data-action="roll-persona" aria-label="${escapeHtml(de ? "Zufällige Figur würfeln" : "Roll random persona")}" title="${escapeHtml(de ? "Zufällige Figur würfeln" : "Roll random persona")}">
            <svg class="ico" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><rect x="3" y="3" width="14" height="14" rx="3"/><circle cx="7" cy="7" r="1.1" fill="currentColor"/><circle cx="13" cy="13" r="1.1" fill="currentColor"/><circle cx="10" cy="10" r="1.1" fill="currentColor"/></svg>
          </button>
          <button type="button" class="persona-tool-btn${editorOpen ? " is-active" : ""}" data-action="toggle-persona-editor" aria-expanded="${editorOpen}" aria-label="${escapeHtml(de ? "Figur anpassen" : "Customize SVG persona")}" title="${escapeHtml(de ? "SVG-Editor öffnen" : "Customize SVG persona")}">
            <svg class="ico" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M13.5 3.5 L16.5 6.5 L7 16 H4 V13 Z"/></svg>
          </button>
        </div>
      </div>
      <div class="title-character-bio">
        <strong class="title-character-name">${escapeHtml(persona.name)}</strong>
        <p class="title-character-story">“${escapeHtml(backstory)}”</p>
      </div>
      ${editorDrawer}
    </div>`;
}

export function renderTitleSavedGamesHtml(
  hasAutosave: boolean,
  autosaveMeta: SaveSlotMeta | null,
  saveSlots: readonly (SaveSlotMeta | null)[],
  activeSlot: 1 | 2 | 3 | null,
  savesOpen: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const occupiedSlots = saveSlots.filter((m) => m !== null).length;
  const totalSaves = (hasAutosave ? 1 : 0) + occupiedSlots;
  if (totalSaves === 0 && !savesOpen) {
    return "";
  }

  const toggleLabel = de
    ? `Spielstände & Slots (${occupiedSlots}/3)`
    : `Saved Runs & Slots (${occupiedSlots}/3)`;

  const rows = ([1, 2, 3] as const)
    .map((slot) => {
      const meta = saveSlots[slot - 1] ?? null;
      const isTarget = activeSlot === slot;
      if (meta === null) {
        return `<div class="title-slot-row is-empty${isTarget ? " is-target" : ""}">
          <span class="save-slot-num tabular">S${slot}</span>
          <span class="title-slot-empty">${escapeHtml(de ? "Freier Slot für neues Spiel" : "Empty slot for a parallel run")}</span>
          <button type="button" class="btn-secondary btn-slot" data-action="start-in-slot" data-slot="${slot}">${svgSave()}<span>${escapeHtml(de ? "Hier starten" : "Start here")}</span></button>
        </div>`;
      }
      const p = meta.persona !== undefined ? normalizePersona(meta.persona) : defaultPersona();
      const ym = de ? `J${meta.year} M${meta.month}` : `Y${meta.year} M${meta.month}`;
      const sub = `${scenarioDisplayName(meta.scenario)} · ${ym} · ${meta.houses} ${de ? (meta.houses === 1 ? "Haus" : "Häuser") : meta.houses === 1 ? "house" : "houses"} · ${formatCompactEur(meta.cashEur, locale)}`;
      return `<div class="title-slot-row${isTarget ? " is-target" : ""}">
        ${renderPersonaSvg(p, "xs")}
        <div class="title-slot-info">
          <strong class="title-slot-name">S${slot} · ${escapeHtml(p.name)}</strong>
          <span class="title-slot-sub tabular">${escapeHtml(sub)}</span>
        </div>
        <button type="button" class="btn-primary btn-slot" data-action="load-slot" data-slot="${slot}">${svgLoad()}<span>${escapeHtml(de ? "Laden" : "Resume")}</span></button>
      </div>`;
    })
    .join("");

  const autoNote =
    hasAutosave && autosaveMeta !== null
      ? (() => {
          const ap = autosaveMeta.persona !== undefined ? normalizePersona(autosaveMeta.persona) : defaultPersona();
          const ym = de ? `J${autosaveMeta.year} M${autosaveMeta.month}` : `Y${autosaveMeta.year} M${autosaveMeta.month}`;
          return `<div class="title-slot-row is-autosave">
            ${renderPersonaSvg(ap, "xs")}
            <div class="title-slot-info">
              <strong class="title-slot-name">${escapeHtml(de ? "Autosave" : "Autosave")} · ${escapeHtml(ap.name)}</strong>
              <span class="title-slot-sub tabular">${escapeHtml(`${scenarioDisplayName(autosaveMeta.scenario)} · ${ym} · ${formatCompactEur(autosaveMeta.cashEur, locale)}`)}</span>
            </div>
            <button type="button" class="btn-secondary btn-slot" data-action="continue-game">${svgCrown()}<span>${escapeHtml(de ? "Weiter" : "Resume")}</span></button>
          </div>`;
        })()
      : "";

  return `
    <div class="title-saves-wrap">
      <button type="button" class="btn-options-link title-saves-toggle" data-action="toggle-title-saves" aria-expanded="${savesOpen}">
        ${escapeHtml(toggleLabel)} ${savesOpen ? "▴" : "▾"}
      </button>
      ${savesOpen ? `<div class="title-saves-drawer">${autoNote}${rows}</div>` : ""}
    </div>`;
}
