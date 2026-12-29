import { lagePerksList, renderLageBadgeHtml } from "./empire_ui.js";
import type { MetricInfoTopic } from "./metric_info.js";
import {
  escapeHtml,
  formatCompactEur,
  formatDate,
  formatEur,
  formatPct,
  formatSignedEur,
  getCopy,
  lookupReason,
  lookupToast,
  toolLabel,
} from "./i18n.js";
import {
  computeRentTierImpact,
  renderCourtyardSpecHtml,
  renderOccupancyBoostHintHtml,
  renderOccupancyConditionBarsHtml,
  renderTenantGroupSelectorHtml,
  renderTopBarDepthHtml,
  renderWillingnessHintHtml,
} from "./hud_depth.js";
import { getKiezName, getSatire, renderPortraitHtml } from "./i18n_v2.js";
import { buildingIcon, ICONS, toolIcon } from "./icons.js";
import {
  svgArrowRight,
  svgArrowUpBounce,
  svgBank,
  svgBolt,
  svgBuild,
  svgCheck,
  svgChevronDown,
  svgClickHand,
  svgClose,
  svgCoin,
  svgCrane,
  svgCrown,
  svgCursor,
  svgDeltaArrow,
  svgFaceFair,
  svgFaceGreedy,
  svgFaceShark,
  svgFaceUltra,
  svgFastForward,
  svgFlame,
  svgGavel,
  svgHouseDashed,
  svgHouseFilled,
  svgKey,
  svgLock,
  svgMegaphone,
  svgMenu,
  svgMergeAnim,
  svgPause,
  svgPerson,
  svgPlay,
  svgSenate,
  svgSnowflake,
  svgSoundOff,
  svgSoundOn,
  svgSparkle,
  svgStar,
  svgStool,
  svgSuitcase,
  svgTopHat,
  svgTrash,
  svgTurbo,
  svgWaterDrop,
  svgWrench,
} from "./icons_v2.js";
import { svgHelpCircle, svgTrophy } from "./icons_v3.js";
import { generateListing } from "./listings.js";
import {
  BUILD_CATALOG,
  canRenovateKind,
  isBuildTool,
  isResidentialKind,
  type BuildingSnapshot,
  type HeatmapMode,
  type HoverPreviewSnapshot,
  type HudSnapshot,
  type Locale,
  type ModalId,
  type ProtestMethod,
  type RentTier,
  type SimSpeed,
  type ToastSnapshot,
  type ToolMode,
} from "./types.js";

export interface LocalToastEntry {
  readonly id: number;
  readonly text: string;
  readonly expiresAt: number;
}

export interface DockPulseFlags {
  readonly build: boolean;
  readonly merge: boolean;
  readonly senate: boolean;
}

const SUPPRESSED_TOASTS = new Set<string>([
  "stage_unlock",
  "neutral_bought",
  "building_sold",
  "loan_taken",
  "loan_repaid",
  "courtyard_upgraded",
  "courtyard_spec_set",
]);

export function filterVisibleToasts(snap: HudSnapshot): readonly ToastSnapshot[] {
  return snap.toasts.filter((t) => !SUPPRESSED_TOASTS.has(t.key)).slice(-2);
}

function renderGoalChipContent(snap: HudSnapshot, locale: Locale): { readonly html: string; readonly title: string } {
  const stage = snap.unlock_stage || 1;
  const key = snap.goal_key;
  const starterSelected = stage === 1 && snap.selected !== null && snap.selected.owner === "player";

  if (snap.active_tool === "merge_block") {
    const lbl = locale === "de" ? "Paar klicken" : "Click gold pair";
    return {
      title: lbl,
      html: `<span class="goal-seq">${svgMergeAnim()}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
    };
  }

  if (snap.active_tool !== "inspect") {
    const lbl = toolLabel(snap.active_tool, locale);
    return {
      title: lbl,
      html: `<span class="goal-seq">${toolIcon(snap.active_tool)}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
    };
  }

  if (stage === 1 || key === "goal_raise_rent") {
    if (starterSelected) {
      const lbl = locale === "de" ? "Miete +" : "Raise rent";
      return {
        title: lbl,
        html: `<span class="goal-seq">${svgCoin()}${svgArrowUpBounce()}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
      };
    }
    const lbl = locale === "de" ? "Dein Haus" : "Your house";
    return {
      title: lbl,
      html: `<span class="goal-seq">${svgClickHand()}${svgArrowRight()}${svgHouseFilled()}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
    };
  }

  if (stage === 2 || key === "goal_own_three") {
    const target = Math.max(1, Math.min(5, snap.goal_target || 3));
    const current = Math.max(0, Math.min(target, snap.goal_current || snap.player_building_count));
    const slots: string[] = [];
    for (let i = 0; i < target; i += 1) {
      const filled = i < current;
      slots.push(
        `<span class="goal-slot ${filled ? "is-filled" : "is-empty"}" aria-hidden="true">${filled ? svgHouseFilled() : svgHouseDashed()}</span>`,
      );
    }
    const title = locale === "de" ? `${current}/${target} Häuser` : `${current}/${target} houses`;
    return {
      title,
      html: `<span class="goal-slots">${slots.join("")}</span><span class="goal-count tabular">${current}/${target}</span>`,
    };
  }

  if (stage === 3 || key === "goal_merge_block") {
    const lbl = locale === "de" ? "Fusion" : "Merge";
    return {
      title: lbl,
      html: `<span class="goal-seq">${svgMergeAnim()}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
    };
  }

  const netTone = snap.monthly_net_eur > 0 ? "is-pos" : snap.monthly_net_eur < 0 ? "is-neg" : "";
  const netShort = `${formatSignedEur(snap.monthly_net_eur, locale)}/m`;

  if (stage === 4 || key === "goal_claim_grant") {
    const lbl = locale === "de" ? "Förderung" : "Grant";
    return {
      title: `${lbl} · ${netShort}`,
      html: `<span class="goal-seq">${svgSenate()}${svgArrowRight()}${svgCoin()}</span><span class="goal-net-mobile tabular ${netTone}">${escapeHtml(netShort)}</span> <span class="goal-label">${escapeHtml(lbl)}</span>`,
    };
  }

  if (stage === 5 || key === "goal_reach_300k") {
    const target = snap.goal_target > 0 ? snap.goal_target : 300_000;
    const pct = Math.max(0, Math.min(100, (snap.net_worth_eur / target) * 100));
    const lbl = formatCompactEur(target, locale);
    return {
      title: `${formatCompactEur(snap.net_worth_eur, locale)} / ${lbl} · ${netShort}`,
      html: `<span class="goal-seq">${svgCrown()}</span><span class="goal-bar-track"><span class="goal-bar-fill" style="width:${pct.toFixed(1)}%"></span></span><span class="goal-net-mobile tabular">${escapeHtml(lbl)}</span><span class="goal-label tabular">${escapeHtml(lbl)}</span>`,
    };
  }

  if (snap.phase === "endless") {
    if (snap.reserve !== undefined && !snap.reserve.annexed) {
      const lbl = locale === "de" ? "Wahrzeichen umwidmen" : "Rezone Landmark";
      return {
        title: `${lbl} · ${netShort}`,
        html: `<span class="goal-seq">${svgSenate()}</span><span class="goal-net-mobile tabular">${escapeHtml(locale === "de" ? "Wahrzeichen" : "Landmark")}</span><span class="goal-label">${escapeHtml(lbl)}</span>`,
      };
    }
    const tiers = [1_000_000, 2_500_000, 5_000_000, 10_000_000, 25_000_000];
    const nextTier = tiers.find((t) => snap.net_worth_eur < t) ?? Math.ceil((snap.net_worth_eur + 5_000_000) / 5_000_000) * 5_000_000;
    const epct = Math.max(0, Math.min(100, (snap.net_worth_eur / nextTier) * 100));
    const elbl = formatCompactEur(nextTier, locale);
    return {
      title: `${formatCompactEur(snap.net_worth_eur, locale)} / ${elbl} · ${netShort}`,
      html: `<span class="goal-seq">${svgCrown()}</span><span class="goal-bar-track"><span class="goal-bar-fill" style="width:${epct.toFixed(1)}%"></span></span><span class="goal-net-mobile tabular">${escapeHtml(elbl)}</span><span class="goal-label tabular">${escapeHtml(elbl)}</span>`,
    };
  }

  const winTarget = snap.victory_target_eur > 0 ? snap.victory_target_eur : 550_000;
  const winRent = snap.victory_target_rent > 0 ? Math.round(snap.victory_target_rent) : 30;
  const pct = Math.max(0, Math.min(100, (snap.net_worth_eur / winTarget) * 100));
  const lbl = `${formatCompactEur(winTarget, locale)} · €${winRent}/m²`;
  return {
    title: `${lbl} · ${netShort}`,
    html: `<span class="goal-seq">${svgCrown()}</span><span class="goal-bar-track"><span class="goal-bar-fill" style="width:${pct.toFixed(1)}%"></span></span><span class="goal-net-mobile tabular">${escapeHtml(formatCompactEur(winTarget, locale))}</span><span class="goal-label tabular">${escapeHtml(lbl)}</span>`,
  };
}

function renderSpeedRing(progress: number): string {
  const clamped = Math.max(0, Math.min(1, progress));
  if (clamped < 0.015) return "";
  const offset = (100 - clamped * 100).toFixed(2);
  return `<svg class="speed-ring" viewBox="0 0 48 36" preserveAspectRatio="none" aria-hidden="true">
    <rect class="sr-track" x="1.5" y="1.5" width="45" height="33" rx="5" pathLength="100" vector-effect="non-scaling-stroke"/>
    <rect class="sr-fg js-month-ring-fg" x="1.5" y="1.5" width="45" height="33" rx="5" pathLength="100" stroke-dasharray="100" stroke-dashoffset="${offset}" stroke-linecap="butt" vector-effect="non-scaling-stroke"/>
  </svg>`;
}

export function renderTopBarHtml(
  snap: HudSnapshot,
  locale: Locale,
  muted: boolean,
  activeModal: ModalId | null,
  cashPopped = false,
  phasePulsed = false,
  unrestPulsed = false,
  ledgerTopic: MetricInfoTopic | null = null,
  roadmapOpen = false,
  trophyCount = 0,
  trophyPulsed = false,
  legendOpen = false,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const de = locale === "de";
  const stage = snap.unlock_stage || 1;
  const refPct = Math.max(0, Math.min(100, snap.referendum_pct));
  const refTone = refPct >= 75 ? "is-danger" : refPct >= 50 ? "is-warn" : refPct >= 15 ? "is-warn" : "is-calm";
  const winTarget = Math.max(1, snap.victory_target_eur || 550_000);
  const winRent = Math.max(1, Math.round(snap.victory_target_rent || 30));
  const winPct = Math.max(0, Math.min(100, Math.round((snap.net_worth_eur / winTarget) * 100)));
  const winTip = de
    ? `Sieg: ${formatCompactEur(snap.net_worth_eur, locale)} / ${formatCompactEur(winTarget, locale)} & ${winRent} €/m²`
    : `Win: ${formatCompactEur(snap.net_worth_eur, locale)} / ${formatCompactEur(winTarget, locale)} & €${winRent}/m²`;
  const loseTip = de
    ? "Enteignungsrisiko — Verlust bei 100 %"
    : "Expropriation risk — lose at 100%";
  const netTone = snap.monthly_net_eur > 0 ? "is-pos" : snap.monthly_net_eur < 0 ? "is-neg" : "";
  const houses = snap.player_building_count;

  const goal = renderGoalChipContent(snap, locale);
  const pauseLabel = locale === "de" ? "Pause" : "Pause";
  const speeds: readonly { readonly s: SimSpeed; readonly icon: string; readonly aria: string }[] = [
    { s: 0, icon: svgPause(), aria: pauseLabel },
    { s: 1, icon: svgPlay(), aria: "1×" },
    { s: 2, icon: svgFastForward(), aria: "2×" },
    { s: 3, icon: svgTurbo(), aria: "3×" },
  ];

  const overlayLabel =
    snap.heatmap !== "none"
      ? `${sat.ui.overlay}: ${c.heatmaps[snap.heatmap]}`
      : sat.ui.overlay;

  const netArrow =
    snap.monthly_net_eur !== 0 ? svgDeltaArrow(snap.monthly_net_eur > 0) : "";

  const cashTip = de ? "Bilanz öffnen" : "Open ledger";
  const trophyLabel = `${de ? "Erfolge" : "Achievements"}: ${trophyCount}/16`;
  const legendLabel = de ? "Symbol-Legende" : "Icon Guide";
  const soundLabel = muted ? sat.ui.muted : sat.ui.sound;
  const cycleNext: SimSpeed = snap.speed === 1 ? 2 : snap.speed === 2 ? 3 : 1;
  const cycleIcon = snap.speed === 3 ? svgTurbo() : snap.speed === 2 ? svgFastForward() : svgPlay();
  const cycleLbl = snap.speed === 3 ? "3×" : snap.speed === 2 ? "2×" : "1×";
  const cycleActive = snap.speed !== 0;
  const cycleRing = cycleActive ? renderSpeedRing(snap.month_progress) : "";
  const cycleAria = de
    ? `Tempo ${cycleLbl} (${cycleNext}×)`
    : `Speed ${cycleLbl} (${cycleNext}×)`;
  const cashOpen = ledgerTopic === "cash";
  const housesOpen = ledgerTopic === "houses";
  const winOpen = ledgerTopic === "win";
  const unrestOpen = ledgerTopic === "unrest";
  const dateOpen = ledgerTopic === "date";
  const dateText = formatDate(snap.year, snap.month, locale);
  const dateTip = de ? `Kalender: ${dateText} · Klicken für Details` : `Calendar: ${dateText} · Click for info`;
  return `
    <div class="top-group top-metrics${stage >= 4 ? " has-depth" : ""} ui-interactive">
      <button type="button" class="metric-pill metric-pill-btn metric-cash-btn${cashOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="cash" aria-expanded="${cashOpen}" title="${escapeHtml(cashTip)}">
        <span class="metric-ico">${svgCoin()}</span>
        <span class="metric-cash-stack">
          <strong class="metric-cash-val${cashPopped ? " is-pop" : ""}">${escapeHtml(formatEur(snap.cash_eur, locale))}</strong>
          <span class="metric-delta-inline ${netTone}">${netArrow}<span>${escapeHtml(formatSignedEur(snap.monthly_net_eur, locale))}</span></span>
        </span>
      </button>
      <span class="top-sep" aria-hidden="true"></span>
      <button type="button" class="metric-pill metric-pill-btn metric-houses${housesOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="houses" aria-expanded="${housesOpen}" title="${escapeHtml(sat.ui.housesCount(houses))}" aria-label="${escapeHtml(sat.ui.housesCount(houses))}">
        <span class="metric-ico metric-ico-house">${svgHouseFilled()}</span>
        <strong>${houses}</strong>
      </button>
      <span class="top-sep" aria-hidden="true"></span>
      <button type="button" class="metric-pill metric-pill-btn metric-gauge metric-win${winOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="win" aria-expanded="${winOpen}" title="${escapeHtml(winTip)}" aria-label="${escapeHtml(winTip)}">
        <span class="metric-ico metric-ico-crown">${svgCrown()}</span>
        <span class="metric-gauge-stack">
          <strong>${winPct}%</strong>
          <span class="ref-track"><span class="ref-fill is-gold" style="width:${winPct}%"></span></span>
        </span>
      </button>
      <span class="top-sep" aria-hidden="true"></span>
      <button type="button" class="metric-pill metric-pill-btn metric-gauge metric-unrest${unrestPulsed ? " is-unrest-pulse" : ""}${unrestOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="unrest" aria-expanded="${unrestOpen}" title="${escapeHtml(loseTip)}" aria-label="${escapeHtml(loseTip)}">
        <span class="metric-ico metric-ico-unrest ${refTone}">${svgMegaphone(refPct >= 50 || unrestPulsed)}</span>
        <span class="metric-gauge-stack">
          <strong class="${refTone}">${escapeHtml(formatPct(refPct))}</strong>
          <span class="ref-track"><span class="ref-fill ${refTone}" style="width:${refPct.toFixed(1)}%"></span></span>
        </span>
      </button>
      ${
        stage >= 4
          ? `
            <span class="top-sep" aria-hidden="true"></span>
            <button type="button" class="metric-pill metric-pill-btn metric-date${dateOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="date" aria-expanded="${dateOpen}" title="${escapeHtml(dateTip)}" aria-label="${escapeHtml(dateTip)}">
              <strong>${escapeHtml(dateText)}</strong>
              <span class="month-track"><span id="month-progress-fill" class="month-fill" style="width:${Math.round(snap.month_progress * 100)}%"></span></span>
            </button>
            ${renderTopBarDepthHtml(snap, locale, phasePulsed, ledgerTopic)}`
          : ""
      }
    </div>

    <div class="goal-wrap${snap.active_tool !== "inspect" ? " has-cancel" : ""} ui-interactive">
      <div class="goal-pill-group">
        <button type="button" class="goal-pill" data-action="focus-goal" title="${escapeHtml(goal.title)}" aria-label="${escapeHtml(goal.title)}">
          ${goal.html}
        </button>
        <button type="button" class="goal-stage-btn${roadmapOpen ? " is-open" : ""} tabular" data-action="toggle-roadmap" aria-expanded="${roadmapOpen}" title="${escapeHtml(de ? `Stufe ${Math.min(6, stage)}/6 · Aufstiegs-Plan` : `Stage ${Math.min(6, stage)}/6 · Roadmap`)}" aria-label="${escapeHtml(de ? `Aufstiegs-Plan Stufe ${Math.min(6, stage)} von 6` : `Empire roadmap stage ${Math.min(6, stage)} of 6`)}">
          <span>${Math.min(6, stage)}/6</span>
          ${svgChevronDown()}
        </button>
      </div>
      ${
        stage >= 4
          ? `<span class="mobile-date-chip tabular" aria-hidden="true">${escapeHtml(formatDate(snap.year, snap.month, locale))}</span>`
          : ""
      }
      ${
        snap.active_tool !== "inspect"
          ? `<button type="button" class="goal-cancel-btn" data-action="cancel-tool" aria-label="${escapeHtml(c.cancel)}" title="${escapeHtml(c.dock.escHint)}">${svgClose()}</button>`
          : ""
      }
    </div>

    <div class="top-group top-controls ui-interactive">
      <div class="speed-strip" role="group" aria-label="Speed">
        ${speeds
          .map((sp) => {
            const active = snap.speed === sp.s;
            const cls = `speed-btn tabular${active ? " is-active" : ""}${active && sp.s === 0 ? " is-paused" : ""}`;
            const ring = active ? renderSpeedRing(snap.month_progress) : "";
            return `<button type="button" class="${cls}" data-action="set-speed" data-speed="${sp.s}" aria-pressed="${active}" aria-label="${escapeHtml(sp.aria)}" title="${escapeHtml(sp.aria)}">${ring}${sp.icon}</button>`;
          })
          .join("")}
        <button type="button" class="speed-btn speed-cycle-mobile tabular${cycleActive ? " is-active" : ""}" data-action="cycle-speed" aria-pressed="${cycleActive}" aria-label="${escapeHtml(cycleAria)}" title="${escapeHtml(cycleAria)}">${cycleRing}${cycleIcon}<span class="speed-cycle-lbl">${cycleLbl}</span></button>
      </div>
      ${
        stage >= 5
          ? `<button type="button" class="top-btn is-icon-only${snap.heatmap !== "none" ? " is-active-gold" : ""}" data-action="cycle-heatmap" aria-pressed="${snap.heatmap !== "none"}" aria-label="${escapeHtml(overlayLabel)}" title="${escapeHtml(overlayLabel)}">${ICONS.heatmap()}${snap.heatmap !== "none" ? '<span class="top-btn-dot" aria-hidden="true"></span>' : ""}</button>`
          : ""
      }
      <button type="button" class="top-btn top-trophy-btn${activeModal === "trophies" ? " is-active-gold" : ""}${trophyPulsed ? " is-trophy-pop" : ""} tabular" data-action="open-trophies" aria-label="${escapeHtml(trophyLabel)}" title="${escapeHtml(trophyLabel)}">${svgTrophy()}<span class="trophy-count">${trophyCount}/16</span></button>
      <button type="button" class="top-btn is-icon-only top-help-btn${legendOpen ? " is-active-gold" : ""}" data-action="toggle-legend" aria-expanded="${legendOpen}" aria-label="${escapeHtml(legendLabel)}" title="${escapeHtml(legendLabel)}">${svgHelpCircle()}</button>
      <button type="button" class="top-btn is-icon-only${muted ? " is-active-gold" : ""}" data-action="toggle-mute" aria-pressed="${muted}" aria-label="${escapeHtml(soundLabel)}" title="${escapeHtml(soundLabel)}">${muted ? svgSoundOff() : svgSoundOn()}</button>
      <button type="button" class="top-btn is-icon-only${activeModal === "menu" ? " is-active-gold" : ""}" data-action="open-menu" aria-expanded="${activeModal === "menu"}" aria-label="${escapeHtml(sat.ui.menu)}" title="${escapeHtml(sat.ui.menu)}">${svgMenu()}</button>
    </div>`;
}

export function renderDockHtml(
  snap: HudSnapshot,
  locale: Locale,
  buildTrayOpen: boolean,
  activeModal: ModalId | null,
  pulses: DockPulseFlags,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const stage = snap.unlock_stage || 1;
  if (stage <= 1) return "";

  const buildActive = buildTrayOpen || isBuildTool(snap.active_tool) || snap.active_tool === "demolish";
  const mergeActive = snap.active_tool === "merge_block";
  const senateActive = activeModal === "senate";
  const grantReady = snap.subsidies.some((s) => s.available && s.unlocked && s.cooldown_months === 0);

  const parts: string[] = [
    `<button type="button" class="dock-btn ui-interactive${snap.active_tool === "inspect" && !buildTrayOpen ? " is-active" : ""}" data-action="tool" data-tool="inspect" data-tip="${escapeHtml(c.dock.inspectTip)}" aria-pressed="${snap.active_tool === "inspect"}">
      ${svgCursor()}
      <span class="dock-label">${escapeHtml(c.dock.inspect)}</span>
    </button>`,
    `<button type="button" class="dock-btn ui-interactive${buildActive ? " is-active" : ""}${pulses.build ? " is-pulse-guide" : ""}" data-action="toggle-build" data-tip="${escapeHtml(c.dock.buildTip)}" aria-expanded="${buildTrayOpen}">
      ${svgBuild()}
      <span class="dock-label">${escapeHtml(c.dock.build)}</span>
    </button>`,
  ];

  if (stage >= 3) {
    parts.push(
      `<button type="button" class="dock-btn ui-interactive${mergeActive ? " is-active" : ""}${pulses.merge ? " is-pulse-guide" : ""}" data-action="tool" data-tool="merge_block" data-tip="${escapeHtml(c.dock.mergeTip)}" aria-pressed="${mergeActive}">
        ${ICONS.merge()}
        <span class="dock-label">${escapeHtml(c.dock.merge)}</span>
      </button>`,
    );
  }

  if (stage >= 4) {
    parts.push(
      `<button type="button" class="dock-btn ui-interactive${senateActive ? " is-active" : ""}${pulses.senate ? " is-pulse-guide" : ""}" data-action="toggle-senate" data-tip="${escapeHtml(c.dock.senateTip)}" aria-expanded="${senateActive}">
        ${svgSenate()}
        <span class="dock-label">${escapeHtml(c.dock.senate)}</span>
        ${grantReady ? `<span class="dock-dot" aria-hidden="true"></span>` : ""}
      </button>`,
    );
  }

  if (snap.can_undo) {
    parts.push(
      `<span class="dock-sep" aria-hidden="true"></span>`,
      `<button type="button" class="dock-btn dock-btn-compact dock-undo-btn ui-interactive" data-action="undo-build" aria-label="${escapeHtml(sat.ui.undo)}">
        ${ICONS.undo()}
        <span class="dock-label">${escapeHtml(sat.ui.undo)}</span>
      </button>`,
    );
  } else {
    parts.push(
      `<button type="button" class="dock-btn dock-btn-compact dock-undo-btn is-mobile-only ui-interactive" data-action="undo-build" aria-label="${escapeHtml(sat.ui.undo)}" disabled>
        ${ICONS.undo()}
        <span class="dock-label">${escapeHtml(sat.ui.undo)}</span>
      </button>`,
    );
  }

  return parts.join("");
}

export function renderBuildTrayHtml(snap: HudSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const stage = snap.unlock_stage || 1;
  const unlockedSet = new Set<ToolMode>(snap.unlocked_tools);
  const visibleItems = BUILD_CATALOG.filter(
    (item) =>
      item.unlockStage <= stage &&
      (unlockedSet.size === 0 || unlockedSet.has(item.tool)),
  );

  const tiles = visibleItems.map((item) => {
    const info = c.buildings[item.kind];
    const selected = snap.active_tool === item.tool;
    const costText = formatCompactEur(item.defaultCostEur, locale);
    const tip = `${info.name} (${item.footprint}) · ${costText} · −${formatEur(item.defaultUpkeepEur, locale)}${c.top.perMonth} — ${info.effect}`;
    const capFreeBadge =
      item.kind === "neubau"
        ? `<span class="build-tile-badge" title="${escapeHtml(locale === "de" ? "§556f mietendeckelfrei" : "§556f rent-cap exempt")}" aria-hidden="true">§</span>`
        : "";
    return `
      <button
        type="button"
        class="build-tile ui-interactive${selected ? " is-active" : ""}"
        data-action="tool"
        data-tool="${item.tool}"
        data-tip="${escapeHtml(tip)}"
        aria-pressed="${selected}"
      >
        ${capFreeBadge}
        <span class="build-tile-ico">${buildingIcon(item.kind)}</span>
        <span class="build-tile-name">${escapeHtml(info.short)}</span>
        <span class="build-tile-cost tabular">${escapeHtml(costText)}</span>
      </button>`;
  });

  const canDemolish = stage >= 3 && (unlockedSet.size === 0 || unlockedSet.has("demolish"));
  if (canDemolish) {
    const selected = snap.active_tool === "demolish";
    tiles.push(
      `<span class="tray-sep" aria-hidden="true"></span>`,
      `<button
        type="button"
        class="build-tile build-tile-danger ui-interactive${selected ? " is-active-danger" : ""}"
        data-action="tool"
        data-tool="demolish"
        data-tip="${escapeHtml(c.dock.demolishTip)}"
        aria-pressed="${selected}"
      >
        <span class="build-tile-ico">${ICONS.demolish()}</span>
        <span class="build-tile-name">${escapeHtml(c.dock.demolish)}</span>
        <span class="build-tile-cost">${escapeHtml(c.senate.free)}</span>
      </button>`,
    );
  }

  const nextStage = stage + 1;
  const upcoming = BUILD_CATALOG.filter((item) => item.unlockStage === nextStage).map(
    (item) => c.buildings[item.kind].short,
  );
  const nextUnlockLine =
    upcoming.length > 0
      ? `<div class="build-tray-unlock-hint">${svgLock()}<span>${escapeHtml(
          locale === "de"
            ? `Stufe ${nextStage} schaltet frei: ${upcoming.join(", ")}`
            : `Stage ${nextStage} unlocks: ${upcoming.join(", ")}`,
        )}</span></div>`
      : "";

  return `<div class="build-tray-row">${tiles.join("")}</div>${nextUnlockLine}`;
}

function rentPreviewForTier(b: BuildingSnapshot, tier: RentTier): number {
  switch (tier) {
    case "fair":
      return b.rent_preview_fair;
    case "greedy":
      return b.rent_preview_greedy;
    case "shark":
      return b.rent_preview_shark;
    case "ultra":
      return b.rent_preview_ultra;
  }
}

function rentTierFaceSvg(tier: RentTier): string {
  switch (tier) {
    case "fair":
      return svgFaceFair();
    case "greedy":
      return svgFaceGreedy();
    case "shark":
      return svgFaceShark();
    case "ultra":
      return svgFaceUltra();
  }
}

function fallbackNeutralPrice(b: BuildingSnapshot): number {
  if (b.buy_price_eur > 0) return b.buy_price_eur;
  const item = BUILD_CATALOG.find((c) => c.kind === b.kind);
  const base = item?.defaultCostEur ?? 14_000;
  return Math.round((base * 1.15) / 500) * 500;
}

export function renderInspectorHtml(
  b: BuildingSnapshot,
  snap: HudSnapshot,
  locale: Locale,
  upgradePct: number | null = null,
  activeTab: "rent" | "upgrades" = "rent",
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const stage = snap.unlock_stage || 1;
  const info = c.buildings[b.kind];
  const kiezText = getKiezName(b.kiez, locale);

  // 1. Neutral (For Sale) neighbor building
  if (b.owner === "neutral") {
    const buyPrice = fallbackNeutralPrice(b);
    const canAfford = snap.cash_eur >= buyPrice;
    const lockedLabel = locale === "de" ? "Erst Miete +" : "Raise rent first";
    const isAltbau = b.kind === "altbau";
    const isResidential = isResidentialKind(b.kind);
    const inAuction = snap.active_auction !== null && snap.active_auction.building_id === b.id;
    const buyCta = isAltbau
      ? locale === "de"
        ? `Altbau kaufen · ${formatEur(buyPrice, locale)}`
        : `Buy Altbau · ${formatEur(buyPrice, locale)}`
      : `${sat.ui.buy} · ${formatEur(buyPrice, locale)}`;
    const heritagePill = isAltbau
      ? `<span class="insp-heritage-pill">${svgSparkle()}<span>${escapeHtml(locale === "de" ? "Altbau-Charme · begrenzt!" : "Altbau-Charme · finite!")}</span></span>`
      : "";
    const statusLabel = inAuction
      ? locale === "de"
        ? "In Zwangsversteigerung"
        : "In Foreclosure Auction"
      : sat.ui.forSale;
    const auctionBid = snap.active_auction !== null ? formatEur(snap.active_auction.current_bid_eur, locale) : "";
    const actionBtn = inAuction
      ? `<button type="button" class="btn-primary insp-btn-lg" data-action="open-auction">
          ${svgGavel(true)}
          <span>${escapeHtml(locale === "de" ? `Zur Auktion · ${auctionBid}` : `Open Auction · ${auctionBid}`)}</span>
        </button>`
      : stage >= 2
        ? `<button type="button" class="btn-buy insp-btn-lg${canAfford ? " is-pulse-sage" : ""}" data-action="buy-neutral" data-id="${b.id}" ${canAfford ? "" : "disabled"}>
            ${svgKey()}
            <span>${escapeHtml(buyCta)}</span>
          </button>`
        : `<div class="insp-locked-row">${svgLock()}${svgCoin()}<span>${escapeHtml(lockedLabel)}</span></div>`;
    return `
      <div class="insp-card ui-interactive is-neutral-card">
        <div class="insp-head">
          <div class="insp-title-row">
            <span class="insp-ico is-dashed">${svgHouseDashed()}</span>
            <div>
              <h3 class="insp-title">${escapeHtml(sat.ui.neighborPrefix(info.name))}</h3>
              <span class="insp-status ${inAuction ? "is-warn" : "is-muted"}">${escapeHtml(statusLabel)}</span>
            </div>
          </div>
          <button type="button" class="btn-close-ico" data-action="close-inspector" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
        </div>
        <div class="insp-kiez-row">
          <span class="insp-kiez-pill">${escapeHtml(kiezText)}</span>
          ${isResidential ? renderLageBadgeHtml(b.lage, b.lage_flags, locale) : ""}
          ${heritagePill}
        </div>
        ${(() => {
          const perks = lagePerksList(b.lage_flags ?? 0, locale);
          const perkRow =
            perks.length > 0
              ? `<div class="auction-perks">${perks.map((p) => `<span class="lage-perk-tag">${escapeHtml(p)}</span>`).join("")}</div>`
              : "";
          const estRent =
            snap.archetype === "honest_coop"
              ? b.rent_preview_fair
              : b.rent_preview_greedy > 0
                ? b.rent_preview_greedy
                : b.rent_preview_fair;
          const maxSqm = Math.round(b.willingness_eur_sqm);
          const metaRow =
            isResidential && (estRent > 0 || maxSqm > 0)
              ? `<div class="neutral-lage-meta tabular"><span>${escapeHtml(locale === "de" ? "Miete (ca.)" : "Est. Rent")}: <strong class="meta-good">${escapeHtml(formatCompactEur(estRent, locale))}/m</strong></span><span>${escapeHtml(maxSqm > 0 ? `Max €${maxSqm}/m²` : "")}</span></div>`
              : "";
          return `${perkRow}${metaRow}`;
        })()}
        ${actionBtn}
      </div>`;
  }

  // 2. Rival (ImmoRex AG) building
  if (b.owner === "rival") {
    return `
      <div class="insp-card ui-interactive is-rival-card">
        <div class="insp-head">
          <div class="insp-title-row">
            ${renderPortraitHtml("quadratmeter", locale, "xs")}
            <div>
              <h3 class="insp-title insp-rival-badge">${svgTopHat()}<span>${escapeHtml(sat.ui.rivalOwner)}</span></h3>
              <span class="insp-status is-danger">${escapeHtml(info.name)}</span>
            </div>
          </div>
          <button type="button" class="btn-close-ico" data-action="close-inspector" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
        </div>
        <div class="insp-actions">
          <button type="button" class="btn-secondary insp-btn" data-action="sabotage-rival" data-id="${b.id}" ${snap.cash_eur < 4500 ? "disabled" : ""}>
            ${ICONS.lizard()}
            <span>${escapeHtml(sat.ui.rivalSabotage)}</span>
            <span class="tabular btn-price">${escapeHtml(formatCompactEur(4500, locale))}</span>
          </button>
          <button type="button" class="btn-primary insp-btn" data-action="buyout-rival" data-id="${b.id}" ${b.buyout_cost_eur > 0 && snap.cash_eur < b.buyout_cost_eur ? "disabled" : ""}>
            ${svgKey()}
            <span>${escapeHtml(sat.ui.rivalBuyout)}</span>
            <span class="tabular btn-price">${escapeHtml(formatCompactEur(b.buyout_cost_eur, locale))}</span>
          </button>
        </div>
      </div>`;
  }

  // 3. Civic landmark / road
  if (b.owner === "civic") {
    return `
      <div class="insp-card ui-interactive is-neutral-card">
        <div class="insp-head">
          <div class="insp-title-row">
            <span class="insp-ico">${buildingIcon(b.kind)}</span>
            <div>
              <h3 class="insp-title">${escapeHtml(info.name)}</h3>
              <span class="insp-status is-muted">${escapeHtml(sat.ui.civic)}</span>
            </div>
          </div>
          <button type="button" class="btn-close-ico" data-action="close-inspector" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
        </div>
        ${b.kind === "rathaus" ? `<p class="insp-note">${escapeHtml(c.inspector.landmarkNote)}</p>` : ""}
      </div>`;
  }

  // 4. Player-owned building (warm gold accent)
  const condLabel = c.conditions[b.condition];
  const condTone =
    b.condition === "normal"
      ? "is-good"
      : b.condition === "upgrading"
        ? "is-warn"
        : "is-danger";
  const residential = isResidentialKind(b.kind);
  const indexDecreeActive = snap.decrees.some((d) => d.id === "indexmiete_auto" && d.active);
  const showUltra = stage >= 6 && indexDecreeActive;
  const tiers: readonly RentTier[] = showUltra
    ? ["fair", "greedy", "shark", "ultra"]
    : ["fair", "greedy", "shark"];
  const coopCapped = snap.archetype === "honest_coop";
  const guideGreedy = stage === 1 && !coopCapped && b.rent_tier === "fair" && b.condition === "normal" && !b.has_oma_erna;

  const warnings: string[] = [];
  if (stage >= 4 && !b.powered && b.kind !== "road" && b.kind !== "heizwerk") {
    warnings.push(`<span class="insp-warn-chip">${ICONS.bolt()} ${escapeHtml(c.inspector.powerOff)}</span>`);
  }
  if (!b.connected && b.kind !== "road") {
    warnings.push(`<span class="insp-warn-chip">${ICONS.road()} ${escapeHtml(c.inspector.roadOff)}</span>`);
  }
  if (b.has_oma_erna) {
    warnings.push(`<span class="insp-oma-pill">${escapeHtml(sat.ui.omaErna)}</span>`);
  }
  if (b.kind === "neubau") {
    warnings.push(`<span class="insp-capfree-pill">§556f · ${escapeHtml(locale === "de" ? "Deckelfrei" : "Cap-free")}</span>`);
  }

  const curPreview = rentPreviewForTier(b, b.rent_tier) || b.monthly_rent_eur;
  const rentBlock = residential
    ? `
      <div class="insp-section">
        ${renderWillingnessHintHtml(b, stage, locale)}
        <div class="seg-control${showUltra ? " seg-4" : ""}" role="group" aria-label="${escapeHtml(c.inspector.rentTier)}">
          ${tiers
            .map((tier) => {
              const t = c.rentTiers[tier];
              const disabled =
                (coopCapped && tier !== "fair") ||
                b.condition === "squatted" ||
                b.has_oma_erna;
              const active = b.rent_tier === tier;
              const pulse = guideGreedy && tier === "greedy";
              const preview = rentPreviewForTier(b, tier);
              const delta = preview > 0 && curPreview > 0 ? preview - curPreview : 0;
              const sub = active
                ? preview > 0
                  ? formatCompactEur(preview, locale)
                  : t.mult
                : delta !== 0
                  ? `${delta > 0 ? "+" : "−"}${formatCompactEur(Math.abs(delta), locale)}`
                  : preview > 0
                    ? formatCompactEur(preview, locale)
                    : t.mult;
              const imp = computeRentTierImpact(b, tier);
              const occChip =
                b.willingness_eur_sqm > 0
                  ? `<span class="rent-chip ${imp.occTone}" title="${escapeHtml(`${locale === "de" ? "Belegung" : "Occupancy"} ${imp.occPct}%`)}">${svgPerson()}${imp.occPct}%</span>`
                  : "";
              const angerChip = `<span class="rent-chip ${imp.angerTone}" title="${escapeHtml(`${c.inspector.unrest} ${imp.angerText}`)}">${svgMegaphone(false)}${imp.angerText}</span>`;
              const arrow = pulse ? `<span class="seg-cta-arrow" aria-hidden="true">${svgArrowUpBounce()}</span>` : "";
              return `<button type="button" class="seg-btn tier-${tier}${active ? ` is-active seg-${tier}` : ""}${pulse ? " is-pulse-cta" : ""}" data-action="rent-tier" data-id="${b.id}" data-tier="${tier}" ${disabled ? "disabled" : ""} aria-pressed="${active}">${arrow}${rentTierFaceSvg(tier)}<span>${escapeHtml(t.label)}</span><small class="tabular rent-delta-val">${escapeHtml(sub)}</small><span class="rent-impact-row tabular">${occChip}${angerChip}</span></button>`;
            })
            .join("")}
        </div>
        ${renderOccupancyBoostHintHtml(b, stage, locale)}
      </div>`
    : "";

  const upgradeBar =
    b.condition === "upgrading"
      ? (() => {
          const pct = upgradePct !== null ? Math.max(8, Math.min(100, Math.round(upgradePct))) : 55;
          const pctText = upgradePct !== null ? `${Math.round(upgradePct)}%` : "";
          return `<div class="insp-upgrade-bar">
            <div class="insp-upgrade-head">
              ${svgCrane()}
              <span>${escapeHtml(condLabel)}</span>
              ${pctText.length > 0 ? `<span class="insp-upgrade-pct">${pctText}</span>` : ""}
            </div>
            <div class="insp-upgrade-track"><div class="insp-upgrade-fill" style="width:${pct}%"></div></div>
          </div>`;
        })()
      : "";

  const de = locale === "de";
  const renovateTip = de
    ? "Modernisierung (§559 BGB): +55 % Miete, −25 % Unterhalt, langsamerer Verschleiß"
    : "Modernize (§559 BGB): +55% rent, −25% heating/upkeep, slower wear";
  const renovateBtn =
    residential && stage >= 2 && canRenovateKind(b.kind) && !b.luxury && b.condition !== "upgrading"
      ? `<button type="button" class="btn-secondary insp-btn insp-renovate-btn" data-action="renovate" data-id="${b.id}" title="${escapeHtml(renovateTip)}" ${b.condition !== "normal" || snap.cash_eur < b.renovate_cost_eur ? "disabled" : ""}>
          ${svgCrane()}
          <span>${escapeHtml(c.inspector.renovate)}</span>
          <span class="insp-btn-tag tabular">${escapeHtml(de ? "+55\u00A0% Miete · −25\u00A0% Kosten" : "+55% rent · −25% upkeep")}</span>
          <span class="tabular btn-price">${escapeHtml(formatCompactEur(b.renovate_cost_eur, locale))}</span>
        </button>`
      : "";

  const tacticChips =
    residential && stage >= 5
      ? `<div class="insp-chips">
          <button type="button" class="chip-btn${b.furnished ? " is-on" : ""}" data-action="furnished" data-id="${b.id}" title="${escapeHtml(sat.ui.birchStool)}" aria-label="${escapeHtml(sat.ui.birchStool)}" aria-pressed="${b.furnished}">${svgStool()}<span>${escapeHtml(de ? "Möbliert" : "Furnish")}</span><small class="tabular">+15%</small></button>
          <button type="button" class="chip-btn${b.vacation_rental ? " is-on" : ""}" data-action="vacation-rental" data-id="${b.id}" title="${escapeHtml(sat.ui.tourists)}" aria-label="${escapeHtml(sat.ui.tourists)}" ${b.has_oma_erna || b.condition === "squatted" ? "disabled" : ""} aria-pressed="${b.vacation_rental}">${svgSuitcase()}<span>${escapeHtml(de ? "Touris" : "Airbnb")}</span><small class="tabular">+55%!</small></button>
          <button type="button" class="chip-btn${b.heat_throttled ? " is-on" : ""}" data-action="throttle-heat" data-id="${b.id}" title="${escapeHtml(sat.ui.cutHeat)}" aria-label="${escapeHtml(sat.ui.cutHeat)}" ${b.condition === "squatted" ? "disabled" : ""} aria-pressed="${b.heat_throttled}">${svgSnowflake()}<span>${escapeHtml(de ? "Heizung" : "Cut Heat")}</span><small class="tabular">−50%€</small></button>
        </div>`
      : "";

  const needsRepair = b.condition === "pipe_burst" || b.condition === "lizard_frozen";
  const crisisBtn =
    b.condition === "squatted"
      ? `<button type="button" class="btn-crimson insp-btn" data-action="open-court" data-id="${b.id}">${svgGavel(true)}<span>${escapeHtml(c.inspector.eviction)}</span></button>`
      : needsRepair
        ? `<button type="button" class="btn-primary insp-btn" data-action="repair" data-id="${b.id}" ${snap.cash_eur < b.repair_cost_eur ? "disabled" : ""}>${b.condition === "pipe_burst" ? svgWaterDrop() : svgWrench()}<span>${escapeHtml(c.inspector.repair)}</span><span class="tabular btn-price">${escapeHtml(formatEur(b.repair_cost_eur, locale))}</span></button>`
        : "";

  const sellRefund = b.sell_refund_eur;
  const sellBtn =
    stage >= 3 && b.can_demolish && sellRefund > 0
      ? `<button type="button" class="btn-ghost-sell insp-btn" data-action="sell-building" data-id="${b.id}">${svgKey()}<span>${escapeHtml(sat.ui.sell)} · +${escapeHtml(formatCompactEur(sellRefund, locale))}</span></button>`
      : "";

  const listingText = residential ? generateListing(b, locale) : "";
  const listingLine = residential
    ? `<p class="insp-listing-line">${
        b.applicants > 0 && !b.has_oma_erna
          ? `<span class="insp-applicants tabular" title="${escapeHtml(sat.ui.applicants(b.applicants))}">${svgPerson()}${escapeHtml(sat.ui.applicants(b.applicants))}</span> · “${escapeHtml(listingText)}”`
          : escapeHtml(listingText)
      }</p>`
    : "";

  const hasUpgradeTab = residential && stage >= 3 && !b.has_oma_erna;
  const tab: "rent" | "upgrades" = hasUpgradeTab ? activeTab : "rent";
  const freeCourtyardReady = (b.kind === "superblock_2x1" || b.kind === "superblock_2x2") && !b.spec_chosen;
  const tabsHtml = hasUpgradeTab
    ? `<div class="insp-tabs" role="tablist">
        <button type="button" class="insp-tab-btn${tab === "rent" ? " is-active" : ""}" role="tab" aria-selected="${tab === "rent"}" data-action="inspector-tab" data-tab="rent">${escapeHtml(de ? "Miete" : "Rent")}</button>
        <button type="button" class="insp-tab-btn${tab === "upgrades" ? " is-active" : ""}" role="tab" aria-selected="${tab === "upgrades"}" data-action="inspector-tab" data-tab="upgrades">${escapeHtml(de ? "Ausbau & Tricks" : "Upgrades")}${freeCourtyardReady ? `<span class="insp-tab-dot" aria-hidden="true"></span>` : ""}</button>
      </div>`
    : "";

  const isCommercialShop =
    b.kind === "spaeti" || b.kind === "matcha_bistro" || b.kind === "klangwerk_club";
  const launderEur =
    b.kind === "klangwerk_club" ? 1_100 : b.kind === "matcha_bistro" ? 750 : 550;
  const cashFrontBtn =
    isCommercialShop && stage >= 5
      ? (() => {
          const on = b.cash_front === true;
          const stateBadge = on ? (de ? "AN" : "ON") : de ? "AUS" : "OFF";
          const lbl = de ? "Nur Barzahlung (Geldwäsche)" : "Cash-Only Front (Launder)";
          const sub = de
            ? `+75\u00A0% · +${formatCompactEur(launderEur, locale)}/m Zürich · +Skandal`
            : `+75% · +${formatCompactEur(launderEur, locale)}/m Zürich · +Scandal`;
          const tip = de
            ? `Nur Barzahlung (${stateBadge}): +75\u00A0% Umsatz & ${launderEur}\u00A0€/Mo direkt ins Zürich-Konto — +1,4\u00A0% Skandal/Mo & Steuerfahndung-Risiko!`
            : `Cash-Only Front (${stateBadge}): +75% shop revenue & €${launderEur}/mo laundered straight to Zürich — +1.4% Scandal/mo & tax-raid risk!`;
          return `<button type="button" class="btn-secondary insp-btn insp-cash-front-btn${on ? " is-active-gold" : ""}" data-action="toggle-cash-front" data-id="${b.id}" title="${escapeHtml(tip)}" aria-pressed="${on}">
            ${svgCoin()}
            <span class="insp-cash-front-lbl">${escapeHtml(lbl)}</span>
            <span class="cash-front-badge${on ? " is-on" : ""}">${escapeHtml(stateBadge)}</span>
            <span class="insp-btn-tag tabular">${escapeHtml(sub)}</span>
          </button>`;
        })()
      : "";

  const venueEffectNote = !residential
    ? `<p class="insp-note">${escapeHtml(info.effect)}${
        isCommercialShop
          ? ` ${escapeHtml(
              de
                ? "Verkauf gibt den Laden an die Stadt zurück — Hype-Aura bleibt erhalten."
                : "Selling returns it to the city while keeping its hype aura.",
            )}`
          : ""
      }</p>`
    : "";

  const tabBody =
    tab === "upgrades"
      ? `${renderTenantGroupSelectorHtml(b, stage, locale)}${renderCourtyardSpecHtml(b, snap.cash_eur, locale)}${tacticChips}${sellBtn}`
      : `${renderOccupancyConditionBarsHtml(b, stage, locale)}${upgradeBar}${rentBlock}${renovateBtn}${venueEffectNote}${cashFrontBtn}${crisisBtn}${!hasUpgradeTab ? sellBtn : ""}${listingLine}`;

  return `
    <div class="insp-card ui-interactive is-player-card">
      <div class="insp-head">
        <div class="insp-title-row">
          <span class="insp-ico is-gold">${svgHouseFilled()}</span>
          <div>
            <h3 class="insp-title">${escapeHtml(sat.ui.yourPrefix(info.name))}</h3>
            ${b.condition !== "normal" || b.luxury ? `<span class="insp-status ${condTone}">${escapeHtml(b.condition === "normal" && b.luxury ? c.inspector.renovated : `${condLabel}${b.luxury ? ` · ${c.inspector.renovated}` : ""}`)}</span>` : ""}
          </div>
        </div>
        <button type="button" class="btn-close-ico" data-action="close-inspector" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>

      ${warnings.length > 0 ? `<div class="insp-kiez-row">${warnings.join("")}</div>` : ""}

      <div class="insp-stats tabular${residential && stage >= 4 ? " cols-3" : ""}">
        <div class="insp-stat"><span class="insp-stat-ico" title="${escapeHtml(isCommercialShop ? (de ? "Gewerbemiete / Laden-Umsatz pro Monat" : "Monthly commercial lease & shop revenue") : c.inspector.monthlyRent)}" aria-label="${escapeHtml(c.inspector.monthlyRent)}">${svgCoin()}<span>${escapeHtml(isCommercialShop ? (de ? "Umsatz" : "Income") : de ? "Miete" : "Rent")}</span></span><strong class="meta-good">${escapeHtml(formatSignedEur(b.monthly_rent_eur, locale))}</strong></div>
        <div class="insp-stat"><span class="insp-stat-ico" title="${escapeHtml(de ? "Vermieter-Anteil nach §2 BetrKV Nebenkosten-Umlage auf belegte Wohnungen" : "Landlord share after §2 BetrKV Nebenkosten pass-through to occupied flats")}" aria-label="${escapeHtml(c.inspector.monthlyUpkeep)}">${svgBank()}<span>${escapeHtml(de ? "Kosten" : "Upkeep")}</span></span><strong class="meta-muted">${escapeHtml(formatEur(b.monthly_upkeep_eur, locale))}</strong></div>
        ${residential && stage >= 4 ? `<div class="insp-stat"><span class="insp-stat-ico" title="${escapeHtml(c.inspector.unrest)}" aria-label="${escapeHtml(c.inspector.unrest)}">${svgMegaphone(false)}<span>${escapeHtml(de ? "Unruhe" : "Unrest")}</span></span><strong class="${b.unrest >= 60 ? "meta-danger" : ""}">${Math.round(b.unrest)}%</strong></div>` : ""}
      </div>

      ${tabsHtml}
      ${tabBody}
    </div>`;
}

export function renderCrisisBannerHtml(snap: HudSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const dis = snap.active_disaster;
  const protests = snap.active_protest_count;
  const parts: string[] = [];

  if (dis !== null) {
    const copy = c.disasters[dis.kind];
    const cost0 = dis.choice_costs[0] ?? 0;
    const cost1 = dis.choice_costs[1] ?? 0;
    parts.push(`
      <div class="crisis-card is-disaster ui-interactive">
        <div class="crisis-head">
          <span class="crisis-title">${ICONS.warning()} ${escapeHtml(copy.title)}</span>
          <span class="crisis-months tabular">${dis.months_left} mo</span>
          <button type="button" class="crisis-jump" data-action="jump-tile" data-tx="${dis.target_x}" data-tz="${dis.target_z}">${escapeHtml(c.jump)}</button>
        </div>
        <p class="crisis-text">${escapeHtml(copy.summary)}</p>
        <div class="crisis-actions">
          <button type="button" class="btn-crisis-primary" data-action="disaster-choice" data-index="0" ${cost0 > 0 && snap.cash_eur < cost0 ? "disabled" : ""}>${escapeHtml(copy.choice0)}${cost0 > 0 ? ` · ${escapeHtml(formatCompactEur(cost0, locale))}` : ""}</button>
          <button type="button" class="btn-crisis-ghost" data-action="disaster-choice" data-index="1" ${cost1 > 0 && snap.cash_eur < cost1 ? "disabled" : ""}>${escapeHtml(copy.choice1)}${cost1 > 0 ? ` · ${escapeHtml(formatCompactEur(cost1, locale))}` : ""}</button>
        </div>
      </div>`);
  }

  if (protests > 0) {
    const de = locale === "de";
    const disc = snap.archetype === "subsidy_baron" ? 0.75 : 1.0;
    const hasPrecinct = (snap.polizeiwache_count ?? 0) > 0;
    const protestMeta: Readonly<Record<ProtestMethod, { readonly cost: number; readonly sub: string }>> = {
      pr_matcha: {
        cost: Math.round(1_800 * disc),
        sub: de ? "−1 Demo · 0 Skandal · +Mieter" : "−1 protest · 0 scandal · +Tenants",
      },
      permit_maze: {
        cost: Math.round(1_200 * disc),
        sub: de ? "−1 Demo · +3\u00A0% Skandal" : "−1 protest · +3% scandal",
      },
      police_gala: {
        cost: Math.round((hasPrecinct ? 2_000 : 3_200) * disc),
        sub: hasPrecinct
          ? de
            ? "−3 Demos · +7\u00A0% Skandal"
            : "−3 protests · +7% scandal"
          : de
            ? "−2 Demos · +9,5\u00A0% Skandal"
            : "−2 protests · +9.5% scandal",
      },
    };
    const methods: readonly ProtestMethod[] = ["pr_matcha", "permit_maze", "police_gala"];
    parts.push(`
      <div class="crisis-card is-protest ui-interactive">
        <div class="crisis-head">
          <span class="crisis-title">${svgMegaphone(true)} ${escapeHtml(c.protest.title(protests))}</span>
        </div>
        <p class="crisis-text">${escapeHtml(c.protest.subtitle)}</p>
        <div class="crisis-actions">
          ${methods
            .map((m) => {
              const mc = c.protest.methods[m];
              const pm = protestMeta[m];
              return `<button type="button" class="btn-crisis-ghost has-sub" data-action="protest-method" data-method="${m}" title="${escapeHtml(mc.tip)}" ${snap.cash_eur < pm.cost ? "disabled" : ""}><span>${escapeHtml(mc.label)} · <strong class="tabular">${escapeHtml(formatCompactEur(pm.cost, locale))}</strong></span><small class="protest-btn-sub">${escapeHtml(pm.sub)}</small></button>`;
            })
            .join("")}
        </div>
      </div>`);
  }

  return parts.join("");
}

function toastIconSvg(key: string, tone: string): string {
  const k = key.toLowerCase();
  if (k.startsWith("court_") || k.includes("evict") || k.includes("squat") || k.includes("auction")) {
    return svgGavel(false, "ico toast-ico");
  }
  if (k.includes("scandal") || k.includes("raid") || k.includes("audit") || k.includes("fire")) {
    return svgFlame("ico toast-ico");
  }
  if (k.includes("power") || k.includes("heat") || k.includes("rate") || k.includes("bolt") || k.includes("margin")) {
    return svgBolt("ico toast-ico");
  }
  if (tone === "is-good") return svgCheck("ico toast-ico");
  return ICONS.warning();
}

export function renderToastsHtml(
  snap: HudSnapshot,
  localToasts: readonly LocalToastEntry[],
  locale: Locale,
): string {
  const recent = filterVisibleToasts(snap);
  const sat = getSatire(locale);
  const simItems = recent.map((t) => {
    let text: string;
    if (t.key === "stage_unlock" && t.param_i64 > 0) {
      text = sat.ui.stageUnlocked(t.param_i64);
    } else if (t.key === "neutral_bought" || t.key === "building_sold") {
      const base = sat.extraToasts[t.key] ?? lookupToast(t.key, 0, locale);
      text = t.param_i64 !== 0 ? `${base} ${formatSignedEur(t.param_i64, locale)}` : base;
    } else if (t.key === "subsidy_audit_hit") {
      const base = sat.extraToasts[t.key] ?? lookupToast(t.key, 0, locale);
      text = t.param_i64 !== 0 ? `${base} −${formatCompactEur(Math.abs(t.param_i64), locale)}` : base;
    } else {
      const extra = sat.extraToasts[t.key] ?? sat.delays[t.key];
      text = extra !== undefined ? extra : lookupToast(t.key, t.param_i64, locale);
    }
    const tone =
      t.severity === "error" || t.severity === "danger"
        ? "is-danger"
        : t.severity === "warning" || t.severity === "warn"
          ? "is-warn"
          : t.severity === "success" || t.severity === "good"
            ? "is-good"
            : "";
    return `
      <button type="button" class="toast-item has-ico ui-interactive ${tone}" data-action="dismiss-toast" data-id="${t.id}">
        ${toastIconSvg(t.key, tone)}
        <span>${escapeHtml(text)}</span>
        <span class="toast-x" aria-hidden="true">×</span>
      </button>`;
  });
  const localItems = localToasts.map(
    (t) => `<div class="toast-item has-ico is-good">${svgCheck("ico toast-ico")}<span>${escapeHtml(t.text)}</span></div>`,
  );
  return [...simItems, ...localItems].slice(-2).join("");
}

export function renderHoverPreviewHtml(
  tool: ToolMode,
  hp: HoverPreviewSnapshot,
  locale: Locale,
): string {
  const c = getCopy(locale);
  if (!hp.valid) {
    const isBroke =
      hp.reason_code === "insufficient_funds" || hp.reason_code === "not_enough_cash";
    if (isBroke && hp.cost_eur > 0) {
      return `${svgCoin()}<span class="hp-pill-text tabular">${escapeHtml(formatCompactEur(hp.cost_eur, locale))}</span>`;
    }
    const reason = lookupReason(hp.reason_code, locale) || c.preview.invalid;
    const icon = hp.reason_code === "locked" ? svgLock() : ICONS.warning();
    return `${icon}<span class="hp-pill-text">${escapeHtml(reason)}</span>`;
  }

  if (tool === "demolish") {
    return `${svgTrash()}<span class="hp-pill-text">${escapeHtml(c.dock.demolish)}</span>`;
  }

  const isMerge = tool === "merge_block";
  const icon = isMerge ? svgMergeAnim() : hp.cost_eur > 0 ? svgCoin() : ICONS.check();
  const mainText =
    hp.cost_eur > 0
      ? formatCompactEur(hp.cost_eur, locale)
      : isMerge
        ? `${hp.w}×${hp.h}`
        : toolLabel(tool, locale);
  const delta =
    hp.rent_delta_eur > 0
      ? `<span class="hp-pill-delta tabular">+${escapeHtml(formatCompactEur(hp.rent_delta_eur, locale))}</span>`
      : "";
  return `${icon}<span class="hp-pill-text tabular">${escapeHtml(mainText)}</span>${delta}`;
}

/** Compact 4-icon live city heatmap toggle strip mounted above the Stage 4+ minimap. */
export function renderMinimapHeatmapStripHtml(active: HeatmapMode, locale: Locale): string {
  const c = getCopy(locale);
  const items: readonly { readonly mode: Exclude<HeatmapMode, "none">; readonly icon: string; readonly cls: string }[] = [
    { mode: "rent", icon: svgCoin(), cls: "is-rent" },
    { mode: "hype", icon: svgStar(), cls: "is-hype" },
    { mode: "unrest", icon: svgMegaphone(false), cls: "is-unrest" },
    { mode: "utility", icon: svgBolt(), cls: "is-utility" },
  ];
  return items
    .map((item) => {
      const isOn = active === item.mode;
      const nextMode: HeatmapMode = isOn ? "none" : item.mode;
      const label = c.heatmaps[item.mode];
      const tip = `${c.top.heatmap}: ${label}${isOn ? ` (${c.heatmaps.none})` : ""}`;
      return `<button type="button" class="mm-heat-btn ${item.cls}${isOn ? " is-active" : ""}" data-action="set-heatmap" data-heatmap="${nextMode}" aria-pressed="${isOn}" aria-label="${escapeHtml(tip)}" title="${escapeHtml(tip)}">${item.icon}</button>`;
    })
    .join("");
}
