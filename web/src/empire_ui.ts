// Wave 23 replayability helpers: Daily Berlin deterministic seed, Run Mutator challenge picker,
// and Multi-District Berlin Empire expansion cards (Senate Masterplan + Victory Newspaper).

import { scenarioDisplayName } from "./hud_depth.js";
import { escapeHtml } from "./i18n.js";
import {
  svgBolt,
  svgCrown,
  svgSection,
  svgSparkle,
  svgTopHat,
} from "./icons_v2.js";
import {
  SCENARIO_ORDER,
  type HudSnapshot,
  type Locale,
  type RunMutator,
  type ScenarioId,
} from "./types.js";

export const RUN_MUTATOR_ORDER: readonly RunMutator[] = [
  "none",
  "mietendeckel",
  "zinsschock",
  "rival_blitz",
];

const DEFAULT_SEED = 2027;

export function dailyBerlinSeed(): number {
  const now = new Date();
  return now.getUTCFullYear() * 10_000 + (now.getUTCMonth() + 1) * 100 + now.getUTCDate();
}

export function formatDailyDateBadge(locale: Locale): string {
  const now = new Date();
  const monthsEn = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const monthsDe = ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"];
  const m = (locale === "de" ? monthsDe : monthsEn)[now.getUTCMonth()] ?? "Jan";
  return `${m} ${now.getUTCDate()}`;
}

export function rollRunSeed(override: number | null, dailySeed: boolean): number {
  if (override !== null) return override;
  if (dailySeed) return dailyBerlinSeed();
  const raw = (Date.now() ^ Math.floor(Math.random() * 0x7fff_ffff)) >>> 0;
  return raw === 0 || raw === DEFAULT_SEED ? DEFAULT_SEED + 1 : raw;
}

export function countConqueredBoroughs(mask: number): number {
  return ((mask & 1) !== 0 ? 1 : 0) + ((mask & 2) !== 0 ? 1 : 0) + ((mask & 4) !== 0 ? 1 : 0);
}

export function nextUnconqueredBorough(current: ScenarioId, mask: number): ScenarioId {
  const idx = SCENARIO_ORDER.indexOf(current);
  for (let step = 1; step <= SCENARIO_ORDER.length; step += 1) {
    const candidate = SCENARIO_ORDER[(idx + step) % SCENARIO_ORDER.length]!;
    const bit = candidate === "kreuz_kiez" ? 1 : candidate === "mitte_spitze" ? 2 : 4;
    if ((mask & bit) === 0 && candidate !== current) return candidate;
  }
  return SCENARIO_ORDER[(idx + 1) % SCENARIO_ORDER.length]!;
}

interface MutatorMeta {
  readonly labelEn: string;
  readonly labelDe: string;
  readonly hintEn: string;
  readonly hintDe: string;
  readonly icon: () => string;
}

const MUTATOR_META: Readonly<Record<RunMutator, MutatorMeta>> = {
  none: {
    labelEn: "Classic",
    labelDe: "Klassisch",
    hintEn: "Standard Berlin landlord rules.",
    hintDe: "Klassische Berliner Spielregeln.",
    icon: () => svgCrown(),
  },
  mietendeckel: {
    labelEn: "Rent Cap",
    labelDe: "Deckel",
    hintEn: "Permanent rent cap unless furnished, Neubau, or Micro-Lofts.",
    hintDe: "Dauer-Mietendeckel außer Möbliert, Neubau oder Mikrolofts.",
    icon: () => svgSection(),
  },
  zinsschock: {
    labelEn: "Rate Shock",
    labelDe: "Zinsschock",
    hintEn: "Starts in 14% Rate Hike + 35% steeper property tax.",
    hintDe: "Startet im 14 %-Zinsschock + 35 % höhere Grundsteuer.",
    icon: () => svgBolt(),
  },
  rival_blitz: {
    labelEn: "Rival Blitz",
    labelDe: "Rival-Blitz",
    hintEn: "ImmoRex AG starts on Month 1 and expands 30% faster.",
    hintDe: "ImmoRex AG startet ab Monat 1 und wächst 30 % schneller.",
    icon: () => svgTopHat(),
  },
};

export function renderMutatorAndSeedHtml(
  selectedMutator: RunMutator,
  dailySeed: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const btns = RUN_MUTATOR_ORDER.map((id) => {
    const m = MUTATOR_META[id];
    const active = id === selectedMutator;
    const tip = de ? m.hintDe : m.hintEn;
    return `<button type="button" class="seg-inline-btn mutator-btn${active ? " is-active" : ""}" data-action="select-mutator" data-mutator="${id}" title="${escapeHtml(tip)}" aria-pressed="${active}">${m.icon()}<span>${escapeHtml(de ? m.labelDe : m.labelEn)}</span></button>`;
  }).join("");
  const dailyBadge = formatDailyDateBadge(locale);
  const seedTip = de
    ? "Tages-Berlin: heute für alle derselbe Kiez-Seed"
    : "Daily Berlin: deterministic shared neighborhood seed for today";
  return `
    <div class="title-opt-row">
      <span class="title-section-label">${escapeHtml(de ? "Modus" : "Challenge")}</span>
      <div class="seg-inline" role="group">${btns}</div>
    </div>
    <div class="title-opt-row">
      <span class="title-section-label">${escapeHtml(de ? "Kiez-Seed" : "City Seed")}</span>
      <div class="seg-inline" role="group">
        <button type="button" class="seg-inline-btn${!dailySeed ? " is-active" : ""}" data-action="set-daily-seed" data-daily="false" aria-pressed="${!dailySeed}">${escapeHtml(de ? "Zufall" : "Random")}</button>
        <button type="button" class="seg-inline-btn${dailySeed ? " is-active" : ""}" data-action="set-daily-seed" data-daily="true" title="${escapeHtml(seedTip)}" aria-pressed="${dailySeed}">${svgSparkle()}<span>${escapeHtml(de ? `Tages-Berlin · ${dailyBadge}` : `Daily · ${dailyBadge}`)}</span></button>
      </div>
    </div>`;
}

export function renderTitleModeSummary(
  scenario: ScenarioId,
  mutator: RunMutator,
  dailySeed: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const m = MUTATOR_META[mutator];
  const parts = [scenarioDisplayName(scenario), de ? m.labelDe : m.labelEn];
  if (dailySeed) parts.push(de ? `Tages-Berlin` : `Daily`);
  return parts.join(" · ");
}

export function renderBoroughExpandDecreeRowHtml(snap: HudSnapshot, locale: Locale): string {
  const res = snap.reserve;
  if (res === undefined) return "";
  const stage = snap.unlock_stage || 1;
  if (stage < 6 && snap.phase !== "endless") return "";
  const de = locale === "de";
  const mask = res.boroughs_conquered_mask ?? 0;
  const count = countConqueredBoroughs(mask);
  const nextSc = nextUnconqueredBorough(snap.scenario, mask);
  const nextName = scenarioDisplayName(nextSc);
  const eligible = snap.phase === "endless" || res.city_charter_active === true;
  const btnLabel = eligible
    ? de ? `Nach ${nextName} →` : `Expand: ${nextName}`
    : de ? "Charta nötig" : "Needs Charter";
  return `
    <div class="policy-row is-landmark-reserve${eligible ? "" : " is-dim"}">
      <span class="policy-ico-badge" aria-hidden="true">${svgCrown()}</span>
      <div class="policy-info">
        <div class="policy-title">${escapeHtml(de ? `Nächster Bezirk: ${nextName}` : `Next Borough: ${nextName}`)}</div>
        <div class="policy-flavor">${escapeHtml(de ? "Nimm 25 % Kriegskasse & Figur mit in den nächsten Bezirk." : "Carry 25% war chest & persona into the next Berlin district.")}</div>
        <div class="policy-chips tabular">
          <span class="chip-num is-good">${escapeHtml(`${count}/3 ${de ? "Bezirke" : "Boroughs"}`)}</span>
          <span class="policy-stat">${svgSparkle()}<span>${escapeHtml(de ? "€28k–60k + Dividende" : "€28k–60k + dividends")}</span></span>
        </div>
      </div>
      <button type="button" class="btn-primary btn-policy" data-action="expand-borough" data-scenario="${nextSc}" ${eligible ? "" : "disabled"}>${escapeHtml(btnLabel)}</button>
    </div>`;
}

export function renderNewspaperExpandBtnHtml(snap: HudSnapshot, locale: Locale): string {
  const mask = (snap.reserve?.boroughs_conquered_mask ?? 0) |
    (snap.scenario === "kreuz_kiez" ? 1 : snap.scenario === "mitte_spitze" ? 2 : 4);
  const nextSc = nextUnconqueredBorough(snap.scenario, mask);
  const nextName = scenarioDisplayName(nextSc);
  const count = countConqueredBoroughs(mask);
  const de = locale === "de";
  const lbl =
    count >= 3
      ? de ? `Berlin-Kaiser (3/3) · ${nextName} →` : `Berlin Emperor (3/3) · ${nextName} →`
      : de ? `Weiter nach ${nextName} (${count}/3) →` : `Expand to ${nextName} (${count}/3) →`;
  return `<button type="button" class="btn-primary" data-action="expand-borough" data-scenario="${nextSc}">${escapeHtml(lbl)}</button>`;
}
