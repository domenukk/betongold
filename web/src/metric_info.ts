import { renderActivePivotsCompactRowsHtml } from "./empire_ui.js";
import { marketPhaseMeta, renderLedgerPopoverHtml } from "./hud_depth.js";
import {
  escapeHtml,
  formatCompactEur,
  formatDate,
  formatEur,
  formatPct,
  formatRent,
  getCopy,
} from "./i18n.js";
import {
  svgBallot,
  svgBank,
  svgBolt,
  svgClose,
  svgCrown,
  svgFlame,
  svgHouseFilled,
  svgMegaphone,
} from "./icons_v2.js";
import type { HudSnapshot, Locale } from "./types.js";

/** Clickable top-left HUD metric popover topics. */
export type MetricInfoTopic =
  | "cash"
  | "houses"
  | "win"
  | "unrest"
  | "date"
  | "market"
  | "power"
  | "vote";

const METRIC_INFO_TOPICS: readonly MetricInfoTopic[] = [
  "cash",
  "houses",
  "win",
  "unrest",
  "date",
  "market",
  "power",
  "vote",
];

/** Narrowing guard for `data-topic` attributes on top-left metric buttons. */
export function isMetricInfoTopic(v: string | undefined): v is MetricInfoTopic {
  return v !== undefined && (METRIC_INFO_TOPICS as readonly string[]).includes(v);
}

/** Cache key for `#ledger-popover` across all clickable top-left metric topics. */
export function computeMetricPopoverKey(
  topic: MetricInfoTopic,
  snap: HudSnapshot,
  locale: Locale,
): string {
  return [
    topic,
    locale,
    snap.unlock_stage,
    snap.phase,
    snap.year,
    snap.month,
    snap.chapter,
    snap.monthly_income_eur,
    snap.monthly_upkeep_eur,
    snap.monthly_interest_eur,
    snap.monthly_debt_service_eur ?? 0,
    snap.monthly_net_eur,
    snap.player_building_count,
    snap.superblock_count,
    snap.total_units,
    snap.rival_buildings,
    Math.round(snap.avg_rent_eur_sqm * 10),
    Math.round(snap.avg_occupancy_pct),
    Math.round(snap.avg_hype_pct),
    Math.floor(snap.net_worth_eur / 500),
    snap.victory_target_eur,
    snap.victory_target_rent,
    Math.floor(snap.offshore_eur / 500),
    snap.offshore_target_eur,
    Math.round(snap.unrest_pct),
    Math.round(snap.referendum_pct),
    Math.round(snap.scandal_pct),
    snap.market_phase,
    snap.market_months_left,
    snap.loan_apr_pct,
    snap.loan_balance_eur,
    snap.margin_call_active === true ? 1 : 0,
    snap.power_used,
    snap.power_capacity,
    snap.referendum_countdown_months ?? -1,
    snap.reserve?.pivots_mask ?? 0,
  ].join("|");
}

function renderPopoverHead(title: string, iconHtml: string, locale: Locale): string {
  const closeLbl = getCopy(locale).close;
  return `
    <div class="ledger-head">
      <span class="ledger-head-title">${iconHtml}<strong>${escapeHtml(title)}</strong></span>
      <button type="button" class="btn-close-ico" data-action="close-ledger" aria-label="${escapeHtml(closeLbl)}" title="${escapeHtml(closeLbl)}">${svgClose()}</button>
    </div>`;
}

function renderHousesInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const stage = snap.unlock_stage || 1;
  const rivalRow =
    stage >= 5
      ? `<div class="ledger-row"><span>${escapeHtml(de ? "ImmoRex AG (Rivale)" : "ImmoRex AG (rival)")}</span><strong class="${snap.rival_buildings >= snap.player_building_count ? "is-danger" : "is-muted"}">${snap.rival_buildings}</strong></div>`
      : "";
  const tip = de
    ? "Kauf Nachbarhäuser, bau Neubauten oder fusioniere ab Stufe 3 zwei Häuser zu Großblöcken (höhere Miete & Innenhof-Bonus)."
    : "Buy neutral neighbors, build new blocks, or merge adjacent houses from Stage 3 into superblocks for higher rent & courtyard perks.";
  return `
    ${renderPopoverHead(de ? "Portfolio & Häuser" : "Portfolio & Houses", svgHouseFilled(), locale)}
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Eigene Gebäude" : "Your buildings")}</span><strong>${snap.player_building_count}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Großblöcke (2×1 / 2×2)" : "Superblocks (2×1 / 2×2)")}</span><strong>${snap.superblock_count}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Wohnungen gesamt" : "Total apartments")}</span><strong>${snap.total_units}</strong></div>
      ${rivalRow}
    </div>
    <div class="ledger-stats tabular">
      <div><span>${escapeHtml(de ? "Ø Miete" : "Avg Rent")}</span><strong>${escapeHtml(formatRent(snap.avg_rent_eur_sqm, locale))}</strong></div>
      <div><span>${escapeHtml(de ? "Belegung" : "Occupancy")}</span><strong>${Math.round(snap.avg_occupancy_pct)}%</strong></div>
      <div><span>${escapeHtml("Hype")}</span><strong>${Math.round(snap.avg_hype_pct)}</strong></div>
    </div>
    <p class="ledger-note">${escapeHtml(tip)}</p>`;
}

function renderWinInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const winTarget = Math.max(1, snap.victory_target_eur || 550_000);
  const winRent = Math.max(1, Math.round(snap.victory_target_rent || 30));
  const winPct = Math.max(0, Math.min(100, Math.round((snap.net_worth_eur / winTarget) * 100)));
  const offTarget = Math.max(1, snap.offshore_target_eur || 250_000);
  const offPct = Math.max(0, Math.min(100, Math.round((snap.offshore_eur / offTarget) * 100)));
  const rentMet = snap.avg_rent_eur_sqm >= winRent;
  const note =
    snap.phase === "endless"
      ? de
        ? "Endlos-Modus aktiv: widme im Senat das geschützte Wahrzeichen um und skaliere dein Imperium weiter."
        : "Endless mode active: rezone the protected landmark in the Senate and keep expanding your empire."
      : de
        ? `3 Siegwege: Betongold-Tycoon (${formatCompactEur(winTarget, locale)} & ${winRent}\u00A0€/m²), Flucht nach Zürich (${formatCompactEur(offTarget, locale)} Offshore) oder 3 Jahre fair als Genossenschaft.`
        : `3 win paths: Tycoon (${formatCompactEur(winTarget, locale)} & €${winRent}/m²), Zürich Escape (${formatCompactEur(offTarget, locale)} offshore), or 3 fair years as Honest Co-op.`;
  return `
    ${renderPopoverHead(de ? "Sieg-Fortschritt" : "Victory Progress", svgCrown(), locale)}
    <div class="ledger-gauges tabular">
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${escapeHtml(de ? "Vermögen" : "Net Worth")}</span>
        <div class="meter-track"><div class="meter-fill is-gold" style="width:${winPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatCompactEur(snap.net_worth_eur, locale))}/${escapeHtml(formatCompactEur(winTarget, locale))}</span>
      </div>
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${escapeHtml(de ? "Zürich" : "Offshore")}</span>
        <div class="meter-track"><div class="meter-fill is-gold" style="width:${offPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatCompactEur(snap.offshore_eur, locale))}/${escapeHtml(formatCompactEur(offTarget, locale))}</span>
      </div>
    </div>
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Ø Miete (Ziel)" : "Avg Rent (target)")}</span><strong class="${rentMet ? "is-good" : ""}">${escapeHtml(formatRent(snap.avg_rent_eur_sqm, locale))} / ${de ? `${winRent}\u00A0€/m²` : `€${winRent}/m²`}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Aktuelles Vermögen" : "Current Net Worth")}</span><strong>${escapeHtml(formatEur(snap.net_worth_eur, locale))}</strong></div>
    </div>
    <p class="ledger-note">${escapeHtml(note)}</p>`;
}

function renderUnrestInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const refPct = Math.max(0, Math.min(100, Math.round(snap.referendum_pct)));
  const refTone = refPct >= 75 ? "is-danger" : refPct >= 50 ? "is-warn" : "is-good";
  const unrestPct = Math.max(0, Math.min(100, Math.round(snap.unrest_pct)));
  const scandalPct = Math.max(0, Math.min(100, Math.round(snap.scandal_pct)));
  const scandalTone = scandalPct >= 60 ? "is-danger" : scandalPct >= 30 ? "is-warn" : "is-good";
  const tip = de
    ? "Bei 100\u00A0% (oder ≥\u00A050\u00A0% am Wahltag) wirst du enteignet! Parks, faire Mieten, Polizei, guter Unterhalt und Mieter-Lobbying beruhigen den Kiez."
    : "At 100% (or ≥ 50% on Vote Day) Berlin expropriates your portfolio! Parks, fair rent, police, maintenance, and tenant lobbying calm unrest.";
  return `
    ${renderPopoverHead(de ? "Enteignung & Unruhe" : "Expropriation & Unrest", svgMegaphone(refPct >= 50), locale)}
    <div class="ledger-gauges tabular">
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${escapeHtml(de ? "Volksentscheid" : "Referendum")}</span>
        <div class="meter-track"><div class="meter-fill ${refTone}" style="width:${refPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatPct(refPct))}</span>
      </div>
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${svgFlame()} ${escapeHtml(de ? "Skandal" : "Scandal")}</span>
        <div class="meter-track"><div class="meter-fill ${scandalTone}" style="width:${scandalPct}%"></div></div>
        <span class="lg-val">${escapeHtml(formatPct(scandalPct))}</span>
      </div>
    </div>
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Ø Bezirks-Unruhe" : "Avg district unrest")}</span><strong class="${unrestPct >= 50 ? "is-danger" : ""}">${escapeHtml(formatPct(unrestPct))}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Besetzte Häuser" : "Squatted houses")}</span><strong class="${snap.squatted_count > 0 ? "is-danger" : "is-muted"}">${snap.squatted_count}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Aktive Demos" : "Active protests")}</span><strong class="${snap.active_protest_count > 0 ? "is-danger" : "is-muted"}">${snap.active_protest_count}</strong></div>
    </div>
    <p class="ledger-note">${escapeHtml(tip)}</p>`;
}

function renderDateInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const act = Math.max(1, Math.min(3, snap.chapter || 1));
  const actLabel =
    act === 1
      ? de ? "Akt I · Aufstieg" : "Act I · Rising"
      : act === 2
        ? de ? "Akt II · Druck steigt" : "Act II · Heat Rises"
        : de ? "Akt III · Endspiel" : "Act III · Endgame";
  const nextTaxIn = 3 - (snap.month % 3);
  const taxLbl = de ? `in ${nextTaxIn} Mo` : `in ${nextTaxIn} mo`;
  const activePivots = renderActivePivotsCompactRowsHtml(snap.reserve?.pivots_mask ?? 0, locale);
  const pivotsBlock =
    activePivots.length > 0
      ? `<div class="ledger-pivots-box"><span class="ledger-subhead">${escapeHtml(de ? "Aktive Jahres-Strategien" : "Active Annual Strategies")}</span>${activePivots}</div>`
      : "";
  const note = de
    ? "Mieten & Unterhalt laufen monatlich. Alle 3 Monate wird Grundsteuer fällig; jedes Jahr wählst du eine dauerhafte Jahres-Strategie."
    : "Rent & upkeep settle monthly. Property tax hits every 3 months; each year you pick a permanent annual strategy.";
  return `
    ${renderPopoverHead(de ? "Kalender & Zyklus" : "Calendar & Cycle", "", locale)}
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Aktueller Monat" : "Current month")}</span><strong>${escapeHtml(formatDate(snap.year, snap.month, locale))}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Kampagnen-Phase" : "Campaign phase")}</span><strong>${escapeHtml(actLabel)}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Nächste Grundsteuer" : "Next property tax")}</span><strong>${escapeHtml(taxLbl)}</strong></div>
    </div>
    ${pivotsBlock}
    <p class="ledger-note">${escapeHtml(note)}</p>`;
}

function renderMarketInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const pm = marketPhaseMeta(snap.market_phase, snap.loan_apr_pct, locale);
  const marginCall = snap.margin_call_active === true;
  const effApr = marginCall ? (snap.loan_apr_pct * 1.8).toFixed(1) : `${snap.loan_apr_pct}`;
  const phaseDesc = (() => {
    switch (snap.market_phase) {
      case "boom":
        return de
          ? "Stabile Zinsen, normale Kaufpreise und entspannte Nachfrage."
          : "Steady interest rates, normal lot prices, and balanced demand.";
      case "bubble":
        return de
          ? "Immobilienblase! Höhere Verkaufserlöse, aber steigende Kaufpreise & 7\u00A0% Zins."
          : "Property bubble! Stronger resale values, pricier acquisitions & 7% APR.";
      case "rate_hike":
        return de
          ? "Zinsschock! Kredite sind teuer (14\u00A0% p.a.) — Schulden drücken hart auf die Bilanz."
          : "Rate shock! Loans cost 14% APR — heavy debt squeezes monthly cashflow.";
      case "recession":
        return de
          ? "Ausverkauf: Nachbarhäuser sind −28\u00A0% günstiger — perfekt zum Einkaufen mit Cash."
          : "Downturn sale: neighbor properties are −28% cheaper — ideal if you hold cash.";
    }
  })();
  const mcRow = marginCall
    ? `<div class="ledger-row"><span>${escapeHtml("Margin Call")}</span><strong class="is-danger">${escapeHtml(de ? "1,8× Strafzins aktiv!" : "1.8× penalty APR!")}</strong></div>`
    : "";
  const monthsLeft = Math.max(1, Math.round(snap.market_months_left));
  return `
    ${renderPopoverHead(de ? "Marktzyklus & Bank" : "Market Cycle & Bank", pm.icon, locale)}
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Aktuelle Phase" : "Current phase")}</span><strong>${escapeHtml(pm.label)}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Phase wechselt in" : "Next shift")}</span><strong>${escapeHtml(de ? `~${monthsLeft} Mo` : `~${monthsLeft} mo`)}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Kreditzins p.a." : "Loan APR")}</span><strong class="${marginCall ? "is-danger" : ""}">${effApr}\u00A0%</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Offener Kredit" : "Loan balance")}</span><strong>${escapeHtml(formatCompactEur(snap.loan_balance_eur, locale))} / ${escapeHtml(formatCompactEur(snap.loan_limit_eur, locale))}</strong></div>
      ${mcRow}
    </div>
    <p class="ledger-note">${escapeHtml(phaseDesc)}</p>
    <button type="button" class="btn-secondary ledger-cta" data-action="open-senate-bank">${svgBank()}<span>${escapeHtml(de ? "Spree-Bank öffnen" : "Open Spree-Bank")}</span></button>`;
}

function renderPowerInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const used = Math.max(0, Math.round(snap.power_used));
  const cap = Math.max(1, Math.round(snap.power_capacity));
  const overload = used > cap;
  const pct = Math.max(0, Math.min(100, Math.round((used / cap) * 100)));
  const tone = overload ? "is-danger" : pct >= 85 ? "is-warn" : "is-good";
  const status = overload
    ? de ? "Überlastet! (−35\u00A0% Miete)" : "Overloaded! (−35% rent)"
    : pct >= 85
      ? de ? "Knapp — Heizwerk einplanen" : "Tight — plan a Heizwerk"
      : de ? "Stabil versorgt" : "Grid healthy";
  const note = de
    ? "Startkapazität: 60 Wohneinheiten. Jedes Heizwerk liefert +90 Einheiten und senkt Heizkosten im Radius 8 um −20\u00A0% (aber direkter Smog im Radius 2)."
    : "Base city grid covers 60 units. Each Heizwerk adds +90 units and cuts heating upkeep by −20% within radius 8 (avoid placing within 2 tiles of luxury flats).";
  return `
    ${renderPopoverHead(de ? "Strom & Fernwärme" : "Power & District Heat", svgBolt(), locale)}
    <div class="ledger-gauges tabular">
      <div class="ledger-gauge-row">
        <span class="lg-lbl">${escapeHtml(de ? "Auslastung" : "Grid load")}</span>
        <div class="meter-track"><div class="meter-fill ${tone}" style="width:${pct}%"></div></div>
        <span class="lg-val">${used}/${cap}</span>
      </div>
    </div>
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml("Status")}</span><strong class="${tone}">${escapeHtml(status)}</strong></div>
    </div>
    <p class="ledger-note">${escapeHtml(note)}</p>`;
}

function renderVoteInfoHtml(snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  const months = Math.max(0, Math.round(snap.referendum_countdown_months ?? 0));
  const refPct = Math.max(0, Math.min(100, Math.round(snap.referendum_pct)));
  const safe = refPct < 50;
  const note = de
    ? "Am Wahltag entscheidet Berlin: Bleibst du unter 50\u00A0%, scheitert der Volksentscheid (+40k\u00A0€ Investoren-Rallye). Bei 50\u00A0%+ wirst du enteignet!"
    : "On Vote Day Berlin decides: stay below 50% to defeat expropriation (+€40k investor rally). At 50%+ you lose your empire!";
  return `
    ${renderPopoverHead(de ? "Volksentscheid-Wahl" : "Referendum Vote", svgBallot(), locale)}
    <div class="ledger-rows tabular">
      <div class="ledger-row"><span>${escapeHtml(de ? "Zeit bis Wahltag" : "Time to Vote Day")}</span><strong>${escapeHtml(de ? `${months} Monate` : `${months} months`)}</strong></div>
      <div class="ledger-row"><span>${escapeHtml(de ? "Aktuelle Zustimmung" : "Current vote share")}</span><strong class="${safe ? "is-good" : "is-danger"}">${escapeHtml(formatPct(refPct))} (${escapeHtml(de ? "Ziel < 50\u00A0%" : "Need < 50%")})</strong></div>
    </div>
    <p class="ledger-note">${escapeHtml(note)}</p>`;
}

/** Renders the active top-left metric popover (`cash` ledger or detailed metric explainer). */
export function renderMetricPopoverHtml(
  topic: MetricInfoTopic,
  snap: HudSnapshot,
  locale: Locale,
): string {
  switch (topic) {
    case "cash":
      return renderLedgerPopoverHtml(snap, locale);
    case "houses":
      return renderHousesInfoHtml(snap, locale);
    case "win":
      return renderWinInfoHtml(snap, locale);
    case "unrest":
      return renderUnrestInfoHtml(snap, locale);
    case "date":
      return renderDateInfoHtml(snap, locale);
    case "market":
      return renderMarketInfoHtml(snap, locale);
    case "power":
      return renderPowerInfoHtml(snap, locale);
    case "vote":
      return renderVoteInfoHtml(snap, locale);
  }
}
