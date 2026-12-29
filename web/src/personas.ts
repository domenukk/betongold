// Mid-century Berlin editorial SVG portraits for the 4 playable archetypes
// and Title-Screen multi-slot save/resume cards.

import { scenarioDisplayName } from "./hud_depth.js";
import { escapeHtml, formatCompactEur } from "./i18n.js";
import { svgCrown } from "./icons_v2.js";
import { svgLoad, svgSave } from "./icons_v3.js";
import type { Archetype, Locale, PlayerPersona, PersonaPresetId, SaveSlotMeta } from "./types.js";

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
];

export function defaultPersona(): PlayerPersona {
  return { ...PERSONA_PRESETS[0]!.persona };
}

export function personaForArchetype(archetype: Archetype): PlayerPersona {
  const match = PERSONA_PRESETS.find((p) => p.defaultArchetype === archetype) ?? PERSONA_PRESETS[0]!;
  return { ...match.persona };
}

export function normalizePersona(raw: unknown): PlayerPersona {
  if (typeof raw !== "object" || raw === null) return defaultPersona();
  const r = raw as Record<string, unknown>;
  const presetRaw = r["presetId"];
  if (
    presetRaw === "justus" ||
    presetRaw === "gisela" ||
    presetRaw === "soeren" ||
    presetRaw === "kalle"
  ) {
    const found = PERSONA_PRESETS.find((p) => p.id === presetRaw);
    if (found !== undefined) return { ...found.persona };
  }
  return defaultPersona();
}

export function personaRenderKey(p: PlayerPersona): string {
  return `${p.presetId}|${p.name}`;
}

function renderJustusMiethaiSvg(cid: string): string {
  // Warm BVG amber-gold editorial poster + Fernsehturm spire + sharp dark wayfarers + charcoal overcoat.
  return `
    <defs>
      <clipPath id="${cid}"><circle cx="48" cy="48" r="45"/></clipPath>
      <linearGradient id="${cid}-bg" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#f8df87"/>
        <stop offset="100%" stop-color="#e3a825"/>
      </linearGradient>
    </defs>
    <g clip-path="url(#${cid})">
      <rect width="96" height="96" fill="url(#${cid}-bg)"/>
      <polygon points="0,0 56,0 26,96 0,96" fill="#fbe9a6" opacity="0.48"/>
      <g opacity="0.22" fill="#8b5a00">
        <rect x="75" y="14" width="2.2" height="50"/>
        <circle cx="76.1" cy="28" r="6"/>
        <rect x="75.5" y="6" width="1.2" height="10"/>
      </g>
      <path d="M10 96 L18 74 Q32 65 48 65 Q64 65 78 74 L86 96 Z" fill="#181b1f"/>
      <path d="M22 72 L36 96 L48 96 L41 67 Z" fill="#2c3139"/>
      <path d="M74 72 L60 96 L48 96 L55 67 Z" fill="#23272e"/>
      <rect x="40" y="62" width="16" height="16" rx="4" fill="#111316"/>
      <circle cx="62" cy="83" r="2.6" fill="#eab91c"/>
      <path d="M41 55 L41 65 Q48 68 55 65 L55 55 Z" fill="#d99f77"/>
      <path d="M48 55 L55 55 L55 65 Q51 67 48 66 Z" fill="#c38760"/>
      <ellipse cx="30.5" cy="43" rx="3.4" ry="5" fill="#eab894"/>
      <ellipse cx="65.5" cy="43" rx="3.4" ry="5" fill="#cf936c"/>
      <path d="M31 35 C31 21 65 21 65 35 L64 46 C63 56 56 62 48 62 C40 62 33 56 32 46 Z" fill="#f3c5a1"/>
      <path d="M48 22 C58 22 65 27 65 35 L64 46 C63 56 56 62 48 62 Z" fill="#e1ab84"/>
      <path d="M29 36 C28 19 42 13 55 15 C64 16 69 24 67 35 C63 26 54 25 41 27 C34 28 31 32 29 36 Z" fill="#1d1816"/>
      <path d="M35 22 C44 17 56 17 62 23 C54 20 44 20 35 22 Z" fill="#3e322d" opacity="0.7"/>
      <path d="M33 35 L63 35" stroke="#18181b" stroke-width="2.4" stroke-linecap="round"/>
      <path d="M32 36 L46.5 36 L45.5 46 C45 48 34 48 33 45 Z" fill="#15181c"/>
      <path d="M49.5 36 L64 36 L63 45 C62 48 51 48 50.5 46 Z" fill="#15181c"/>
      <path d="M34.5 37.8 L44.5 37.8 L44 44.5 L35.2 44.5 Z" fill="#232c36"/>
      <path d="M51.5 37.8 L61.5 37.8 L60.8 44.5 L52 44.5 Z" fill="#1f2730"/>
      <polygon points="36,38 39,38 36.2,44 35.2,44" fill="#f7e29a" opacity="0.65"/>
      <polygon points="53,38 56,38 53.2,44 52.2,44" fill="#f7e29a" opacity="0.5"/>
      <path d="M47.5 45 L49 50.5 L46.5 51.2" fill="none" stroke="#b97b55" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M42.5 55 Q49 57.5 54.5 53.5" fill="none" stroke="#7c3e2b" stroke-width="2.1" stroke-linecap="round"/>
    </g>
    <circle cx="48" cy="48" r="45.2" fill="none" stroke="#d49b12" stroke-width="2.4"/>`;
}

function renderGiselaBaronSvg(cid: string): string {
  // Cool Charlottenburg slate-blue editorial poster + neoclassical arch + silver bob + gold round glasses + silk scarf.
  return `
    <defs>
      <clipPath id="${cid}"><circle cx="48" cy="48" r="45"/></clipPath>
      <linearGradient id="${cid}-bg" x1="0" y1="0" x2="0.9" y2="1">
        <stop offset="0%" stop-color="#c9d9ee"/>
        <stop offset="100%" stop-color="#6c8bb5"/>
      </linearGradient>
    </defs>
    <g clip-path="url(#${cid})">
      <rect width="96" height="96" fill="url(#${cid}-bg)"/>
      <path d="M16 96 L16 38 A32 32 0 0 1 80 38 L80 96 Z" fill="#dce7f6" opacity="0.34"/>
      <path d="M11 96 L20 73 Q34 65 48 65 Q62 65 76 73 L85 96 Z" fill="#1e314d"/>
      <path d="M23 72 L38 96 L48 96 L42 66 Z" fill="#2c4468"/>
      <path d="M73 72 L58 96 L48 96 L54 66 Z" fill="#16263d"/>
      <path d="M39 66 Q48 75 57 66 L54 88 L48 82 L42 88 Z" fill="#f5e7c4"/>
      <path d="M48 68 Q53 72 57 66 L54 88 L48 82 Z" fill="#e5cf9a"/>
      <path d="M42 56 L42 67 Q48 70 54 67 L54 56 Z" fill="#d9a584"/>
      <path d="M25 56 C24 30 31 15 48 15 C65 15 72 30 71 56 C67 52 65 46 64 38 C60 25 36 25 32 38 C31 46 29 52 25 56 Z" fill="#cfd6e0"/>
      <path d="M32 36 C32 23 64 23 64 36 L63 47 C62 56 55 61 48 61 C41 61 34 56 33 47 Z" fill="#f4cbb0"/>
      <path d="M48 24 C57 24 64 29 64 36 L63 47 C62 56 55 61 48 61 Z" fill="#e4b394"/>
      <circle cx="31.2" cy="48.5" r="2.5" fill="#fffaf0"/>
      <circle cx="64.8" cy="48.5" r="2.5" fill="#e5d9c3"/>
      <path d="M27 37 C28 19 44 13 57 16 C66 18 71 27 69 40 C65 29 55 24 41 28 C34 30 30 33 27 37 Z" fill="#dde3ec"/>
      <path d="M48 15 C59 16 69 24 70 40 C65 30 57 25 48 25 Z" fill="#b7c2d1"/>
      <circle cx="40.5" cy="42" r="6.4" fill="#ffffff" fill-opacity="0.22" stroke="#d4a024" stroke-width="2"/>
      <circle cx="55.5" cy="42" r="6.4" fill="#ffffff" fill-opacity="0.22" stroke="#d4a024" stroke-width="2"/>
      <line x1="46.9" y1="42" x2="49.1" y2="42" stroke="#d4a024" stroke-width="1.8"/>
      <circle cx="40.8" cy="42.2" r="2.1" fill="#1d2430"/>
      <circle cx="55.2" cy="42.2" r="2.1" fill="#1d2430"/>
      <line x1="52.5" y1="38.2" x2="58.5" y2="45.2" stroke="#fff9e2" stroke-width="1.4" opacity="0.7"/>
      <path d="M35.5 34.5 Q40.5 32.5 44.5 34.2" fill="none" stroke="#808b99" stroke-width="1.6" stroke-linecap="round"/>
      <path d="M51.5 34.2 Q55.5 32.5 60.5 34.5" fill="none" stroke="#808b99" stroke-width="1.6" stroke-linecap="round"/>
      <path d="M43 54 Q48 57 53 53.5" fill="none" stroke="#b34d4d" stroke-width="2.1" stroke-linecap="round"/>
    </g>
    <circle cx="48" cy="48" r="45.2" fill="none" stroke="#365986" stroke-width="2.4"/>`;
}

function renderSoerenHipsterSvg(cid: string): string {
  // Matcha-sage editorial backdrop + Bauhaus terracotta sun + ribbed fisherman beanie + round frames + tote strap.
  return `
    <defs>
      <clipPath id="${cid}"><circle cx="48" cy="48" r="45"/></clipPath>
      <linearGradient id="${cid}-bg" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#c6dec0"/>
        <stop offset="100%" stop-color="#7fa87d"/>
      </linearGradient>
    </defs>
    <g clip-path="url(#${cid})">
      <rect width="96" height="96" fill="url(#${cid}-bg)"/>
      <circle cx="71" cy="24" r="16" fill="#d96b43" opacity="0.55"/>
      <path d="M12 96 L19 73 Q33 65 48 65 Q63 65 77 73 L84 96 Z" fill="#ebe1ce"/>
      <path d="M48 65 Q63 65 77 73 L84 96 L48 96 Z" fill="#dad0bb"/>
      <rect x="39" y="61" width="18" height="14" rx="5" fill="#e2d7c1"/>
      <path d="M23 70 L37 96 L47 96 L32 67 Z" fill="#2b332d"/>
      <path d="M41 55 L41 64 Q48 67 55 64 L55 55 Z" fill="#d8a27c"/>
      <ellipse cx="30.5" cy="44" rx="3.2" ry="4.6" fill="#ecc09c"/>
      <ellipse cx="65.5" cy="44" rx="3.2" ry="4.6" fill="#d6a07b"/>
      <path d="M31 37 C31 24 65 24 65 37 L64 47 C63 57 56 63 48 63 C40 63 33 57 32 47 Z" fill="#f1c6a4"/>
      <path d="M48 25 C58 25 65 30 65 37 L64 47 C63 57 56 63 48 63 Z" fill="#dfb08c"/>
      <path d="M33 48 C34 57 40 63 48 63 C56 63 62 57 63 48 C59 53 54 54 48 54 C42 54 37 53 33 48 Z" fill="#5e4332" opacity="0.88"/>
      <path d="M29 36 C30 28 34 25 48 25 C62 25 66 28 67 36 C63 32 56 31 48 31 C40 31 33 32 29 36 Z" fill="#4f3728"/>
      <path d="M30 30 C31 15 41 11 48 11 C55 11 65 15 66 30 Z" fill="#c95b38"/>
      <path d="M48 11 C55 11 65 15 66 30 L48 30 Z" fill="#ae492a"/>
      <rect x="27.5" y="25.5" width="41" height="8" rx="4" fill="#d96b43"/>
      <g stroke="#9b3d20" stroke-width="1.3" opacity="0.55">
        <line x1="35" y1="26" x2="35" y2="33"/>
        <line x1="42" y1="26" x2="42" y2="33"/>
        <line x1="48" y1="26" x2="48" y2="33"/>
        <line x1="54" y1="26" x2="54" y2="33"/>
        <line x1="61" y1="26" x2="61" y2="33"/>
      </g>
      <circle cx="40.2" cy="42.5" r="5.9" fill="#ffffff" fill-opacity="0.16" stroke="#2c241f" stroke-width="2.1"/>
      <circle cx="55.8" cy="42.5" r="5.9" fill="#ffffff" fill-opacity="0.16" stroke="#2c241f" stroke-width="2.1"/>
      <line x1="46.1" y1="42.5" x2="49.9" y2="42.5" stroke="#2c241f" stroke-width="2"/>
      <circle cx="40.4" cy="42.6" r="2.0" fill="#1e1b18"/>
      <circle cx="55.6" cy="42.6" r="2.0" fill="#1e1b18"/>
      <path d="M43.5 55.5 Q48 57.6 52.5 55.5" fill="none" stroke="#f1c6a4" stroke-width="1.9" stroke-linecap="round"/>
    </g>
    <circle cx="48" cy="48" r="45.2" fill="none" stroke="#537d51" stroke-width="2.4"/>`;
}

function renderKalleGenosseSvg(cid: string): string {
  // Warm terracotta-apricot Altbau backdrop + curly warm hair + friendly open smile + teal work jacket + Breton stripes.
  return `
    <defs>
      <clipPath id="${cid}"><circle cx="48" cy="48" r="45"/></clipPath>
      <linearGradient id="${cid}-bg" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#f3d2be"/>
        <stop offset="100%" stop-color="#d88f6e"/>
      </linearGradient>
    </defs>
    <g clip-path="url(#${cid})">
      <rect width="96" height="96" fill="url(#${cid}-bg)"/>
      <polygon points="8,96 8,44 26,28 44,44 44,96" fill="#fbe4d5" opacity="0.34"/>
      <path d="M11 96 L18 73 Q33 65 48 65 Q63 65 78 73 L85 96 Z" fill="#235756"/>
      <path d="M48 65 Q63 65 78 73 L85 96 L48 96 Z" fill="#1b4443"/>
      <path d="M36 67 L60 67 L57 96 L39 96 Z" fill="#f7f1e3"/>
      <g stroke="#29465b" stroke-width="2.6">
        <line x1="38" y1="75" x2="58" y2="75"/>
        <line x1="38" y1="82" x2="58" y2="82"/>
        <line x1="39" y1="89" x2="57" y2="89"/>
      </g>
      <path d="M35 65 Q48 73 61 65 L59 72 Q48 78 37 72 Z" fill="#c24833"/>
      <path d="M41 55 L41 66 Q48 69 55 66 L55 55 Z" fill="#d39672"/>
      <ellipse cx="30" cy="43.5" rx="3.4" ry="4.8" fill="#eab996"/>
      <ellipse cx="66" cy="43.5" rx="3.4" ry="4.8" fill="#d59c76"/>
      <path d="M31 36 C31 22 65 22 65 36 L64 47 C63 56 56 62 48 62 C40 62 33 56 32 47 Z" fill="#f1c29e"/>
      <path d="M48 23 C58 23 65 28 65 36 L64 47 C63 56 56 62 48 62 Z" fill="#dfa983"/>
      <path d="M27 37 C24 27 30 16 40 15 C45 12 56 12 62 17 C69 20 71 30 68 38 C64 30 57 27 48 27 C39 27 31 30 27 37 Z" fill="#6b3e28"/>
      <path d="M48 13 C57 13 69 20 68 38 C64 30 57 27 48 27 Z" fill="#542f1d"/>
      <circle cx="40.5" cy="42" r="2.5" fill="#1d1b19"/>
      <circle cx="55.5" cy="42" r="2.5" fill="#1d1b19"/>
      <circle cx="41.3" cy="41.2" r="0.8" fill="#ffffff"/>
      <circle cx="56.3" cy="41.2" r="0.8" fill="#ffffff"/>
      <path d="M35.5 36.2 Q40.5 33.8 44.5 36" fill="none" stroke="#542f1d" stroke-width="1.9" stroke-linecap="round"/>
      <path d="M51.5 36 Q55.5 33.8 60.5 36.2" fill="none" stroke="#542f1d" stroke-width="1.9" stroke-linecap="round"/>
      <path d="M41.5 52.5 Q48 58 54.5 52.5" fill="none" stroke="#803d29" stroke-width="2.2" stroke-linecap="round"/>
    </g>
    <circle cx="48" cy="48" r="45.2" fill="none" stroke="#b95638" stroke-width="2.4"/>`;
}

export function renderPersonaSvg(persona: PlayerPersona, size: "xs" | "sm" | "md" | "lg"): string {
  const cid = `bp-${persona.presetId}-${size}`;
  const art =
    persona.presetId === "gisela"
      ? renderGiselaBaronSvg(cid)
      : persona.presetId === "soeren"
        ? renderSoerenHipsterSvg(cid)
        : persona.presetId === "kalle"
          ? renderKalleGenosseSvg(cid)
          : renderJustusMiethaiSvg(cid);
  return `
    <span class="persona-avatar persona-${size}" title="${escapeHtml(persona.name)}">
      <svg class="persona-svg" viewBox="0 0 96 96" role="img" aria-label="${escapeHtml(persona.name)}">
        ${art}
      </svg>
    </span>`;
}

export function renderTitleSavedGamesHtml(
  hasAutosave: boolean,
  autosaveMeta: SaveSlotMeta | null,
  saveSlots: readonly (SaveSlotMeta | null)[],
  activeSlot: 1 | 2 | 3 | null,
  open: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const filledCount = saveSlots.filter((s) => s !== null).length;
  const toggleLabel = de
    ? `Spielstände (${filledCount}/3) ${open ? "▲" : "▼"}`
    : `Saved Games (${filledCount}/3) ${open ? "▲" : "▼"}`;

  const slotRows = ([1, 2, 3] as const).map((slot) => {
    const meta = saveSlots[slot - 1] ?? null;
    const isTarget = activeSlot === slot;
    if (meta === null) {
      return `
        <div class="title-slot-row is-empty${isTarget ? " is-target" : ""}">
          <span class="title-slot-badge tabular">${slot}</span>
          <span class="title-slot-meta">${escapeHtml(de ? "Freier Platz" : "Empty Slot")}</span>
          <button type="button" class="btn-secondary title-slot-btn" data-action="start-in-slot" data-slot="${slot}">${svgSave()}<span>${escapeHtml(de ? "Hier starten" : "Start Here")}</span></button>
        </div>`;
    }
    const ym = de ? `J${meta.year} M${meta.month}` : `Y${meta.year} M${meta.month}`;
    const pName = meta.persona?.name ?? (de ? "Vermieter" : "Landlord");
    const sub = `${scenarioDisplayName(meta.scenario)} · ${ym} · ${meta.houses} ${de ? (meta.houses === 1 ? "Haus" : "Häuser") : meta.houses === 1 ? "house" : "houses"} · ${formatCompactEur(meta.cashEur, locale)}`;
    return `
      <div class="title-slot-row${isTarget ? " is-target" : ""}">
        <span class="title-slot-badge tabular">${slot}</span>
        ${meta.persona !== undefined ? renderPersonaSvg(meta.persona, "xs") : ""}
        <div class="title-slot-info">
          <strong class="title-slot-name">${escapeHtml(pName)}</strong>
          <span class="title-slot-sub tabular">${escapeHtml(sub)}</span>
        </div>
        <button type="button" class="btn-primary title-slot-btn" data-action="load-slot" data-slot="${slot}">${svgLoad()}<span>${escapeHtml(de ? "Laden" : "Load")}</span></button>
      </div>`;
  });

  const autoRow =
    hasAutosave && autosaveMeta !== null
      ? (() => {
          const ym = de ? `J${autosaveMeta.year} M${autosaveMeta.month}` : `Y${autosaveMeta.year} M${autosaveMeta.month}`;
          return `
            <div class="title-slot-row is-auto">
              <span class="title-slot-badge">${svgCrown()}</span>
              ${autosaveMeta.persona !== undefined ? renderPersonaSvg(autosaveMeta.persona, "xs") : ""}
              <div class="title-slot-info">
                <strong class="title-slot-name">${escapeHtml(de ? "Autosave" : "Autosave")} · ${escapeHtml(autosaveMeta.persona?.name ?? "")}</strong>
                <span class="title-slot-sub tabular">${escapeHtml(`${scenarioDisplayName(autosaveMeta.scenario)} · ${ym} · ${formatCompactEur(autosaveMeta.cashEur, locale)}`)}</span>
              </div>
              <button type="button" class="btn-primary title-slot-btn" data-action="continue-game">${svgLoad()}<span>${escapeHtml(de ? "Weiter" : "Resume")}</span></button>
            </div>`;
        })()
      : "";

  return `
    <div class="title-saves-wrap">
      <button type="button" class="title-options-toggle title-saves-toggle" data-action="toggle-title-saves" aria-expanded="${open}">
        ${escapeHtml(toggleLabel)}
      </button>
      ${open ? `<div class="title-saves-drawer">${autoRow}${slotRows.join("")}</div>` : ""}
    </div>`;
}
