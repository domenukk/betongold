import {
  renderActivePivotsStripHtml,
  renderBoroughExpandDecreeRowHtml,
  renderMutatorAndSeedHtml,
  renderNewspaperExpandBtnHtml,
  renderSandboxToolsGroupHtml,
  renderTitleModeSummary,
} from "./empire_ui.js";
import { policyVisualMeta, renderScenarioPickerHtml, scenarioDisplayName } from "./hud_depth.js";
import {
  renderBankCreditCardHtml,
  renderDemandCardHtml,
  renderMarketCycleStripHtml,
  renderSingleSparklineHtml,
} from "./hud_panels_v2.js";
import {
  escapeHtml,
  formatCompactEur,
  formatEur,
  formatPct,
  formatRent,
  getCopy,
  lookupHeadline,
  lookupPolicy,
} from "./i18n.js";
import { getSatire, renderPortraitHtml } from "./i18n_v2.js";
import { ICONS } from "./icons.js";
import {
  svgClose,
  svgCoin,
  svgCrown,
  svgFaceFair,
  svgFaceGreedy,
  svgFaceShark,
  svgFaceUltra,
  svgFlame,
  svgMegaphone,
  svgMergeAnim,
  svgSenate,
  svgSoundOn,
  svgSparkle,
  svgWaterDrop,
  svgWrench,
} from "./icons_v2.js";
import {
  svgBookGuide,
  svgCamera,
  svgExport,
  svgFullscreen,
  svgGlobe,
  svgImport,
  svgLoad,
  svgMouseScroll,
  svgSave,
  svgSun,
  svgTrophy,
} from "./icons_v3.js";
import {
  defaultPersona,
  normalizePersona,
  renderPersonaSvg,
  renderTitlePersonaStudioHtml,
  renderTitleSavedGamesHtml,
} from "./personas.js";
import { renderFontSizeRowHtml, type FontSizePref } from "./ui_prefs.js";
import {
  ARCHETYPE_ORDER,
  DIFFICULTY_ORDER,
  HEATMAP_ORDER,
  MOOD_ORDER,
  type AdvisorId,
  type Archetype,
  type AudioVolumes,
  type CameraMode,
  type Difficulty,
  type FactionId,
  type HeatmapMode,
  type HudSnapshot,
  type LightingMood,
  type Locale,
  type PlayerPersona,
  type RunMutator,
  type SaveSlotMeta,
  type ScenarioId,
  type SenateTabId,
} from "./types.js";

export interface MenuRenderState {
  readonly locale: Locale;
  readonly stage: number;
  readonly mood: LightingMood;
  readonly camera: CameraMode;
  readonly heatmap: HeatmapMode;
  readonly volumes: AudioVolumes;
  readonly persistentStorage: boolean;
  readonly statusMessage: string;
  readonly newGameOpen: boolean;
  readonly selectedArchetype: Archetype;
  readonly selectedDifficulty: Difficulty;
  readonly selectedScenario: ScenarioId;
  readonly selectedMutator?: RunMutator;
  readonly dailySeed?: boolean;
  readonly sandbox: boolean;
  readonly isFullscreen: boolean;
  readonly edgeScrollEnabled: boolean;
  readonly isTouchDevice: boolean;
  readonly saveSlots: readonly (SaveSlotMeta | null)[];
  readonly activeSlot?: 1 | 2 | 3 | null;
  readonly trophyCount?: number;
  readonly fontSize?: FontSizePref;
  readonly activeSandbox?: boolean;
}

export interface TitleStudioState {
  readonly persona: PlayerPersona;
  readonly personaEditorOpen: boolean;
  readonly saveSlots: readonly (SaveSlotMeta | null)[];
  readonly activeSlot: 1 | 2 | 3 | null;
  readonly titleSavesOpen: boolean;
  readonly selectedMutator?: RunMutator;
  readonly dailySeed?: boolean;
  readonly fontSize?: FontSizePref;
}

interface TitlePersonaMeta {
  readonly shortEn: string;
  readonly shortDe: string;
  readonly perkEn: string;
  readonly perkDe: string;
  readonly icon: () => string;
}

const TITLE_PERSONAS: Readonly<Record<Archetype, TitlePersonaMeta>> = {
  rent_shark: {
    shortEn: "Rent Shark",
    shortDe: "Miethai",
    perkEn: "+20% rent hikes · −20% renos · +20% unrest",
    perkDe: "+20 % Mieterhöhung · −20 % Sanierung · +20 % Unruhe",
    icon: () => svgFaceUltra(),
  },
  subsidy_baron: {
    shortEn: "Grant Baron",
    shortDe: "Subv.-Baron",
    perkEn: "+40% Senate grants · −25% decrees · €3.5k lobbying",
    perkDe: "+40 % Zuschüsse · −25 % Dekrete · 3,5k € Lobby",
    icon: () => svgSenate(),
  },
  hipster_flipper: {
    shortEn: "Gentrifier",
    shortDe: "Gentrifizierer",
    perkEn: "+35% Späti & Matcha hype · sells mold as patina",
    perkDe: "+35 % Späti- & Matcha-Hype · Schimmel als Patina",
    icon: () => ICONS.matcha_bistro(),
  },
  honest_coop: {
    shortEn: "Honest Co-op",
    shortDe: "Genosse",
    perkEn: "−50% unrest · fair rents only · brutal co-op upkeep (Hard Mode)",
    perkDe: "−50 % Unruhe · faire Mieten · harter Genossenschafts-Unterhalt (Schwer)",
    icon: () => svgFaceFair(),
  },
};

export function renderTitleHtml(
  locale: Locale,
  selectedArchetype: Archetype,
  selectedDifficulty: Difficulty,
  selectedScenario: ScenarioId,
  sandbox: boolean,
  optionsOpen: boolean,
  hasSave: boolean,
  autosaveMeta: SaveSlotMeta | null = null,
  trophyCount = 0,
  studio?: TitleStudioState,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const de = locale === "de";
  const trophyAria = `${de ? "Erfolge" : "Achievements"}: ${trophyCount}/16`;
  const persona = studio?.persona ?? defaultPersona();
  const personaEditorOpen = studio?.personaEditorOpen === true;
  const saveSlots = studio?.saveSlots ?? [null, null, null];
  const activeSlot = studio?.activeSlot ?? null;
  const titleSavesOpen = studio?.titleSavesOpen === true;

  const personaChips = ARCHETYPE_ORDER.map((id) => {
    const p = TITLE_PERSONAS[id];
    const active = id === selectedArchetype;
    const shortName = de ? p.shortDe : p.shortEn;
    return `<button type="button" class="title-persona-chip${active ? " is-selected" : ""}" role="radio" aria-checked="${active}" data-action="select-archetype" data-archetype="${id}" title="${escapeHtml(de ? p.perkDe : p.perkEn)}">
      <span class="title-persona-ico">${p.icon()}</span>
      <span class="title-persona-name">${escapeHtml(shortName)}</span>
    </button>`;
  }).join("");
  const activePersona = TITLE_PERSONAS[selectedArchetype];
  const personaHeading = de ? "Spielstil & Bonus" : "Playstyle & Perk";
  const personaPerk = de ? activePersona.perkDe : activePersona.perkEn;

  const optionsDrawer = optionsOpen
    ? (() => {
        const diffs = DIFFICULTY_ORDER.map((d) => {
          const info = sat.difficulties[d];
          const active = d === selectedDifficulty;
          return `<button type="button" class="seg-inline-btn${active ? " is-active" : ""}" data-action="select-difficulty" data-difficulty="${d}" title="${escapeHtml(info.hint)}" aria-pressed="${active}">${escapeHtml(info.label)}</button>`;
        }).join("");

        const activeDiffHint = sat.difficulties[selectedDifficulty].hint;
        return `
          <div class="title-options-drawer">
            ${renderScenarioPickerHtml(selectedScenario, locale, false)}
            ${renderMutatorAndSeedHtml(studio?.selectedMutator ?? "none", studio?.dailySeed === true, locale)}
            <div class="title-opt-row">
              <span class="title-section-label">${escapeHtml(sat.ui.difficulty)}</span>
              <div class="seg-inline" role="group">${diffs}</div>
              <p class="opt-explain-line">${escapeHtml(activeDiffHint)}</p>
            </div>
            ${renderTitlePersonaStudioHtml(persona, personaEditorOpen, locale)}
            ${renderFontSizeRowHtml(studio?.fontSize ?? "md", locale)}
            <button type="button" class="sandbox-toggle${sandbox ? " is-on" : ""}" data-action="toggle-sandbox" aria-pressed="${sandbox}">
              <span class="sandbox-box" aria-hidden="true">${sandbox ? "✓" : ""}</span>
              <span>${escapeHtml(sat.ui.sandbox)}</span>
            </button>
          </div>`;
      })()
    : "";

  return `
    <div class="title-panel ui-interactive${optionsOpen ? " is-expanded" : ""}">
      <div class="title-top-row">
        <button type="button" class="title-trophy-btn tabular" data-action="open-trophies" aria-label="${escapeHtml(trophyAria)}" title="${escapeHtml(trophyAria)}">${svgTrophy()}<span>${trophyCount}/16</span></button>
        <div class="lang-switch" role="group" aria-label="Language">
          <button type="button" class="lang-btn${locale === "en" ? " is-active" : ""}" data-action="set-locale" data-locale="en" aria-pressed="${locale === "en"}">EN</button>
          <button type="button" class="lang-btn${locale === "de" ? " is-active" : ""}" data-action="set-locale" data-locale="de" aria-pressed="${locale === "de"}">DE</button>
        </div>
      </div>

      <div class="title-hero">
        ${renderPersonaSvg(persona, "lg")}
        <div>
          <h1 class="title-masthead">BETONGOLD</h1>
          <p class="title-tagline">${escapeHtml(c.tagline)}</p>
          <div class="title-loop-strip" aria-hidden="true">
            <span class="title-loop-chip">${svgCoin()}<span>${escapeHtml(de ? "Miete" : "Rent")}</span></span>
            <span class="intro-op">→</span>
            <span class="title-loop-chip">${svgMergeAnim()}<span>${escapeHtml(de ? "Fusion" : "Merge")}</span></span>
            <span class="intro-op">→</span>
            <span class="title-loop-chip is-gold">${svgCrown()}<span>${escapeHtml(de ? "Sieg" : "Win")}</span></span>
          </div>
        </div>
      </div>

      <div class="title-persona-box">
        <div class="title-persona-kicker">${escapeHtml(personaHeading)}</div>
        <div class="title-persona-strip" role="radiogroup" aria-label="${escapeHtml(personaHeading)}">${personaChips}</div>
        <p class="title-persona-perk">${escapeHtml(personaPerk)}</p>
      </div>

      <div class="title-actions">
        <button type="button" class="btn-primary btn-play-hero" data-action="start-game">${escapeHtml(c.play)}</button>
        ${
          hasSave
            ? (() => {
                const detail =
                  autosaveMeta !== null
                    ? ` · ${autosaveMeta.houses} ${
                        locale === "de"
                          ? autosaveMeta.houses === 1
                            ? "Haus"
                            : "Häuser"
                          : autosaveMeta.houses === 1
                            ? "House"
                            : "Houses"
                      } · ${formatCompactEur(autosaveMeta.cashEur, locale)}`
                    : "";
                return `<button type="button" class="btn-secondary btn-continue-hero tabular" data-action="continue-game">${escapeHtml(c.continueRun + detail)}</button>`;
              })()
            : ""
        }
      </div>

      ${renderTitleSavedGamesHtml(hasSave, autosaveMeta, saveSlots, activeSlot, titleSavesOpen, locale)}

      <div class="title-options-bar">
        <button type="button" class="btn-options-link" data-action="toggle-title-options" aria-expanded="${optionsOpen}">
          ${escapeHtml(de ? "Spiel anpassen" : "Customize Run")} · ${escapeHtml(renderTitleModeSummary(selectedScenario, studio?.selectedMutator ?? "none", studio?.dailySeed === true, locale))} ${optionsOpen ? "▴" : "▾"}
        </button>
      </div>

      ${optionsDrawer}
    </div>`;
}

// Synced 1:1 with `crates/bg_kernel/src/politics/mod.rs`.
interface GrantUnlockRule {
  readonly unlockMonth: number;
  readonly minSenate: number;
  readonly requiresCreative?: boolean;
}

const GRANT_UNLOCKS: Readonly<Record<string, GrantUnlockRule>> = {
  klima_fassade: { unlockMonth: 1, minSenate: 40 },
  sozial_alibi: { unlockMonth: 1, minSenate: 44 },
  digital_fax_hub: { unlockMonth: 4, minSenate: 48 },
  kultur_schirm: { unlockMonth: 4, minSenate: 46, requiresCreative: true },
  denkmal_trick: { unlockMonth: 7, minSenate: 52 },
  biodiversitaet_fledermaus: { unlockMonth: 7, minSenate: 48 },
  eu_quartier_topf: { unlockMonth: 10, minSenate: 56 },
  fernwaerme_mogelpackung: { unlockMonth: 10, minSenate: 50 },
};

const DECREE_UNLOCK_MONTHS: Readonly<Record<string, number>> = {
  moeblierungs_trick: 1,
  indexmiete_auto: 4,
  spaeti_steuer: 4,
  buerokratie_turbo: 4,
  propaganda_litfass: 4,
  eigenbedarf_express: 7,
  mietspiegel_frisieren: 7,
  polizei_sondergala: 7,
  offshore_holding: 10,
  denkmalschutz_ex: 10,
};

function grantLockedLabel(id: string, snap: HudSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const rule = GRANT_UNLOCKS[id];
  if (rule === undefined) return c.senate.unavailable;
  const totalMonths = Math.max(1, (snap.year - 1) * 12 + snap.month);
  if (totalMonths < rule.unlockMonth) return sat.ui.monthUnlock(rule.unlockMonth);
  const senatePct = snap.factions.find((f) => f.id === "senate")?.approval_pct ?? 100;
  if (senatePct + 0.01 < rule.minSenate) return sat.ui.senateUnlock(rule.minSenate);
  if (rule.requiresCreative === true) return sat.ui.needsCreative;
  return c.senate.unavailable;
}

function decreeLockedLabel(id: string, snap: HudSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const unlockMonth = DECREE_UNLOCK_MONTHS[id];
  const totalMonths = Math.max(1, (snap.year - 1) * 12 + snap.month);
  if (unlockMonth !== undefined && totalMonths < unlockMonth) {
    return sat.ui.monthUnlock(unlockMonth);
  }
  return c.locked;
}

interface CabinetFactionMeta {
  readonly portrait: AdvisorId;
  readonly schemeEn: string;
  readonly schemeDe: string;
  readonly tagHtmlEn: string;
  readonly tagHtmlDe: string;
  readonly tipEn: string;
  readonly tipDe: string;
  readonly quipsEn: readonly [string, string, string];
  readonly quipsDe: readonly [string, string, string];
}

const CABINET_FACTION_META: Readonly<Record<FactionId, CabinetFactionMeta>> = {
  tenants: {
    portrait: "baerbel",
    schemeEn: "Coffee PR",
    schemeDe: "Kaffeeklatsch",
    tagHtmlEn: `${svgMegaphone(false)}−5% · ${ICONS.faction_investors()}−3%`,
    tagHtmlDe: `${svgMegaphone(false)}−5% · ${ICONS.faction_investors()}−3%`,
    tipEn: "Kiez-Kaffeeklatsch: +12% Tenants, −5% Vote, +4% occupancy on weakest house, −3% Investors, +2% Scandal",
    tipDe: "Kiez-Kaffeeklatsch: +12 % Mieter, −5 % Votum, +4 % Belegung im schwächsten Haus, −3 % Investoren, +2 % Skandal",
    quipsEn: [
      "“Printing 10,000 expropriation flyers!”",
      "“We're watching the heating meter.”",
      "“Almost fair… don't spoil it.”",
    ],
    quipsDe: [
      "„Wir drucken 10.000 Enteignungs-Flyer!“",
      "„Wir beobachten die Heizkosten.“",
      "„Fast fair… verspiel es nicht.“",
    ],
  },
  senate: {
    portrait: "faxmann",
    schemeEn: "Donate",
    schemeDe: "Spende",
    tagHtmlEn: `−2m CD · ${ICONS.faction_creatives()}−2%`,
    tagHtmlDe: `−2m Sperre · ${ICONS.faction_creatives()}−2%`,
    tipEn: "Backroom Donation: +14% Senate, trims 2 mo off longest grant cooldown, −2% Creatives, +6% Scandal",
    tipDe: "Hinterzimmer-Spende: +14 % Senat, verkürzt längste Förder-Sperre um 2 Mo, −2 % Kreative, +6 % Skandal",
    quipsEn: [
      "“Your permit is lost in fax queue B.”",
      "“Form 47-B awaits a tasteful nudge.”",
      "“Stamped before the ink dried!”",
    ],
    quipsDe: [
      "„Ihr Antrag steckt im Fax-Stau B.“",
      "„Formular 47-B wartet auf Schwung.“",
      "„Abgestempelt vor Fristbeginn!“",
    ],
  },
  investors: {
    portrait: "hebel",
    schemeEn: "Pitch",
    schemeDe: "Pitch",
    tagHtmlEn: `${svgCoin()}+Rebate · ${ICONS.faction_tenants()}−5%`,
    tagHtmlDe: `${svgCoin()}+Bonus · ${ICONS.faction_tenants()}−5%`,
    tipEn: "Champagne Pitch: +12% Investors, +4 Hype, refunds 1 mo interest (or +€1.5k rebate), −5% Tenants",
    tipDe: "Champagner-Pitch: +12 % Investoren, +4 Hype, erstattet 1 Mo Zinsen (oder +1,5k €), −5 % Mieter",
    quipsEn: [
      "“My yacht is embarrassed by this yield.”",
      "“Pivot to micro-lofts by Q3, darling.”",
      "“Champagne! Double the Kaltmiete!”",
    ],
    quipsDe: [
      "„Meine Yacht schämt sich für die Rendite.“",
      "„Bis Q3 auf Mikro-Lofts umschwenken.“",
      "„Champagner! Kaltmiete verdoppeln!“",
    ],
  },
  creatives: {
    portrait: "matti",
    schemeEn: "Rave",
    schemeDe: "Loft-Rave",
    tagHtmlEn: `${svgSparkle()}+6 · ${ICONS.faction_senate()}−2%`,
    tagHtmlDe: `${svgSparkle()}+6 · ${ICONS.faction_senate()}−2%`,
    tipEn: "Secret Loft Rave: +14% Creatives, +6 Hype, +5% condition on a venue/block, +3% Vote, −2% Senate",
    tipDe: "Geheimer Loft-Rave: +14 % Kreative, +6 Hype, +5 % Zustand auf einem Haus, +3 % Votum, −2 % Senat",
    quipsEn: [
      "“Zero vibe. Pure investor drywall.”",
      "“More concrete, fewer oat-milk chains.”",
      "“Iconic raw patina. Very Klangwerk.”",
    ],
    quipsDe: [
      "„Null Vibe. Purer Investor-Rigips.“",
      "„Mehr Beton, weniger Hafermilch-Ketten.“",
      "„Ikonische Patina. Sehr clubtauglich.“",
    ],
  },
};

export function renderSenateModalHtml(
  snap: HudSnapshot,
  tab: SenateTabId,
  locale: Locale,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const de = locale === "de";
  const stage = snap.unlock_stage || 1;
  const tabs: readonly { readonly id: SenateTabId; readonly label: string }[] = [
    { id: "grants", label: sat.ui.tabGrants },
    { id: "decrees", label: sat.ui.tabDecrees },
    { id: "empire", label: sat.ui.tabEmpire },
  ];

  const tabBar = tabs
    .map(
      (t) =>
        `<button type="button" class="tab-btn${t.id === tab ? " is-active" : ""}" role="tab" aria-selected="${t.id === tab}" data-action="senate-tab" data-tab="${t.id}">${escapeHtml(t.label)}</button>`,
    )
    .join("");

  let body = "";
  if (tab === "grants") {
    const items = snap.subsidies
      .map((s) => {
        const info = sat.extraSubsidies[s.id] ?? lookupPolicy(c.subsidies, s.id);
        let btnLabel = c.senate.claim;
        let disabled = false;
        if (!s.unlocked) {
          btnLabel = grantLockedLabel(s.id, snap, locale);
          disabled = true;
        } else if (s.cooldown_months > 0) {
          btnLabel = c.senate.cooldown(s.cooldown_months);
          disabled = true;
        } else if (!s.available) {
          btnLabel = grantLockedLabel(s.id, snap, locale);
          disabled = true;
        }
        const vis = policyVisualMeta(s.id, locale);
        const scandalSign = s.scandal_delta > 0 ? "+" : "";
        const scandalTone = s.scandal_delta > 0 ? " is-danger" : s.scandal_delta < 0 ? " is-good" : "";
        const badgeChip =
          vis.badge !== undefined
            ? `<span class="chip-num chip-ico ${vis.badge.tone}">${vis.badge.icon}<span>${escapeHtml(vis.badge.label)}</span></span>`
            : "";
        return `
          <div class="policy-row${disabled ? " is-dim" : ""}">
            <span class="policy-ico-badge" aria-hidden="true">${vis.icon}</span>
            <div class="policy-info">
              <div class="policy-title">${escapeHtml(info.name)}</div>
              <div class="policy-flavor">${escapeHtml(vis.punchline)}</div>
              <div class="policy-chips tabular">
                <span class="policy-stat is-good">${svgCoin()}<span>+${escapeHtml(formatCompactEur(s.payout_eur, locale))}</span></span>
                ${s.scandal_delta !== 0 ? `<span class="policy-stat${scandalTone}" title="${escapeHtml(c.senate.scandal(s.scandal_delta))}">${svgFlame()}<span>${scandalSign}${Math.round(s.scandal_delta)}%</span></span>` : ""}
                ${badgeChip}
              </div>
            </div>
            <button type="button" class="btn-primary btn-policy" data-action="claim-subsidy" data-id="${escapeHtml(s.id)}" ${disabled ? "disabled" : ""}>${escapeHtml(btnLabel)}</button>
          </div>`;
      })
      .join("");
    body = `<div class="policy-list">${items}</div>`;
  } else if (tab === "decrees") {
    const reserveCard = renderLandmarkReserveRowHtml(snap, locale);
    const items = snap.decrees
      .map((d) => {
        const info = sat.extraDecrees[d.id] ?? lookupPolicy(c.decrees, d.id);
        const disabled = !d.unlocked || (!d.active && snap.cash_eur < d.cost_eur);
        const btnLabel = !d.unlocked
          ? decreeLockedLabel(d.id, snap, locale)
          : d.active
            ? c.senate.repeal
            : c.senate.enact;
        const costText = d.cost_eur > 0 ? formatCompactEur(d.cost_eur, locale) : c.senate.free;
        const monthlyText =
          d.monthly_cost_eur > 0
            ? `${formatCompactEur(d.monthly_cost_eur, locale)}${c.senate.monthly}`
            : "";
        const vis = policyVisualMeta(d.id, locale);
        const badgeChip =
          vis.badge !== undefined
            ? `<span class="chip-num chip-ico ${vis.badge.tone}">${vis.badge.icon}<span>${escapeHtml(vis.badge.label)}</span></span>`
            : "";
        return `
          <div class="policy-row${d.active ? " is-active-row" : ""}${!d.unlocked ? " is-dim" : ""}">
            <span class="policy-ico-badge" aria-hidden="true">${vis.icon}</span>
            <div class="policy-info">
              <div class="policy-title">${escapeHtml(info.name)}</div>
              <div class="policy-flavor">${escapeHtml(vis.punchline)}</div>
              <div class="policy-chips tabular">
                <span class="policy-stat">${svgCoin()}<span>${escapeHtml(costText)}</span></span>
                ${monthlyText.length > 0 ? `<span class="policy-stat is-muted">${escapeHtml(monthlyText)}</span>` : ""}
                ${badgeChip}
                ${d.active ? `<span class="chip-num is-gold">${escapeHtml(c.senate.active)}</span>` : ""}
              </div>
            </div>
            <button type="button" class="${d.active ? "btn-secondary" : "btn-primary"} btn-policy" data-action="toggle-decree" data-id="${escapeHtml(d.id)}" ${disabled ? "disabled" : ""}>${escapeHtml(btnLabel)}</button>
          </div>`;
      })
      .join("");
    body = `<div class="policy-list">${reserveCard}${items}</div>`;
  } else {
    // Cabinet tab: Upkeep stance, active demand, 4 Tropico Faction Cards with gouache portraits + 1-click lobbying, Rival, Zürich Vault, sparkline
    const avg = Math.round((snap.budget_heating + snap.budget_transit + snap.budget_waste) / 3);
    const activePct: 50 | 85 | 115 = avg <= 67 ? 50 : avg <= 100 ? 85 : 115;
    const fixedDecrees = snap.decrees.reduce((sum, d) => sum + (d.active ? d.monthly_cost_eur : 0), 0);
    const fixedDebt = Math.max(
      0,
      Math.round(snap.monthly_debt_service_eur ?? snap.monthly_interest_eur),
    );
    const fixedCosts = fixedDecrees + fixedDebt;
    const varUpkeep = Math.max(0, snap.monthly_upkeep_eur - fixedCosts);
    const baseVar = varUpkeep > 0 ? varUpkeep / Math.max(0.4, avg / 100) : 0;
    const stances = [
      {
        pct: 50 as const,
        label: sat.ui.upkeepLow,
        effect: de ? "Rohrbruch-Risiko" : "Risk bursts",
        tone: "is-low",
        icon: svgWaterDrop(),
        tip: c.senate.maintLow,
      },
      {
        pct: 85 as const,
        label: sat.ui.upkeepMid,
        effect: de ? "Ausgewogen" : "Balanced",
        tone: "is-mid",
        icon: svgWrench(),
        tip: c.senate.maintNorm,
      },
      {
        pct: 115 as const,
        label: sat.ui.upkeepHigh,
        effect: de ? "Ruhig +10%" : "Calm +10%",
        tone: "is-high",
        icon: svgSparkle(),
        tip: c.senate.maintHigh,
      },
    ];

    const upkeepBlock = `
      <div class="empire-card">
        <div class="empire-card-head">
          <strong>${escapeHtml(sat.ui.upkeepTitle)}</strong>
          <strong class="tabular empire-cost">${escapeHtml(formatEur(snap.monthly_upkeep_eur, locale))}${escapeHtml(c.senate.monthly)}</strong>
        </div>
        <div class="stance-seg" role="group" aria-label="${escapeHtml(sat.ui.upkeepTitle)}">
          ${stances
            .map((st) => {
              const selected = st.pct === activePct;
              const estCost = selected
                ? snap.monthly_upkeep_eur
                : fixedCosts + Math.round(baseVar * (st.pct / 100));
              const sub = `${formatEur(estCost, locale)}${c.senate.monthly}`;
              return `<button type="button" class="stance-btn ${st.tone}${selected ? " is-active" : ""}" data-action="set-all-upkeep" data-pct="${st.pct}" title="${escapeHtml(st.tip)}" aria-pressed="${selected}"><span class="stance-btn-top">${st.icon}<span>${escapeHtml(st.label)} ${st.pct}%</span></span><small class="tabular">${escapeHtml(sub)}</small><span class="stance-effect-tag">${escapeHtml(st.effect)}</span></button>`;
            })
            .join("")}
        </div>
      </div>`;

    const demandHtml =
      snap.active_demand !== null ? renderDemandCardHtml(snap.active_demand, locale) : "";

    const cabinetCards = snap.factions
      .map((f) => {
        const info = c.factions[f.id];
        const meta = CABINET_FACTION_META[f.id];
        const pct = Math.max(0, Math.min(100, f.approval_pct));
        const tone = pct < 30 ? "is-danger" : pct < 55 ? "is-warn" : "is-good";
        const face = pct >= 55 ? svgFaceFair() : pct >= 30 ? svgFaceGreedy() : svgFaceShark();
        const cd = Math.max(0, Math.round(f.lobby_cooldown_months ?? 0));
        const cost =
          f.lobby_cost_eur !== undefined && f.lobby_cost_eur > 0
            ? f.lobby_cost_eur
            : snap.archetype === "subsidy_baron"
              ? 3_500
              : 4_500;
        const disabled = cd > 0 || snap.cash_eur < cost;
        const schemeName = de ? meta.schemeDe : meta.schemeEn;
        const schemeTagHtml = de ? meta.tagHtmlDe : meta.tagHtmlEn;
        const schemeTip = de ? meta.tipDe : meta.tipEn;
        const costPill = cd > 0 ? (de ? `${cd} Mo` : `${cd} mo`) : formatCompactEur(cost, locale);
        const quipTier = pct < 35 ? 0 : pct < 65 ? 1 : 2;
        const quip = (de ? meta.quipsDe : meta.quipsEn)[quipTier];
        return `
          <div class="cabinet-card" data-faction-card="${f.id}" title="${escapeHtml(quip)}">
            <div class="cabinet-card-top">
              ${renderPortraitHtml(meta.portrait, locale, "xs")}
              <div class="cabinet-card-meta">
                <div class="cabinet-card-head">
                  <span class="cabinet-name">${escapeHtml(info.name)}</span>
                  <span class="faction-face ${tone}" aria-hidden="true">${face}</span>
                  <strong class="tabular cabinet-pct">${escapeHtml(formatPct(pct))}</strong>
                </div>
                <div class="meter-track"><div class="meter-fill ${tone}" style="width:${pct.toFixed(1)}%"></div></div>
              </div>
            </div>
            <button type="button" class="cabinet-lobby-btn${cd > 0 ? " is-cooldown" : ""}" data-action="lobby-faction" data-faction="${f.id}" title="${escapeHtml(schemeTip)}" ${disabled ? "disabled" : ""}>
              <span class="cabinet-lobby-name">${escapeHtml(schemeName)}</span>
              <span class="cabinet-lobby-tag">${schemeTagHtml}</span>
              <span class="cabinet-lobby-cost tabular">${escapeHtml(costPill)}</span>
            </button>
          </div>`;
      })
      .join("");

    const rivalBlock =
      stage >= 5 || snap.rival_buildings > 0
        ? `
          <div class="empire-card rival-row-card">
            ${renderPortraitHtml("quadratmeter", locale, "xs")}
            <strong>${escapeHtml(sat.ui.rivalHeader)}</strong>
            <strong class="tabular rival-count${snap.rival_buildings >= 11 ? " meta-danger" : ""}">${snap.rival_buildings} / 14</strong>
          </div>`
        : "";

    const vaultBlock =
      stage >= 6 || snap.offshore_eur > 0
        ? (() => {
            const target = Math.max(1, snap.offshore_target_eur || 250_000);
            const pct = Math.max(0, Math.min(100, (snap.offshore_eur / target) * 100));
            const cd = Math.max(0, Math.round(snap.offshore_cooldown_months));
            const risk = Math.max(0, Math.min(100, Math.round(snap.offshore_audit_risk_pct)));
            const unlockedTransfer = stage >= 6;
            const canWire = unlockedTransfer && snap.cash_eur >= 25_000 && cd === 0;
            const canFlee = unlockedTransfer && snap.offshore_eur >= target;
            const wireLabel = !unlockedTransfer
              ? de
                ? "Überweisung ab Stufe 6"
                : "Wire unlocks Stage 6"
              : cd > 0
                ? sat.ui.offshoreCooldown(cd)
                : sat.ui.wireBtn;
            return `
              <div class="empire-card vault-card">
                <div class="empire-card-head">
                  <strong>${ICONS.vault()} ${escapeHtml(sat.ui.offshoreTitle)}</strong>
                  <span class="chip-num tabular${risk >= 40 ? " is-danger" : ""}">${escapeHtml(sat.ui.offshoreAuditRisk(risk))}</span>
                  <strong class="tabular empire-cost">${escapeHtml(formatCompactEur(snap.offshore_eur, locale))} / ${escapeHtml(formatCompactEur(target, locale))}</strong>
                </div>
                <div class="meter-track"><div class="meter-fill ${canFlee ? "is-good" : "is-warn"}" style="width:${pct.toFixed(1)}%"></div></div>
                <div class="vault-actions">
                  <button type="button" class="btn-secondary" data-action="skim-offshore" ${canWire ? "" : "disabled"}>${escapeHtml(wireLabel)}</button>
                  <button type="button" class="btn-primary" data-action="flee-offshore" ${canFlee ? "" : "disabled"}>${escapeHtml(sat.ui.fleeBtn)}</button>
                </div>
              </div>`;
          })()
        : "";

    body = `
      <div class="empire-panel">
        ${demandHtml}
        ${renderActivePivotsStripHtml(snap.reserve?.pivots_mask ?? 0, snap.reserve?.pending_pivots ?? [], locale)}
        <div class="cabinet-grid">${cabinetCards}</div>
        ${upkeepBlock}
        ${renderMarketCycleStripHtml(snap, locale)}
        ${renderBankCreditCardHtml(snap, locale)}
        ${rivalBlock}
        ${vaultBlock}
        ${renderSingleSparklineHtml(snap.history, locale, snap.monthly_net_eur)}
      </div>`;
  }

  const senatePctHeader = Math.max(0, Math.min(100, Math.round(snap.factions.find((f) => f.id === "senate")?.approval_pct ?? 50)));
  const senateTone = senatePctHeader >= 70 ? "is-good" : senatePctHeader < 40 ? "is-danger" : "";
  const senatePill = `<span class="chip-num chip-ico${senateTone.length > 0 ? ` ${senateTone}` : ""} tabular" title="${escapeHtml(de ? "Aktuelle Senats-Zustimmung" : "Current Berlin Senate approval")}">${svgSenate()}<span>${senatePctHeader}%</span></span>`;
  const scandalPct = Math.max(0, Math.min(100, Math.round(snap.scandal_pct)));
  const scandalTone = scandalPct >= 52 ? "is-danger" : scandalPct >= 25 ? "is-warn" : "";
  const scandalTip = de
    ? "Skandal-Risiko — >52 % droht Prüfungs-Abzug bei Zuschüssen"
    : "Scandal risk — >52% risks grant audits";
  const scandalPill = `<span class="chip-num chip-ico senate-scandal-pill${scandalTone.length > 0 ? ` ${scandalTone}` : ""} tabular" title="${escapeHtml(scandalTip)}">${svgFlame()}<span>${escapeHtml(de ? "Skandal" : "Scandal")} ${scandalPct}%</span></span>`;

  return `
    <div class="modal-sheet modal-senate ui-interactive">
      <div class="modal-header">
        <div class="modal-title-line">
          <h2 class="modal-title">${ICONS.senate()} ${escapeHtml(c.dock.senate)}</h2>
          ${senatePill}
          ${scandalPill}
          ${snap.rival_buildings > 6 ? `<span class="chip-num is-danger tabular">${escapeHtml(sat.ui.rivalHeader)} ${snap.rival_buildings}/14</span>` : ""}
        </div>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>
      <div class="tab-bar tab-bar-3" role="tablist">${tabBar}</div>
      <div class="modal-body">${body}</div>
    </div>`;
}

export function renderMenuModalHtml(state: MenuRenderState): string {
  const c = getCopy(state.locale);
  const sat = getSatire(state.locale);

  const cameras: readonly CameraMode[] = ["street_diorama", "tactical", "strategic"];
  const channels: readonly { readonly key: "master" | "music" | "sfx"; readonly label: string }[] = [
    { key: "master", label: c.settings.master },
    { key: "music", label: c.settings.music },
    { key: "sfx", label: c.settings.sfx },
  ];

  const sliders = channels
    .map((ch) => {
      const pct = Math.round(state.volumes[ch.key] * 100);
      return `
        <label class="volume-row">
          <span class="volume-label">${escapeHtml(ch.label)}</span>
          <input type="range" class="range-slider" min="0" max="100" step="1" value="${pct}" data-action="volume-slider" data-channel="${ch.key}" />
          <span class="volume-pct tabular" data-volume-readout="${ch.key}">${pct}%</span>
        </label>`;
    })
    .join("");

  const newGamePanel = state.newGameOpen
    ? `
      <div class="menu-newgame-box">
        ${renderScenarioPickerHtml(state.selectedScenario, state.locale, true)}
        <div class="arch-grid-compact">
          ${ARCHETYPE_ORDER.map((id) => {
            const a = c.archetypes[id];
            const active = id === state.selectedArchetype;
            return `<button type="button" class="seg-inline-btn${active ? " is-active" : ""}" data-action="select-archetype" data-archetype="${id}" aria-pressed="${active}">${escapeHtml(a.name)}</button>`;
          }).join("")}
        </div>
        <div class="seg-inline" role="group">
          ${DIFFICULTY_ORDER.map((d) => {
            const active = d === state.selectedDifficulty;
            return `<button type="button" class="seg-inline-btn${active ? " is-active" : ""}" data-action="select-difficulty" data-difficulty="${d}" aria-pressed="${active}">${escapeHtml(sat.difficulties[d].label)}</button>`;
          }).join("")}
        </div>
        ${renderMutatorAndSeedHtml(state.selectedMutator ?? "none", state.dailySeed === true, state.locale)}
        <button type="button" class="sandbox-toggle${state.sandbox ? " is-on" : ""}" data-action="toggle-sandbox" aria-pressed="${state.sandbox}">
          <span class="sandbox-box" aria-hidden="true">${state.sandbox ? "✓" : ""}</span>
          <span>${escapeHtml(sat.ui.sandbox)}</span>
        </button>
        <button type="button" class="btn-primary" data-action="start-new-from-menu">${escapeHtml(sat.ui.startNewGame)}</button>
      </div>`
    : "";

  const trophyCount = state.trophyCount ?? 0;
  const de = state.locale === "de";
  return `
    <div class="modal-sheet modal-menu ui-interactive">
      <div class="modal-header">
        <h2 class="modal-title">${escapeHtml(sat.ui.menu)}</h2>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>
      <div class="modal-body settings-body">
        <button type="button" class="btn-primary btn-resume" data-action="close-modal">${escapeHtml(sat.ui.resume)}</button>

        <div class="menu-quick-row">
          <button type="button" class="btn-secondary menu-quick-btn tabular" data-action="open-trophies">${svgTrophy()}<span>${escapeHtml(de ? "Erfolge" : "Trophies")} (${trophyCount}/16)</span></button>
          <button type="button" class="btn-secondary menu-quick-btn" data-action="replay-intro">${svgBookGuide()}<span>${escapeHtml("Intro & Guide")}</span></button>
        </div>

        <div class="settings-row">
          <span class="settings-label">${svgGlobe()}<span>${escapeHtml(c.settings.language)}</span></span>
          <div class="seg-inline" role="group">
            <button type="button" class="seg-inline-btn${state.locale === "en" ? " is-active" : ""}" data-action="set-locale" data-locale="en" aria-pressed="${state.locale === "en"}">EN</button>
            <button type="button" class="seg-inline-btn${state.locale === "de" ? " is-active" : ""}" data-action="set-locale" data-locale="de" aria-pressed="${state.locale === "de"}">DE</button>
          </div>
        </div>

        ${renderFontSizeRowHtml(state.fontSize ?? "md", state.locale)}

        <div class="settings-row">
          <span class="settings-label">${svgSun()}<span>${escapeHtml(sat.ui.time)}</span></span>
          <div class="seg-inline" role="group">
            ${MOOD_ORDER.map((m) => `<button type="button" class="seg-inline-btn${state.mood === m ? " is-active" : ""}" data-action="set-mood" data-mood="${m}" aria-pressed="${state.mood === m}">${escapeHtml(c.moods[m])}</button>`).join("")}
          </div>
        </div>

        <div class="settings-row">
          <span class="settings-label">${svgCamera()}<span>${escapeHtml(sat.ui.camera)}</span></span>
          <div class="seg-inline" role="group">
            ${cameras.map((cam) => `<button type="button" class="seg-inline-btn${state.camera === cam ? " is-active" : ""}" data-action="set-camera" data-camera="${cam}" aria-pressed="${state.camera === cam}">${escapeHtml(c.cameras[cam])}</button>`).join("")}
          </div>
        </div>

        ${
          !state.isTouchDevice
            ? `<div class="settings-row">
                <span class="settings-label">${svgMouseScroll()}<span>${escapeHtml(de ? "Rand-Scroll" : "Edge Scroll")}</span></span>
                <div class="seg-inline" role="group">
                  <button type="button" class="seg-inline-btn${state.edgeScrollEnabled ? " is-active" : ""}" data-action="set-edge-scroll" data-enabled="true" aria-pressed="${state.edgeScrollEnabled}">${escapeHtml(de ? "AN" : "ON")}</button>
                  <button type="button" class="seg-inline-btn${!state.edgeScrollEnabled ? " is-active" : ""}" data-action="set-edge-scroll" data-enabled="false" aria-pressed="${!state.edgeScrollEnabled}">${escapeHtml(de ? "AUS" : "OFF")}</button>
                </div>
              </div>`
            : ""
        }

        ${
          state.stage >= 4
            ? `<div class="settings-row">
                <span class="settings-label">${ICONS.heatmap()}<span>${escapeHtml(sat.ui.overlay)}</span></span>
                <div class="seg-inline" role="group">
                  ${HEATMAP_ORDER.map((hm: HeatmapMode) => `<button type="button" class="seg-inline-btn${state.heatmap === hm ? " is-active" : ""}" data-action="set-heatmap" data-heatmap="${hm}" aria-pressed="${state.heatmap === hm}">${escapeHtml(c.heatmaps[hm])}</button>`).join("")}
                </div>
              </div>`
            : ""
        }

        <div class="settings-group">
          <div class="settings-group-title">${svgSoundOn()}<span>${escapeHtml(c.settings.audio)}</span></div>
          ${sliders}
        </div>

        <div class="settings-group">
          <div class="settings-group-title">${svgSave()}<span>${escapeHtml(de ? "Speichern / Laden" : "Save / Load")}</span></div>
          <div class="save-slots-list">
            ${([1, 2, 3] as const)
              .map((slot) => {
                const meta = state.saveSlots[slot - 1] ?? null;
                const isTarget = state.activeSlot === slot;
                const ym = meta !== null ? (de ? `J${meta.year} M${meta.month}` : `Y${meta.year} M${meta.month}`) : "";
                const slotPersona = meta?.persona !== undefined ? normalizePersona(meta.persona) : null;
                const avatarHtml = slotPersona !== null ? renderPersonaSvg(slotPersona, "xs") : "";
                const namePrefix =
                  slotPersona !== null
                    ? `<span class="save-slot-persona-name">${escapeHtml(slotPersona.name)}</span> · `
                    : "";
                const info =
                  meta !== null
                    ? `${meta.houses} ${de ? (meta.houses === 1 ? "Haus" : "Häuser") : meta.houses === 1 ? "House" : "Houses"} · ${formatCompactEur(meta.cashEur, state.locale)} · ${ym} · ${scenarioDisplayName(meta.scenario)}`
                    : de
                      ? "Leer"
                      : "Empty";
                return `
                  <div class="save-slot-row${isTarget ? " is-target" : ""}">
                    <span class="save-slot-num tabular">S${slot}</span>
                    ${avatarHtml}
                    <span class="save-slot-meta tabular${meta === null ? " is-empty" : ""}">${namePrefix}${escapeHtml(info)}</span>
                    <button type="button" class="btn-secondary btn-slot" data-action="save-slot" data-slot="${slot}">${svgSave()}<span>${escapeHtml(de ? "Speichern" : "Save")}</span></button>
                    <button type="button" class="btn-secondary btn-slot" data-action="load-slot" data-slot="${slot}" ${meta === null ? "disabled" : ""}>${svgLoad()}<span>${escapeHtml(de ? "Laden" : "Load")}</span></button>
                  </div>`;
              })
              .join("")}
          </div>
          <div class="settings-actions">
            <button type="button" class="btn-secondary" data-action="save-now">${svgSave()}<span>${escapeHtml(c.settings.saveNow)}</span></button>
            <button type="button" class="btn-secondary" data-action="toggle-fullscreen">${svgFullscreen()}<span>${escapeHtml(state.isFullscreen ? c.close : c.top.fullscreen)}</span></button>
            <button type="button" class="btn-secondary" data-action="export-save">${svgExport()}<span>${escapeHtml(c.settings.exportJson)}</span></button>
            <button type="button" class="btn-secondary" data-action="import-save">${svgImport()}<span>${escapeHtml(c.settings.importJson)}</span></button>
          </div>
          ${!state.persistentStorage ? `<p class="settings-note">${escapeHtml(c.settings.memoryOnlyNote)}</p>` : ""}
          ${state.statusMessage.length > 0 ? `<p class="settings-status">${escapeHtml(state.statusMessage)}</p>` : ""}
        </div>

        ${renderSandboxToolsGroupHtml(state.activeSandbox === true, state.locale)}

        <div class="settings-group">
          <button type="button" class="btn-secondary" data-action="toggle-menu-newgame" aria-expanded="${state.newGameOpen}">${escapeHtml(sat.ui.newGame)} ${state.newGameOpen ? "▴" : "▾"}</button>
          ${newGamePanel}
        </div>

        <div class="menu-controls-chips" aria-label="${escapeHtml(de ? "Steuerung" : "Controls")}">
          ${sat.ui.controlsLine
            .split("·")
            .map((part) => {
              const trimmed = part.trim();
              const colon = trimmed.indexOf(":");
              if (colon <= 0) return `<span class="ctrl-chip">${escapeHtml(trimmed)}</span>`;
              const key = trimmed.slice(0, colon).trim();
              const act = trimmed.slice(colon + 1).trim();
              return `<span class="ctrl-chip"><kbd>${escapeHtml(key)}</kbd><span>${escapeHtml(act)}</span></span>`;
            })
            .join("")}
        </div>
      </div>
    </div>`;
}

interface ReserveCopy {
  readonly titleEn: string;
  readonly titleDe: string;
  readonly bodyEn: string;
  readonly bodyDe: string;
}

const RESERVE_COPY: Readonly<Record<ScenarioId, ReserveCopy>> = {
  kreuz_kiez: {
    titleEn: "Rezone Tempelhofer Feld",
    titleDe: "Tempelhofer Feld umwidmen",
    bodyEn: "Pave runway into 56 unroaded lots.",
    bodyDe: "Landebahn in 56 Bauplätze umwidmen.",
  },
  mitte_spitze: {
    titleEn: "Rezone Großer Tiergarten-Süd",
    titleDe: "Großer Tiergarten-Süd umwidmen",
    bodyEn: "Carve 56 embassy lots from park.",
    bodyDe: "56 Botschafts-Parzellen freigeben.",
  },
  ost_platte: {
    titleEn: "Rezone Altes Gleisdreieck",
    titleDe: "Altes Gleisdreieck umwidmen",
    bodyEn: "Clear railyard into 56 blank lots.",
    bodyDe: "Güterbahnhof in 56 Parzellen teilen.",
  },
};

function renderLandmarkReserveRowHtml(snap: HudSnapshot, locale: Locale): string {
  const res = snap.reserve;
  if (res === undefined) return "";
  const de = locale === "de";
  const copy = RESERVE_COPY[snap.scenario] ?? RESERVE_COPY.kreuz_kiez;
  const senatePct = snap.factions.find((f) => f.id === "senate")?.approval_pct ?? 0;
  const needsSenate = senatePct + 0.01 < res.min_senate_pct;
  const disabled = res.annexed || needsSenate || snap.cash_eur < res.cost_eur;
  const btnLabel = res.annexed
    ? de ? "Umgewidmet" : "Rezoned"
    : needsSenate
      ? de ? `Senat ${res.min_senate_pct} %` : `Senate ${res.min_senate_pct}%`
      : de ? "Umwidmen" : "Rezone";
  const chips = res.annexed
    ? `<span class="chip-num is-good">${escapeHtml(de ? "56 Bauplätze frei · Straßen bauen" : "56 lots open · lay roads")}</span>`
    : `<span class="policy-stat">${svgCoin()}<span>${escapeHtml(formatCompactEur(res.cost_eur, locale))}</span></span>
       <span class="chip-num chip-ico is-good">${svgSparkle()}<span>${escapeHtml(de ? "+56 Plätze" : "+56 lots")}</span></span>
       <span class="policy-stat${needsSenate ? " is-warn" : ""}">${svgSenate()}<span>${escapeHtml(de ? `≥${res.min_senate_pct} %` : `≥${res.min_senate_pct}%`)}</span></span>
       <span class="policy-stat is-danger">${svgMegaphone(false)}<span>+12%</span></span>`;
  const reserveRow = `
    <div class="policy-row is-landmark-reserve${res.annexed ? " is-annexed" : disabled ? " is-dim" : ""}">
      <span class="policy-ico-badge" aria-hidden="true">${svgCrown()}</span>
      <div class="policy-info">
        <div class="policy-title">${escapeHtml(de ? copy.titleDe : copy.titleEn)}</div>
        <div class="policy-flavor">${escapeHtml(de ? copy.bodyDe : copy.bodyEn)}</div>
        <div class="policy-chips tabular">${chips}</div>
      </div>
      <button type="button" class="${res.annexed ? "btn-secondary" : "btn-primary"} btn-policy" data-action="annex-reserve" ${disabled ? "disabled" : ""}>${escapeHtml(btnLabel)}</button>
    </div>`;

  // Act IV City Planner Masterplan projects (Stage 5+ East Spree Bridge, Stage 6+/Endless City Charter).
  const stage = snap.unlock_stage || 1;
  let plannerRows = "";
  if (stage >= 5) {
    const built = res.east_bridge_built === true;
    const cost = res.east_bridge_cost_eur ?? 24_000;
    const needSen = senatePct + 0.01 < 65;
    const dis = built || needSen || snap.cash_eur < cost;
    const lbl = built
      ? de ? "Eröffnet" : "Opened"
      : needSen ? (de ? "Senat 65 %" : "Senate 65%") : (de ? "Bauen" : "Build");
    plannerRows += `
      <div class="policy-row is-landmark-reserve${built ? " is-annexed" : dis ? " is-dim" : ""}">
        <span class="policy-ico-badge" aria-hidden="true">${ICONS.road()}</span>
        <div class="policy-info">
          <div class="policy-title">${escapeHtml(de ? "Spree-Brücke Ost (x=17)" : "East Spree Bridge")}</div>
          <div class="policy-flavor">${escapeHtml(de ? "3. Spree-Querung verbindet das Ost-Viertel." : "3rd Spree crossing linking east avenues.")}</div>
          <div class="policy-chips tabular">
            ${built ? `<span class="chip-num is-good">${escapeHtml(de ? "Ost-Boulevard verbunden" : "East avenue linked")}</span>` : `<span class="policy-stat">${svgCoin()}<span>${escapeHtml(formatCompactEur(cost, locale))}</span></span><span class="chip-num chip-ico is-good">${svgSparkle()}<span>+6 Hype</span></span><span class="policy-stat${needSen ? " is-warn" : ""}">${svgSenate()}<span>≥65%</span></span>`}
          </div>
        </div>
        <button type="button" class="${built ? "btn-secondary" : "btn-primary"} btn-policy" data-action="build-east-bridge" ${dis ? "disabled" : ""}>${escapeHtml(lbl)}</button>
      </div>`;
  }
  if (stage >= 6 || snap.phase === "endless") {
    const active = res.city_charter_active === true;
    const cost = res.city_charter_cost_eur ?? 45_000;
    const needSen = senatePct + 0.01 < 75;
    const dis = active || needSen || snap.cash_eur < cost;
    const lbl = active
      ? de ? "Aktiv" : "Active"
      : needSen ? (de ? "Senat 75 %" : "Senate 75%") : (de ? "Erlassen" : "Enact");
    plannerRows += `
      <div class="policy-row is-landmark-reserve${active ? " is-annexed" : dis ? " is-dim" : ""}">
        <span class="policy-ico-badge" aria-hidden="true">${svgSenate()}</span>
        <div class="policy-info">
          <div class="policy-title">${escapeHtml(de ? "Stadtentwicklungs-Charta" : "City Planner Charter")}</div>
          <div class="policy-flavor">${escapeHtml(de ? "Parks bebauen · −35 % Straße & U-Bahn." : "Build on city parks · −35% Road & U-Bahn.")}</div>
          <div class="policy-chips tabular">
            ${active ? `<span class="chip-num is-good">${escapeHtml(de ? "Stadtplaner-Vollmacht aktiv" : "Full City Planner active")}</span>` : `<span class="policy-stat">${svgCoin()}<span>${escapeHtml(formatCompactEur(cost, locale))}</span></span><span class="chip-num chip-ico is-good">${svgSparkle()}<span>−35% Infra</span></span><span class="policy-stat${needSen ? " is-warn" : ""}">${svgSenate()}<span>≥75%</span></span><span class="policy-stat is-danger">${svgMegaphone(false)}<span>+8%</span></span>`}
          </div>
        </div>
        <button type="button" class="${active ? "btn-secondary" : "btn-primary"} btn-policy" data-action="claim-city-charter" ${dis ? "disabled" : ""}>${escapeHtml(lbl)}</button>
      </div>`;
  }
  return `${reserveRow}${plannerRows}${renderBoroughExpandDecreeRowHtml(snap, locale)}`;
}

export function renderNewspaperHtml(snap: HudSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const paper = snap.newspaper;
  const isVictory =
    snap.phase === "victory" ||
    snap.phase === "victory_offshore" ||
    snap.phase === "victory_saint";

  const extra =
    (paper !== null ? sat.extraHeadlines[paper.headline_key] : undefined) ??
    sat.extraHeadlines[snap.phase];
  const fallbackKind = isVictory
    ? "victory"
    : snap.phase === "defeat_bankrupt"
      ? "defeat_bankrupt"
      : "defeat_expropriated";
  const baseHl = lookupHeadline(paper?.headline_key ?? fallbackKind, fallbackKind, locale);
  const head = extra?.head ?? baseHl.head;
  const sub = extra?.sub ?? baseHl.sub;
  const article = extra?.article ?? "";
  const edition = isVictory ? c.newspaper.editionVictory : c.newspaper.editionDefeat;

  const finalWorth = paper?.final_net_worth ?? snap.net_worth_eur;
  const finalRent = paper?.final_rent ?? snap.avg_rent_eur_sqm;
  const months = paper?.months_survived ?? (snap.year - 1) * 12 + snap.month;
  const superblocks = paper?.superblocks ?? snap.superblock_count;
  const grade = (snap.grade || "B").slice(0, 2).toUpperCase();
  const advisor =
    paper?.headline_key === "defeat_bankrupt_coop"
      ? "baerbel"
      : snap.phase === "victory_offshore"
        ? "hebel"
        : snap.phase === "victory_saint"
          ? "matti"
          : snap.phase === "defeat_expropriated"
            ? "baerbel"
            : snap.phase === "defeat_bankrupt"
              ? "quadratmeter"
              : "faxmann";

  return `
    <article class="newspaper-sheet ui-interactive">
      <div class="news-top-rule">
        <span>${escapeHtml(edition)}</span>
        <span>${escapeHtml(c.newspaper.price)}</span>
      </div>
      <div class="news-masthead-row">
        <h1 class="news-masthead">${escapeHtml(c.newspaper.masthead)}</h1>
        <div class="news-grade-stamp" aria-label="${escapeHtml(sat.ui.grade)} ${escapeHtml(grade)}">
          <span>${escapeHtml(sat.ui.grade)}</span>
          <strong>${escapeHtml(grade)}</strong>
        </div>
      </div>
      <div class="news-double-rule"></div>
      <h2 class="news-headline">${escapeHtml(head)}</h2>
      <p class="news-subline">${escapeHtml(sub)}</p>

      ${
        article.length > 0
          ? `<div class="news-feature">
               ${renderPortraitHtml(advisor, locale, "md")}
               <p class="news-article">${escapeHtml(article)}</p>
             </div>`
          : ""
      }

      <div class="news-stats">
        <div class="news-stat">
          <span class="news-stat-label">${escapeHtml(c.newspaper.statNetWorth)}</span>
          <strong class="tabular">${escapeHtml(formatEur(finalWorth, locale))}</strong>
        </div>
        <div class="news-stat">
          <span class="news-stat-label">${escapeHtml(c.newspaper.statAvgRent)}</span>
          <strong class="tabular">${escapeHtml(formatRent(finalRent, locale))}</strong>
        </div>
        <div class="news-stat">
          <span class="news-stat-label">${escapeHtml(c.newspaper.statMonths)}</span>
          <strong class="tabular">${months}</strong>
        </div>
        <div class="news-stat">
          <span class="news-stat-label">${escapeHtml(c.newspaper.statSuperblocks)}</span>
          <strong class="tabular">${superblocks}</strong>
        </div>
        <div class="news-stat">
          <span class="news-stat-label">${escapeHtml(sat.ui.score)}</span>
          <strong class="tabular">${snap.score_points}</strong>
        </div>
      </div>

      <div class="news-actions">
        ${isVictory ? renderNewspaperExpandBtnHtml(snap, locale) : ""}
        ${isVictory ? `<button type="button" class="btn-secondary" data-action="continue-endless">${escapeHtml(c.continueEndless)}</button>` : ""}
        <button type="button" class="${isVictory ? "btn-secondary" : "btn-primary"}" data-action="restart-run">${escapeHtml(c.playAgain)}</button>
      </div>
    </article>`;
}
