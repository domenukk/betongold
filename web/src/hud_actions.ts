import type { AchievementCategory } from "./achievements.js";
import { getCopy } from "./i18n.js";
import { isFontSizePref, type FontSizePref } from "./ui_prefs.js";
import { isMetricInfoTopic, type MetricInfoTopic } from "./metric_info.js";
import type { IntroStep, TutorialStepId } from "./intro_tutorial.js";
import { isPersonaPresetId, type PersonaTrait } from "./personas.js";
import {
  isBuildTool,
  TILE_SIZE_M,
  type Archetype,
  type CameraMode,
  type CourtRound2Action,
  type Difficulty,
  type HeatmapMode,
  type HudSnapshot,
  type LightingMood,
  type Locale,
  type ModalId,
  type PersonaPresetId,
  type ProtestMethod,
  type RentTier,
  type RunMutator,
  type ScenarioId,
  type SenateTabId,
  type SimCommand,
  type SimSpeed,
  type ToolMode,
} from "./types.js";

export interface HudActionContext {
  readonly locale: Locale;
  readonly snapshot: HudSnapshot | null;
  onCommand(cmd: SimCommand): void;
  onStartGame(
    archetype: Archetype,
    difficulty: Difficulty,
    sandbox: boolean,
    scenario: ScenarioId,
    mutator: RunMutator,
    dailySeed: boolean,
  ): void;
  onStartInSlot(
    slot: 1 | 2 | 3,
    archetype: Archetype,
    difficulty: Difficulty,
    sandbox: boolean,
    scenario: ScenarioId,
    mutator: RunMutator,
    dailySeed: boolean,
  ): void;
  onContinueGame(): void;
  onCycleHeatmap(): void;
  onSetMood(mood: LightingMood): void;
  onSetCamera(camera: CameraMode): void;
  onSetHeatmap(heatmap: HeatmapMode): void;
  onFocusWorld(worldX: number, worldZ: number): void;
  onSetLocale(locale: Locale): void;
  setFontSize(size: FontSizePref): void;
  onToggleMute(): void;
  onSaveNow(): boolean;
  onSaveSlot(slot: 1 | 2 | 3): boolean;
  onLoadSlot(slot: 1 | 2 | 3): boolean;
  onExportSave(): void;
  onToggleFullscreen(): void;
  onSetEdgeScroll(enabled: boolean): void;
  onUiClick(): void;
  toggleLedger(topic?: MetricInfoTopic): void;
  closeLedger(): void;
  toggleRoadmap(): void;
  closeRoadmap(): void;
  toggleLegend(): void;
  closeLegend(): void;
  introNext(): void;
  introPrev(): void;
  introSkip(): void;
  introGoto(step: IntroStep): void;
  replayIntroAndTutorial(): void;
  dismissTutorial(): void;
  getTutorialStep(): TutorialStepId | null;
  setTrophyTab(tab: AchievementCategory): void;
  clearHoverPreview(): void;
  selectArchetype(a: Archetype): void;
  getArchetype(): Archetype;
  selectDifficulty(d: Difficulty): void;
  getDifficulty(): Difficulty;
  selectScenario(s: ScenarioId): void;
  getScenario(): ScenarioId;
  selectMutator(m: RunMutator): void;
  getMutator(): RunMutator;
  setDailySeed(daily: boolean): void;
  getDailySeed(): boolean;
  toggleSandbox(): void;
  getSandbox(): boolean;
  toggleTitleOptions(): void;
  toggleTitleSaves(): void;
  togglePersonaEditor(): void;
  selectPersonaPreset(id: PersonaPresetId): void;
  cyclePersonaTrait(trait: PersonaTrait): void;
  rollPersona(): void;
  toggleMenuNewGame(): void;
  focusGoal(): void;
  openModal(m: ModalId | null): void;
  toggleModal(m: ModalId): void;
  toggleBuildTray(): void;
  setBuildTrayOpen(open: boolean): void;
  setSenateTab(tab: SenateTabId): void;
  setInspectorTab(tab: "rent" | "upgrades"): void;
  clearSuppressedCourt(): void;
  setSettingsStatus(msg: string): void;
  pushLocalToast(msg: string): void;
  triggerImportFile(): void;
  refreshDock(): void;
  dismissBanter(): void;
}

export function dispatchHudAction(btn: HTMLElement, ctx: HudActionContext): void {
  const action = btn.dataset["action"];
  if (action === undefined) return;
  ctx.onUiClick();

  switch (action) {
    case "select-archetype": {
      const arch = btn.dataset["archetype"] as Archetype | undefined;
      if (arch !== undefined) ctx.selectArchetype(arch);
      break;
    }
    case "select-difficulty": {
      const diff = btn.dataset["difficulty"];
      if (diff === "relaxed" || diff === "standard" || diff === "berlin_hell") {
        ctx.selectDifficulty(diff);
      }
      break;
    }
    case "select-scenario": {
      const sc = btn.dataset["scenario"];
      if (sc === "kreuz_kiez" || sc === "mitte_spitze" || sc === "ost_platte") {
        ctx.selectScenario(sc);
      }
      break;
    }
    case "select-mutator": {
      const m = btn.dataset["mutator"];
      if (m === "none" || m === "mietendeckel" || m === "zinsschock" || m === "rival_blitz") {
        ctx.selectMutator(m);
      }
      break;
    }
    case "set-daily-seed":
      ctx.setDailySeed(btn.dataset["daily"] === "true");
      break;
    case "toggle-sandbox":
      ctx.toggleSandbox();
      break;
    case "toggle-title-options":
      ctx.toggleTitleOptions();
      break;
    case "toggle-title-saves":
      ctx.toggleTitleSaves();
      break;
    case "toggle-persona-editor":
      ctx.togglePersonaEditor();
      break;
    case "select-persona-preset": {
      const preset = btn.dataset["preset"];
      if (isPersonaPresetId(preset)) ctx.selectPersonaPreset(preset);
      break;
    }
    case "cycle-persona-trait": {
      const trait = btn.dataset["trait"];
      if (
        trait === "hair" ||
        trait === "glasses" ||
        trait === "outfit" ||
        trait === "prop" ||
        trait === "accent" ||
        trait === "backstory"
      ) {
        ctx.cyclePersonaTrait(trait);
      }
      break;
    }
    case "roll-persona":
      ctx.rollPersona();
      break;
    case "start-in-slot": {
      const s = Number(btn.dataset["slot"]);
      if (s === 1 || s === 2 || s === 3) {
        ctx.onStartInSlot(
          s,
          ctx.getArchetype(),
          ctx.getDifficulty(),
          ctx.getSandbox(),
          ctx.getScenario(),
          ctx.getMutator(),
          ctx.getDailySeed(),
        );
      }
      break;
    }
    case "toggle-menu-newgame":
      ctx.toggleMenuNewGame();
      break;
    case "start-game":
      ctx.onStartGame(
        ctx.getArchetype(),
        ctx.getDifficulty(),
        ctx.getSandbox(),
        ctx.getScenario(),
        ctx.getMutator(),
        ctx.getDailySeed(),
      );
      break;
    case "start-new-from-menu":
      ctx.openModal(null);
      ctx.onStartGame(
        ctx.getArchetype(),
        ctx.getDifficulty(),
        ctx.getSandbox(),
        ctx.getScenario(),
        ctx.getMutator(),
        ctx.getDailySeed(),
      );
      break;
    case "continue-game":
      ctx.onContinueGame();
      break;
    case "continue-endless":
      ctx.onCommand({ cmd: "continue_endless" });
      break;
    case "restart-run":
      ctx.openModal(null);
      ctx.onCommand({ cmd: "restart" });
      break;
    case "set-locale": {
      const loc = btn.dataset["locale"];
      if (loc === "en" || loc === "de") ctx.onSetLocale(loc);
      break;
    }
    case "set-mood": {
      const m = btn.dataset["mood"];
      if (m === "midday" || m === "golden" || m === "night" || m === "rain") {
        ctx.onSetMood(m);
      }
      break;
    }
    case "set-camera": {
      const cam = btn.dataset["camera"];
      if (cam === "tactical" || cam === "street_diorama" || cam === "strategic") {
        ctx.onSetCamera(cam);
      }
      break;
    }
    case "set-heatmap": {
      const hm = btn.dataset["heatmap"];
      if (hm === "none" || hm === "rent" || hm === "hype" || hm === "unrest" || hm === "utility") {
        ctx.onSetHeatmap(hm);
      }
      break;
    }
    case "set-speed": {
      const raw = Number(btn.dataset["speed"]);
      if (raw === 0 || raw === 1 || raw === 2 || raw === 3) {
        ctx.onCommand({ cmd: "set_speed", speed: raw });
      }
      break;
    }
    case "cycle-speed": {
      const cur = ctx.snapshot?.speed ?? 1;
      const next: SimSpeed = cur === 1 ? 2 : cur === 2 ? 3 : 1;
      ctx.onCommand({ cmd: "set_speed", speed: next });
      break;
    }
    case "focus-goal":
      ctx.focusGoal();
      break;
    case "undo-build":
      ctx.onCommand({ cmd: "undo_last_build" });
      break;
    case "cycle-heatmap":
      ctx.onCycleHeatmap();
      break;
    case "toggle-mute":
      ctx.onToggleMute();
      break;
    case "open-menu":
      ctx.toggleModal("menu");
      break;
    case "toggle-fullscreen":
      ctx.onToggleFullscreen();
      break;
    case "set-edge-scroll":
      ctx.onSetEdgeScroll(btn.dataset["enabled"] === "true");
      break;
    case "toggle-ledger": {
      const raw = btn.dataset["topic"];
      ctx.toggleLedger(isMetricInfoTopic(raw) ? raw : "cash");
      break;
    }
    case "open-senate-bank":
      ctx.closeLedger();
      ctx.setSenateTab("empire");
      ctx.openModal("senate");
      break;
    case "close-ledger":
      ctx.closeLedger();
      break;
    case "toggle-roadmap":
      ctx.toggleRoadmap();
      break;
    case "close-roadmap":
      ctx.closeRoadmap();
      break;
    case "toggle-legend":
      ctx.toggleLegend();
      break;
    case "close-legend":
      ctx.closeLegend();
      break;
    case "open-trophies":
      ctx.toggleModal("trophies");
      break;
    case "trophy-tab": {
      const tab = btn.dataset["tab"];
      if (tab === "all" || tab === "starter" || tab === "empire" || tab === "scheme" || tab === "chaos") {
        ctx.setTrophyTab(tab);
      }
      break;
    }
    case "intro-next":
      ctx.introNext();
      break;
    case "intro-prev":
      ctx.introPrev();
      break;
    case "intro-skip":
      ctx.introSkip();
      break;
    case "intro-goto": {
      const raw = Number(btn.dataset["step"]);
      if (raw === 0 || raw === 1 || raw === 2) ctx.introGoto(raw);
      break;
    }
    case "replay-intro":
      ctx.replayIntroAndTutorial();
      break;
    case "tutorial-dismiss":
      ctx.dismissTutorial();
      break;
    case "tutorial-focus": {
      const step = ctx.getTutorialStep();
      if (step === "open_senate") {
        ctx.setSenateTab("grants");
        ctx.openModal("senate");
      } else if (step === "expand_city") {
        ctx.toggleBuildTray();
      } else if (step === "open_merge") {
        ctx.setBuildTrayOpen(false);
        if (ctx.snapshot?.selected !== null) ctx.onCommand({ cmd: "clear_selection" });
        ctx.onCommand({ cmd: "set_tool", tool: "merge_block" });
        ctx.refreshDock();
      } else if (step === "raise_rent" && ctx.snapshot?.selected?.owner === "player") {
        const greedy = document.querySelector<HTMLElement>('[data-action="rent-tier"][data-tier="greedy"]');
        greedy?.focus();
      } else {
        ctx.focusGoal();
      }
      break;
    }
    case "save-slot": {
      const s = Number(btn.dataset["slot"]);
      if (s === 1 || s === 2 || s === 3) {
        if (ctx.onSaveSlot(s)) {
          ctx.setSettingsStatus(ctx.locale === "de" ? `Slot ${s} gespeichert.` : `Saved to Slot ${s}.`);
        }
      }
      break;
    }
    case "load-slot": {
      const s = Number(btn.dataset["slot"]);
      if (s === 1 || s === 2 || s === 3) {
        const ok = ctx.onLoadSlot(s);
        if (ok) {
          ctx.openModal(null);
          ctx.pushLocalToast(ctx.locale === "de" ? `Slot ${s} geladen.` : `Loaded Slot ${s}.`);
        } else {
          ctx.setSettingsStatus(getCopy(ctx.locale).settings.importFail);
        }
      }
      break;
    }
    case "cancel-tool":
      ctx.setBuildTrayOpen(false);
      ctx.clearHoverPreview();
      ctx.onCommand({ cmd: "set_tool", tool: "inspect" });
      ctx.refreshDock();
      break;
    case "auction-bid":
      ctx.onCommand({ cmd: "auction_bid" });
      break;
    case "auction-pass":
      ctx.onCommand({ cmd: "auction_pass" });
      ctx.openModal(null);
      break;
    case "toggle-build":
      ctx.toggleBuildTray();
      break;
    case "toggle-senate":
      if ((ctx.snapshot?.unlock_stage ?? 1) >= 4) {
        ctx.toggleModal("senate");
      }
      break;
    case "close-modal":
      ctx.openModal(null);
      break;
    case "senate-tab": {
      const tab = btn.dataset["tab"];
      if (tab === "grants" || tab === "decrees" || tab === "empire") {
        ctx.setSenateTab(tab);
      }
      break;
    }
    case "tool": {
      const tool = btn.dataset["tool"] as ToolMode | undefined;
      if (tool === undefined) break;
      const current = ctx.snapshot?.active_tool ?? "inspect";
      const next: ToolMode = current === tool && tool !== "inspect" ? "inspect" : tool;
      if (!isBuildTool(next)) ctx.setBuildTrayOpen(false);
      if (next === "inspect") ctx.clearHoverPreview();
      if (next === "merge_block" && ctx.snapshot?.selected !== null) {
        ctx.onCommand({ cmd: "clear_selection" });
      }
      ctx.onCommand({ cmd: "set_tool", tool: next });
      ctx.refreshDock();
      break;
    }
    case "close-inspector":
      ctx.onCommand({ cmd: "clear_selection" });
      break;
    case "buy-neutral": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "buy_neutral", id });
      break;
    }
    case "sell-building": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "sell_building", id });
      break;
    }
    case "rent-tier": {
      const id = Number(btn.dataset["id"]);
      const tier = btn.dataset["tier"] as RentTier | undefined;
      if (Number.isFinite(id) && tier !== undefined) {
        ctx.onCommand({ cmd: "set_rent_tier", id, tier });
      }
      break;
    }
    case "set-tenant-group": {
      const id = Number(btn.dataset["id"]);
      const group = btn.dataset["group"];
      if (
        Number.isFinite(id) &&
        (group === "locals" || group === "creatives" || group === "expats")
      ) {
        ctx.onCommand({ cmd: "set_tenant_group", id, group });
      }
      break;
    }
    case "set-courtyard-spec": {
      const id = Number(btn.dataset["id"]);
      const spec = btn.dataset["spec"];
      if (
        Number.isFinite(id) &&
        (spec === "garden" || spec === "concierge" || spec === "microlofts")
      ) {
        ctx.onCommand({ cmd: "set_courtyard_spec", id, spec });
      }
      break;
    }
    case "take-loan": {
      const raw = Number(btn.dataset["amount"]);
      const amount = Number.isFinite(raw) && raw > 0 ? Math.round(raw) : 50_000;
      ctx.onCommand({ cmd: "take_loan", amount_eur: amount });
      break;
    }
    case "repay-loan": {
      const raw = Number(btn.dataset["amount"]);
      const amount = Number.isFinite(raw) && raw > 0 ? Math.round(raw) : 50_000;
      ctx.onCommand({ cmd: "repay_loan", amount_eur: amount });
      break;
    }
    case "renovate": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "luxury_renovate", id });
      break;
    }
    case "furnished": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "toggle_furnished_loophole", id });
      break;
    }
    case "vacation-rental": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "toggle_vacation_rental", id });
      break;
    }
    case "throttle-heat": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "toggle_throttle_heat", id });
      break;
    }
    case "toggle-cash-front": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "toggle_cash_front", id });
      break;
    }
    case "buyout-rival": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "buyout_rival", id });
      break;
    }
    case "sabotage-rival": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "sabotage_rival", id });
      break;
    }
    case "repair": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "repair_building", id });
      break;
    }
    case "open-court": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) {
        ctx.clearSuppressedCourt();
        ctx.onCommand({ cmd: "open_court_case", building_id: id });
      }
      break;
    }
    case "claim-subsidy": {
      const id = btn.dataset["id"];
      if (id !== undefined) {
        ctx.onCommand({ cmd: "claim_subsidy", subsidy_id: id });
        flashSenateStamp(btn, "GENEHMIGT");
      }
      break;
    }
    case "toggle-decree": {
      const id = btn.dataset["id"];
      if (id !== undefined) {
        ctx.onCommand({ cmd: "toggle_decree", decree_id: id });
        flashSenateStamp(btn, "VERTRAULICH");
      }
      break;
    }
    case "annex-reserve": {
      ctx.onCommand({ cmd: "annex_reserve" });
      flashSenateStamp(btn, "UMGEWIDMET");
      break;
    }
    case "build-east-bridge": {
      ctx.onCommand({ cmd: "build_east_bridge" });
      flashSenateStamp(btn, "BRÜCKE OST");
      break;
    }
    case "claim-city-charter": {
      ctx.onCommand({ cmd: "claim_city_charter" });
      flashSenateStamp(btn, "STADTPLANER");
      break;
    }
    case "expand-borough": {
      const sc = btn.dataset["scenario"];
      if (sc === "kreuz_kiez" || sc === "mitte_spitze" || sc === "ost_platte") {
        ctx.openModal(null);
        ctx.onCommand({ cmd: "expand_to_borough", scenario: sc });
      }
      break;
    }
    case "open-pivot": {
      ctx.openModal("pivot");
      break;
    }
    case "open-auction": {
      ctx.openModal("auction");
      break;
    }
    case "focus-auction": {
      const tx = Number(btn.dataset["x"]);
      const tz = Number(btn.dataset["z"]);
      ctx.openModal(null);
      if (Number.isFinite(tx) && Number.isFinite(tz)) {
        ctx.onFocusWorld((tx + 0.5) * TILE_SIZE_M, (tz + 0.5) * TILE_SIZE_M);
      }
      break;
    }
    case "select-pivot": {
      const p = btn.dataset["pivot"];
      if (
        p === "jersey_briefkasten" ||
        p === "esg_greenwashing" ||
        p === "eigenbedarf_kanzlei" ||
        p === "airbnb_schattenflotte" ||
        p === "kiez_maezen" ||
        p === "beton_syndikat"
      ) {
        ctx.openModal(null);
        ctx.onCommand({ cmd: "select_boardroom_pivot", pivot: p });
      }
      break;
    }
    case "lobby-faction": {
      const faction = btn.dataset["faction"];
      if (
        faction === "tenants" ||
        faction === "senate" ||
        faction === "investors" ||
        faction === "creatives"
      ) {
        ctx.onCommand({ cmd: "lobby_faction", faction });
      }
      break;
    }
    case "set-all-upkeep": {
      const pct = Number(btn.dataset["pct"]);
      if (pct === 50 || pct === 85 || pct === 115) {
        ctx.onCommand({ cmd: "set_all_infra_stance", percent: pct });
      }
      break;
    }
    case "skim-offshore":
      ctx.onCommand({ cmd: "skim_to_offshore", amount_eur: 25_000 });
      break;
    case "flee-offshore":
      ctx.onCommand({ cmd: "flee_to_offshore" });
      break;
    case "court-choice": {
      const idx = Number(btn.dataset["index"]);
      if (idx === 0 || idx === 1 || idx === 2) {
        ctx.onCommand({ cmd: "resolve_court_choice", choice_index: idx });
      }
      break;
    }
    case "court-round2": {
      const r2 = btn.dataset["r2"] as CourtRound2Action | undefined;
      if (r2 === "appeal_bribe" || r2 === "appeal_loophole" || r2 === "settle") {
        ctx.onCommand({ cmd: "court_appeal_or_settle", action: r2 });
      }
      break;
    }
    case "dilemma-choice": {
      const idx = Number(btn.dataset["index"]);
      if (idx === 0 || idx === 1 || idx === 2) {
        ctx.onCommand({ cmd: "resolve_dilemma", choice_index: idx });
      }
      break;
    }
    case "disaster-choice": {
      const idx = Number(btn.dataset["index"]);
      if (idx === 0 || idx === 1) {
        ctx.onCommand({ cmd: "resolve_disaster", choice_index: idx });
      }
      break;
    }
    case "protest-method": {
      const method = btn.dataset["method"] as ProtestMethod | undefined;
      if (method !== undefined) ctx.onCommand({ cmd: "resolve_protest", method });
      break;
    }
    case "jump-tile": {
      const tx = Number(btn.dataset["tx"]);
      const tz = Number(btn.dataset["tz"]);
      if (Number.isFinite(tx) && Number.isFinite(tz)) {
        ctx.onFocusWorld((tx + 0.5) * TILE_SIZE_M, (tz + 0.5) * TILE_SIZE_M);
      }
      break;
    }
    case "world-pin": {
      const id = Number(btn.dataset["id"]);
      const wx = Number(btn.dataset["wx"]);
      const wz = Number(btn.dataset["wz"]);
      if (Number.isFinite(wx) && Number.isFinite(wz)) ctx.onFocusWorld(wx, wz);
      if (Number.isFinite(id) && id > 0) ctx.onCommand({ cmd: "select_building", id });
      break;
    }
    case "select-building-overlay": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id) && id > 0) {
        if (ctx.snapshot !== null && ctx.snapshot.active_tool !== "inspect") {
          ctx.setBuildTrayOpen(false);
          ctx.onCommand({ cmd: "set_tool", tool: "inspect" });
          ctx.refreshDock();
        }
        ctx.onCommand({ cmd: "select_building", id });
      }
      break;
    }
    case "merge-hint": {
      const tx = Number(btn.dataset["tx"]);
      const tz = Number(btn.dataset["tz"]);
      if (Number.isFinite(tx) && Number.isFinite(tz)) {
        ctx.setBuildTrayOpen(false);
        ctx.clearHoverPreview();
        ctx.onCommand({ cmd: "tile_action", x: tx, z: tz });
      }
      break;
    }
    case "dismiss-toast": {
      const id = Number(btn.dataset["id"]);
      if (Number.isFinite(id)) ctx.onCommand({ cmd: "dismiss_ticker_toast", toast_id: id });
      break;
    }
    case "dismiss-banter":
      ctx.dismissBanter();
      break;
    case "save-now":
      ctx.setSettingsStatus(ctx.onSaveNow() ? getCopy(ctx.locale).settings.savedOk : "");
      break;
    case "export-save":
      ctx.onExportSave();
      break;
    case "import-save":
      ctx.triggerImportFile();
      break;
    case "set-font-size": {
      const sz = btn.dataset["size"];
      if (isFontSizePref(sz)) {
        ctx.setFontSize(sz);
      }
      break;
    }
    case "inspector-tab": {
      const t = btn.dataset["tab"];
      if (t === "rent" || t === "upgrades") {
        ctx.setInspectorTab(t);
      }
      break;
    }
    case "sandbox-tool": {
      const a = btn.dataset["toolAction"];
      if (
        a === "add_cash" ||
        a === "calm_city" ||
        a === "cycle_market" ||
        a === "unlock_masterplan" ||
        a === "trigger_chaos"
      ) {
        ctx.onCommand({ cmd: "sandbox_action", action: a });
        if (a === "trigger_chaos") ctx.openModal(null);
      }
      break;
    }
    default:
      break;
  }
}

export interface HudDomEventTargets {
  readonly hudRoot: HTMLElement;
  readonly modalBackdropEl: HTMLElement;
  readonly modalHostEl: HTMLElement;
  readonly dockWrapEl: HTMLElement;
  readonly importInputEl: HTMLInputElement;
  readonly onUiClick: () => void;
  readonly onCloseModal: () => void;
  readonly onCloseLedger: () => void;
  readonly isLedgerOpen: () => boolean;
  readonly onCloseRoadmap: () => void;
  readonly isRoadmapOpen: () => boolean;
  readonly onCloseLegend: () => void;
  readonly isLegendOpen: () => boolean;
  readonly onAction: (btn: HTMLElement) => void;
  readonly onPersonaNameInput: (value: string) => void;
  readonly onVolumeInput: (ch: keyof import("./types.js").AudioVolumes, value01: number) => void;
  readonly onSetDraggingSlider: (dragging: boolean) => void;
  readonly onShowDockTip: (text: string) => void;
  readonly onHideDockTip: () => void;
  readonly onImportFileText: (text: string) => void;
}

export function bindHudDomEvents(t: HudDomEventTargets): void {
  t.hudRoot.addEventListener(
    "error",
    (ev: Event) => {
      const target = ev.target;
      if (target instanceof HTMLImageElement && target.classList.contains("portrait-img")) {
        target.parentElement?.classList.add("is-broken");
      }
    },
    true,
  );

  t.hudRoot.addEventListener("click", (ev: MouseEvent) => {
    const target = ev.target;
    if (!(target instanceof Element)) return;
    if (target === t.modalBackdropEl) {
      t.onUiClick();
      t.onCloseModal();
      return;
    }
    const btn = target.closest<HTMLElement>("[data-action]");
    if (
      t.isLedgerOpen() &&
      target.closest("#ledger-popover") === null &&
      target.closest('[data-action="toggle-ledger"]') === null
    ) {
      t.onCloseLedger();
    }
    if (
      t.isRoadmapOpen() &&
      target.closest("#roadmap-popover") === null &&
      target.closest('[data-action="toggle-roadmap"]') === null
    ) {
      t.onCloseRoadmap();
    }
    if (
      t.isLegendOpen() &&
      target.closest("#legend-popover") === null &&
      target.closest('[data-action="toggle-legend"]') === null
    ) {
      t.onCloseLegend();
    }
    if (btn === null) return;
    if (btn instanceof HTMLButtonElement && btn.disabled) return;
    if (btn.getAttribute("aria-disabled") === "true") return;
    t.onAction(btn);
  });

  t.hudRoot.addEventListener("input", (ev: Event) => {
    const target = ev.target;
    if (!(target instanceof HTMLInputElement)) return;
    if (target.id === "persona-name-input") {
      t.onPersonaNameInput(target.value);
      return;
    }
    if (target.dataset["action"] !== "volume-slider") return;
    const ch = target.dataset["channel"] as keyof import("./types.js").AudioVolumes | undefined;
    if (ch === undefined) return;
    const pct = Math.max(0, Math.min(100, Math.round(Number(target.value))));
    const readout = t.modalHostEl.querySelector<HTMLElement>(`[data-volume-readout="${ch}"]`);
    if (readout !== null) readout.textContent = `${pct}%`;
    t.onVolumeInput(ch, pct / 100);
  });

  t.hudRoot.addEventListener("pointerdown", (ev: PointerEvent) => {
    if (ev.target instanceof HTMLInputElement && ev.target.type === "range") {
      t.onSetDraggingSlider(true);
    }
  });
  window.addEventListener("pointerup", () => t.onSetDraggingSlider(false));

  const onTipOver = (ev: Event): void => {
    const target = ev.target;
    if (!(target instanceof Element)) return;
    const tip = target.closest<HTMLElement>("[data-tip]")?.dataset["tip"];
    if (tip !== undefined && tip.length > 0) t.onShowDockTip(tip);
  };
  t.dockWrapEl.addEventListener("pointerover", onTipOver);
  t.dockWrapEl.addEventListener("focusin", onTipOver);
  t.dockWrapEl.addEventListener("pointerleave", t.onHideDockTip);
  t.dockWrapEl.addEventListener("focusout", t.onHideDockTip);

  t.importInputEl.addEventListener("change", () => {
    const file = t.importInputEl.files?.[0];
    t.importInputEl.value = "";
    if (file !== undefined) {
      void file.text().then(t.onImportFileText);
    }
  });

  window.addEventListener("pointerdown", (ev: PointerEvent) => {
    const target = ev.target;
    const isEl = target instanceof Element;
    if (
      t.isLedgerOpen() &&
      (!isEl ||
        (target.closest("#ledger-popover") === null &&
          target.closest('[data-action="toggle-ledger"]') === null))
    ) {
      t.onCloseLedger();
    }
    if (
      t.isRoadmapOpen() &&
      (!isEl ||
        (target.closest("#roadmap-popover") === null &&
          target.closest('[data-action="toggle-roadmap"]') === null))
    ) {
      t.onCloseRoadmap();
    }
    if (
      t.isLegendOpen() &&
      (!isEl ||
        (target.closest("#legend-popover") === null &&
          target.closest('[data-action="toggle-legend"]') === null))
    ) {
      t.onCloseLegend();
    }
  });
}

function flashSenateStamp(anchor: HTMLElement, label: string): void {
  const modal = anchor.closest(".modal-senate") ?? document.querySelector(".modal-senate");
  if (!(modal instanceof HTMLElement)) return;
  const stamp = document.createElement("div");
  stamp.className = "senate-stamp-slam";
  stamp.setAttribute("aria-hidden", "true");
  stamp.textContent = label;
  modal.appendChild(stamp);
  window.setTimeout(() => {
    stamp.remove();
  }, 900);
}
