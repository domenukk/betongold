// Wave 11 (CONTRACTS_V5) SVG-first deep-strategy HUD helpers & cache-key builders.
// Strictly stage-gated (Stages 2–6) so Stage 1 stays completely serene and uncluttered.
// Bilingual EN / DE parity with ultra-short labels (zero raw snake_case keys).

import { renderLageBadgeHtml, renderTopBarAuctionChipHtml, renderTopBarPivotChipHtml } from "./empire_ui.js";
import {
  escapeHtml,
  formatCompactEur,
  formatEur,
  formatPct,
  formatRent,
  formatSignedEur,
  getCopy,
} from "./i18n.js";
import { ICONS } from "./icons.js";
import {
  svgBallot,
  svgBank,
  svgBolt,
  svgBuild,
  svgCheck,
  svgClose,
  svgCoin,
  svgCrane,
  svgCrown,
  svgFaceFair,
  svgFlame,
  svgGavel,
  svgGrid,
  svgHouseFilled,
  svgHouseMini,
  svgLaptop,
  svgLeaf,
  svgMegaphone,
  svgMergeAnim,
  svgMinus,
  svgPalette,
  svgPerson,
  svgPlus,
  svgRadiator,
  svgSection,
  svgSenate,
  svgSparkle,
  svgStar,
  svgStool,
  svgTopHat,
  svgTrendBubble,
  svgTrendDown,
  svgTrendUp,
  svgWrench,
} from "./icons_v2.js";
import {
  isResidentialKind,
  isSuperblockKind,
  MARKET_PHASE_ORDER,
  SCENARIO_ORDER,
  TILE_SIZE_M,
  type BuildingSnapshot,
  type CourtyardSpec,
  type HudSnapshot,
  type Locale,
  type MarketPhase,
  type ModalId,
  type RentTier,
  type ScenarioId,
  type SenateTabId,
  type TenantGroup,
} from "./types.js";

const LOAN_STEP_EUR = 50_000;
const COURTYARD_SWITCH_COST_EUR = 6_000;

interface PhaseMeta {
  readonly icon: string;
  readonly label: string;
  readonly shortStep: string;
  readonly tip: string;
  readonly tone: string;
}

export function marketPhaseMeta(
  phase: MarketPhase,
  aprPct: number,
  locale: Locale,
): PhaseMeta {
  const de = locale === "de";
  const apr = Math.round(aprPct);
  switch (phase) {
    case "boom":
      return {
        icon: svgTrendUp(),
        label: "Boom",
        shortStep: "Boom",
        tip: de ? "Aufschwung" : "Boom",
        tone: "is-boom",
      };
    case "bubble":
      return {
        icon: svgTrendBubble(),
        label: de ? "Blase" : "Bubble",
        shortStep: de ? "Blase" : "Bubble",
        tip: de ? "Spekulation" : "Overheated",
        tone: "is-bubble",
      };
    case "rate_hike":
      return {
        icon: svgBolt(),
        label: de ? `${apr}% Zins` : `${apr}% Rates`,
        shortStep: de ? "Zins" : "Rates",
        tip: de ? "Zinsschock" : "Tightening",
        tone: "is-hike",
      };
    case "recession":
      return {
        icon: svgTrendDown(),
        label: "Sale −28%",
        shortStep: "Sale",
        tip: de ? "Ausverkauf" : "Downturn",
        tone: "is-recession",
      };
  }
}

/** Top-bar Stage 4+ depth chips: Market Cycle badge, Power Capacity pill, Act III Vote chip. */
export function renderTopBarDepthHtml(
  snap: HudSnapshot,
  locale: Locale,
  phasePulsed: boolean,
  activeTopic: string | null = null,
): string {
  if ((snap.unlock_stage || 1) < 4) return "";
  const de = locale === "de";
  const pm = marketPhaseMeta(snap.market_phase, snap.loan_apr_pct, locale);
  const marginCall = snap.margin_call_active === true;
  const mcLabel = de ? "MARGIN CALL · 1,8× APR" : "MARGIN CALL · 1.8× APR";
  const mcPill = marginCall
    ? `<span class="margin-call-badge is-topbar" title="${escapeHtml(mcLabel)}">${ICONS.warning()}<span>${escapeHtml(mcLabel)}</span></span>`
    : "";
  const marketOpen = activeTopic === "market";
  const marketPill = `
    <span class="top-sep" aria-hidden="true"></span>
    <button type="button" class="metric-pill metric-pill-btn metric-market ${pm.tone}${phasePulsed ? " is-phase-pulse" : ""}${marginCall ? " is-margin-call" : ""}${marketOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="market" aria-expanded="${marketOpen}" title="${escapeHtml(marginCall ? `${pm.tip} · ${mcLabel}` : pm.tip)}" aria-label="${escapeHtml(marginCall ? `${pm.tip}, ${mcLabel}` : pm.tip)}">
      <span class="metric-ico">${pm.icon}</span>
      <strong>${escapeHtml(pm.label)}</strong>
      ${mcPill}
    </button>`;

  const used = Math.max(0, Math.round(snap.power_used));
  const cap = Math.max(0, Math.round(snap.power_capacity));
  const overload = cap > 0 ? used > cap : used > 0;
  const nearLimit = !overload && cap > 0 && used / cap >= 0.85;
  const powerTone = overload ? "is-danger" : nearLimit ? "is-warn" : "is-calm";
  const powerTip = de ? `Fernwärme: ${used}/${cap}` : `Power: ${used}/${cap}`;
  const powerOpen = activeTopic === "power";
  const powerPill = `
    <span class="top-sep" aria-hidden="true"></span>
    <button type="button" class="metric-pill metric-pill-btn metric-power ${powerTone}${powerOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="power" aria-expanded="${powerOpen}" title="${escapeHtml(powerTip)}" aria-label="${escapeHtml(powerTip)}">
      <span class="metric-ico">${svgBolt()}</span>
      <strong>${used}/${cap}</strong>
    </button>`;

  const voteMonths = snap.referendum_countdown_months;
  const voteOpen = activeTopic === "vote";
  const votePill =
    voteMonths !== null
      ? (() => {
          const m = Math.max(0, Math.round(voteMonths));
          const lbl = de ? `Wahl · ${m} Mo` : `Vote · ${m} mo`;
          const tip = de ? "Volksentscheid-Countdown" : "Referendum countdown";
          return `
            <span class="top-sep" aria-hidden="true"></span>
            <button type="button" class="metric-pill metric-pill-btn metric-vote${voteOpen ? " is-open" : ""} tabular" data-action="toggle-ledger" data-topic="vote" aria-expanded="${voteOpen}" title="${escapeHtml(tip)}" aria-label="${escapeHtml(lbl)}">
              <span class="metric-ico">${svgBallot()}</span>
              <strong>${escapeHtml(lbl)}</strong>
            </button>`;
        })()
      : "";

  return `${marketPill}${powerPill}${votePill}${renderTopBarAuctionChipHtml(snap, locale)}${renderTopBarPivotChipHtml(snap, locale)}`;
}

function vitalTone(pct: number, warnBelow: number, dangerBelow: number): string {
  if (pct < dangerBelow) return "is-danger";
  if (pct < warnBelow) return "is-warn";
  return "is-good";
}

/** Compact twin Occupancy & Condition SVG micro-bars (hidden on Stage 1 when both are 100%). */
export function renderOccupancyConditionBarsHtml(
  b: BuildingSnapshot,
  stage: number,
  locale: Locale,
): string {
  if (!isResidentialKind(b.kind)) return "";
  const occ = Math.max(0, Math.min(100, Math.round(b.occupancy_pct)));
  const cond = Math.max(0, Math.min(100, Math.round(b.condition_pct)));
  if (stage < 2 && occ >= 100 && cond >= 100) return "";
  const de = locale === "de";
  const occLabel = de ? "Belegung" : "Occupancy";
  const condLabel = de ? "Zustand" : "Condition";
  const occTone = vitalTone(occ, 78, 50);
  const condTone = vitalTone(cond, 75, 45);
  return `
    <div class="insp-vitals tabular">
      <div class="vital-chip ${occTone}" title="${escapeHtml(occLabel)}: ${occ}%">
        <span class="vital-head">${svgPerson()}<strong>${occ}%</strong></span>
        <span class="vital-track"><span class="vital-fill" style="width:${occ}%"></span></span>
      </div>
      <div class="vital-chip ${condTone}" title="${escapeHtml(condLabel)}: ${cond}%">
        <span class="vital-head">${svgWrench()}<strong>${cond}%</strong></span>
        <span class="vital-track"><span class="vital-fill" style="width:${cond}%"></span></span>
      </div>
    </div>`;
}

/** Tiny `Max €14/m²` willingness-to-pay hint shown above rent buttons at Stage 2+. */
export function renderWillingnessHintHtml(
  b: BuildingSnapshot,
  stage: number,
  locale: Locale,
): string {
  if (stage < 2 || b.willingness_eur_sqm <= 0) return "";
  const de = locale === "de";
  const maxVal = Math.round(b.willingness_eur_sqm);
  const curVal = b.rent_eur_sqm;
  const overpriced = curVal > b.willingness_eur_sqm * 1.05;
  const tight = !overpriced && curVal > b.willingness_eur_sqm * 0.92;
  const tone = overpriced ? "is-danger" : tight ? "is-warn" : "is-good";
  const text = de ? `Max ${maxVal} €/m²` : `Max €${maxVal}/m²`;
  const title = de ? "Zahlungsbereitschaft im Kiez" : "Max tenant willingness";
  const rentTitle = getCopy(locale).inspector.rentTier;
  const lageHtml = renderLageBadgeHtml(b.lage, b.lage_flags, locale);
  return `
    <div class="insp-subhead">
      <span class="insp-subhead-lbl">${escapeHtml(rentTitle)}</span>
      <span class="insp-subhead-right">${lageHtml}<span class="willing-pill ${tone} tabular" title="${escapeHtml(title)}">${escapeHtml(text)}</span></span>
    </div>`;
}

/** Stage 3+ Tenant Group 3-button SVG selector (Locals / Creatives / Tech). */
export function renderTenantGroupSelectorHtml(
  b: BuildingSnapshot,
  stage: number,
  locale: Locale,
): string {
  if (stage < 3 || !isResidentialKind(b.kind) || b.has_oma_erna) return "";
  const de = locale === "de";
  const heading = de ? "Mieter" : "Tenants";
  const disabled = b.condition === "squatted";
  const groups: readonly {
    readonly id: TenantGroup;
    readonly icon: string;
    readonly label: string;
    readonly tag: string;
    readonly desc: string;
  }[] = [
    {
      id: "locals",
      icon: svgHouseMini(),
      label: de ? "Kiez" : "Locals",
      tag: de ? "×1.0 · ruhig" : "×1.0 · calm",
      desc: de
        ? "−20 % Unruhe · bleibt auch in Rezession voll belegt."
        : "−20% unrest · stays full during recessions.",
    },
    {
      id: "creatives",
      icon: svgPalette(),
      label: de ? "Kreative" : "Creatives",
      tag: "×1.15 · +Hype",
      desc: de
        ? "Kreative: ×1,15 Miete, −10 % Unruhe, strahlt +3,5 Hype auf Nachbarn (+12 Altbau)."
        : "Creatives: ×1.15 rent, −10% unrest, radiates +3.5 hype to neighbors (+12 Altbau).",
    },
    {
      id: "expats",
      icon: svgLaptop(),
      label: "Tech",
      tag: de ? "×1.65 · +Lärm" : "×1.65 · +noise",
      desc: de
        ? "Tech & Expats: ×1,65 Miete, braucht hohen Hype, +3 Unruhe neben Clubs."
        : "Tech & Expats: ×1.65 rent, demands high hype, +3 unrest next to clubs.",
    },
  ];
  return `
    <div class="insp-section">
      <div class="insp-subhead">
        <span class="insp-subhead-lbl">${escapeHtml(heading)}</span>
        <span class="insp-subhead-hint">${escapeHtml(de ? "−15 % Wechsel" : "−15% turnover")}</span>
      </div>
      <div class="tenant-seg" role="group" aria-label="${escapeHtml(heading)}">
        ${groups
          .map((g) => {
            const active = b.tenant_group === g.id;
            return `<button type="button" class="tenant-btn${active ? " is-active" : ""}" data-action="set-tenant-group" data-id="${b.id}" data-group="${g.id}" title="${escapeHtml(g.desc)}" aria-pressed="${active}" ${disabled ? "disabled" : ""}>${g.icon}<span>${escapeHtml(g.label)}</span><small class="tabular">${escapeHtml(g.tag)}</small></button>`;
          })
          .join("")}
      </div>
    </div>`;
}

/** Merged superblock Courtyard Specialization 3-card visual picker (`FREE` then `€6k`). */
export function renderCourtyardSpecHtml(
  b: BuildingSnapshot,
  cashEur: number,
  locale: Locale,
): string {
  if (!isSuperblockKind(b.kind)) return "";
  const de = locale === "de";
  const heading = de ? "Innenhof" : "Courtyard";
  const isFree = !b.spec_chosen;
  const priceText = isFree
    ? de
      ? "GRATIS"
      : "FREE"
    : formatCompactEur(COURTYARD_SWITCH_COST_EUR, locale);
  const canAfford = isFree || cashEur >= COURTYARD_SWITCH_COST_EUR;
  const specs: readonly {
    readonly id: Exclude<CourtyardSpec, "standard">;
    readonly icon: string;
    readonly label: string;
    readonly tagHtml: string;
    readonly tip: string;
    readonly tone: string;
  }[] = [
    {
      id: "garden",
      icon: svgLeaf(),
      label: de ? "Garten" : "Garden",
      tagHtml: `<span class="cy-chip">${svgMegaphone(false)}−30%</span><span class="cy-chip">${svgSparkle()}+15</span>`,
      tip: de
        ? "Garten: −30 % Unruhe, +15 Hype, +10 % Zahlungsbereitschaft (Kiez/Kreative)."
        : "Garden: −30% unrest, +15 hype, +10% locals & creatives willingness to pay.",
      tone: "is-garden",
    },
    {
      id: "concierge",
      icon: svgCrown(),
      label: "Concierge",
      tagHtml: `<span class="cy-chip">${svgCoin()}+45%</span><span class="cy-chip is-warn">+40%€</span>`,
      tip: de
        ? "Concierge: +45 % Miete, +20 % Tech-Nachfrage — aber +40 % Unterhalt & +20 % Unruhe."
        : "Concierge: +45% rent, +20% Tech appeal — costs +40% upkeep & +20% unrest.",
      tone: "is-concierge",
    },
    {
      id: "microlofts",
      icon: svgGrid(),
      label: de ? "Mikrolofts" : "Micro-Lofts",
      tagHtml: `<span class="cy-chip">${svgPerson()}+55%</span><span class="cy-chip is-warn">${svgFlame()}+2%</span>`,
      tip: de
        ? "Mikrolofts: +55 % Wohnungen, umgeht Mietendeckel — +2 % Skandal/Mo & +25 % Unruhe."
        : "Micro-Lofts: +55% flats, bypasses rent freeze — +2% scandal/mo & +25% unrest.",
      tone: "is-lofts",
    },
  ];
  return `
    <div class="insp-section">
      <div class="insp-subhead">
        <span class="insp-subhead-lbl">${escapeHtml(heading)}</span>
        <span class="spec-price-chip${isFree ? " is-free" : ""} tabular">${escapeHtml(priceText)}</span>
      </div>
      <div class="courtyard-grid" role="group" aria-label="${escapeHtml(heading)}">
        ${specs
          .map((s) => {
            const active = b.courtyard_spec === s.id;
            const disabled = !active && !canAfford;
            return `<button type="button" class="courtyard-card ${s.tone}${active ? " is-active" : ""}" data-action="set-courtyard-spec" data-id="${b.id}" data-spec="${s.id}" title="${escapeHtml(s.tip)}" aria-pressed="${active}" ${disabled ? "disabled" : ""}>${s.icon}<span>${escapeHtml(s.label)}</span><small class="courtyard-tag-row tabular">${s.tagHtml}</small></button>`;
          })
          .join("")}
      </div>
    </div>`;
}

/** Senate -> Empire tab: compact 4-step Market Cycle strip (Stage 4+). */
export function renderMarketCycleStripHtml(snap: HudSnapshot, locale: Locale): string {
  if ((snap.unlock_stage || 1) < 4) return "";
  const de = locale === "de";
  const title = de ? "Marktzyklus · Kreditlimit" : "Market Cycle · Credit limit";
  const monthsLeft = Math.max(0, Math.round(snap.market_months_left));
  const leftLabel = de ? `${monthsLeft} Mo` : `${monthsLeft} mo left`;
  const stepInfo = (phase: MarketPhase): { readonly mult: string; readonly tip: string } => {
    switch (phase) {
      case "boom":
        return { mult: "×1.0", tip: de ? "Boom: 5% Zins · 1,0× Kredit" : "Boom: 5% APR · 1.0× credit" };
      case "bubble":
        return { mult: "×1.45", tip: de ? "Blase: 7% Zins · 1,45× Kredit" : "Bubble: 7% APR · 1.45× credit" };
      case "rate_hike":
        return { mult: "×0.85", tip: de ? "Zins: 14% Zins · 0,85× Kredit" : "Rates: 14% APR · 0.85× credit" };
      case "recession":
        return { mult: "×0.65", tip: de ? "Sale: −28% Preise · 0,65× Kredit" : "Sale: −28% prices · 0.65× credit" };
    }
  };
  const steps = MARKET_PHASE_ORDER.map((phase, idx) => {
    const pm = marketPhaseMeta(phase, snap.loan_apr_pct, locale);
    const si = stepInfo(phase);
    const active = snap.market_phase === phase;
    const arrow = idx > 0 ? `<span class="market-step-arrow" aria-hidden="true">→</span>` : "";
    return `${arrow}<span class="market-step ${pm.tone}${active ? " is-active" : ""}" title="${escapeHtml(si.tip)}">${pm.icon}<span>${escapeHtml(pm.shortStep)}</span><span class="market-step-mult">${si.mult}</span></span>`;
  }).join("");
  return `
    <div class="empire-card market-strip-card">
      <div class="empire-card-head">
        <strong>${escapeHtml(title)}</strong>
        <span class="market-left-meta tabular empire-cost">${escapeHtml(leftLabel)}</span>
      </div>
      <div class="market-strip" aria-label="${escapeHtml(title)}">${steps}</div>
    </div>`;
}

/** Senate -> Empire tab: Spree-Bank Credit Line card (Stage 4+). */
export function renderBankCreditCardHtml(snap: HudSnapshot, locale: Locale): string {
  if ((snap.unlock_stage || 1) < 4) return "";
  const de = locale === "de";
  const balance = Math.max(0, Math.round(snap.loan_balance_eur));
  const limit = Math.max(0, Math.round(snap.loan_limit_eur));
  const apr = Math.max(0, Math.round(snap.loan_apr_pct));
  const interest = Math.max(0, Math.round(snap.monthly_interest_eur));
  const debtService = Math.max(0, Math.round(snap.monthly_debt_service_eur ?? 0));
  const marginCall = snap.margin_call_active === true;
  const avail = Math.max(0, limit - balance);
  const step = Math.min(LOAN_STEP_EUR, avail);
  const pct = limit > 0 ? Math.max(0, Math.min(100, (balance / limit) * 100)) : 0;
  const rateHike = snap.market_phase === "rate_hike" || apr >= 12 || marginCall;
  const fullStep = Math.min(LOAN_STEP_EUR, balance);
  const partialStep = Math.min(balance, Math.floor(Math.max(0, snap.cash_eur) / 1_000) * 1_000);
  const repayAmt =
    balance <= 0
      ? 0
      : snap.cash_eur >= fullStep
        ? fullStep
        : partialStep >= 1_000
          ? partialStep
          : Math.min(balance, 1_000);
  const canBorrow = step > 0;
  const canRepay = repayAmt > 0 && snap.cash_eur >= repayAmt;
  const borrowLabel =
    step > 0
      ? de
        ? `Leihen ${formatCompactEur(step, locale)}`
        : `Borrow ${formatCompactEur(step, locale)}`
      : de
        ? "Limit erreicht"
        : "Limit maxed";
  const repayLabel =
    balance > 0
      ? de
        ? `Tilgen ${formatCompactEur(repayAmt, locale)}`
        : `Repay ${formatCompactEur(repayAmt, locale)}`
      : de
        ? "Schuldenfrei"
        : "No balance";
  const aprLabel = de ? `${apr}% Zins` : `${apr}% APR`;
  const monthlyCost = debtService > 0 ? debtService : interest;
  const amort = debtService > 0 ? Math.max(0, debtService - interest) : 0;
  const costTip =
    debtService > 0
      ? de
        ? `${formatEur(interest, locale)} Zinsen + ${formatEur(amort, locale)} Tilgung (3%)`
        : `${formatEur(interest, locale)} interest + ${formatEur(amort, locale)} amortization (3%)`
      : de
        ? "Monatliche Kreditzinsen"
        : "Monthly loan interest";
  const interestChip =
    balance > 0 && monthlyCost > 0
      ? `<span class="bank-interest tabular" title="${escapeHtml(costTip)}">· −${escapeHtml(formatEur(monthlyCost, locale))}${de ? "/Mo" : "/mo"}${debtService > 0 ? (de ? " (3% Tilg.)" : " (3% amort)") : ""}</span>`
      : "";
  const marginCallBadge = marginCall
    ? `<div class="bank-margin-row"><span class="margin-call-badge">${ICONS.warning()}<span>${escapeHtml(de ? "MARGIN CALL · 1,8× APR" : "MARGIN CALL · 1.8× APR")}</span></span></div>`
    : "";

  return `
    <div class="empire-card bank-card${marginCall ? " is-margin-call" : ""}">
      <div class="empire-card-head">
        <strong>${svgBank()} Spree-Bank</strong>
        <span class="bank-meta-inline${rateHike ? " is-hike-pulse" : ""} tabular">${escapeHtml(aprLabel)}${interestChip}</span>
        <strong class="tabular empire-cost">${escapeHtml(formatCompactEur(balance, locale))} / ${escapeHtml(formatCompactEur(limit, locale))}</strong>
      </div>
      ${marginCallBadge}
      <div class="meter-track"><div class="meter-fill ${pct >= 80 || marginCall ? "is-danger" : pct >= 45 ? "is-warn" : "is-good"}" style="width:${pct.toFixed(1)}%"></div></div>
      <div class="bank-actions">
        <button type="button" class="btn-primary bank-btn" data-action="take-loan" data-amount="${step}" ${canBorrow ? "" : "disabled"}>${canBorrow ? svgPlus() : ""}<span>${escapeHtml(borrowLabel)}</span></button>
        <button type="button" class="btn-secondary bank-btn" data-action="repay-loan" data-amount="${repayAmt}" ${canRepay ? "" : "disabled"}>${svgMinus()}<span>${escapeHtml(repayLabel)}</span></button>
      </div>
    </div>`;
}

/** Title -> Options & Menu -> New Game: compact 3-Scenario Berlin Map picker. */
export function renderScenarioPickerHtml(
  selected: ScenarioId,
  locale: Locale,
  compact: boolean,
): string {
  const de = locale === "de";
  const heading = de ? "Stadtteil" : "Neighborhood";
  const scenarios: readonly {
    readonly id: ScenarioId;
    readonly name: string;
    readonly tag: string;
    readonly desc: string;
    readonly icon: string;
  }[] = [
    {
      id: "kreuz_kiez",
      name: "Kreuzberg",
      tag: de ? "Klassisch · 550k €" : "Balanced · €550k",
      desc: de
        ? "Ausgewogener Berliner Altbau-Kiez — ideal zum Starten (Ziel: 550k €)."
        : "Balanced classic Berlin neighborhood — best place to start (€550k goal).",
      icon: svgHouseMini(),
    },
    {
      id: "mitte_spitze",
      name: "Mitte",
      tag: de ? "Edel · 820k €" : "Wealthy · €820k",
      desc: de
        ? "Boulevards & Parks mit hoher Nachfrage, aber teurer Sanierung und 820k-€-Ziel."
        : "Embassy boulevards & parks with high rent demand, steeper upgrades, and an €820k goal.",
      icon: svgCrown(),
    },
    {
      id: "ost_platte",
      name: "Marzahn",
      tag: de ? "Dicht · 500k €" : "Dense · €500k",
      desc: de
        ? "Günstige Plattenbauten & weite Straßen — weniger Hype, schnelleres 500k-€-Ziel."
        : "Dense concrete blocks & cheaper lots — lower starting hype, faster €500k goal.",
      icon: svgGrid(),
    },
  ];
  const activeSc = scenarios.find((s) => s.id === selected) ?? scenarios[0]!;
  return `
    <div class="scenario-picker">
      <div class="title-section-label">${escapeHtml(heading)}</div>
      <div class="scenario-grid${compact ? " is-compact" : ""}" role="radiogroup" aria-label="${escapeHtml(heading)}">
        ${SCENARIO_ORDER.map((id) => {
          const sc = scenarios.find((s) => s.id === id)!;
          const active = id === selected;
          return `<button type="button" class="scenario-card${active ? " is-selected" : ""}" data-action="select-scenario" data-scenario="${id}" aria-pressed="${active}"><span class="scenario-name">${sc.icon}<span>${escapeHtml(sc.name)}</span></span>${compact ? "" : `<span class="scenario-tag">${escapeHtml(sc.tag)}</span>`}</button>`;
        }).join("")}
      </div>
      ${compact ? "" : `<p class="opt-explain-line">${escapeHtml(activeSc.desc)}</p>`}
    </div>`;
}

export interface PolicyVisual {
  readonly icon: string;
  readonly punchline: string;
  readonly badge?: { readonly icon: string; readonly label: string; readonly tone: string };
}

/** Thematic 28px SVG + <=4-word punchline for every Senate grant & decree (#86). */
export function policyVisualMeta(id: string, locale: Locale): PolicyVisual {
  const de = locale === "de";
  switch (id) {
    case "klima_fassade":
      return {
        icon: svgLeaf(),
        punchline: de ? "Dämmung auf Staatskosten" : "Taxpayer foam facade",
        badge: { icon: svgFaceFair(), label: de ? "Wenig Skandal" : "Low scandal", tone: "is-good" },
      };
    case "sozial_alibi":
      return {
        icon: svgHouseMini(),
        punchline: de ? "Alibi-Sozialwohnung" : "One token flat",
      };
    case "digital_fax_hub":
      return {
        icon: ICONS.news(),
        punchline: de ? "Thermofax-Offensive 1998" : "1998 thermal fax",
        badge: { icon: ICONS.faction_senate(), label: de ? "+Senat" : "+Senate", tone: "is-good" },
      };
    case "kultur_schirm":
      return {
        icon: svgPalette(),
        punchline: de ? "Pop-up-Galerie-Schirm" : "Pop-up art shield",
        badge: { icon: svgSparkle(), label: de ? "Leerstand frei" : "No fine", tone: "is-good" },
      };
    case "denkmal_trick":
      return {
        icon: svgSparkle(),
        punchline: de ? "Farbe als Fresko" : "Peeling paint fresco",
      };
    case "biodiversitaet_fledermaus":
      return {
        icon: ICONS.lizard(),
        punchline: de ? "Dachboden-Biotop" : "Attic bat grant",
      };
    case "eu_quartier_topf":
      return {
        icon: ICONS.crown(),
        punchline: de ? "Brüsseler Millionen-Topf" : "Brussels mega grant",
      };
    case "fernwaerme_mogelpackung":
      return {
        icon: svgRadiator(),
        punchline: de ? "Heizungs-Zuschuss" : "District heat bonus",
      };
    case "moeblierungs_trick":
      return {
        icon: svgStool(),
        punchline: de ? "Hocker = Luxus" : "Stool dodges cap",
        badge: { icon: svgSection(), label: de ? "Deckelfrei" : "Cap-free", tone: "is-gold" },
      };
    case "indexmiete_auto":
      return {
        icon: svgTrendUp(),
        punchline: de ? "Inflations-Mietautomatik" : "Unlocks Ultra tier",
        badge: { icon: svgTrendUp(), label: "Ultra 3.3×", tone: "is-danger" },
      };
    case "spaeti_steuer":
      return {
        icon: ICONS.spaeti(),
        punchline: de ? "Sonntags-Limo-Steuer" : "Tax Sunday Spätis",
        badge: { icon: svgCoin(), label: "+€ / −Hype", tone: "is-warn" },
      };
    case "buerokratie_turbo":
      return {
        icon: ICONS.stamp(),
        punchline: de ? "Eigene Anträge zuerst" : "Fast build & cap APR",
        badge: { icon: svgBank(), label: "≤ 7% APR", tone: "is-good" },
      };
    case "propaganda_litfass":
      return {
        icon: svgMegaphone(false),
        punchline: de ? "Hochglanz-Litfaßsäulen" : "City PR blitz",
        badge: { icon: svgFaceFair(), label: de ? "−Unruhe" : "−Unrest", tone: "is-good" },
      };
    case "eigenbedarf_express":
      return {
        icon: svgGavel(false),
        punchline: de ? "47 Cousins melden" : "Boost court odds",
        badge: { icon: svgGavel(false), label: de ? "+Siegchance" : "+Win %", tone: "is-gold" },
      };
    case "mietspiegel_frisieren":
      return {
        icon: svgSection(),
        punchline: de ? "Mietspiegel schönrechnen" : "Skew rent index",
      };
    case "polizei_sondergala":
      return {
        icon: ICONS.polizeiwache(),
        punchline: de ? "Präsidiums-Ball sponsern" : "Stronger dispersal",
      };
    case "offshore_holding":
      return {
        icon: ICONS.vault(),
        punchline: de ? "Palmen-Briefkasten" : "Tax-haven mailbox",
        badge: { icon: svgFlame(), label: de ? "−Steuer" : "−Tax", tone: "is-danger" },
      };
    case "denkmalschutz_ex":
      return {
        icon: svgCrane(),
        punchline: de ? "Denkmalschutz streichen" : "Cheaper upgrades",
      };
    default:
      return {
        icon: svgSection(),
        punchline: de ? "Senats-Maßnahme" : "Senate measure",
      };
  }
}

export function isEndgamePhase(phase: HudSnapshot["phase"]): boolean {
  return (
    phase === "victory" ||
    phase === "victory_offshore" ||
    phase === "victory_saint" ||
    phase === "defeat_expropriated" ||
    phase === "defeat_bankrupt"
  );
}

export function scenarioDisplayName(id: ScenarioId): string {
  switch (id) {
    case "mitte_spitze":
      return "Mitte-Spitze";
    case "ost_platte":
      return "Ost-Platte";
    default:
      return "Kreuz-Kiez";
  }
}

/** 1-click floating financial ledger popover toggled from the top-left cash pill (#88). */
export function renderLedgerPopoverHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const stage = snap.unlock_stage || 1;
  const winTarget = Math.max(1, snap.victory_target_eur || 550_000);
  const winRent = Math.max(1, Math.round(snap.victory_target_rent || 30));
  const winPct = Math.max(0, Math.min(100, Math.round((snap.net_worth_eur / winTarget) * 100)));
  const losePct = Math.max(0, Math.min(100, Math.round(snap.referendum_pct)));
  const debtService = Math.max(0, Math.round(snap.monthly_debt_service_eur ?? 0));
  const showInterest = stage >= 4 || snap.loan_balance_eur > 0 || snap.monthly_interest_eur > 0;
  const debtIncluded = debtService > 0 ? debtService : snap.monthly_interest_eur;
  const baseUpkeep = Math.max(0, snap.monthly_upkeep_eur - debtIncluded);
  const netTone = snap.monthly_net_eur >= 0 ? "is-good" : "is-danger";
  const loseTone = losePct >= 75 ? "is-danger" : losePct >= 50 ? "is-warn" : "is-good";
  const debtRow =
    debtService > 0
      ? `<div class="ledger-row"><span>${escapeHtml(de ? "Schuldendienst (Zins + 3%)" : "Debt service (int + 3%)")}</span><strong class="is-danger">−${escapeHtml(formatEur(debtService, locale))}</strong></div>`
      : showInterest
        ? `<div class="ledger-row"><span>${escapeHtml(de ? "Kreditzinsen" : "Loan interest")}</span><strong class="${snap.monthly_interest_eur > 0 ? "is-danger" : "is-muted"}">−${escapeHtml(formatEur(snap.monthly_interest_eur, locale))}</strong></div>`
        : "";
  const closeLbl = getCopy(locale).close;
  const scandalPct = Math.max(0, Math.min(100, Math.round(snap.scandal_pct)));
  const scandalTone = scandalPct >= 60 ? "is-danger" : scandalPct >= 30 ? "is-warn" : "is-good";
  const scandalRow =
    stage >= 4 && snap.scandal_pct > 0
      ? `<div class="ledger-gauge-row">
        <span class="lg-lbl">${svgFlame()} ${escapeHtml(de ? "Skandal" : "Scandal")}</span>
        <div class="meter-track"><div class="meter-fill ${scandalTone}" style="width:${scandalPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatPct(scandalPct))}</span>
      </div>`
      : "";
  return `
    <div class="ledger-head">
      <strong>${escapeHtml(de ? "Monatsbilanz" : "Monthly Ledger")}</strong>
      <button type="button" class="btn-close-ico" data-action="close-ledger" aria-label="${escapeHtml(closeLbl)}" title="${escapeHtml(closeLbl)}">${svgClose()}</button>
    </div>
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Mieteinnahmen" : "Rent income")}</span><strong class="is-good">${escapeHtml(formatSignedEur(snap.monthly_income_eur, locale))}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Unterhalt" : "Upkeep")}</span><strong class="is-muted">−${escapeHtml(formatEur(baseUpkeep, locale))}</strong></div>
      ${debtRow}
      <div class="ledger-row is-total"><span>${escapeHtml(de ? "Netto / Mo" : "Net / mo")}</span><strong class="${netTone}">${escapeHtml(formatSignedEur(snap.monthly_net_eur, locale))}</strong></div>
    </div>
    <div class="ledger-stats tabular">
      <div><span>${escapeHtml(de ? "Ø Miete" : "Avg Rent")}</span><strong>${escapeHtml(formatRent(snap.avg_rent_eur_sqm, locale))}</strong></div>
      <div><span>${escapeHtml(de ? "Belegung" : "Occupancy")}</span><strong>${Math.round(snap.avg_occupancy_pct)}%</strong></div>
      <div><span>${escapeHtml(de ? "Vermögen" : "Net Worth")}</span><strong>${escapeHtml(formatCompactEur(snap.net_worth_eur, locale))}</strong></div>
    </div>
    <div class="ledger-gauges tabular">
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${svgCrown()} ${escapeHtml(de ? "Sieg" : "Win")}</span>
        <div class="meter-track"><div class="meter-fill is-gold" style="width:${winPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatCompactEur(snap.net_worth_eur, locale))}/${escapeHtml(formatCompactEur(winTarget, locale))} · €${winRent}</span>
      </div>
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${svgMegaphone(false)} ${escapeHtml(de ? "Risiko" : "Risk")}</span>
        <div class="meter-track"><div class="meter-fill ${loseTone}" style="width:${losePct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatPct(losePct))}</span>
      </div>
      ${scandalRow}
    </div>`;
}

const RENT_TIER_MULT: Readonly<Record<RentTier, number>> = {
  fair: 1.0,
  greedy: 1.65,
  shark: 2.45,
  ultra: 3.3,
};

const RENT_TIER_ANGER: Readonly<Record<RentTier, { readonly text: string; readonly tone: string }>> = {
  fair: { text: "−1", tone: "is-good" },
  greedy: { text: "+2", tone: "is-warn" },
  shark: { text: "+5", tone: "is-danger" },
  ultra: { text: "+9", tone: "is-danger" },
};

/** Projected occupancy % and anger chip for a rent tier button (#88). */
export function computeRentTierImpact(
  b: BuildingSnapshot,
  tier: RentTier,
): { readonly occPct: number; readonly occTone: string; readonly angerText: string; readonly angerTone: string } {
  const curMult = RENT_TIER_MULT[b.rent_tier] || 1.0;
  const tierMult = RENT_TIER_MULT[tier] || 1.0;
  const tierSqm = b.rent_eur_sqm > 0 ? b.rent_eur_sqm * (tierMult / curMult) : 0;
  let occPct = 100;
  if (b.willingness_eur_sqm > 0 && tierSqm > b.willingness_eur_sqm * 1.02) {
    occPct = Math.max(15, Math.min(99, Math.round((b.willingness_eur_sqm / tierSqm) * 100)));
  }
  const occTone = occPct < 60 ? "is-danger" : occPct < 85 ? "is-warn" : "is-good";
  const anger = RENT_TIER_ANGER[tier];
  return { occPct, occTone, angerText: anger.text, angerTone: anger.tone };
}

/** 3-icon occupancy recovery hint shown when `occupancy_pct < 100` (Stage 2+). */
export function renderOccupancyBoostHintHtml(
  b: BuildingSnapshot,
  stage: number,
  locale: Locale,
): string {
  if (
    stage < 2 ||
    Math.round(b.occupancy_pct) >= 100 ||
    (b.willingness_eur_sqm > 0 && b.rent_eur_sqm <= b.willingness_eur_sqm * 0.98)
  ) {
    return "";
  }
  const txt = locale === "de" ? "max € heben" : "raise € max";
  return `<div class="insp-boost-hint" aria-label="${escapeHtml(txt)}">${ICONS.city_park()}${svgCrane()}${ICONS.ubahn_station()}<span>→ ${escapeHtml(txt)}</span></div>`;
}

/** Compact 6-step visual SVG progression roadmap popover toggled from the goal chip. */
export function renderRoadmapPopoverHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const stage = Math.max(1, Math.min(6, snap.unlock_stage || 1));
  const winTarget = formatCompactEur(snap.victory_target_eur || 550_000, locale);
  const winRent = Math.max(1, Math.round(snap.victory_target_rent || 30));
  const vaultTarget = formatCompactEur(snap.offshore_target_eur || 250_000, locale);
  const steps: readonly { readonly n: number; readonly label: string; readonly icon: string }[] = [
    { n: 1, label: de ? "Miete" : "Rent", icon: svgCoin() },
    { n: 2, label: de ? "3 Häuser" : "3 Houses", icon: svgHouseFilled() },
    { n: 3, label: de ? "Fusion" : "Merge", icon: svgMergeAnim() },
    { n: 4, label: de ? "Senat" : "Senate", icon: svgSenate() },
    { n: 5, label: de ? "Rivale" : "Rival", icon: svgTopHat() },
    { n: 6, label: de ? "Wahl" : "Vote", icon: svgBallot() },
  ];
  const stepHtml = steps
    .map((s) => {
      const state = s.n < stage ? "is-done" : s.n === stage ? "is-current" : "is-upcoming";
      const finale = s.n === 6 ? " is-finale" : "";
      const marker =
        s.n < stage
          ? `<span class="rm-mark">${svgCheck()}</span>`
          : s.n === 6
            ? `<span class="rm-mark">${svgStar()}</span>`
            : s.n === stage
              ? `<span class="rm-mark rm-dot-filled" aria-hidden="true"></span>`
              : `<span class="rm-mark rm-dot-open" aria-hidden="true"></span>`;
      return `
        <div class="roadmap-step ${state}${finale}" data-roadmap-step="${s.n}">
          ${marker}
          <span class="rm-ico">${s.icon}</span>
          <span class="rm-lbl tabular">${s.n}. ${escapeHtml(s.label)}</span>
        </div>`;
    })
    .join("");
  const winRentText = de ? `${winTarget} & ${winRent} €/m²` : `${winTarget} & €${winRent}/m²`;
  const towerText = de ? "Mega-Turm" : "Tower";
  const vaultText = de ? `${vaultTarget} Zürich-Tresor` : `${vaultTarget} Zürich Vault`;
  const closeLbl = getCopy(locale).close;
  return `
    <div class="roadmap-head">
      <strong>${escapeHtml(de ? "Aufstiegs-Plan" : "Empire Roadmap")}</strong>
      <span class="roadmap-progress-tag tabular">${stage}/6</span>
      <button type="button" class="btn-close-ico" data-action="close-roadmap" aria-label="${escapeHtml(closeLbl)}" title="${escapeHtml(closeLbl)}">${svgClose()}</button>
    </div>
    <div class="roadmap-grid" role="list" aria-label="${escapeHtml(de ? "6 Stufen" : "6 stages")}">
      ${stepHtml}
    </div>
    <div class="roadmap-win-bar">
      <span class="rm-win-kicker">${escapeHtml(de ? "Sieg:" : "Win:")}</span>
      <span class="rm-win-chip tabular">${svgCrown()}<span>${escapeHtml(winRentText)}</span></span>
      <span class="rm-win-sep" aria-hidden="true">/</span>
      <span class="rm-win-chip">${ICONS.mega_tower()}<span>${escapeHtml(towerText)}</span></span>
      <span class="rm-win-sep" aria-hidden="true">/</span>
      <span class="rm-win-chip tabular">${ICONS.vault()}<span>${escapeHtml(vaultText)}</span></span>
    </div>`;
}

/** Auto-fading 2.5s golden fanfare pill shown below the goal chip when `unlock_stage` advances. */
export function renderStageBannerHtml(stage: number, locale: Locale): string {
  const de = locale === "de";
  let icon: string;
  let text: string;
  switch (stage) {
    case 2:
      icon = svgBuild();
      text = de ? "Bauen freigeschaltet!" : "Build unlocked!";
      break;
    case 3:
      icon = svgMergeAnim();
      text = de ? "Fusion freigeschaltet!" : "Merge unlocked!";
      break;
    case 4:
      icon = svgSenate();
      text = de ? "Senat · Bank · Markt! +8k €" : "Senate · Bank · Market! +€8k";
      break;
    case 5:
      icon = svgTopHat();
      text = de ? "Rivale & Drama!" : "Rival & Drama!";
      break;
    default:
      icon = ICONS.mega_tower();
      text = de ? "Finale & Wahl!" : "Endgame Vote!";
      break;
  }
  return `<div class="stage-banner-pill" data-stage="${stage}"><span class="stage-banner-ico">${icon}</span><span class="stage-banner-text">${escapeHtml(text)}</span></div>`;
}

/** Cache-key builders extracted from `hud.ts` to keep `hud.ts` well under 1,100 lines. */
export function computeTopBarKey(
  snap: HudSnapshot,
  locale: Locale,
  muted: boolean,
  activeModal: ModalId | null,
  phasePulsed: boolean,
  unrestPulsed: boolean,
  ledgerTopic: string | null,
  roadmapOpen = false,
  trophyCount = 0,
  trophyPulsed = false,
  legendOpen = false,
): string {
  const refPct = Math.max(0, Math.min(100, snap.referendum_pct));
  const starterSel =
    (snap.unlock_stage || 1) === 1 && snap.selected !== null && snap.selected.owner === "player";
  return [
    locale,
    snap.unlock_stage,
    snap.cash_eur,
    snap.monthly_net_eur,
    snap.player_building_count,
    refPct.toFixed(0),
    snap.year,
    snap.month,
    snap.goal_key,
    snap.goal_current,
    snap.goal_target,
    Math.floor(snap.net_worth_eur / 1000),
    snap.victory_target_eur,
    Math.round(snap.avg_rent_eur_sqm),
    starterSel ? 1 : 0,
    snap.active_tool,
    snap.speed,
    snap.heatmap,
    muted ? 1 : 0,
    activeModal ?? "",
    snap.market_phase,
    snap.loan_apr_pct,
    snap.margin_call_active === true ? 1 : 0,
    snap.power_used,
    snap.power_capacity,
    snap.referendum_countdown_months ?? -1,
    phasePulsed ? 1 : 0,
    unrestPulsed ? 1 : 0,
    ledgerTopic ?? "",
    roadmapOpen ? 1 : 0,
    trophyCount,
    trophyPulsed ? 1 : 0,
    legendOpen ? 1 : 0,
    snap.active_auction?.id ?? 0,
    (snap.reserve?.pending_pivots ?? []).filter((p) => p !== null).join(","),
  ].join("|");
}

export function computeInspectorKey(
  b: BuildingSnapshot,
  snap: HudSnapshot,
  locale: Locale,
  upgradePct: number | null,
): string {
  return [
    locale,
    snap.unlock_stage,
    b.id,
    b.kind,
    b.owner,
    b.rent_tier,
    b.luxury ? 1 : 0,
    b.furnished ? 1 : 0,
    b.condition,
    b.monthly_rent_eur,
    b.monthly_upkeep_eur,
    Math.round(b.rent_eur_sqm * 10),
    Math.round(b.unrest),
    b.powered ? 1 : 0,
    b.connected ? 1 : 0,
    b.renovate_cost_eur,
    b.repair_cost_eur,
    b.buy_price_eur,
    b.sell_refund_eur,
    b.buyout_cost_eur,
    b.rent_preview_fair,
    b.rent_preview_greedy,
    b.rent_preview_shark,
    b.rent_preview_ultra,
    b.can_demolish ? 1 : 0,
    b.vacation_rental ? 1 : 0,
    b.heat_throttled ? 1 : 0,
    b.cash_front === true ? 1 : 0,
    b.applicants,
    b.kiez,
    b.has_oma_erna ? 1 : 0,
    b.tenant_group,
    b.courtyard_spec,
    b.spec_chosen ? 1 : 0,
    Math.round(b.occupancy_pct),
    Math.round(b.condition_pct),
    Math.round(b.willingness_eur_sqm * 10),
    snap.decrees.some((d) => d.id === "indexmiete_auto" && d.active) ? 1 : 0,
    Math.floor(snap.cash_eur / 50),
    snap.archetype,
    snap.active_auction?.building_id ?? 0,
    snap.active_auction?.current_bid_eur ?? 0,
    upgradePct ?? -1,
  ].join("|");
}

export function computeSenateModalKey(
  snap: HudSnapshot,
  tab: SenateTabId,
  locale: Locale,
): string {
  return [
    "senate",
    locale,
    tab,
    snap.unlock_stage,
    snap.revision,
    `${snap.budget_heating},${snap.budget_transit},${snap.budget_waste}`,
    snap.offshore_eur,
    snap.offshore_cooldown_months,
    snap.offshore_audit_risk_pct,
    snap.rival_buildings,
    snap.market_phase,
    snap.market_months_left,
    snap.loan_balance_eur,
    snap.loan_limit_eur,
    snap.loan_apr_pct,
    snap.monthly_interest_eur,
    snap.monthly_debt_service_eur ?? 0,
    snap.margin_call_active === true ? 1 : 0,
    snap.monthly_net_eur,
    Math.round(snap.scandal_pct),
    snap.reserve?.annexed === true ? 1 : 0,
    snap.reserve?.east_bridge_built === true ? 1 : 0,
    snap.reserve?.city_charter_active === true ? 1 : 0,
    snap.reserve?.pivots_mask ?? 0,
    snap.factions
      .map((f) => `${Math.round(f.approval_pct)}:${f.lobby_cooldown_months ?? 0}:${f.lobby_cost_eur ?? 0}`)
      .join(","),
    Math.floor(snap.cash_eur / 100),
  ].join("|");
}

export interface SuppressedModalState {
  courtId: number | null;
  dilemmaId: string | null;
  auctionId: number | null;
  pivotSig: string | null;
}

/** Reconciles modal auto-open / auto-close when a new HudSnapshot arrives. */
export function reconcileAutoModal(
  snap: HudSnapshot,
  prev: HudSnapshot | null,
  active: ModalId | null,
  suppressed: SuppressedModalState,
): { readonly next: ModalId | null; readonly changed: boolean; readonly closeTray: boolean } {
  if (snap.phase === "title") {
    const keep: ModalId | null = active === "trophies" ? "trophies" : null;
    return { next: keep, changed: active !== keep, closeTray: true };
  }
  if (isEndgamePhase(snap.phase)) {
    return { next: null, changed: active !== null, closeTray: true };
  }
  let target: ModalId | null = active;
  if (snap.active_court !== null) {
    const id = snap.active_court.building_id;
    if (prev?.active_court?.building_id !== id && suppressed.courtId !== id) target = "court";
  } else {
    suppressed.courtId = null;
    if (target === "court") target = null;
  }
  if (snap.phase === "playing" || snap.phase === "endless") {
    const pList = (snap.reserve?.pending_pivots ?? []).filter((p): p is NonNullable<typeof p> => p !== null);
    const pSig = pList.join(",");
    if (pList.length > 0) {
      if (suppressed.pivotSig !== pSig && target === null) {
        target = "pivot";
      }
    } else {
      suppressed.pivotSig = null;
      if (target === "pivot") target = null;
    }
    if (snap.active_dilemma !== null) {
      const id = snap.active_dilemma.id;
      if (prev?.active_dilemma?.id !== id && suppressed.dilemmaId !== id && target !== "court") {
        target = "dilemma";
      }
    } else {
      suppressed.dilemmaId = null;
      if (target === "dilemma") target = null;
    }
    if (snap.active_auction !== null) {
      const id = snap.active_auction.id;
      if (
        prev?.active_auction?.id !== id &&
        suppressed.auctionId !== id &&
        target !== "court" &&
        target !== "dilemma"
      ) {
        target = "auction";
      }
    } else {
      suppressed.auctionId = null;
      if (target === "auction") target = null;
    }
  }
  return { next: target, changed: target !== active, closeTray: false };
}

export interface GoalFocusResult {
  readonly openSenateGrants?: boolean;
  readonly focus?: readonly [number, number];
  readonly pendingId?: number;
  readonly selectId?: number;
}

export function resolveGoalFocus(snap: HudSnapshot): GoalFocusResult {
  if (snap.goal_key === "goal_claim_grant" && (snap.unlock_stage || 1) >= 4) {
    return { openSenateGrants: true };
  }
  if (snap.beacon_building_id !== null) {
    const id = snap.beacon_building_id;
    const pin = snap.world_pins.find((p) => p.building_id === id);
    const selectId = snap.selected?.id !== id ? id : undefined;
    if (pin !== undefined) {
      return { focus: [pin.world_x, pin.world_z], ...(selectId !== undefined ? { selectId } : {}) };
    }
    if (snap.selected !== null && snap.selected.id === id) {
      return {
        focus: [
          (snap.selected.x + snap.selected.w * 0.5) * TILE_SIZE_M,
          (snap.selected.z + snap.selected.h * 0.5) * TILE_SIZE_M,
        ],
      };
    }
    return {
      focus: [snap.starter_focus_x, snap.starter_focus_z],
      pendingId: id,
      ...(selectId !== undefined ? { selectId } : {}),
    };
  }
  return { focus: [snap.starter_focus_x, snap.starter_focus_z] };
}
