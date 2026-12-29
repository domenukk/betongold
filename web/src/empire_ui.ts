// Wave 23 replayability helpers: Daily Berlin deterministic seed, Run Mutator challenge picker,
// and Multi-District Berlin Empire expansion cards (Senate Masterplan + Victory Newspaper).

import { scenarioDisplayName } from "./hud_depth.js";
import { escapeHtml, formatCompactEur } from "./i18n.js";
import {
  svgBank,
  svgBolt,
  svgClose,
  svgCrane,
  svgCrown,
  svgGavel,
  svgHouseMini,
  svgLeaf,
  svgSection,
  svgSparkle,
  svgSuitcase,
  svgTopHat,
} from "./icons_v2.js";
import {
  SCENARIO_ORDER,
  type BoardroomPivotId,
  type HudSnapshot,
  type Locale,
  type LocationTier,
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
  const activeMeta = MUTATOR_META[selectedMutator];
  const activeHint = de ? activeMeta.hintDe : activeMeta.hintEn;
  const seedHint = dailySeed
    ? de
      ? `Heute für alle dieselbe Berliner Karte (${dailyBadge}).`
      : `Same Berlin map layout for everyone today (${dailyBadge}).`
    : de
      ? "Jeder Durchlauf mischt Nachbarschaft und freie Parzellen neu."
      : "Each new game shuffles outer buildings and open lots.";
  return `
    <div class="title-opt-row">
      <span class="title-section-label">${escapeHtml(de ? "Regeln" : "Challenge")}</span>
      <div class="seg-inline" role="group">${btns}</div>
      <p class="opt-explain-line">${escapeHtml(activeHint)}</p>
    </div>
    <div class="title-opt-row">
      <span class="title-section-label">${escapeHtml(de ? "Kiez-Seed" : "City Layout")}</span>
      <div class="seg-inline" role="group">
        <button type="button" class="seg-inline-btn${!dailySeed ? " is-active" : ""}" data-action="set-daily-seed" data-daily="false" aria-pressed="${!dailySeed}">${escapeHtml(de ? "Zufall" : "Random")}</button>
        <button type="button" class="seg-inline-btn${dailySeed ? " is-active" : ""}" data-action="set-daily-seed" data-daily="true" title="${escapeHtml(seedTip)}" aria-pressed="${dailySeed}">${svgSparkle()}<span>${escapeHtml(de ? `Tages-Berlin · ${dailyBadge}` : `Daily · ${dailyBadge}`)}</span></button>
      </div>
      <p class="opt-explain-line">${escapeHtml(seedHint)}</p>
    </div>`;
}

export function renderTitleQuickRunStripHtml(
  selectedScenario: ScenarioId,
  selectedMutator: RunMutator,
  dailySeed: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const districts: readonly { readonly id: ScenarioId; readonly label: string; readonly tip: string }[] = [
    { id: "kreuz_kiez", label: "Kreuz-Kiez", tip: de ? "Ausgewogen · Ziel 550k €" : "Balanced · €550k target" },
    { id: "mitte_spitze", label: "Mitte-Spitze", tip: de ? "Edel · Boulevards & Parks · 820k €" : "Affluent · boulevards & parks · €820k" },
    { id: "ost_platte", label: "Ost-Platte", tip: de ? "Dicht · Supergrid & Plattenbau · 500k €" : "Dense · supergrid & slabs · €500k" },
  ];
  const districtBtns = districts
    .map((d) => {
      const active = d.id === selectedScenario;
      return `<button type="button" class="title-quick-tab${active ? " is-active" : ""}" data-action="select-scenario" data-scenario="${d.id}" title="${escapeHtml(d.tip)}" aria-pressed="${active}">${escapeHtml(d.label)}</button>`;
    })
    .join("");
  const mutatorBtns = RUN_MUTATOR_ORDER.map((id) => {
    const m = MUTATOR_META[id];
    const active = id === selectedMutator;
    const tip = de ? m.hintDe : m.hintEn;
    return `<button type="button" class="title-quick-tab${active ? " is-active" : ""}" data-action="select-mutator" data-mutator="${id}" title="${escapeHtml(tip)}" aria-pressed="${active}">${m.icon()}<span>${escapeHtml(de ? m.labelDe : m.labelEn)}</span></button>`;
  }).join("");
  const dailyBadge = formatDailyDateBadge(locale);
  const dailyTip = de
    ? `Tages-Berlin (${dailyBadge}): heute für alle derselbe Kiez-Seed`
    : `Daily Berlin (${dailyBadge}): deterministic shared neighborhood seed for today`;
  const dailyNext = dailySeed ? "false" : "true";
  const dailyBtn = `<button type="button" class="title-quick-tab title-daily-tab${dailySeed ? " is-active" : ""}" data-action="set-daily-seed" data-daily="${dailyNext}" title="${escapeHtml(dailyTip)}" aria-pressed="${dailySeed}">${svgSparkle()}<span>${escapeHtml(de ? "Tag" : "Daily")}</span></button>`;
  return `
    <div class="title-quick-strip">
      <div class="title-quick-row" role="group" aria-label="${escapeHtml(de ? "Bezirk" : "District")}">${districtBtns}</div>
      <div class="title-quick-row" role="group" aria-label="${escapeHtml(de ? "Modus" : "Challenge")}">${mutatorBtns}${dailyBtn}</div>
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
  const distName =
    scenario === "mitte_spitze" ? "Mitte" : scenario === "ost_platte" ? "Marzahn" : "Kreuzberg";
  const parts = [distName, de ? m.labelDe : m.labelEn];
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

interface PivotMeta {
  readonly bit: number;
  readonly nameEn: string;
  readonly nameDe: string;
  readonly descEn: string;
  readonly descDe: string;
  readonly upEn: string;
  readonly upDe: string;
  readonly downEn: string;
  readonly downDe: string;
  readonly icon: () => string;
}

const PIVOT_META: Readonly<Record<BoardroomPivotId, PivotMeta>> = {
  jersey_briefkasten: {
    bit: 1,
    nameEn: "Jersey Mailbox GmbH",
    nameDe: "Jersey Briefkasten GmbH",
    descEn: "Routes loans through an offshore shell: halves bank interest and raises your credit cap, but Senate grants draw extra scandal.",
    descDe: "Leitet Kredite über eine Briefkastenfirma: halbiert deine Bankzinsen und hebt das Kreditlimit, macht Senats-Zuschüsse aber skandalöser.",
    upEn: "−50% loan interest · +€40k credit cap",
    upDe: "−50\u00A0% Kreditzinsen · +40k\u00A0€ Limit",
    downEn: "+50% Scandal from Senate grants",
    downDe: "+50\u00A0% Skandal bei Senats-Zuschüssen",
    icon: () => svgBank(),
  },
  esg_greenwashing: {
    bit: 2,
    nameEn: "ESG Greenwashing Fund",
    nameDe: "ESG Greenwashing-Fonds",
    descEn: "Pays a monthly green dividend for every City Park and Garden courtyard you own, but aggressive rents anger tenants faster.",
    descDe: "Zahlt dir monatlich +650\u00A0€ Öko-Dividende für jeden Stadtpark und Garten-Innenhof — dafür sorgen Haifisch-/Ultra-Mieten für mehr Unruhe.",
    upEn: "+€650/mo per Park & Garden courtyard",
    upDe: "+650\u00A0€/Mo pro Park & Garten-Hof",
    downEn: "Shark/Ultra rent adds +3 extra unrest",
    downDe: "Haifisch/Ultra +3 Extra-Unruhe",
    icon: () => svgLeaf(),
  },
  eigenbedarf_kanzlei: {
    bit: 4,
    nameEn: "Eigenbedarf Law Firm",
    nameDe: "Eigenbedarf-Kanzlei",
    descEn: "Puts eviction lawyers on retainer: higher court win odds and cheaper trials, at the cost of permanently capping Tenants' Union approval.",
    descDe: "Räumungsanwälte auf Abruf: höhere Gewinnchance vor Gericht und günstigere Prozesse — dafür bleibt der Mieterverein dauerhaft verärgert.",
    upEn: "+15% Court win odds · −40% legal fees",
    upDe: "+15\u00A0% Gerichtschance · −40\u00A0% Kosten",
    downEn: "Tenants' Union capped at 50%",
    downDe: "Mieterverein dauerhaft max. 50\u00A0%",
    icon: () => svgGavel(false),
  },
  airbnb_schattenflotte: {
    bit: 8,
    nameEn: "Shadow Airbnb Fleet",
    nameDe: "Airbnb-Schattenflotte",
    descEn: "Supercharges short-term tourist rentals (Stage 5+ Airbnb toggle on houses) with +30% extra revenue, while adding monthly scandal.",
    descDe: "Steigert die Einnahmen aller auf ‚Touris‘ gestellten Wohnhäuser (ab Stufe 5) um +30\u00A0% — erzeugt aber jeden Monat Extra-Skandal.",
    upEn: "+30% extra tourist rental income",
    upDe: "+30\u00A0% höhere Touristen-Einnahmen",
    downEn: "+2% extra monthly Scandal per Airbnb",
    downDe: "+2\u00A0% Extra-Skandal/Mo pro Ferienwohnung",
    icon: () => svgSuitcase(),
  },
  kiez_maezen: {
    bit: 16,
    nameEn: "Kiez Benefactor",
    nameDe: "Kiez-Mäzen",
    descEn: "Turns Kiez Locals into loyal cash cows who pay +25% more and never squat, while Tech Expats pay −25% less.",
    descDe: "Macht Kiez-Mieter zu loyalen Stammkunden (+25\u00A0% Miete, besetzen nie) — dafür zahlen Tech-Mieter −25\u00A0% weniger.",
    upEn: "Locals pay +25% rent & never squat",
    upDe: "Kiez-Mieter zahlen +25\u00A0% & besetzen nie",
    downEn: "Tech tenants pay −25% rent",
    downDe: "Tech-Mieter zahlen −25\u00A0% Miete",
    icon: () => svgHouseMini(),
  },
  beton_syndikat: {
    bit: 32,
    nameEn: "Concrete Syndicate",
    nameDe: "Beton-Syndikat",
    descEn: "Bulk-builder discount cuts Superblock merge and luxury renovation costs by −30%, in exchange for higher quarterly property tax.",
    descDe: "Großbau-Rabatt spart −30\u00A0% bei jeder Block-Fusion und Luxus-Sanierung — dafür steigt deine vierteljährliche Grundsteuer um +20\u00A0%.",
    upEn: "−30% Merge & Renovate costs",
    upDe: "−30\u00A0% Fusions- & Sanierungskosten",
    downEn: "+20% steeper quarterly property tax",
    downDe: "+20\u00A0% höhere Grundsteuer pro Quartal",
    icon: () => svgCrane(),
  },
};

function pivotLiveHint(id: BoardroomPivotId, snap: HudSnapshot, locale: Locale): string {
  const de = locale === "de";
  switch (id) {
    case "jersey_briefkasten":
      return de
        ? `Aktuell: ${formatCompactEur(snap.loan_balance_eur, locale)} Kredit · ${snap.loan_apr_pct}\u00A0% Zins`
        : `Now: ${formatCompactEur(snap.loan_balance_eur, locale)} loan · ${snap.loan_apr_pct}% APR`;
    case "esg_greenwashing":
      return de
        ? `Aktiv für jeden eigenen Stadtpark & Garten-Großblock`
        : `Pays out on every City Park & Garden superblock you own`;
    case "eigenbedarf_kanzlei":
      return de
        ? `Aktuell: ${snap.squatted_count} besetzte Häuser`
        : `Now: ${snap.squatted_count} squatted houses`;
    case "airbnb_schattenflotte":
      return de
        ? `Gilt für Häuser mit ‚Touris‘-Schalter im Inspektor`
        : `Applies to houses with the Airbnb toggle enabled`;
    case "kiez_maezen":
      return de
        ? `Aktuell: ${snap.player_building_count} Häuser · Ø ${Math.round(snap.avg_rent_eur_sqm)}\u00A0€/m²`
        : `Now: ${snap.player_building_count} buildings · avg €${Math.round(snap.avg_rent_eur_sqm)}/m²`;
    case "beton_syndikat":
      return de
        ? `Aktuell: ${snap.superblock_count} Großblöcke im Portfolio`
        : `Now: ${snap.superblock_count} superblocks in portfolio`;
  }
}

export function renderBoardroomPivotModalHtml(
  pending: readonly (BoardroomPivotId | null)[],
  snap: HudSnapshot,
  locale: Locale,
): string {
  const de = locale === "de";
  const choices = pending
    .filter((p): p is BoardroomPivotId => p !== null)
    .map((id) => {
      const m = PIVOT_META[id];
      const liveHint = pivotLiveHint(id, snap, locale);
      return `
        <button type="button" class="court-choice" data-action="select-pivot" data-pivot="${id}">
          <div class="court-choice-head">
            <div class="court-choice-title-wrap">
              <span class="court-role-chip is-legal">${m.icon()}</span>
              <span class="court-choice-title">${escapeHtml(de ? m.nameDe : m.nameEn)}</span>
            </div>
            <span class="pivot-context tabular">${escapeHtml(liveHint)}</span>
          </div>
          <p class="pivot-desc">${escapeHtml(de ? m.descDe : m.descEn)}</p>
          <div class="court-choice-meta">
            <span class="meta-good">${escapeHtml(de ? `Vorteil: ${m.upDe}` : `Upside: ${m.upEn}`)}</span>
            <span class="meta-danger">${escapeHtml(de ? `Risiko: ${m.downDe}` : `Trade-off: ${m.downEn}`)}</span>
          </div>
        </button>`;
    })
    .join("");
  return `
    <div class="modal-sheet modal-court ui-interactive">
      <div class="modal-header">
        <div class="modal-title-line">
          <h2 class="modal-title">${svgCrown()} ${escapeHtml(de ? `Jahres-Strategie · Jahr ${snap.year}` : `Boardroom Pivot · Year ${snap.year}`)}</h2>
        </div>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(de ? "Schließen" : "Close")}">${svgClose()}</button>
      </div>
      <div class="modal-body">
        <p class="court-stakes">${escapeHtml(de ? "Wähle 1 dauerhafte Firmen-Strategie. Sie bleibt ab sofort bis Spielende aktiv (jedes Jahr kommt eine weitere dazu):" : "Pick 1 permanent company strategy. It stays active for the rest of this run (a new draft arrives each year):")}</p>
        <div class="court-list">${choices}</div>
      </div>
    </div>`;
}

export function renderTopBarPivotChipHtml(snap: HudSnapshot, locale: Locale): string {
  const hasPending = (snap.reserve?.pending_pivots ?? []).some((p) => p !== null);
  if (!hasPending) return "";
  const de = locale === "de";
  const lbl = de ? "Strategie!" : "Pivot!";
  const tip = de ? "Jahres-Geschäftsmodell wählen" : "Pick your annual Boardroom Pivot";
  return `<span class="top-sep" aria-hidden="true"></span><button type="button" class="metric-pill top-pivot-btn" data-action="open-pivot" title="${escapeHtml(tip)}" aria-label="${escapeHtml(tip)}"><span class="metric-ico">${svgCrown()}</span><strong>${escapeHtml(lbl)}</strong></button>`;
}

export function renderTopBarAuctionChipHtml(snap: HudSnapshot, locale: Locale): string {
  if (snap.active_auction === null) return "";
  const de = locale === "de";
  const lbl = de ? "Auktion!" : "Auction!";
  const tip = de ? "Zwangsversteigerung öffnen" : "Reopen foreclosure auction";
  return `<span class="top-sep" aria-hidden="true"></span><button type="button" class="metric-pill top-pivot-btn" data-action="open-auction" title="${escapeHtml(tip)}" aria-label="${escapeHtml(tip)}"><span class="metric-ico">${svgGavel(true)}</span><strong>${escapeHtml(lbl)}</strong></button>`;
}

export function lagePerksList(flags: number, locale: Locale): readonly string[] {
  const de = locale === "de";
  const perks: string[] = [];
  if ((flags & (1 << 0)) !== 0) perks.push(de ? "Spree-Ufer" : "Riverfront");
  if ((flags & ((1 << 1) | (1 << 2))) !== 0) perks.push("Park");
  if ((flags & (1 << 3)) !== 0) perks.push("U-Bahn");
  if ((flags & (1 << 5)) !== 0) perks.push("Späti");
  if ((flags & (1 << 6)) !== 0) perks.push("Club");
  if ((flags & (1 << 4)) !== 0) perks.push(de ? "⚠ Heizwerk-Smog" : "⚠ Smog");
  return perks;
}

export function renderLageBadgeHtml(
  lage: LocationTier | undefined,
  flags: number | undefined,
  locale: Locale,
): string {
  const tier: LocationTier = lage ?? "medium";
  const de = locale === "de";
  const label =
    tier === "prime"
      ? de ? "Top-Lage" : "Top Location"
      : tier === "good"
        ? de ? "Gute Lage" : "Good Location"
        : tier === "simple"
          ? de ? "Einfache Lage" : "Basic Location"
          : de ? "Mittlere Lage" : "Mid Location";
  const perks = lagePerksList(flags ?? 0, locale);
  const tip =
    perks.length > 0
      ? `${label} · ${perks.join(" · ")}`
      : de
        ? `${label} (Mietspiegel-Wohnlage)`
        : `${label} (Berlin neighborhood tier)`;
  return `<span class="lage-pill is-${tier}" title="${escapeHtml(tip)}">${escapeHtml(label)}</span>`;
}

export function renderActivePivotsCompactRowsHtml(mask: number, locale: Locale): string {
  const active = (Object.keys(PIVOT_META) as BoardroomPivotId[]).filter(
    (id) => (mask & PIVOT_META[id].bit) !== 0,
  );
  if (active.length === 0) return "";
  const de = locale === "de";
  const rows = active
    .map((id) => {
      const m = PIVOT_META[id];
      return `
        <div class="pivot-active-row">
          <div class="pivot-active-name">${m.icon()}<strong>${escapeHtml(de ? m.nameDe : m.nameEn)}</strong></div>
          <div class="pivot-active-effects">
            <span class="meta-good">${escapeHtml(de ? m.upDe : m.upEn)}</span>
            <span class="meta-danger">${escapeHtml(de ? m.downDe : m.downEn)}</span>
          </div>
        </div>`;
    })
    .join("");
  return `<div class="pivot-active-list">${rows}</div>`;
}

export function renderActivePivotsStripHtml(
  mask: number,
  pending: readonly (BoardroomPivotId | null)[],
  locale: Locale,
): string {
  const hasPending = pending.some((p) => p !== null);
  if (mask === 0 && !hasPending) return "";
  const de = locale === "de";
  const rows = renderActivePivotsCompactRowsHtml(mask, locale);
  const pickBtn = hasPending
    ? `<button type="button" class="btn-primary btn-policy" data-action="open-pivot">${escapeHtml(de ? "Strategie wählen" : "Pick Pivot")}</button>`
    : "";
  return `<div class="empire-card"><div class="empire-card-head"><strong>${escapeHtml(de ? "Aktive Jahres-Strategien" : "Active Annual Strategies")}</strong>${pickBtn}</div>${rows}</div>`;
}

export function renderSandboxToolsGroupHtml(activeSandbox: boolean, locale: Locale): string {
  if (!activeSandbox) return "";
  const de = locale === "de";
  const btns: readonly { readonly id: string; readonly en: string; readonly de: string }[] = [
    { id: "add_cash", en: "+€100k", de: "+100k €" },
    { id: "calm_city", en: "Calm City", de: "Kiez beruhigen" },
    { id: "cycle_market", en: "Next Market", de: "Nächster Markt" },
    { id: "unlock_masterplan", en: "Unlock Map", de: "Karte öffnen" },
    { id: "trigger_chaos", en: "Random Event", de: "Zufalls-Event" },
  ];
  return `
    <div class="settings-group">
      <div class="settings-group-title">${svgSparkle()}<span>${escapeHtml(de ? "Sandbox-Werkzeuge" : "Sandbox Playground")}</span></div>
      <div class="settings-actions">
        ${btns.map((b) => `<button type="button" class="btn-secondary" data-action="sandbox-tool" data-tool-action="${b.id}">${escapeHtml(de ? b.de : b.en)}</button>`).join("")}
      </div>
    </div>`;
}
