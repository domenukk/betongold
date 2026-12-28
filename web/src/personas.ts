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

const SKIN_TONES: readonly string[] = [
  "#f2c9a5",
  "#eac09c",
  "#dfb18b",
  "#d5a07a",
  "#f0c4a2",
  "#c68e68",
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
    case 0: // Cashmere dark turtleneck
      return `<path d="M16 78 C18 59 62 59 64 78 Z" fill="#232629"/><rect x="33" y="53" width="14" height="9" rx="3" fill="#232629"/>`;
    case 1: // Senate navy blazer + pearl necklace
      return `<path d="M15 78 C18 59 62 59 65 78 Z" fill="#2b3d54"/><path d="M33 58 L40 72 L47 58 Z" fill="#f7f2e7"/><circle cx="36" cy="61" r="1.6" fill="#fffdf7"/><circle cx="40" cy="63" r="1.6" fill="#fffdf7"/><circle cx="44" cy="61" r="1.6" fill="#fffdf7"/>`;
    case 2: // Architect oat-linen jacket
      return `<path d="M15 78 C18 59 62 59 65 78 Z" fill="#cbb99d"/><path d="M34 58 L40 76 L46 58 Z" fill="#465447"/>`;
    case 3: // Co-op work jacket + collar
      return `<path d="M15 78 C18 59 62 59 65 78 Z" fill="#415865"/><path d="M31 58 L37 67 L40 61 L43 67 L49 58 Z" fill="#d98a3c"/>`;
    default: // Aristocrat pinstripe vest + gold cravat
      return `<path d="M15 78 C18 59 62 59 65 78 Z" fill="#1e2024"/><path d="M34 58 L40 73 L46 58 Z" fill="#f6efe2"/><path d="M38 60 L42 60 L41 71 L39 71 Z" fill="#d8a31a"/>`;
  }
}

function renderHairOrHatSvg(idx: number): string {
  switch (idx % 6) {
    case 0: // Slicked-back investor side-part
      return `<path d="M24 34 C23 20 34 15 44 16 C53 17 57 24 56 34 C53 26 46 23 36 24 C29 25 26 29 24 34 Z" fill="#2c221b"/>`;
    case 1: // Structured Charlottenburg bob + gold pearl studs
      return `<path d="M22 44 C20 25 28 16 40 16 C52 16 60 25 58 44 C56 33 53 26 40 25 C27 26 24 33 22 44 Z" fill="#8b6b4f"/><circle cx="24.5" cy="43" r="2.1" fill="#f3d47c"/><circle cx="55.5" cy="43" r="2.1" fill="#f3d47c"/>`;
    case 2: // Gentrifier architect top-knot + subtle beard shadow
      return `<circle cx="40" cy="14" r="5.5" fill="#3b2e25"/><path d="M24 33 C25 21 33 17 40 17 C47 17 55 21 56 33 C51 26 29 26 24 33 Z" fill="#3b2e25"/>`;
    case 3: // Vintage BVG-yellow/navy workman cap + friendly moustache
      return `<path d="M23 29 C24 18 33 15 40 15 C48 15 56 18 57 29 Z" fill="#1f2d42"/><path d="M21 29 Q40 25 60 30 L58 33 Q40 29 22 32 Z" fill="#eab91c"/><path d="M34 47 Q40 44 46 47" stroke="#4a3728" stroke-width="2.6" stroke-linecap="round" fill="none"/>`;
    case 4: // Aristocrat silk top-hat with gold band
      return `<rect x="27" y="7" width="26" height="19" rx="2.5" fill="#1b1d20"/><rect x="27" y="22" width="26" height="3.5" fill="#d9a41a"/><rect x="20" y="25" width="40" height="3.5" rx="1.7" fill="#1b1d20"/>`;
    default: // Knit Berlin techno beanie
      return `<path d="M24 31 C24 17 32 13 40 13 C48 13 56 17 56 31 Z" fill="#8f2d38"/><rect x="23" y="27" width="34" height="5.5" rx="2.5" fill="#6d1f28"/>`;
  }
}

function renderGlassesSvg(idx: number): string {
  switch (idx % 6) {
    case 0: // Gold investor aviators
      return `<g stroke="#c69214" stroke-width="1.7" fill="#1d2b36" fill-opacity="0.72"><rect x="27" y="34" width="11" height="8" rx="3"/><rect x="42" y="34" width="11" height="8" rx="3"/><line x1="38" y1="36.5" x2="42" y2="36.5"/></g>`;
    case 1: // Half-moon Bauamt reading glasses
      return `<g stroke="#5a3826" stroke-width="1.7" fill="#ffffff" fill-opacity="0.32"><path d="M28 37 H38 A5 5 0 0 1 28 37 Z"/><path d="M42 37 H52 A5 5 0 0 1 42 37 Z"/><line x1="38" y1="37" x2="42" y2="37"/></g>`;
    case 2: // Bold round Corbusier architect frames
      return `<g stroke="#1b1d20" stroke-width="2.3" fill="none"><circle cx="33" cy="37.5" r="5.2"/><circle cx="47" cy="37.5" r="5.2"/><line x1="38.2" y1="37.5" x2="41.8" y2="37.5"/></g>`;
    case 3: // Brass aristocrat monocle + chain
      return `<g fill="none"><circle cx="47" cy="37.5" r="5.4" stroke="#d49b16" stroke-width="2"/><path d="M52 39 Q55 48 51 58" stroke="#d49b16" stroke-width="1.2" stroke-dasharray="1.5 1.5"/></g>`;
    case 4: // Sleek dark club wrap shades
      return `<path d="M26 34 H54 L52 41 H42 L40 38 L38 41 H28 Z" fill="#141619" stroke="#eab91c" stroke-width="1.1"/>`;
    default: // Bare eyes with raised eyebrow
      return `<path d="M29 33 Q33 31 37 33" stroke="#3b2c22" stroke-width="1.6" stroke-linecap="round" fill="none"/>`;
  }
}

function renderPropBadgeSvg(idx: number, badgeBg: string): string {
  let glyph = "";
  switch (idx % 6) {
    case 0: // Espresso cup
      glyph = `<path d="M58 58 H68 V64 A4 4 0 0 1 64 68 H62 A4 4 0 0 1 58 64 Z" fill="#f7f2e7"/><path d="M68 60 H70 A2 2 0 0 1 70 64 H68" stroke="#f7f2e7" stroke-width="1.5" fill="none"/>`;
      break;
    case 1: // Bauamt stamp / fax scroll
      glyph = `<rect x="58" y="57" width="11" height="12" rx="1.5" fill="#f7f2e7"/><line x1="60" y1="61" x2="67" y2="61" stroke="#c23b2b" stroke-width="1.6"/><line x1="60" y1="65" x2="65" y2="65" stroke="#1d1f21" stroke-width="1.4"/>`;
      break;
    case 2: // Oat-milk carton
      glyph = `<path d="M59 59 L63.5 55.5 L68 59 V69 H59 Z" fill="#e8dcc4" stroke="#1d1f21" stroke-width="1.2"/><circle cx="63.5" cy="64" r="2.2" fill="#5b7d5a"/>`;
      break;
    case 3: // Co-op steel wrench
      glyph = `<path d="M59 68 L66 61 M65 57 A3.2 3.2 0 1 0 68 60 L65.5 59.5 Z" stroke="#f4efe6" stroke-width="2" stroke-linecap="round" fill="none"/>`;
      break;
    case 4: // Golden Altbau key
      glyph = `<circle cx="61.5" cy="60.5" r="3" stroke="#eab91c" stroke-width="2" fill="none"/><path d="M64 63 L69 68 M67 66 L65.5 67.5" stroke="#eab91c" stroke-width="2" stroke-linecap="round"/>`;
      break;
    default: // Champagne flute
      glyph = `<path d="M60.5 56 H66.5 L65.5 63 A2 2 0 0 1 61.5 63 Z" fill="#f6d878"/><line x1="63.5" y1="64.5" x2="63.5" y2="69" stroke="#f7f2e7" stroke-width="1.5"/><line x1="60.5" y1="69" x2="66.5" y2="69" stroke="#f7f2e7" stroke-width="1.5"/>`;
      break;
  }
  return `<circle cx="63.5" cy="63.5" r="11.5" fill="${badgeBg}" stroke="#fffaf0" stroke-width="1.8"/>${glyph}`;
}

let nextPersonaClipSeq = 0;

export function renderPersonaSvg(
  persona: PlayerPersona,
  size: "xs" | "sm" | "md" | "lg" = "lg",
): string {
  const sw = ACCENT_SWATCHES[Math.abs(persona.accentIdx) % ACCENT_SWATCHES.length] ?? ACCENT_SWATCHES[0]!;
  const skin = SKIN_TONES[Math.abs(persona.hairIdx + persona.outfitIdx) % SKIN_TONES.length] ?? SKIN_TONES[0]!;
  const showProp = size !== "xs";
  nextPersonaClipSeq += 1;
  const clipId = `bg-pclip-${nextPersonaClipSeq}`;
  const bodyClip = `clip-path="url(#${clipId})"`;
  return `<span class="persona-avatar persona-${size}" title="${escapeHtml(persona.name)}">
    <svg class="persona-svg" viewBox="0 0 80 80" role="img" aria-label="${escapeHtml(persona.name)}">
      <defs><clipPath id="${clipId}"><circle cx="40" cy="40" r="36.6"/></clipPath></defs>
      <circle cx="40" cy="40" r="38" fill="${sw.bg}"/>
      <g ${bodyClip}>
        <path d="M10 54 H70 M24 12 V68 M56 12 V68" stroke="${sw.ring}" stroke-opacity="0.16" stroke-width="1"/>
        ${renderOutfitSvg(persona.outfitIdx)}
        <rect x="35" y="48" width="10" height="9" rx="4" fill="${skin}"/>
        <circle cx="24.5" cy="39" r="3.2" fill="${skin}"/>
        <circle cx="55.5" cy="39" r="3.2" fill="${skin}"/>
        <rect x="25" y="21" width="30" height="31" rx="14" fill="${skin}"/>
        <circle cx="33.5" cy="37.5" r="1.7" fill="#1f1a17"/>
        <circle cx="46.5" cy="37.5" r="1.7" fill="#1f1a17"/>
        <path d="M39.5 38.5 L38.2 43 H41.2" stroke="#b98563" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
        <path d="M35.5 47.2 Q40 50.2 45 46.8" stroke="#7c4b38" stroke-width="1.8" stroke-linecap="round" fill="none"/>
        ${renderHairOrHatSvg(persona.hairIdx)}
        ${renderGlassesSvg(persona.glassesIdx)}
      </g>
      <circle cx="40" cy="40" r="37.5" fill="none" stroke="${sw.ring}" stroke-width="2.5"/>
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
        <span class="title-persona-kicker">${escapeHtml(de ? "Deine Vermieter-Figur" : "Your Landlord Persona")}</span>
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
