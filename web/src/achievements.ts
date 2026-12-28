// Wave 13 achievements catalog, bitmask helpers, trophy cabinet modal, and unlock ribbon toast.
// Strictly structural against existing HudSnapshot fields plus RunStatsView (matching kernel RunStatsSnapshot).

import { escapeHtml, formatCompactEur, formatRent } from "./i18n.js";
import {
  svgCheck,
  svgClose,
  svgCoin,
  svgGavel,
  svgHouseFilled,
  svgMergeAnim,
} from "./icons_v2.js";
import {
  svgAchievementMedal,
  svgLockMedal,
  svgSparkBurst,
  svgTrophy,
  type AchievementId,
} from "./icons_v3.js";
import type { HudSnapshot, Locale } from "./types.js";

export type AchievementCategory = "all" | "starter" | "empire" | "scheme" | "chaos";

export interface RunStatsView {
  readonly loans_taken: number;
  readonly decrees_enacted: number;
  readonly merges_completed: number;
  readonly subsidies_claimed: number;
  readonly parks_owned: number;
  readonly neubau_owned: number;
  readonly max_rent_eur_sqm: number;
  readonly total_rent_collected_eur: number;
}

export interface AchievementDef {
  readonly bit: number;
  readonly id: AchievementId;
  readonly category: Exclude<AchievementCategory, "all">;
  readonly secret?: boolean;
  readonly titleEn: string;
  readonly titleDe: string;
  readonly descEn: string;
  readonly descDe: string;
}

export const ACHIEVEMENT_TOTAL = 16;

const FULL_MASK = (1 << ACHIEVEMENT_TOTAL) - 1;

export const ACHIEVEMENT_DEFS: readonly AchievementDef[] = [
  {
    bit: 0,
    id: "first_rent_hike",
    category: "starter",
    titleEn: "First Markup",
    titleDe: "Erster Aufschlag",
    descEn: "Raise one house's rent",
    descDe: "Miete einmal anheben",
  },
  {
    bit: 1,
    id: "greenwashing",
    category: "starter",
    titleEn: "Greenwashing",
    titleDe: "Greenwashing",
    descEn: "Own a city park",
    descDe: "Einen Stadtpark besitzen",
  },
  {
    bit: 2,
    id: "kiez_collector",
    category: "empire",
    titleEn: "Kiez Collector",
    titleDe: "Kiez-Sammler",
    descEn: "Own 5 district buildings",
    descDe: "5 Gebäude besitzen",
  },
  {
    bit: 3,
    id: "loophole_builder",
    category: "scheme",
    titleEn: "§ Loophole Builder",
    titleDe: "§-Lückenbauer",
    descEn: "Build a cap-free Neubau",
    descDe: "Einen Neubau errichten",
  },
  {
    bit: 4,
    id: "first_merge",
    category: "empire",
    titleEn: "First Superblock",
    titleDe: "Erster Superblock",
    descEn: "Merge two neighbor houses",
    descDe: "Zwei Häuser vereinen",
  },
  {
    bit: 5,
    id: "oat_milk_wave",
    category: "starter",
    titleEn: "Oat-Milk Wave",
    titleDe: "Hafermilch-Welle",
    descEn: "Upgrade courtyard or tenants",
    descDe: "Hof oder Mieter aufwerten",
  },
  {
    bit: 6,
    id: "grant_hunter",
    category: "scheme",
    titleEn: "Grant Hunter",
    titleDe: "Förderjäger",
    descEn: "Claim a Senate grant",
    descDe: "Senatszuschuss abrufen",
  },
  {
    bit: 7,
    id: "lawmaker",
    category: "scheme",
    titleEn: "Shadow Lawmaker",
    titleDe: "Erlass-Profi",
    descEn: "Enact any Senate decree",
    descDe: "Einen Erlass aktivieren",
  },
  {
    bit: 8,
    id: "leveraged",
    category: "starter",
    titleEn: "Leveraged",
    titleDe: "Gehebelt",
    descEn: "Take a Spree-Bank loan",
    descDe: "Einen Kredit aufnehmen",
  },
  {
    bit: 9,
    id: "debt_free",
    category: "empire",
    titleEn: "Debt Free",
    titleDe: "Schuldenfrei",
    descEn: "Hold a loan 1 mo & repay",
    descDe: "Kredit 1 Mo halten & tilgen",
  },
  {
    bit: 10,
    id: "courtroom_star",
    category: "chaos",
    titleEn: "Courtroom Star",
    titleDe: "Gerichts-Star",
    descEn: "Win an Amtsgericht case",
    descDe: "Einen Prozess gewinnen",
  },
  {
    bit: 11,
    id: "mega_block",
    category: "empire",
    titleEn: "Mega Block",
    titleDe: "Mega-Block",
    descEn: "Merge a 2×2 superblock",
    descDe: "2×2-Superblock bauen",
  },
  {
    bit: 12,
    id: "rent_shark_25",
    category: "chaos",
    titleEn: "Rent Shark 25",
    titleDe: "Miethai 25",
    descEn: "Hit €25/m² average rent",
    descDe: "25 €/m² Ø-Miete erreichen",
  },
  {
    bit: 13,
    id: "swiss_bunker",
    category: "scheme",
    titleEn: "Swiss Bunker",
    titleDe: "Zürich-Bunker",
    descEn: "Stash €100k offshore",
    descDe: "100k € offshore bunkern",
  },
  {
    bit: 14,
    id: "berlin_mogul",
    category: "empire",
    titleEn: "Berlin Mogul",
    titleDe: "Berlin-Mogul",
    descEn: "Win a Berlin run",
    descDe: "Eine Partie gewinnen",
  },
  {
    bit: 15,
    id: "bankrupt_saint",
    category: "chaos",
    secret: true,
    titleEn: "Bankrupt Saint",
    titleDe: "Pleite-Heiliger",
    descEn: "Go broke as Honest Co-op",
    descDe: "Als Genossenschaft pleite",
  },
] as const;

const CATEGORIES: readonly {
  readonly id: AchievementCategory;
  readonly en: string;
  readonly de: string;
}[] = [
  { id: "all", en: "All", de: "Alle" },
  { id: "starter", en: "Starter", de: "Start" },
  { id: "empire", en: "Empire", de: "Imperium" },
  { id: "scheme", en: "Scheme", de: "Tricks" },
  { id: "chaos", en: "Chaos", de: "Chaos" },
];

/** Count unlocked achievement bits in the lower 16 bits of a bitmask. */
export function countUnlockedAchievements(mask: number): number {
  let bits = (mask >>> 0) & FULL_MASK;
  let count = 0;
  while (bits !== 0) {
    bits &= bits - 1;
    count += 1;
  }
  return count;
}

/** Return achievement IDs newly set between prevMask and nextMask, in bit order 0..=15. */
export function diffNewAchievements(prevMask: number, nextMask: number): readonly AchievementId[] {
  const added = ((nextMask >>> 0) & ~(prevMask >>> 0)) & FULL_MASK;
  if (added === 0) {
    return [];
  }
  const out: AchievementId[] = [];
  for (const def of ACHIEVEMENT_DEFS) {
    if ((added & (1 << def.bit)) !== 0) {
      out.push(def.id);
    }
  }
  return out;
}

/** Look up the metadata definition for an AchievementId. */
export function getAchievementDef(id: AchievementId): AchievementDef {
  for (const def of ACHIEVEMENT_DEFS) {
    if (def.id === id) {
      return def;
    }
  }
  // Exhaustive fallback unreachable for typed AchievementId.
  const first = ACHIEVEMENT_DEFS[0];
  if (first !== undefined) {
    return first;
  }
  throw new Error(`Unknown achievement: ${String(id)}`);
}

interface CardProgress {
  readonly pct: number;
  readonly label: string;
}

function computeCardProgress(
  id: AchievementId,
  snap: HudSnapshot | null,
  stats: RunStatsView | null,
  locale: Locale,
): CardProgress | null {
  if (snap === null || snap.phase === "title") {
    return null;
  }
  const de = locale === "de";
  if (id === "kiez_collector") {
    const cur = Math.max(0, Math.min(5, Math.floor(snap.player_building_count)));
    return { pct: Math.round((cur / 5) * 100), label: `${cur}/5` };
  }
  if (id === "rent_shark_25") {
    const peak = Math.max(snap.avg_rent_eur_sqm, stats?.max_rent_eur_sqm ?? 0);
    const cur = Math.max(0, Math.min(25, Math.floor(peak)));
    return {
      pct: Math.round((Math.min(25, Math.max(0, peak)) / 25) * 100),
      label: de ? `${cur} €/25 €` : `€${cur}/€25`,
    };
  }
  if (id === "swiss_bunker") {
    const cur = Math.max(0, Math.min(100_000, snap.offshore_eur));
    return {
      pct: Math.round((cur / 100_000) * 100),
      label: `${formatCompactEur(cur, locale)} / ${formatCompactEur(100_000, locale)}`,
    };
  }
  return null;
}

function renderRunStatsStrip(
  snap: HudSnapshot,
  stats: RunStatsView | null,
  locale: Locale,
): string {
  const de = locale === "de";
  const houses = Math.max(0, snap.player_building_count);
  const peakRent = Math.max(snap.avg_rent_eur_sqm, stats?.max_rent_eur_sqm ?? 0);
  const merges = stats !== null ? stats.merges_completed : snap.superblock_count;
  const courts = Math.max(0, snap.courts_won);

  const mergeCount = Math.max(0, merges);
  const tiles: readonly { readonly ico: string; readonly val: string; readonly lbl: string; readonly tone?: string }[] = [
    { ico: svgHouseFilled(), val: String(houses), lbl: de ? (houses === 1 ? "Haus" : "Häuser") : houses === 1 ? "House" : "Houses", tone: "is-gold" },
    { ico: svgCoin(), val: formatRent(peakRent, locale), lbl: de ? "Spitze" : "Peak" },
    { ico: svgMergeAnim(), val: String(mergeCount), lbl: de ? (mergeCount === 1 ? "Fusion" : "Fusionen") : mergeCount === 1 ? "Merge" : "Merges", tone: "is-sage" },
    { ico: svgGavel(false), val: String(courts), lbl: de ? (courts === 1 ? "Urteil" : "Urteile") : courts === 1 ? "Court" : "Courts", tone: "is-crimson" },
  ];

  return `<div class="trophy-stats-row" aria-label="${escapeHtml(de ? "Lauf-Statistik" : "Run stats")}">
    ${tiles
      .map(
        (t) => `<div class="trophy-stat">
          <span class="trophy-stat-ico${t.tone !== undefined ? ` ${t.tone}` : ""}">${t.ico}</span>
          <strong class="tabular">${escapeHtml(t.val)}</strong>
          <span>${escapeHtml(t.lbl)}</span>
        </div>`,
      )
      .join("")}
  </div>`;
}

/** Render the interactive Achievements / Trophy Cabinet modal sheet. */
export function renderTrophyModalHtml(
  lifetimeMask: number,
  runMask: number,
  snap: HudSnapshot | null,
  stats: RunStatsView | null,
  tab: AchievementCategory,
  locale: Locale,
): string {
  const de = locale === "de";
  const unlockedMask = ((lifetimeMask >>> 0) | (runMask >>> 0)) & FULL_MASK;
  const currentRunMask = (runMask >>> 0) & FULL_MASK;
  const unlockedCount = countUnlockedAchievements(unlockedMask);
  const totalPct = Math.round((unlockedCount / ACHIEVEMENT_TOTAL) * 100);

  const heading = de ? "Erfolge" : "Achievements";
  const closeLbl = de ? "Schließen" : "Close";
  const secretDesc = de ? "Geheimer Erfolg" : "Secret achievement";

  const tabsHtml = CATEGORIES.map((cat) => {
    const active = cat.id === tab;
    let catUnlocked = 0;
    let catTotal = 0;
    for (const def of ACHIEVEMENT_DEFS) {
      if (cat.id === "all" || def.category === cat.id) {
        catTotal += 1;
        if ((unlockedMask & (1 << def.bit)) !== 0) {
          catUnlocked += 1;
        }
      }
    }
    const label = de ? cat.de : cat.en;
    return `<button type="button" class="trophy-tab${active ? " is-active" : ""}" data-action="trophy-tab" data-tab="${cat.id}" role="tab" aria-selected="${active}">
      <span>${escapeHtml(label)}</span>
      <span class="trophy-tab-num tabular">${catUnlocked}/${catTotal}</span>
    </button>`;
  }).join("");

  const visibleDefs =
    tab === "all"
      ? ACHIEVEMENT_DEFS
      : ACHIEVEMENT_DEFS.filter((def) => def.category === tab);

  const cardsHtml = visibleDefs
    .map((def) => {
      const bitFlag = 1 << def.bit;
      const unlocked = (unlockedMask & bitFlag) !== 0;
      const thisRun = unlocked && (currentRunMask & bitFlag) !== 0;
      const hiddenSecret = def.secret === true && !unlocked;

      const medalHtml = unlocked
        ? svgAchievementMedal(def.id)
        : hiddenSecret
          ? svgLockMedal()
          : `${svgAchievementMedal(def.id, "ach-medal-svg is-locked-ghost")}${svgLockMedal("ach-medal-lock-badge")}`;

      const title = hiddenSecret ? "???" : de ? def.titleDe : def.titleEn;
      const desc = hiddenSecret ? secretDesc : de ? def.descDe : def.descEn;

      const badgeTip = thisRun
        ? de
          ? "In dieser Partie freigeschaltet"
          : "Unlocked this run"
        : de
          ? "Zuvor freigeschaltet"
          : "Unlocked earlier";
      const badgeHtml = unlocked
        ? `<span class="trophy-check-dot${thisRun ? " is-this-run" : ""}" title="${escapeHtml(badgeTip)}" aria-label="${escapeHtml(badgeTip)}">${svgCheck()}</span>`
        : "";

      const prog = unlocked ? null : computeCardProgress(def.id, snap, stats, locale);
      const progHtml =
        prog !== null
          ? `<div class="trophy-card-prog">
              <div class="trophy-card-prog-track" aria-hidden="true"><span class="trophy-card-prog-fill" style="width:${prog.pct}%"></span></div>
              <span class="trophy-card-prog-lbl tabular">${escapeHtml(prog.label)}</span>
            </div>`
          : "";

      const cardCls = `trophy-card${unlocked ? " is-unlocked" : " is-locked"}${thisRun ? " is-run" : ""}`;
      return `<article class="${cardCls}" data-achievement="${def.id}">
        <div class="trophy-medal">${medalHtml}</div>
        <div class="trophy-card-body">
          <div class="trophy-card-top">
            <h3 class="trophy-card-title">${escapeHtml(title)}</h3>
            ${badgeHtml}
          </div>
          <p class="trophy-card-desc">${escapeHtml(desc)}</p>
          ${progHtml}
        </div>
      </article>`;
    })
    .join("");

  const statsHtml =
    snap !== null && snap.phase !== "title" ? renderRunStatsStrip(snap, stats, locale) : "";

  return `<div class="modal-sheet modal-trophies ui-interactive">
    <header class="modal-header trophy-header">
      <div class="trophy-title-group">
        <h2 class="modal-title">${svgTrophy("ico ico-trophy is-gold")}<span>${escapeHtml(heading)}</span></h2>
        <span class="trophy-count-pill tabular">${unlockedCount} / ${ACHIEVEMENT_TOTAL}</span>
      </div>
      <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(closeLbl)}" title="${escapeHtml(closeLbl)}">${svgClose()}</button>
    </header>
    <div class="trophy-progress-wrap">
      <div class="trophy-progress-track" role="progressbar" aria-valuenow="${unlockedCount}" aria-valuemin="0" aria-valuemax="${ACHIEVEMENT_TOTAL}" aria-label="${escapeHtml(`${heading}: ${unlockedCount} / ${ACHIEVEMENT_TOTAL}`)}">
        <span class="trophy-progress-fill" style="width:${totalPct}%"></span>
      </div>
    </div>
    ${statsHtml}
    <div class="trophy-tabs" role="tablist" aria-label="${escapeHtml(de ? "Kategorien" : "Categories")}">
      ${tabsHtml}
    </div>
    <div class="trophy-grid" role="tabpanel">
      ${cardsHtml}
    </div>
  </div>`;
}

/** Render the sleek top-center dark-ink & BVG-yellow achievement unlock ribbon. */
export function renderAchievementToastHtml(id: AchievementId, locale: Locale): string {
  const def = getAchievementDef(id);
  const de = locale === "de";
  const kicker = de ? "ERFOLG" : "ACHIEVEMENT";
  const title = de ? def.titleDe : def.titleEn;
  const aria = `${kicker}: ${title}`;

  return `<button type="button" class="ach-toast-ribbon ui-interactive" data-action="open-trophies" role="status" aria-live="polite" aria-label="${escapeHtml(aria)}" data-achievement="${def.id}">
    <span class="ach-toast-spark">${svgSparkBurst()}</span>
    <span class="ach-toast-medal">${svgAchievementMedal(def.id, "ach-medal-svg ach-medal-sm")}</span>
    <div class="ach-toast-body">
      <span class="ach-toast-kicker">${escapeHtml(kicker)}</span>
      <strong class="ach-toast-title">${escapeHtml(title)}</strong>
    </div>
  </button>`;
}
