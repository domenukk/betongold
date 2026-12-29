import { renderTrophyModalHtml } from "./achievements.js";
import { renderBoardroomPivotModalHtml } from "./empire_ui.js";
import { bindHudDomEvents, dispatchHudAction } from "./hud_actions.js";
import {
  computeInspectorKey,
  computeSenateModalKey,
  computeTopBarKey,
  isEndgamePhase,
  reconcileAutoModal,
  renderRoadmapPopoverHtml,
  renderStageBannerHtml,
  resolveGoalFocus,
  type SuppressedModalState,
} from "./hud_depth.js";
import { computeMetricPopoverKey, renderMetricPopoverHtml, type MetricInfoTopic } from "./metric_info.js";
import { HudOnboardingController } from "./hud_onboarding.js";
import {
  renderMenuModalHtml,
  renderNewspaperHtml,
  renderSenateModalHtml,
  renderTitleHtml,
} from "./hud_panels.js";
import {
  renderAuctionModalHtml,
  renderBanterHtml,
  renderCourtModalV2Html,
  renderDilemmaModalHtml,
} from "./hud_panels_v2.js";
import {
  filterVisibleToasts,
  renderBuildTrayHtml,
  renderCrisisBannerHtml,
  renderDockHtml,
  renderHoverPreviewHtml,
  renderInspectorHtml,
  renderMinimapHeatmapStripHtml,
  renderToastsHtml,
  renderTopBarHtml,
  type LocalToastEntry,
} from "./hud_views.js";
import { escapeHtml, formatBuildingAddress, getCopy } from "./i18n.js";
import { collectUiSummary, WorldOverlayLayer } from "./hud_overlays.js";
import { ICONS } from "./icons.js";
import { MinimapController } from "./minimap.js";
import { applyPersonaNameToDom, cyclePersonaTrait, getPresetPersona, personaForArchetype, personaRenderKey, rollRandomPersona } from "./personas.js";
import { applyFontSizeToDom, loadFontSizePref, pickLoadingTip, replaceHtmlPreservingScroll, saveFontSizePref, type FontSizePref } from "./ui_prefs.js";
import {
  GRID_SIZE,
  isBuildTool,
  TILE_SIZE_M,
  type Archetype,
  type AudioVolumes,
  type CameraMode,
  type Difficulty,
  type HeatmapMode,
  type HudSnapshot,
  type LightingMood,
  type Locale,
  type MarketPhase,
  type ModalId,
  type OverlayFramePayload,
  type PlayerPersona,
  type RunMutator,
  type SaveSlotMeta,
  type ScenarioId,
  type SenateTabId,
  type SimCommand,
  type UiSummary,
} from "./types.js";

const BANTER_DURATION_MS = 4_500;
const PHASE_PULSE_DURATION_MS = 1_400;
const STAGE_BANNER_DURATION_MS = 2_500;

export interface HudCallbacks {
  onCommand(cmd: SimCommand): void;
  onStartGame(archetype: Archetype, difficulty: Difficulty, sandbox: boolean, scenario: ScenarioId, mutator: RunMutator, dailySeed: boolean): void;
  onStartInSlot(slot: 1 | 2 | 3, archetype: Archetype, difficulty: Difficulty, sandbox: boolean, scenario: ScenarioId, mutator: RunMutator, dailySeed: boolean): void;
  onPersonaChanged(persona: PlayerPersona): void;
  onContinueGame(): void;
  onCycleHeatmap(): void;
  onSetMood(mood: LightingMood): void;
  onSetCamera(camera: CameraMode): void;
  onSetHeatmap(heatmap: HeatmapMode): void;
  onFocusWorld(worldX: number, worldZ: number): void;
  onSetLocale(locale: Locale): void;
  onToggleMute(): void;
  onVolumeChange(channel: keyof AudioVolumes, value: number): void;
  onSaveNow(): boolean;
  onSaveSlot(slot: 1 | 2 | 3): boolean;
  onLoadSlot(slot: 1 | 2 | 3): boolean;
  onExportSave(): void;
  onImportSaveText(json: string): boolean;
  onToggleFullscreen(): void;
  onSetEdgeScroll(enabled: boolean): void;
  onUiClick(): void;
  onModalChanged(modal: ModalId | null): void;
  onPersistAchievementsMask(mask: number): void;
  onMarkIntroSeen(): void;
  onPersistTutorialDismissed(dismissed: boolean): void;
  onAchievementUnlocked(): void;
  onIntroChanged(open: boolean): void;
}

export interface HudInitOptions {
  readonly locale: Locale; readonly cleanHud: boolean; readonly hasSave: boolean;
  readonly autosaveMeta: SaveSlotMeta | null; readonly saveSlots: readonly (SaveSlotMeta | null)[];
  readonly activeSlot: 1 | 2 | 3 | null; readonly persona: PlayerPersona;
  readonly persistentStorage: boolean; readonly volumes: AudioVolumes; readonly muted: boolean;
  readonly edgeScrollEnabled: boolean; readonly isTouchDevice: boolean;
  readonly seenIntro: boolean; readonly tutorialDismissed: boolean; readonly lifetimeMask: number;
}

function mustEl<T extends Element>(id: string): T {
  const el = document.getElementById(id);
  if (el === null) {
    throw new Error(`BETONGOLD: missing required DOM element #${id}`);
  }
  return el as unknown as T;
}

export class HudController {
  private readonly cb: HudCallbacks;
  private readonly onboarding: HudOnboardingController;
  private readonly hudRoot: HTMLElement; private readonly vignetteEl: HTMLElement;
  private readonly overlays: WorldOverlayLayer; private readonly hoverPreviewEl: HTMLElement;
  private readonly topBarEl: HTMLElement; private readonly ledgerEl: HTMLElement;
  private readonly roadmapEl: HTMLElement; private readonly stageBannerEl: HTMLElement;
  private readonly banterStripEl: HTMLElement; private readonly crisisBannerEl: HTMLElement;
  private readonly toastStackEl: HTMLElement; private readonly minimapWrapEl: HTMLElement;
  private readonly minimapHeatStripEl: HTMLElement;
  private readonly minimap: MinimapController; private readonly inspectorEl: HTMLElement;
  private readonly dockWrapEl: HTMLElement; private readonly dockTooltipEl: HTMLElement;
  private readonly buildTrayEl: HTMLElement; private readonly bottomDockEl: HTMLElement;
  private readonly modalBackdropEl: HTMLElement; private readonly modalHostEl: HTMLElement;
  private readonly newspaperEl: HTMLElement; private readonly titleEl: HTMLElement;
  private readonly importInputEl: HTMLInputElement; private readonly recoveryEl: HTMLElement;
  private readonly curtainEl: HTMLElement; private readonly curtainFillEl: HTMLElement;
  private readonly curtainStatusEl: HTMLElement; private readonly curtainNoteEl: HTMLElement;
  private readonly curtainTaglineEl: HTMLElement; private readonly curtainPctEl: HTMLElement | null;
  private fontSize: FontSizePref = loadFontSizePref();
  private curtainTipIdx = 0; private curtainTipTimer: number | null = null;

  private locale: Locale; private cleanHud: boolean; private hasSave: boolean;
  private autosaveMeta: SaveSlotMeta | null; private saveSlots: readonly (SaveSlotMeta | null)[];
  private persistentStorage: boolean; private volumes: AudioVolumes; private muted: boolean;
  private edgeScrollEnabled: boolean; private isTouchDevice: boolean; private settingsStatus = "";
  private selectedArchetype: Archetype = "rent_shark"; private selectedDifficulty: Difficulty = "standard";
  private selectedScenario: ScenarioId = "kreuz_kiez"; private selectedMutator: RunMutator = "none"; private dailySeed = false; private selectedSandbox = false;
  private titleOptionsOpen = false; private titleSavesOpen = false; private menuNewGameOpen = false;
  private persona: PlayerPersona; private personaEditorOpen = false; private personaRollSeq = 1;
  private activeSlot: 1 | 2 | 3 | null;
  private activeModal: ModalId | null = null; private senateTab: SenateTabId = "grants";
  private inspectorTab: "rent" | "upgrades" = "rent"; private lastInspectedId: number | null = null;
  private buildTrayOpen = false; private curtainActive = true;
  private readonly suppressed: SuppressedModalState = { courtId: null, dilemmaId: null, auctionId: null, pivotSig: null };
  private dismissedBanterId: number | null = null; private banterShownId: number | null = null;
  private banterExpiresAt = 0; private draggingSlider = false;
  private pendingFocusBuildingId: number | null = null; private hasOverlaySync = false;
  private lastOverlay: OverlayFramePayload | null = null; private lastCashEur: number | null = null;
  private lastReferendumPct: number | null = null; private unrestPulseUntil = 0;
  private ledgerTopic: MetricInfoTopic | null = null; private roadmapOpen = false;
  private stageBannerStage: number | null = null; private stageBannerExpiresAt = 0;
  private lastMarketPhase: MarketPhase | null = null; private marketPhasePulseUntil = 0;
  private seenBuildPulse = false; private seenMergePulse = false; private seenSenatePulse = false;
  private cursorX = 0; private cursorY = 0; private hasCursor = false;

  private lastSnapshot: HudSnapshot | null = null;
  private lastTopKey = ""; private lastDockKey = ""; private lastBuildTrayKey = "";
  private lastInspectorKey = ""; private lastCrisisKey = ""; private lastToastKey = "";
  private lastModalKey = ""; private lastModalScope = ""; private lastNewspaperKey = ""; private lastTitleKey = "";
  private lastPreviewKey = ""; private lastLedgerKey = ""; private lastRoadmapKey = "";
  private lastTooltipText = ""; private lastBanterKey = ""; private lastMinimapStripKey = "";

  private readonly localToasts: LocalToastEntry[] = [];
  private nextLocalToastId = -1;

  public constructor(callbacks: HudCallbacks, opts: HudInitOptions) {
    this.cb = callbacks;
    this.locale = opts.locale;
    this.cleanHud = opts.cleanHud;
    this.hasSave = opts.hasSave;
    this.autosaveMeta = opts.autosaveMeta; this.saveSlots = [...opts.saveSlots];
    this.activeSlot = opts.activeSlot; this.persona = opts.persona;
    this.persistentStorage = opts.persistentStorage; this.volumes = { ...opts.volumes };
    this.muted = opts.muted;
    this.edgeScrollEnabled = opts.edgeScrollEnabled;
    this.isTouchDevice = opts.isTouchDevice;

    this.hudRoot = mustEl("hud-root");
    this.vignetteEl = mustEl("stage1-vignette");
    this.overlays = new WorldOverlayLayer(
      {
        synergySvgEl: mustEl<SVGSVGElement>("synergy-svg"),
        ownerBadgesEl: mustEl("owner-badges"),
        mergeHintsEl: mustEl("merge-hints"),
        pinsEl: mustEl("world-pins"),
        popupsEl: mustEl("floating-popups"),
        beaconEl: mustEl("beacon-layer"),
        hoverTagEl: mustEl("hover-tag-layer"),
      },
      this.locale,
    );
    this.hoverPreviewEl = mustEl("hover-preview"); this.topBarEl = mustEl("top-bar");
    this.ledgerEl = mustEl("ledger-popover"); this.roadmapEl = mustEl("roadmap-popover");
    this.stageBannerEl = mustEl("stage-banner"); this.banterStripEl = mustEl("banter-strip");
    this.crisisBannerEl = mustEl("crisis-banner"); this.toastStackEl = mustEl("toast-stack");
    this.minimapWrapEl = mustEl("minimap-wrap"); this.minimapHeatStripEl = mustEl("minimap-heat-strip");
    this.minimap = new MinimapController(
      mustEl<HTMLCanvasElement>("minimap-canvas"),
      mustEl("minimap-label"),
      (wx, wz) => this.cb.onFocusWorld(wx, wz),
    );
    this.minimap.setLocale(this.locale);
    this.inspectorEl = mustEl("inspector-panel"); this.dockWrapEl = mustEl("bottom-dock-wrap");
    this.dockTooltipEl = mustEl("dock-tooltip"); this.buildTrayEl = mustEl("build-tray");
    this.bottomDockEl = mustEl("bottom-dock"); this.modalBackdropEl = mustEl("modal-backdrop");
    this.modalHostEl = mustEl("modal-host"); this.newspaperEl = mustEl("newspaper-overlay");
    this.titleEl = mustEl("title-overlay"); this.importInputEl = mustEl<HTMLInputElement>("save-import-input");
    this.recoveryEl = mustEl("recovery-banner"); this.curtainEl = mustEl("loading-curtain");
    this.curtainFillEl = mustEl("curtain-progress-fill"); this.curtainStatusEl = mustEl("curtain-status");
    this.curtainNoteEl = mustEl("curtain-note"); this.curtainTaglineEl = mustEl("curtain-tagline");
    this.curtainPctEl = document.getElementById("curtain-pct");
    applyFontSizeToDom(this.fontSize);
    this.curtainNoteEl.textContent = pickLoadingTip(0, this.locale);
    this.curtainTipTimer = window.setInterval(() => {
      if (!this.curtainActive) return;
      this.curtainTipIdx += 1;
      this.curtainNoteEl.textContent = pickLoadingTip(this.curtainTipIdx, this.locale);
    }, 3_500);
    this.onboarding = new HudOnboardingController(
      {
        onPersistAchievementsMask: (m) => this.cb.onPersistAchievementsMask(m),
        onMarkIntroSeen: () => this.cb.onMarkIntroSeen(),
        onPersistTutorialDismissed: (d) => this.cb.onPersistTutorialDismissed(d),
        onAchievementUnlocked: () => this.cb.onAchievementUnlocked(),
        onIntroChanged: (open) => {
          if (this.lastOverlay !== null) this.flushOverlays(this.lastOverlay);
          this.cb.onIntroChanged(open);
        },
        onTopBarDirty: () => { this.lastTopKey = ""; if (this.lastSnapshot !== null) this.renderTopBar(this.lastSnapshot); },
        onTitleDirty: () => { this.lastTitleKey = ""; this.renderTitle(); },
        onTrophyModalDirty: () => { if (this.activeModal === "trophies") { this.lastModalKey = ""; this.renderModal(); } },
      },
      { locale: opts.locale, seenIntro: opts.seenIntro, tutorialDismissed: opts.tutorialDismissed, lifetimeMask: opts.lifetimeMask, isTouchDevice: opts.isTouchDevice },
    );

    this.applyCleanHudClass();
    this.bindEvents();
    this.updateCurtainCopy();
  }

  public isCurtainActive(): boolean { return this.curtainActive; }
  public isCleanHud(): boolean { return this.cleanHud; }
  public getLocale(): Locale { return this.locale; }
  public getActiveModal(): ModalId | null { return this.activeModal; }
  public isBuildTrayOpen(): boolean { return this.buildTrayOpen; }
  public isTitleVisible(): boolean { return this.lastSnapshot === null || this.lastSnapshot.phase === "title"; }
  public isEndgameVisible(): boolean { return this.lastSnapshot !== null && isEndgamePhase(this.lastSnapshot.phase); }
  public isIntroOpen(): boolean { return this.onboarding.isIntroOpen(); }
  public isPopoverOpen(): boolean { return this.ledgerTopic !== null || this.roadmapOpen || this.onboarding.isLegendOpen(); }
  public nextIntro(): void { this.onboarding.nextIntro(); }
  public prevIntro(): void { this.onboarding.prevIntro(); }
  public skipIntro(): void { this.onboarding.skipIntro(); }
  public getAchievementsMask(): number { return (this.onboarding.getLifetimeMask() | this.onboarding.getRunMask()) >>> 0; }
  public getTutorialStep(): string | null { return this.onboarding.getTutorialStep(); }
  public maybeOpenIntro(sandbox: boolean): boolean {
    if (!this.onboarding.shouldAutoOpenIntro(sandbox, this.cleanHud)) return false;
    this.onboarding.openIntro(true);
    return true;
  }

  public setEdgeScrollDisplay(enabled: boolean, isTouch: boolean): void {
    if (this.edgeScrollEnabled === enabled && this.isTouchDevice === isTouch) return;
    this.edgeScrollEnabled = enabled;
    this.isTouchDevice = isTouch;
    if (this.activeModal === "menu") {
      this.lastModalKey = "";
      this.renderModal();
    }
  }

  public setSaveState(hasSave: boolean, autosaveMeta: SaveSlotMeta | null, saveSlots: readonly (SaveSlotMeta | null)[], activeSlot: 1 | 2 | 3 | null): void {
    this.hasSave = hasSave; this.autosaveMeta = autosaveMeta; this.saveSlots = [...saveSlots]; this.activeSlot = activeSlot;
    this.lastTitleKey = ""; this.renderTitle();
    if (this.activeModal === "menu") { this.lastModalKey = ""; this.renderModal(); }
  }

  public setPersona(persona: PlayerPersona): void {
    this.persona = persona; this.lastTitleKey = ""; this.renderTitle();
  }

  public setLocale(locale: Locale): void {
    if (this.locale === locale) return;
    this.locale = locale;
    document.documentElement.lang = locale;
    this.minimap.setLocale(locale);
    this.overlays.setLocale(locale);
    this.onboarding.setLocale(locale);
    this.invalidateAllKeys();
    this.updateCurtainCopy();
    this.renderAll();
    if (this.lastOverlay !== null) this.flushOverlays(this.lastOverlay);
  }

  public setCleanHud(enabled: boolean): void {
    if (this.cleanHud === enabled) return;
    this.cleanHud = enabled; this.applyCleanHudClass(); this.onboarding.setCleanHud(enabled);
    if (enabled) this.overlays.clearAll();
  }
  public setAudioDisplay(volumes: AudioVolumes, muted: boolean): void {
    this.volumes = { ...volumes }; this.muted = muted; this.lastTopKey = "";
    if (this.lastSnapshot !== null) this.renderTopBar(this.lastSnapshot);
  }
  public setCurtainProgress(pct: number, status: string, note = ""): void {
    const clamped = Math.max(0, Math.min(100, pct));
    this.curtainFillEl.style.width = `${clamped.toFixed(1)}%`;
    if (this.curtainPctEl !== null) this.curtainPctEl.textContent = `${Math.round(clamped)}%`;
    this.curtainStatusEl.textContent = status;
    if (note.length > 0) this.curtainNoteEl.textContent = note;
  }

  public dismissCurtain(): void {
    if (!this.curtainActive) return;
    this.curtainActive = false;
    if (this.curtainTipTimer !== null) { window.clearInterval(this.curtainTipTimer); this.curtainTipTimer = null; }
    this.curtainEl.setAttribute("aria-busy", "false");
    this.curtainEl.classList.add("is-done");
    this.onboarding.setUiState(this.buildTrayOpen, this.activeModal, false);
    this.renderAll();
    if (this.lastOverlay !== null) this.flushOverlays(this.lastOverlay);
  }

  public showRecoveryBanner(message: string): void {
    this.recoveryEl.innerHTML = `${ICONS.warning()} <span>${escapeHtml(message)}</span>`;
    this.recoveryEl.classList.remove("is-hidden");
  }

  public hideRecoveryBanner(): void {
    this.recoveryEl.classList.add("is-hidden");
  }

  public pushLocalToast(text: string): void {
    this.localToasts.push({
      id: this.nextLocalToastId,
      text,
      expiresAt: performance.now() + 3_200,
    });
    this.nextLocalToastId -= 1;
    while (this.localToasts.length > 2) {
      this.localToasts.shift();
    }
    this.lastToastKey = "";
    if (this.lastSnapshot !== null) {
      this.renderToasts(this.lastSnapshot);
    }
  }

  public setCursorScreenPos(x: number, y: number): void {
    this.cursorX = x;
    this.cursorY = y;
    this.hasCursor = true;
    this.positionHoverPreview();
  }

  public clearCursor(): void {
    this.hasCursor = false;
    this.hoverPreviewEl.classList.add("is-hidden");
    this.hoverPreviewEl.setAttribute("aria-hidden", "true");
  }

  /** Strict N×N modal exclusivity: opening any modal closes every other modal. */
  public openModal(modal: ModalId | null): void {
    if (modal === "court" && (this.lastSnapshot === null || this.lastSnapshot.active_court === null)) return;
    if (modal === "dilemma" && (this.lastSnapshot === null || this.lastSnapshot.active_dilemma === null)) return;
    if (modal === "auction" && (this.lastSnapshot === null || this.lastSnapshot.active_auction === null)) return;
    if (
      modal === "pivot" &&
      (this.lastSnapshot === null ||
        !(this.lastSnapshot.reserve?.pending_pivots ?? []).some((p) => p !== null))
    ) {
      return;
    }
    if (modal === null) {
      if (this.activeModal === "court" && this.lastSnapshot?.active_court != null) this.suppressed.courtId = this.lastSnapshot.active_court.building_id;
      if (this.activeModal === "dilemma" && this.lastSnapshot?.active_dilemma != null) this.suppressed.dilemmaId = this.lastSnapshot.active_dilemma.id;
      if (this.activeModal === "auction" && this.lastSnapshot?.active_auction != null) this.suppressed.auctionId = this.lastSnapshot.active_auction.id;
      if (this.activeModal === "pivot" && this.lastSnapshot?.reserve?.pending_pivots != null) this.suppressed.pivotSig = this.lastSnapshot.reserve.pending_pivots.filter((p): p is NonNullable<typeof p> => p !== null).join(",");
    }
    if (this.activeModal === modal) {
      return;
    }
    this.activeModal = modal;
    if (modal === "senate") {
      this.seenSenatePulse = true;
    }
    if (modal === "auction" && this.lastSnapshot?.active_auction != null) {
      const a = this.lastSnapshot.active_auction;
      this.cb.onFocusWorld((a.x + 0.5) * TILE_SIZE_M, (a.z + 0.5) * TILE_SIZE_M);
    }
    if (modal !== null) {
      this.buildTrayOpen = false;
      this.ledgerTopic = null;
      this.ledgerEl.classList.add("is-hidden");
      this.roadmapOpen = false;
      this.roadmapEl.classList.add("is-hidden");
      this.onboarding.closeLegend();
      this.settingsStatus = "";
      this.menuNewGameOpen = false;
      this.hideDockTooltip();
    }
    this.lastModalKey = "";
    this.lastDockKey = "";
    this.lastTopKey = "";
    this.renderModal();
    this.onboarding.setUiState(this.buildTrayOpen, this.activeModal, this.curtainActive);
    if (this.lastSnapshot !== null) {
      this.renderDock(this.lastSnapshot);
      this.renderBuildTray(this.lastSnapshot);
      this.renderTopBar(this.lastSnapshot);
    }
    this.cb.onModalChanged(this.activeModal);
  }

  public toggleModal(modal: ModalId): void {
    if (this.activeModal === modal) {
      this.openModal(null);
    } else {
      this.openModal(modal);
    }
  }

  public toggleBuildTray(): void {
    const stage = this.lastSnapshot?.unlock_stage ?? 1;
    if (stage <= 1) return;
    if (this.activeModal !== null) {
      this.openModal(null);
    }
    this.buildTrayOpen = !this.buildTrayOpen;
    if (this.buildTrayOpen) {
      this.seenBuildPulse = true;
    }
    this.lastDockKey = "";
    this.lastBuildTrayKey = "";
    this.onboarding.setUiState(this.buildTrayOpen, this.activeModal, this.curtainActive);
    if (this.lastSnapshot !== null) {
      this.renderDock(this.lastSnapshot);
      this.renderBuildTray(this.lastSnapshot);
    }
  }

  public closeBuildTray(): void {
    if (!this.buildTrayOpen) return;
    this.buildTrayOpen = false;
    this.hideDockTooltip();
    this.lastDockKey = "";
    this.lastBuildTrayKey = "";
    this.onboarding.setUiState(this.buildTrayOpen, this.activeModal, this.curtainActive);
    if (this.lastSnapshot !== null) {
      this.renderDock(this.lastSnapshot);
      this.renderBuildTray(this.lastSnapshot);
    }
  }

  /** Universal exit: Esc closes modal -> closes build tray -> exits tool -> clears selection. */
  public handleEscape(): void {
    if (this.curtainActive) return;
    if (this.onboarding.isIntroOpen()) { this.onboarding.skipIntro(); return; }
    if (this.onboarding.isLegendOpen()) { this.onboarding.closeLegend(); return; }
    if (this.roadmapOpen) { this.closeRoadmap(); return; }
    if (this.ledgerTopic !== null) { this.closeLedger(); return; }
    if (this.activeModal !== null) {
      this.openModal(null);
      return;
    }
    if (this.buildTrayOpen) {
      this.closeBuildTray();
    }
    const snap = this.lastSnapshot;
    if (snap !== null && snap.active_tool !== "inspect") {
      this.hideHoverPreview();
      this.cb.onCommand({ cmd: "set_tool", tool: "inspect" });
      return;
    }
    if (snap !== null && snap.selected !== null) {
      this.cb.onCommand({ cmd: "clear_selection" });
    }
  }

  public handleCanvasRightClick(): void {
    if (this.curtainActive || this.activeModal !== null) return;
    if (this.buildTrayOpen) {
      this.closeBuildTray();
    }
    if (this.lastSnapshot !== null && this.lastSnapshot.active_tool !== "inspect") {
      this.hideHoverPreview();
      this.cb.onCommand({ cmd: "set_tool", tool: "inspect" });
    }
  }

  private hideHoverPreview(): void {
    this.hoverPreviewEl.classList.add("is-hidden");
    this.hoverPreviewEl.setAttribute("aria-hidden", "true");
  }

  /** Same-rAF lockstep overlay sync pushed from Bevy's `Last` schedule (#63/#64 / Wave 10). */
  public syncOverlays(payload: OverlayFramePayload): void {
    this.hasOverlaySync = true;
    this.lastOverlay = payload;
    this.flushOverlays(payload);
  }

  private flushOverlays(payload: OverlayFramePayload): void {
    if (
      payload.clean_hud ||
      this.cleanHud ||
      this.curtainActive ||
      this.isTitleVisible() ||
      this.isEndgameVisible() ||
      this.onboarding.isIntroOpen()
    ) {
      this.overlays.clearAll();
      return;
    }
    const selId = this.lastSnapshot?.selected?.id ?? null;
    const isMerge = this.lastSnapshot?.active_tool === "merge_block";
    const hoverInvalid = this.lastSnapshot?.hover_preview?.valid === false;
    this.overlays.sync(payload, selId, isMerge, hoverInvalid);
    if (this.overlays.isHoverTagVisible() && this.lastSnapshot !== null && !isBuildTool(this.lastSnapshot.active_tool)) {
      this.hoverPreviewEl.classList.add("is-hidden");
      this.hoverPreviewEl.setAttribute("aria-hidden", "true");
    }
  }

  public tickUi(): void {
    const now = performance.now();
    this.onboarding.tick(now);
    const snap = this.lastSnapshot;
    if (snap === null || snap.phase === "title" || isEndgamePhase(snap.phase)) return;
    if (!this.banterStripEl.classList.contains("is-hidden") && now >= this.banterExpiresAt) {
      this.banterStripEl.classList.add("is-hidden");
    }
    if (this.stageBannerStage !== null && now >= this.stageBannerExpiresAt) {
      this.stageBannerStage = null;
      this.stageBannerEl.classList.add("is-hidden");
      this.stageBannerEl.setAttribute("aria-hidden", "true");
    }
    let refreshTop = false;
    if (this.marketPhasePulseUntil > 0 && now >= this.marketPhasePulseUntil) { this.marketPhasePulseUntil = 0; refreshTop = true; }
    if (this.unrestPulseUntil > 0 && now >= this.unrestPulseUntil) { this.unrestPulseUntil = 0; refreshTop = true; }
    if (refreshTop) this.renderTopBar(snap);
    if (this.localToasts.length > 0) this.renderToasts(snap);
  }

  public applySnapshot(snap: HudSnapshot): void {
    const prev = this.lastSnapshot;
    this.lastSnapshot = snap;

    if (
      this.pendingFocusBuildingId !== null &&
      snap.selected !== null &&
      snap.selected.id === this.pendingFocusBuildingId
    ) {
      this.pendingFocusBuildingId = null;
      this.cb.onFocusWorld(
        (snap.selected.x + snap.selected.w * 0.5) * TILE_SIZE_M,
        (snap.selected.z + snap.selected.h * 0.5) * TILE_SIZE_M,
      );
    }

    const prevStage = prev?.unlock_stage || 1;
    const nextStage = snap.unlock_stage || 1;
    if (
      prev !== null &&
      prev.phase === "playing" &&
      snap.phase === "playing" &&
      nextStage > prevStage &&
      nextStage >= 2 &&
      nextStage <= 6 &&
      snap.tick >= prev.tick
    ) {
      this.showStageBanner(nextStage);
    }

    if ((snap.unlock_stage || 1) <= 1) {
      this.buildTrayOpen = false;
      this.seenBuildPulse = false; this.seenMergePulse = false; this.seenSenatePulse = false;
    } else if (snap.phase === "title") {
      this.seenBuildPulse = false; this.seenMergePulse = false; this.seenSenatePulse = false;
    } else if (snap.active_tool === "merge_block") {
      this.seenMergePulse = true;
    }

    const modalSync = reconcileAutoModal(snap, prev, this.activeModal, this.suppressed);
    if (modalSync.closeTray) this.buildTrayOpen = false;
    if (modalSync.changed) this.openModal(modalSync.next);

    if (snap.active_banter !== null && snap.active_banter.id !== this.banterShownId) {
      this.banterShownId = snap.active_banter.id;
      this.banterExpiresAt = performance.now() + BANTER_DURATION_MS;
      this.lastBanterKey = "";
    }

    if ((snap.unlock_stage || 1) >= 4) {
      if (this.lastMarketPhase !== null && this.lastMarketPhase !== snap.market_phase) {
        this.marketPhasePulseUntil = performance.now() + PHASE_PULSE_DURATION_MS;
      }
      this.lastMarketPhase = snap.market_phase;
    } else {
      this.lastMarketPhase = null;
      this.marketPhasePulseUntil = 0;
    }
    if (snap.phase === "playing" || snap.phase === "endless") {
      if (
        prev !== null &&
        prev.phase === snap.phase &&
        this.lastReferendumPct !== null &&
        snap.referendum_pct > this.lastReferendumPct + 0.05
      ) {
        this.unrestPulseUntil = performance.now() + 1_200;
      }
      this.lastReferendumPct = snap.referendum_pct;
    } else {
      this.lastReferendumPct = null;
      this.unrestPulseUntil = 0;
    }

    this.onboarding.syncSnapshot(snap, prev, this.buildTrayOpen, this.activeModal, this.cleanHud, this.curtainActive);
    this.renderAll();
    if (
      this.lastOverlay !== null &&
      (prev?.phase !== snap.phase ||
        prev?.selected?.id !== snap.selected?.id ||
        prev?.active_tool !== snap.active_tool ||
        prev?.hover_preview?.valid !== snap.hover_preview?.valid)
    ) {
      this.flushOverlays(this.lastOverlay);
    }
  }

  public getUiSummary(): UiSummary {
    return collectUiSummary(
      this.hudRoot,
      this.topBarEl,
      this.dockWrapEl,
      this.minimapWrapEl,
      this.lastSnapshot,
      this.activeModal,
      this.cleanHud,
    );
  }

  private focusGoal(): void {
    const snap = this.lastSnapshot;
    if (snap === null) return;
    const res = resolveGoalFocus(snap);
    if (res.openSenateGrants) {
      this.senateTab = "grants";
      this.openModal("senate");
      return;
    }
    if (res.pendingId !== undefined) this.pendingFocusBuildingId = res.pendingId;
    if (res.focus !== undefined) this.cb.onFocusWorld(res.focus[0], res.focus[1]);
    if (res.selectId !== undefined) this.cb.onCommand({ cmd: "select_building", id: res.selectId });
  }

  private applyCleanHudClass(): void {
    const val = this.cleanHud ? "true" : "false";
    document.documentElement.setAttribute("data-clean-hud", val);
    this.hudRoot.setAttribute("data-clean-hud", val);
  }

  private updateCurtainCopy(): void {
    this.curtainTaglineEl.textContent = getCopy(this.locale).tagline;
  }

  private invalidateAllKeys(): void {
    this.lastTopKey = ""; this.lastDockKey = ""; this.lastBuildTrayKey = "";
    this.lastInspectorKey = ""; this.lastCrisisKey = ""; this.lastToastKey = "";
    this.lastModalKey = ""; this.lastNewspaperKey = ""; this.lastTitleKey = "";
    this.lastPreviewKey = ""; this.lastLedgerKey = ""; this.lastRoadmapKey = ""; this.lastBanterKey = ""; this.lastMinimapStripKey = "";
  }

  private toggleLedger(topic: MetricInfoTopic = "cash"): void {
    if (this.ledgerTopic === topic) { this.closeLedger(); return; }
    this.roadmapOpen = false;
    this.roadmapEl.classList.add("is-hidden");
    this.onboarding.closeLegend();
    this.ledgerTopic = topic;
    this.lastLedgerKey = "";
    this.lastTopKey = "";
    if (this.lastSnapshot !== null) {
      this.renderTopBar(this.lastSnapshot);
      this.renderLedger(this.lastSnapshot);
    }
  }

  private closeLedger(): void {
    if (this.ledgerTopic === null) return;
    this.ledgerTopic = null;
    this.ledgerEl.classList.add("is-hidden");
    this.lastTopKey = "";
    if (this.lastSnapshot !== null) this.renderTopBar(this.lastSnapshot);
  }

  private toggleRoadmap(): void {
    if (this.roadmapOpen) { this.closeRoadmap(); return; }
    this.ledgerTopic = null;
    this.ledgerEl.classList.add("is-hidden");
    this.onboarding.closeLegend();
    this.roadmapOpen = true;
    this.lastRoadmapKey = "";
    this.lastTopKey = "";
    if (this.lastSnapshot !== null) {
      this.renderTopBar(this.lastSnapshot);
      this.renderRoadmap(this.lastSnapshot);
    }
  }

  private closeRoadmap(): void {
    if (!this.roadmapOpen) return;
    this.roadmapOpen = false;
    this.roadmapEl.classList.add("is-hidden");
    this.lastTopKey = "";
    if (this.lastSnapshot !== null) this.renderTopBar(this.lastSnapshot);
  }

  private renderRoadmap(snap: HudSnapshot): void {
    const visible = this.roadmapOpen && this.activeModal === null && !this.curtainActive;
    this.roadmapEl.classList.toggle("is-hidden", !visible);
    if (!visible) return;
    const key = `${this.locale}|${snap.unlock_stage}|${snap.victory_target_eur}|${snap.victory_target_rent}|${snap.offshore_target_eur}`;
    if (key === this.lastRoadmapKey) return;
    this.lastRoadmapKey = key;
    this.roadmapEl.innerHTML = renderRoadmapPopoverHtml(snap, this.locale);
  }

  private showStageBanner(stage: number): void {
    this.stageBannerStage = stage;
    this.stageBannerExpiresAt = performance.now() + STAGE_BANNER_DURATION_MS;
    this.stageBannerEl.innerHTML = renderStageBannerHtml(stage, this.locale);
    this.stageBannerEl.classList.remove("is-hidden");
    this.stageBannerEl.setAttribute("aria-hidden", "false");
  }

  private renderLedger(snap: HudSnapshot): void {
    const topic = this.ledgerTopic;
    const visible = topic !== null && this.activeModal === null && !this.curtainActive;
    this.ledgerEl.classList.toggle("is-hidden", !visible);
    if (!visible || topic === null) return;
    const key = computeMetricPopoverKey(topic, snap, this.locale);
    if (key === this.lastLedgerKey) return;
    this.lastLedgerKey = key;
    this.ledgerEl.innerHTML = renderMetricPopoverHtml(topic, snap, this.locale);
  }

  private renderAll(): void {
    const snap = this.lastSnapshot;
    this.renderTitle();

    if (snap === null || snap.phase === "title") {
      for (const el of [this.topBarEl, this.ledgerEl, this.roadmapEl, this.stageBannerEl, this.dockWrapEl, this.inspectorEl, this.crisisBannerEl, this.hoverPreviewEl, this.newspaperEl, this.toastStackEl, this.minimapWrapEl, this.banterStripEl]) {
        el.classList.add("is-hidden");
      }
      this.ledgerTopic = null; this.roadmapOpen = false; this.stageBannerStage = null;
      this.vignetteEl.classList.remove("is-active");
      this.overlays.clearAll();
      this.renderModal();
      return;
    }

    const endgame = isEndgamePhase(snap.phase);
    const stage = snap.unlock_stage || 1;
    const showVignette =
      !endgame && stage === 1 && snap.selected === null && !this.curtainActive && !this.cleanHud;
    this.vignetteEl.classList.toggle("is-active", showVignette);
    this.topBarEl.classList.toggle("is-hidden", endgame);
    this.dockWrapEl.classList.toggle("is-hidden", endgame || stage <= 1);
    this.toastStackEl.classList.toggle("is-hidden", endgame);

    if (!endgame) {
      this.renderTopBar(snap);
      this.renderLedger(snap);
      this.renderRoadmap(snap);
      if (stage >= 2) {
        this.renderDock(snap);
        this.renderBuildTray(snap);
      }
      this.renderInspector(snap);
      this.renderCrisisBanner(snap);
      this.renderToasts(snap);
      this.renderHoverPreview(snap);
      this.renderBanter(snap);

      if (!this.hasOverlaySync && !this.cleanHud) {
        this.overlays.sync(
          {
            camera_distance: 28,
            camera_yaw_rad: snap.camera_yaw_rad,
            camera_target_x: snap.camera_target_x,
            camera_target_z: snap.camera_target_z,
            unlock_stage: stage,
            clean_hud: false,
            world_pins: snap.world_pins,
            floating_popups: snap.floating_popups,
          },
          snap.selected?.id ?? null,
          snap.active_tool === "merge_block",
        );
      }

      const showMap = stage >= 4 && snap.minimap_codes.length === GRID_SIZE * GRID_SIZE;
      this.minimapWrapEl.classList.toggle("is-hidden", !showMap);
      this.toastStackEl.classList.toggle("has-minimap", showMap);
      if (showMap) {
        this.minimap.update(snap);
        const stripKey = `${this.locale}|${snap.heatmap}`;
        if (stripKey !== this.lastMinimapStripKey) {
          this.lastMinimapStripKey = stripKey;
          this.minimapHeatStripEl.innerHTML = renderMinimapHeatmapStripHtml(snap.heatmap, this.locale);
        }
      }
    } else {
      for (const el of [this.ledgerEl, this.roadmapEl, this.stageBannerEl, this.inspectorEl, this.crisisBannerEl, this.hoverPreviewEl, this.minimapWrapEl, this.banterStripEl]) {
        el.classList.add("is-hidden");
      }
      this.ledgerTopic = null; this.roadmapOpen = false; this.stageBannerStage = null;
      this.overlays.clearAll();
    }

    this.renderModal();
    this.renderNewspaper(snap);
  }

  private computeTitleKey(): string {
    const metaKey = this.autosaveMeta !== null ? `${this.autosaveMeta.houses}:${this.autosaveMeta.cashEur}:${this.autosaveMeta.persona?.name ?? ""}` : "";
    const slotsKey = this.saveSlots.map((m) => (m !== null ? `${m.houses}:${m.cashEur}:${m.persona?.name ?? ""}` : "")).join(",");
    return `${this.locale}|${this.fontSize}|${this.selectedArchetype}|${this.selectedDifficulty}|${this.selectedScenario}|${this.selectedMutator}|${this.dailySeed ? 1 : 0}|${this.selectedSandbox ? 1 : 0}|${this.titleOptionsOpen ? 1 : 0}|${this.titleSavesOpen ? 1 : 0}|${this.personaEditorOpen ? 1 : 0}|${this.activeSlot ?? 0}|${personaRenderKey(this.persona)}|${this.hasSave ? 1 : 0}|${metaKey}|${slotsKey}|${this.onboarding.getUnlockedCount()}`;
  }

  private renderTitle(): void {
    const visible = !this.curtainActive && (this.lastSnapshot === null || this.lastSnapshot.phase === "title");
    this.titleEl.classList.toggle("is-hidden", !visible);
    if (!visible) return;
    const key = this.computeTitleKey();
    if (key === this.lastTitleKey) return;
    this.lastTitleKey = key;
    const titleHtml = renderTitleHtml(
      this.locale, this.selectedArchetype, this.selectedDifficulty, this.selectedScenario,
      this.selectedSandbox, this.titleOptionsOpen, this.hasSave, this.autosaveMeta, this.onboarding.getUnlockedCount(),
      { persona: this.persona, personaEditorOpen: this.personaEditorOpen, saveSlots: this.saveSlots, activeSlot: this.activeSlot, titleSavesOpen: this.titleSavesOpen, selectedMutator: this.selectedMutator, dailySeed: this.dailySeed, fontSize: this.fontSize },
    );
    replaceHtmlPreservingScroll(this.titleEl, titleHtml, true, [".title-panel"]);
  }

  private renderTopBar(snap: HudSnapshot): void {
    const now = performance.now();
    const phasePulsed = this.marketPhasePulseUntil > 0 && now < this.marketPhasePulseUntil;
    const unrestPulsed = this.unrestPulseUntil > 0 && now < this.unrestPulseUntil;
    const trophies = this.onboarding.getUnlockedCount();
    const trophyPulsed = this.onboarding.isTrophyPulsing(now);
    const legendOpen = this.onboarding.isLegendOpen();
    const key = computeTopBarKey(snap, this.locale, this.muted, this.activeModal, phasePulsed, unrestPulsed, this.ledgerTopic, this.roadmapOpen, trophies, trophyPulsed, legendOpen);
    if (key !== this.lastTopKey) {
      const cashPopped = this.lastCashEur !== null && this.lastCashEur !== snap.cash_eur;
      this.lastCashEur = snap.cash_eur;
      this.lastTopKey = key;
      this.topBarEl.innerHTML = renderTopBarHtml(snap, this.locale, this.muted, this.activeModal, cashPopped, phasePulsed, unrestPulsed, this.ledgerTopic, this.roadmapOpen, trophies, trophyPulsed, legendOpen);
    } else {
      const pct = Math.max(0, Math.min(100, snap.month_progress * 100));
      const fill = document.getElementById("month-progress-fill");
      if (fill !== null) fill.style.width = `${pct.toFixed(1)}%`;
      const dashOff = (100 - pct).toFixed(2);
      for (const ring of this.topBarEl.querySelectorAll(".js-month-ring-fg")) {
        ring.setAttribute("stroke-dashoffset", dashOff);
      }
    }
  }

  private renderDock(snap: HudSnapshot): void {
    const stage = snap.unlock_stage || 1;
    const buildActive = this.buildTrayOpen || isBuildTool(snap.active_tool) || snap.active_tool === "demolish";
    const senateActive = this.activeModal === "senate";
    const grantReady = snap.subsidies.some((s) => s.available && s.unlocked && s.cooldown_months === 0);
    const pulses = {
      build: stage === 2 && !this.seenBuildPulse && !buildActive,
      merge: stage === 3 && !this.seenMergePulse && snap.active_tool !== "merge_block",
      senate: stage === 4 && !this.seenSenatePulse && !senateActive && grantReady,
    };
    const key = `${this.locale}|${stage}|${snap.active_tool}|${buildActive ? 1 : 0}|${senateActive ? 1 : 0}|${grantReady ? 1 : 0}|${snap.can_undo ? 1 : 0}|${pulses.build ? 1 : 0}${pulses.merge ? 1 : 0}${pulses.senate ? 1 : 0}`;
    if (key === this.lastDockKey) return;
    this.lastDockKey = key;
    this.bottomDockEl.innerHTML = renderDockHtml(snap, this.locale, this.buildTrayOpen, this.activeModal, pulses);
  }

  private renderBuildTray(snap: HudSnapshot): void {
    this.buildTrayEl.classList.toggle("is-hidden", !this.buildTrayOpen);
    if (!this.buildTrayOpen) return;
    const key = `${this.locale}|${snap.unlock_stage}|${snap.active_tool}|${snap.unlocked_tools.join(",")}`;
    if (key === this.lastBuildTrayKey) return;
    this.lastBuildTrayKey = key;
    this.buildTrayEl.innerHTML = renderBuildTrayHtml(snap, this.locale);
  }

  private renderInspector(snap: HudSnapshot): void {
    const b = snap.selected;
    if (b === null || this.activeModal !== null || snap.active_tool === "merge_block") {
      this.inspectorEl.classList.add("is-hidden"); this.lastInspectedId = null; return;
    }
    if (this.lastInspectedId !== b.id) { this.lastInspectedId = b.id; this.inspectorTab = "rent"; }
    this.inspectorEl.classList.remove("is-hidden");
    const badge = this.lastOverlay?.owner_badges?.find((o) => o.id === b.id);
    const upgradePct = b.condition === "upgrading" && badge !== undefined ? Math.round(badge.upgrade_pct) : null;
    const key = `${computeInspectorKey(b, snap, this.locale, upgradePct)}|${this.inspectorTab}`;
    if (key === this.lastInspectorKey) return;
    this.lastInspectorKey = key;
    replaceHtmlPreservingScroll(this.inspectorEl, renderInspectorHtml(b, snap, this.locale, upgradePct, this.inspectorTab), this.lastInspectedId === b.id, [".insp-card"]);
  }

  private renderCrisisBanner(snap: HudSnapshot): void {
    const dis = snap.active_disaster; const protests = snap.active_protest_count;
    if (dis === null && protests <= 0) { this.crisisBannerEl.classList.add("is-hidden"); return; }
    this.crisisBannerEl.classList.remove("is-hidden");
    const key = [this.locale, snap.archetype, snap.polizeiwache_count ?? 0, dis?.kind ?? "", dis?.months_left ?? 0, dis?.choice_costs.join(",") ?? "", protests, Math.floor(snap.cash_eur / 100)].join("|");
    if (key === this.lastCrisisKey) return;
    this.lastCrisisKey = key;
    this.crisisBannerEl.innerHTML = renderCrisisBannerHtml(snap, this.locale);
  }

  private renderToasts(snap: HudSnapshot): void {
    const now = performance.now();
    for (let i = this.localToasts.length - 1; i >= 0; i -= 1) {
      if ((this.localToasts[i]?.expiresAt ?? Infinity) <= now) this.localToasts.splice(i, 1);
    }
    const recent = filterVisibleToasts(snap);
    const key = `${this.locale}|${snap.unlock_stage}|${recent.map((t) => `${t.id}:${t.key}:${t.param_i64}`).join(",")}|${this.localToasts.map((t) => t.id).join(",")}`;
    if (key === this.lastToastKey) return;
    this.lastToastKey = key;
    this.toastStackEl.innerHTML = renderToastsHtml(snap, this.localToasts, this.locale);
  }

  private renderHoverPreview(snap: HudSnapshot): void {
    const hp = snap.hover_preview;
    const hideEmptyMerge =
      snap.active_tool === "merge_block" &&
      hp !== null &&
      !hp.valid &&
      hp.reason_code === "no_merge_cluster" &&
      (this.lastOverlay?.merge_hints?.length ?? 0) > 0;
    if (hp === null || !this.hasCursor || this.activeModal !== null || snap.active_tool === "inspect" || hideEmptyMerge || (this.overlays.isHoverTagVisible() && !isBuildTool(snap.active_tool))) {
      this.hideHoverPreview();
      return;
    }

    this.hoverPreviewEl.classList.remove("is-hidden");
    this.hoverPreviewEl.setAttribute("aria-hidden", "false");
    this.positionHoverPreview();

    const key = `${this.locale}|${snap.active_tool}|${hp.x},${hp.z}|${hp.w}x${hp.h}|${hp.valid ? 1 : 0}|${hp.cost_eur}|${hp.rent_delta_eur}|${hp.reason_code}`;
    if (key === this.lastPreviewKey) return;
    this.lastPreviewKey = key;

    const isMerge = snap.active_tool === "merge_block";
    this.hoverPreviewEl.classList.toggle("is-valid", hp.valid && !isMerge);
    this.hoverPreviewEl.classList.toggle("is-merge", hp.valid && isMerge);
    this.hoverPreviewEl.classList.toggle("is-invalid", !hp.valid);
    this.hoverPreviewEl.innerHTML = renderHoverPreviewHtml(snap.active_tool, hp, this.locale);
  }

  private positionHoverPreview(): void {
    if (!this.hasCursor || this.hoverPreviewEl.classList.contains("is-hidden")) return;
    const pad = 12;
    const maxX = Math.max(pad, window.innerWidth - 204);
    const maxY = Math.max(pad, window.innerHeight - 52);
    const x = Math.min(maxX, this.cursorX + 16);
    const y = Math.min(maxY, this.cursorY + 14);
    this.hoverPreviewEl.style.transform = `translate3d(${Math.round(x)}px, ${Math.round(y)}px, 0)`;
  }

  private renderBanter(snap: HudSnapshot): void {
    const b = snap.active_banter;
    const visible =
      b !== null &&
      b.id !== this.dismissedBanterId &&
      performance.now() < this.banterExpiresAt &&
      this.activeModal === null;
    this.banterStripEl.classList.toggle("is-hidden", !visible);
    if (!visible || b === null) return;
    this.banterStripEl.classList.toggle("is-shifted", snap.selected !== null);
    const key = `${this.locale}|${b.id}|${b.advisor}|${b.key}`;
    if (key === this.lastBanterKey) return;
    this.lastBanterKey = key;
    this.banterStripEl.innerHTML = renderBanterHtml(b, this.locale);
  }

  private renderModal(): void {
    if (this.draggingSlider) return;
    const modal = this.activeModal;
    const visible = modal !== null && !this.curtainActive;
    this.modalBackdropEl.classList.toggle("is-hidden", !visible);
    this.modalBackdropEl.setAttribute("aria-hidden", String(!visible));
    if (!visible) { this.modalHostEl.innerHTML = ""; this.lastModalKey = ""; this.lastModalScope = ""; return; }
    const setModal = (scope: string, html: string): void => {
      replaceHtmlPreservingScroll(this.modalHostEl, html, scope === this.lastModalScope, [".modal-body", ".trophy-grid"]);
      this.lastModalScope = scope;
    };

    const snap = this.lastSnapshot;
    if (modal === "senate" && snap !== null) {
      const key = computeSenateModalKey(snap, this.senateTab, this.locale);
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal(`senate:${this.senateTab}`, renderSenateModalHtml(snap, this.senateTab, this.locale));
    } else if (modal === "court" && snap !== null && snap.active_court !== null) {
      const ct = snap.active_court;
      const key = `court|${this.locale}|${ct.building_id}|r${ct.round}|${ct.rebuttal_key ?? ""}|${ct.judge_quirk ?? ""}|${ct.cousin_claims_used ?? 0}|${ct.hazard_bonus_active === true ? 1 : 0}|${Math.floor(snap.cash_eur / 100)}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal(`court:${ct.building_id}:${ct.round}`, renderCourtModalV2Html(ct, snap.cash_eur, this.locale));
    } else if (modal === "dilemma" && snap !== null && snap.active_dilemma !== null) {
      const key = `dilemma|${this.locale}|${snap.active_dilemma.id}|${snap.active_dilemma.expires_months}|${Math.floor(snap.cash_eur / 100)}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      const dHash = snap.active_dilemma.id.split("").reduce((acc, ch) => (acc * 31 + ch.charCodeAt(0)) & 0xffff, 7);
      const addr =
        snap.selected !== null
          ? formatBuildingAddress(snap.selected.id, snap.selected.x, snap.selected.z, snap.selected.kind)
          : formatBuildingAddress((dHash % 90) + 10, (dHash % 12) + 2, ((dHash >> 4) % 8) + 2, "altbau");
      setModal(`dilemma:${snap.active_dilemma.id}`, renderDilemmaModalHtml(snap.active_dilemma, snap.cash_eur, this.locale, addr));
    } else if (modal === "auction" && snap !== null && snap.active_auction !== null) {
      const a = snap.active_auction;
      const key = `auction|${this.locale}|${a.id}|${a.current_bid_eur}|${a.next_bid_eur}|${a.player_leading ? 1 : 0}|${a.rounds_left}|${a.months_left}|${Math.floor(snap.cash_eur / 500)}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal(`auction:${a.id}`, renderAuctionModalHtml(a, snap.cash_eur, this.locale));
    } else if (modal === "pivot" && snap !== null) {
      const pending = snap.reserve?.pending_pivots ?? [];
      const key = `pivot|${this.locale}|${snap.year}|${pending.join(",")}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal(`pivot:${snap.year}`, renderBoardroomPivotModalHtml(pending, snap, this.locale));
    } else if (modal === "trophies") {
      const lm = this.onboarding.getLifetimeMask(); const rm = this.onboarding.getRunMask();
      const tab = this.onboarding.getTrophyTab(); const rs = snap?.run_stats ?? null;
      const key = `trophies|${this.locale}|${tab}|${lm}|${rm}|${snap?.phase ?? "title"}|${snap?.player_building_count ?? 0}|${Math.floor(snap?.avg_rent_eur_sqm ?? 0)}|${Math.floor((snap?.offshore_eur ?? 0) / 1000)}|${snap?.courts_won ?? 0}|${rs?.merges_completed ?? 0}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal(`trophies:${tab}`, renderTrophyModalHtml(lm, rm, snap, rs, tab, this.locale));
    } else if (modal === "menu") {
      const stage = snap?.unlock_stage ?? 1;
      const mood = snap?.mood ?? "midday";
      const camera = snap?.camera_mode ?? "tactical";
      const heatmap = snap?.heatmap ?? "none";
      const isFs = document.fullscreenElement !== null;
      const slotsKey = this.saveSlots.map((m) => (m !== null ? `${m.houses}:${m.cashEur}:${m.savedAtMs}:${m.persona?.name ?? ""}` : "")).join(",");
      const trophies = this.onboarding.getUnlockedCount();
      const key = `menu|${this.locale}|${this.fontSize}|${snap?.reserve?.sandbox === true ? 1 : 0}|${stage}|${mood}|${camera}|${heatmap}|${this.persistentStorage ? 1 : 0}|${this.settingsStatus}|${this.menuNewGameOpen ? 1 : 0}|${this.selectedArchetype}|${this.selectedDifficulty}|${this.selectedScenario}|${this.selectedMutator}|${this.dailySeed ? 1 : 0}|${this.selectedSandbox ? 1 : 0}|${isFs ? 1 : 0}|${this.edgeScrollEnabled ? 1 : 0}|${this.isTouchDevice ? 1 : 0}|${this.activeSlot ?? 0}|${slotsKey}|${trophies}`;
      if (key === this.lastModalKey) return;
      this.lastModalKey = key;
      setModal("menu", renderMenuModalHtml({
        locale: this.locale, stage, mood, camera, heatmap, volumes: this.volumes,
        persistentStorage: this.persistentStorage, statusMessage: this.settingsStatus,
        newGameOpen: this.menuNewGameOpen, selectedArchetype: this.selectedArchetype,
        selectedDifficulty: this.selectedDifficulty, selectedScenario: this.selectedScenario,
        selectedMutator: this.selectedMutator, dailySeed: this.dailySeed,
        sandbox: this.selectedSandbox, isFullscreen: isFs,
        edgeScrollEnabled: this.edgeScrollEnabled, isTouchDevice: this.isTouchDevice,
        saveSlots: this.saveSlots, activeSlot: this.activeSlot, trophyCount: trophies, fontSize: this.fontSize, activeSandbox: snap?.reserve?.sandbox === true,
      }));
    }
  }

  private renderNewspaper(snap: HudSnapshot): void {
    const visible = isEndgamePhase(snap.phase) && !this.curtainActive;
    this.newspaperEl.classList.toggle("is-hidden", !visible);
    if (!visible) return;
    const key = `${this.locale}|${snap.phase}|${snap.newspaper?.headline_key ?? ""}|${snap.net_worth_eur}`;
    if (key === this.lastNewspaperKey) return;
    this.lastNewspaperKey = key;
    this.newspaperEl.innerHTML = renderNewspaperHtml(snap, this.locale);
  }

  private showDockTooltip(text: string): void {
    if (text === this.lastTooltipText) return;
    this.lastTooltipText = text;
    this.dockTooltipEl.textContent = text;
    this.dockTooltipEl.classList.remove("is-hidden");
  }

  private hideDockTooltip(): void {
    if (this.lastTooltipText === "") return;
    this.lastTooltipText = "";
    this.dockTooltipEl.classList.add("is-hidden");
  }

  private bindEvents(): void {
    bindHudDomEvents({
      hudRoot: this.hudRoot,
      modalBackdropEl: this.modalBackdropEl,
      modalHostEl: this.modalHostEl,
      dockWrapEl: this.dockWrapEl,
      importInputEl: this.importInputEl,
      onUiClick: () => this.cb.onUiClick(),
      onCloseModal: () => this.openModal(null),
      onCloseLedger: () => this.closeLedger(),
      isLedgerOpen: () => this.ledgerTopic !== null,
      onCloseRoadmap: () => this.closeRoadmap(),
      isRoadmapOpen: () => this.roadmapOpen,
      onCloseLegend: () => this.onboarding.closeLegend(),
      isLegendOpen: () => this.onboarding.isLegendOpen(),
      onAction: (btn) => this.handleAction(btn),
      onPersonaNameInput: (val) => {
        this.persona = applyPersonaNameToDom(this.titleEl, val, this.persona);
        this.lastTitleKey = this.computeTitleKey();
        this.cb.onPersonaChanged(this.persona);
      },
      onVolumeInput: (ch, val) => {
        this.volumes = { ...this.volumes, [ch]: val };
        this.cb.onVolumeChange(ch, val);
      },
      onSetDraggingSlider: (dragging) => { this.draggingSlider = dragging; },
      onShowDockTip: (text) => this.showDockTooltip(text),
      onHideDockTip: () => this.hideDockTooltip(),
      onImportFileText: (text) => {
        const ok = this.cb.onImportSaveText(text);
        const c = getCopy(this.locale).settings;
        this.settingsStatus = ok ? c.importOk : c.importFail;
        this.lastModalKey = "";
        this.renderModal();
        this.pushLocalToast(this.settingsStatus);
      },
    });
  }

  private handleAction(btn: HTMLElement): void {
    const refreshSelectionViews = (): void => {
      this.lastTitleKey = "";
      this.renderTitle();
      if (this.activeModal === "menu") {
        this.lastModalKey = "";
        this.renderModal();
      }
    };

    dispatchHudAction(btn, {
      ...this.cb,
      locale: this.locale,
      snapshot: this.lastSnapshot,
      setFontSize: (sz) => { this.fontSize = sz; saveFontSizePref(sz); refreshSelectionViews(); },
      toggleLedger: (topic) => this.toggleLedger(topic),
      closeLedger: () => this.closeLedger(),
      toggleRoadmap: () => this.toggleRoadmap(),
      closeRoadmap: () => this.closeRoadmap(),
      toggleLegend: () => { this.closeLedger(); this.closeRoadmap(); this.onboarding.toggleLegend(); },
      closeLegend: () => this.onboarding.closeLegend(),
      introNext: () => this.onboarding.nextIntro(),
      introPrev: () => this.onboarding.prevIntro(),
      introSkip: () => this.onboarding.skipIntro(),
      introGoto: (step) => this.onboarding.gotoIntro(step),
      replayIntroAndTutorial: () => { this.onboarding.replayIntroAndTutorial(); this.openModal(null); },
      dismissTutorial: () => this.onboarding.dismissTutorial(),
      getTutorialStep: () => this.onboarding.getTutorialStep(),
      setTrophyTab: (tab) => this.onboarding.setTrophyTab(tab),
      clearHoverPreview: () => this.hideHoverPreview(),
      selectArchetype: (a) => { this.selectedArchetype = a; this.persona = personaForArchetype(a); this.cb.onPersonaChanged(this.persona); refreshSelectionViews(); },
      getArchetype: () => this.selectedArchetype,
      selectDifficulty: (d) => { this.selectedDifficulty = d; refreshSelectionViews(); },
      getDifficulty: () => this.selectedDifficulty,
      selectScenario: (s) => { this.selectedScenario = s; refreshSelectionViews(); }, getScenario: () => this.selectedScenario,
      selectMutator: (m) => { this.selectedMutator = m; refreshSelectionViews(); }, getMutator: () => this.selectedMutator,
      setDailySeed: (d) => { this.dailySeed = d; refreshSelectionViews(); }, getDailySeed: () => this.dailySeed,
      toggleSandbox: () => { this.selectedSandbox = !this.selectedSandbox; refreshSelectionViews(); },
      getSandbox: () => this.selectedSandbox,
      toggleTitleOptions: () => { this.titleOptionsOpen = !this.titleOptionsOpen; this.lastTitleKey = ""; this.renderTitle(); },
      toggleTitleSaves: () => { this.titleSavesOpen = !this.titleSavesOpen; this.lastTitleKey = ""; this.renderTitle(); },
      togglePersonaEditor: () => { this.personaEditorOpen = !this.personaEditorOpen; this.lastTitleKey = ""; this.renderTitle(); },
      selectPersonaPreset: (id) => { this.persona = { ...getPresetPersona(id).persona }; this.cb.onPersonaChanged(this.persona); this.lastTitleKey = ""; this.renderTitle(); },
      cyclePersonaTrait: (t) => { this.persona = cyclePersonaTrait(this.persona, t); this.cb.onPersonaChanged(this.persona); this.lastTitleKey = ""; this.renderTitle(); },
      rollPersona: () => { this.personaRollSeq += 1; this.persona = rollRandomPersona(Date.now() ^ (this.personaRollSeq * 997)); this.cb.onPersonaChanged(this.persona); this.lastTitleKey = ""; this.renderTitle(); },
      toggleMenuNewGame: () => { this.menuNewGameOpen = !this.menuNewGameOpen; this.lastModalKey = ""; this.renderModal(); },
      focusGoal: () => this.focusGoal(),
      openModal: (m) => this.openModal(m),
      toggleModal: (m) => this.toggleModal(m),
      toggleBuildTray: () => this.toggleBuildTray(),
      setBuildTrayOpen: (open) => { this.buildTrayOpen = open; },
      setSenateTab: (tab) => { if (tab !== this.senateTab) { this.senateTab = tab; this.lastModalKey = ""; this.renderModal(); } },
      setInspectorTab: (tab) => { if (tab !== this.inspectorTab) { this.inspectorTab = tab; this.lastInspectorKey = ""; if (this.lastSnapshot !== null) this.renderInspector(this.lastSnapshot); } },
      clearSuppressedCourt: () => { this.suppressed.courtId = null; },
      setSettingsStatus: (msg) => { this.settingsStatus = msg; this.lastModalKey = ""; this.renderModal(); },
      pushLocalToast: (msg) => this.pushLocalToast(msg),
      triggerImportFile: () => this.importInputEl.click(),
      refreshDock: () => { this.lastDockKey = ""; this.lastBuildTrayKey = ""; if (this.lastSnapshot !== null) { this.renderDock(this.lastSnapshot); this.renderBuildTray(this.lastSnapshot); } },
      dismissBanter: () => { if (this.lastSnapshot?.active_banter !== null && this.lastSnapshot !== null) this.dismissedBanterId = this.lastSnapshot.active_banter.id; this.banterExpiresAt = 0; this.banterStripEl.classList.add("is-hidden"); },
    });
  }
}
