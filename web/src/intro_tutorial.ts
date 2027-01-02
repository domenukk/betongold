// Wave 13 3-beat visual intro overlay, interactive tutorial coachmark, and compact icon legend popover.

import { escapeHtml, formatCompactEur } from "./i18n.js";
import { ICONS } from "./icons.js";
import {
  svgArrowRight,
  svgBolt,
  svgBuild,
  svgClickHand,
  svgClose,
  svgCoin,
  svgCrown,
  svgFlame,
  svgHouseFilled,
  svgMegaphone,
  svgMergeAnim,
  svgSection,
  svgSenate,
  svgTrendDown,
  svgTrendUp,
} from "./icons_v2.js";
import {
  svgArrowLeft,
  svgArrowUp,
  svgBookGuide,
  svgIntroScene,
  svgMouseScroll,
  svgTapRipple,
} from "./icons_v3.js";
import type { HudSnapshot, Locale, ModalId } from "./types.js";

export type IntroStep = 0 | 1 | 2;

export const INTRO_STEP_COUNT = 3;

export type TutorialStepId =
  | "tap_house"
  | "raise_rent"
  | "expand_city"
  | "open_merge"
  | "exec_merge"
  | "open_senate";

interface IntroSlideCopy {
  readonly tag: string;
  readonly headlineEn: string;
  readonly headlineDe: string;
  readonly formula: (de: boolean, winLabel: string, isTouch: boolean) => string;
}

function chip(iconHtml: string, text: string, tone = ""): string {
  return `<span class="intro-chip${tone.length > 0 ? ` ${tone}` : ""}">${iconHtml}<span>${escapeHtml(text)}</span></span>`;
}

function op(symbol: string, cls = ""): string {
  return `<span class="intro-op${cls.length > 0 ? ` ${cls}` : ""}" aria-hidden="true">${escapeHtml(symbol)}</span>`;
}

const INTRO_SLIDES: readonly IntroSlideCopy[] = [
  {
    tag: "01 / 03",
    headlineEn: "Squeeze Your Altbau",
    headlineDe: "Altbau ausquetschen",
    formula: (de, _winLabel, isTouch) =>
      `${chip(svgClickHand(), de ? (isTouch ? "Tippen" : "Klick") : isTouch ? "Tap" : "Click")}` +
      `${op("→")}` +
      `${chip(svgHouseFilled(), "Altbau", "is-gold")}` +
      `${op("→")}` +
      `${chip(svgCoin(), de ? "Gierig / Hai €+" : "Greedy / Shark €+", "is-sage")}`,
  },
  {
    tag: "02 / 03",
    headlineEn: "Merge & Milk the Senate",
    headlineDe: "Fusion & Subventionen",
    formula: (de) =>
      `<span class="intro-formula-group">${chip("", "1×1")}${op("+")}${chip("", "1×1")}${op("→")}${chip(svgMergeAnim(), "2×1", "is-gold")}</span>` +
      `${op("·")}` +
      `${chip(svgSenate(), de ? "Senat €+" : "Senate €+", "is-sage")}`,
  },
  {
    tag: "03 / 03",
    headlineEn: "Crush Protests. Own Berlin.",
    headlineDe: "Aufstand stoppen. Berlin erobern.",
    formula: (de, winLabel) =>
      `${chip(svgCrown(), winLabel, "is-gold")}` +
      `${op(de ? "vs." : "vs", "is-vs")}` +
      `${chip(svgMegaphone(false), de ? "Votum 100 %" : "Vote 100%", "is-crimson")}`,
  },
] as const;

/** Render the 3-beat illustrated Berlin-poster onboarding overlay (not a .modal-sheet). */
export function renderIntroOverlayHtml(
  step: IntroStep,
  locale: Locale,
  winTargetEur = 550_000,
  isTouch = false,
): string {
  const de = locale === "de";
  const winLabel = formatCompactEur(winTargetEur > 0 ? winTargetEur : 550_000, locale);
  const voteLabel = de ? "100% Votum" : "100% Vote";
  const clamped: IntroStep = step === 2 ? 2 : step === 1 ? 1 : 0;
  const slide = INTRO_SLIDES[clamped] ?? INTRO_SLIDES[0];
  if (slide === undefined) {
    return "";
  }

  const headline = de ? slide.headlineDe : slide.headlineEn;
  const skipLbl = de ? "Überspringen" : "Skip";
  const backLbl = de ? "Zurück" : "Back";
  const isLast = clamped === INTRO_STEP_COUNT - 1;
  const nextLbl = isLast
    ? de
      ? "Los geht's"
      : "Start Playing"
    : de
      ? "Weiter"
      : "Next";
  const dialogLbl = de ? `Einführung ${clamped + 1} von 3` : `Intro ${clamped + 1} of 3`;

  const dotsHtml = ([0, 1, 2] as const)
    .map((idx) => {
      const active = idx === clamped;
      const aria = de ? `Schritt ${idx + 1} von 3` : `Step ${idx + 1} of 3`;
      return `<button type="button" class="intro-dot${active ? " is-active" : ""}" data-action="intro-goto" data-step="${idx}" aria-label="${escapeHtml(aria)}"${active ? ' aria-current="step"' : ""}></button>`;
    })
    .join("");

  const backBtn =
    clamped > 0
      ? `<button type="button" class="intro-back-btn" data-action="intro-prev" aria-label="${escapeHtml(backLbl)}" title="${escapeHtml(backLbl)}">${svgArrowLeft()}</button>`
      : "";

  return `<div class="intro-backdrop" data-action="intro-skip" aria-hidden="true"></div>
  <section class="intro-card ui-interactive" role="dialog" aria-modal="true" aria-label="${escapeHtml(dialogLbl)}" data-intro-step="${clamped}">
    <div class="intro-top">
      <span class="intro-tag tabular">${escapeHtml(slide.tag)}</span>
      <button type="button" class="intro-skip-btn" data-action="intro-skip">${escapeHtml(skipLbl)}</button>
    </div>
    <div class="intro-scene-wrap">
      ${svgIntroScene(clamped, winLabel, voteLabel)}
    </div>
    <h2 class="intro-title">${escapeHtml(headline)}</h2>
    <div class="intro-formula">
      ${slide.formula(de, winLabel, isTouch)}
    </div>
    <div class="intro-foot">
      <div class="intro-foot-left">
        ${backBtn}
        <div class="intro-dots" role="group" aria-label="${escapeHtml(de ? "Schritte" : "Steps")}">
          ${dotsHtml}
        </div>
      </div>
      <button type="button" class="intro-next-btn" data-action="intro-next">
        <span>${escapeHtml(nextLbl)}</span>
        ${isLast ? "" : svgArrowRight()}
      </button>
    </div>
  </section>`;
}

/** Resolve the single active interactive tutorial coachmark step (or null when inactive). */
export function resolveTutorialStep(
  snap: HudSnapshot | null,
  buildTrayOpen: boolean,
  activeModal: ModalId | null,
  introOpen: boolean,
  dismissed: boolean,
): TutorialStepId | null {
  if (
    snap === null ||
    snap.phase !== "playing" ||
    introOpen ||
    dismissed ||
    activeModal !== null ||
    snap.unlock_stage >= 5
  ) {
    return null;
  }

  const stage = snap.unlock_stage || 1;
  if (stage === 1) {
    return snap.selected?.owner === "player" ? "raise_rent" : "tap_house";
  }
  if (stage === 2) {
    return buildTrayOpen ? null : "expand_city";
  }
  if (stage === 3) {
    return snap.active_tool === "merge_block" ? "exec_merge" : "open_merge";
  }
  if (stage === 4) {
    return "open_senate";
  }
  return null;
}

interface CoachMeta {
  readonly dotIndex: number;
  readonly icon: string;
  readonly textEn: string;
  readonly textDe: string;
  readonly tone: string;
}

function getCoachMeta(step: TutorialStepId, remaining: number, isTouch: boolean): CoachMeta {
  switch (step) {
    case "tap_house":
      return {
        dotIndex: 0,
        icon: svgClickHand("ico ico-tut-hand"),
        textEn: isTouch ? "Tap your gold house" : "Click your gold house",
        textDe: isTouch ? "Gold-Haus antippen" : "Gold-Haus anklicken",
        tone: "is-gold",
      };
    case "raise_rent":
      return {
        dotIndex: 1,
        icon: svgArrowUp("ico ico-tut-bounce"),
        textEn: "Pick Greedy rent",
        textDe: "Miete auf Gierig",
        tone: "is-gold",
      };
    case "expand_city":
      return {
        dotIndex: 2,
        icon: svgBuild("ico"),
        textEn: remaining <= 1 ? "Buy or build 1 more" : `Buy ${remaining} or build a Park`,
        textDe: remaining <= 1 ? "Noch 1 Haus bauen" : `${remaining} kaufen / Park bauen`,
        tone: "is-sage",
      };
    case "open_merge":
      return {
        dotIndex: 3,
        icon: svgMergeAnim("ico ico-merge-anim"),
        textEn: isTouch ? "Tap Merge below" : "Click Merge below",
        textDe: "Unten Vereinen wählen",
        tone: "is-gold",
      };
    case "exec_merge":
      return {
        dotIndex: 3,
        icon: svgTapRipple("ico ico-tap-ripple"),
        textEn: "Merge 2 neighbor roofs",
        textDe: "2 Nachbar-Dächer vereinen",
        tone: "is-gold",
      };
    case "open_senate":
      return {
        dotIndex: 4,
        icon: svgSenate("ico"),
        textEn: "Open Senate → Grant",
        textDe: "Senat → Zuschuss",
        tone: "is-gold",
      };
  }
}

/** Render the compact bottom-center floating tutorial coachmark pill. */
export function renderTutorialCoachHtml(
  step: TutorialStepId,
  snap: HudSnapshot,
  locale: Locale,
  isTouch = false,
): string {
  const de = locale === "de";
  const stage = Math.max(1, Math.min(6, snap.unlock_stage || 1));
  const hasDock = stage >= 2;
  const remaining = Math.max(1, (snap.goal_target > 0 && stage === 2 ? snap.goal_target : 3) - snap.player_building_count);
  const meta = getCoachMeta(step, remaining, isTouch);
  const prompt = de ? meta.textDe : meta.textEn;
  const dismissLbl = de ? "Hinweis ausblenden" : "Dismiss tip";
  const focusLbl = de ? `Tipp: ${prompt}` : `Tip: ${prompt}`;

  return `<div class="tut-pill ui-interactive${hasDock ? " has-dock" : ""}" data-tutorial-step="${step}" role="status" aria-live="polite">
    <button type="button" class="tut-main" data-action="tutorial-focus" aria-label="${escapeHtml(focusLbl)}">
      <span class="tut-ico ${meta.tone}">${meta.icon}</span>
      <span class="tut-text">${escapeHtml(prompt)}</span>
      <span class="tut-stage-badge tabular" aria-hidden="true">${stage}/6</span>
    </button>
    <button type="button" class="btn-close-ico tut-dismiss" data-action="tutorial-dismiss" aria-label="${escapeHtml(dismissLbl)}" title="${escapeHtml(dismissLbl)}">${svgClose()}</button>
  </div>`;
}

interface LegendEntry {
  readonly icon: string;
  readonly en: string;
  readonly de: string;
  readonly tone?: string;
}

/** Render the compact 2-column visual icon legend popover. */
export function renderLegendPopoverHtml(locale: Locale, winTargetEur = 550_000): string {
  const de = locale === "de";
  const winLabel = formatCompactEur(winTargetEur > 0 ? winTargetEur : 550_000, locale);
  const title = de ? "Symbol-Legende" : "Icon Guide";
  const closeLbl = de ? "Schließen" : "Close";
  const panLbl = de ? "WASD / Ziehen" : "WASD / Drag";
  const zoomLbl = de ? "Scrollen" : "Scroll";
  const entries: readonly LegendEntry[] = [
    { icon: svgCoin(), en: "Cash / Ledger", de: "Kasse / Bilanz" },
    { icon: svgHouseFilled(), en: "Your Houses", de: "Deine Häuser", tone: "is-gold" },
    { icon: svgCrown(), en: `Win: ${winLabel}`, de: `Sieg: ${winLabel}`, tone: "is-gold" },
    { icon: svgMegaphone(false), en: "100%: Lose", de: "100 %: Verlust", tone: "is-crimson" },
    { icon: svgBolt(), en: "Power Grid", de: "Fernwärme", tone: "is-gold" },
    { icon: svgFlame(), en: "Scandal Risk", de: "Skandal-Risiko", tone: "is-crimson" },
    { icon: svgSection(), en: "Cap-free Neubau", de: "Ohne Mietdeckel" },
    { icon: ICONS.city_park(), en: "Park: +18%", de: "Park: +18 %", tone: "is-sage" },
    { icon: svgTrendUp(), en: "Boom / Bubble", de: "Boom / Blase", tone: "is-sage" },
    { icon: svgTrendDown(), en: "Rates / Sale", de: "Zins / Rabatt", tone: "is-crimson" },
  ];

  const itemsHtml = entries.map(
    (entry) => `<div class="legend-item">
      <span class="legend-ico${entry.tone !== undefined ? ` ${entry.tone}` : ""}">${entry.icon}</span>
      <span>${escapeHtml(de ? entry.de : entry.en)}</span>
    </div>`,
  ).join("");

  return `<div class="legend-head">
    ${svgBookGuide()}
    <span>${escapeHtml(title)}</span>
    <button type="button" class="btn-close-ico" data-action="close-legend" aria-label="${escapeHtml(closeLbl)}" title="${escapeHtml(closeLbl)}">${svgClose()}</button>
  </div>
  <div class="legend-grid">
    ${itemsHtml}
  </div>
  <div class="legend-keys" aria-label="${escapeHtml(de ? "Steuerung" : "Controls")}">
    <span class="legend-key"><kbd>${escapeHtml(panLbl)}</kbd></span>
    <span class="legend-key">${svgMouseScroll()}<span>${escapeHtml(zoomLbl)}</span></span>
    <span class="legend-key"><kbd>Esc</kbd></span>
  </div>`;
}
