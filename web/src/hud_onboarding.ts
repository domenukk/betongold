// Wave 13 onboarding, tutorial coachmark, icon guide popover, and achievement toast controller.
// Extracted from `hud.ts` to keep `hud.ts` compact and strictly < 1,200 lines.

import {
  countUnlockedAchievements,
  diffNewAchievements,
  renderAchievementToastHtml,
  type AchievementCategory,
} from "./achievements.js";
import { isEndgamePhase } from "./hud_depth.js";
import type { AchievementId } from "./icons_v3.js";
import {
  INTRO_STEP_COUNT,
  renderIntroOverlayHtml,
  renderLegendPopoverHtml,
  renderTutorialCoachHtml,
  resolveTutorialStep,
  type IntroStep,
  type TutorialStepId,
} from "./intro_tutorial.js";
import type { HudSnapshot, Locale, ModalId } from "./types.js";

const ACH_TOAST_DURATION_MS = 3_800;
const TROPHY_PULSE_DURATION_MS = 1_600;
const MASK_16 = 0xffff;

export interface OnboardingCallbacks {
  onPersistAchievementsMask(mask: number): void;
  onMarkIntroSeen(): void;
  onPersistTutorialDismissed(dismissed: boolean): void;
  onAchievementUnlocked(): void;
  onIntroChanged(open: boolean): void;
  onTopBarDirty(): void;
  onTitleDirty(): void;
  onTrophyModalDirty(): void;
}

export interface OnboardingInitOptions {
  readonly locale: Locale;
  readonly seenIntro: boolean;
  readonly tutorialDismissed: boolean;
  readonly lifetimeMask: number;
  readonly skipIntroParam?: boolean;
  readonly isTouchDevice?: boolean;
}

function mustEl(id: string): HTMLElement {
  const el = document.getElementById(id);
  if (el === null) {
    throw new Error(`BETONGOLD: missing required DOM element #${id}`);
  }
  return el;
}

function readSkipIntroParam(): boolean {
  try {
    const val = new URLSearchParams(window.location.search).get("skip_intro");
    return val === "1" || val === "true";
  } catch {
    return false;
  }
}

export class HudOnboardingController {
  private readonly cb: OnboardingCallbacks;
  private readonly introEl: HTMLElement;
  private readonly tutorialEl: HTMLElement;
  private readonly toastEl: HTMLElement;
  private readonly legendEl: HTMLElement;

  private locale: Locale;
  private introOpen = false;
  private introStep: IntroStep = 0;
  private markSeenOnClose = true;
  private seenIntro: boolean;
  private readonly skipIntroParam: boolean;
  private readonly isTouchDevice: boolean;
  private tutorialDismissed: boolean;
  private legendOpen = false;

  private lifetimeMask: number;
  private lastRunMask = 0;
  private trophyTab: AchievementCategory = "all";
  private readonly toastQueue: AchievementId[] = [];
  private activeToastId: AchievementId | null = null;
  private activeToastUntil = 0;
  private trophyPulseUntil = 0;

  private currentTutorialStep: TutorialStepId | null = null;
  private lastSnap: HudSnapshot | null = null;
  private lastBuildTrayOpen = false;
  private lastActiveModal: ModalId | null = null;
  private lastCleanHud = false;
  private lastCurtainActive = true;

  private lastIntroKey = "";
  private lastTutorialKey = "";
  private lastLegendKey = "";

  public constructor(cb: OnboardingCallbacks, opts: OnboardingInitOptions) {
    this.cb = cb;
    this.introEl = mustEl("intro-overlay");
    this.tutorialEl = mustEl("tutorial-coach");
    this.toastEl = mustEl("achievement-toast");
    this.legendEl = mustEl("legend-popover");

    this.locale = opts.locale;
    this.seenIntro = opts.seenIntro;
    this.skipIntroParam = opts.skipIntroParam ?? readSkipIntroParam();
    this.isTouchDevice = opts.isTouchDevice ?? false;
    this.tutorialDismissed = opts.tutorialDismissed;
    this.lifetimeMask = (opts.lifetimeMask >>> 0) & MASK_16;
  }

  public isIntroOpen(): boolean { return this.introOpen; }
  public isLegendOpen(): boolean { return this.legendOpen; }
  public isTrophyPulsing(now = performance.now()): boolean {
    return this.trophyPulseUntil > 0 && now < this.trophyPulseUntil;
  }
  public getLifetimeMask(): number { return this.lifetimeMask; }
  public getRunMask(): number { return this.lastRunMask; }
  public getUnlockedCount(): number {
    return countUnlockedAchievements(((this.lifetimeMask | this.lastRunMask) >>> 0) & MASK_16);
  }
  public getTrophyTab(): AchievementCategory { return this.trophyTab; }
  public getTutorialStep(): TutorialStepId | null { return this.currentTutorialStep; }

  public setTrophyTab(tab: AchievementCategory): void {
    if (this.trophyTab === tab) return;
    this.trophyTab = tab;
    this.cb.onTrophyModalDirty();
  }

  public setLocale(locale: Locale): void {
    if (this.locale === locale) return;
    this.locale = locale;
    this.lastIntroKey = "";
    this.lastTutorialKey = "";
    this.lastLegendKey = "";
    this.renderAll();
    if (this.activeToastId !== null) {
      this.toastEl.innerHTML = renderAchievementToastHtml(this.activeToastId, this.locale);
    }
  }

  public shouldAutoOpenIntro(sandbox: boolean, cleanHud: boolean): boolean {
    return !sandbox && !this.seenIntro && !this.skipIntroParam && !cleanHud;
  }

  public openIntro(markSeenOnClose = true): void {
    this.markSeenOnClose = markSeenOnClose;
    this.introStep = 0;
    this.lastIntroKey = "";
    const wasOpen = this.introOpen;
    this.introOpen = true;
    this.closeLegend();
    this.renderAll();
    if (!wasOpen) {
      this.cb.onIntroChanged(true);
    }
  }

  public nextIntro(): void {
    if (!this.introOpen) return;
    if (this.introStep + 1 < INTRO_STEP_COUNT) {
      this.introStep = (this.introStep + 1) as IntroStep;
      this.renderIntro();
    } else {
      this.closeIntro(true);
    }
  }

  public prevIntro(): void {
    if (!this.introOpen || this.introStep <= 0) return;
    this.introStep = (this.introStep - 1) as IntroStep;
    this.renderIntro();
  }

  public gotoIntro(step: IntroStep): void {
    if (!this.introOpen || this.introStep === step) return;
    this.introStep = step;
    this.renderIntro();
  }

  public skipIntro(): void {
    this.closeIntro(true);
  }

  public replayIntroAndTutorial(): void {
    this.tutorialDismissed = false;
    this.cb.onPersistTutorialDismissed(false);
    this.openIntro(true);
  }

  public dismissTutorial(): void {
    if (this.tutorialDismissed) return;
    this.tutorialDismissed = true;
    this.cb.onPersistTutorialDismissed(true);
    this.renderTutorial();
  }

  public toggleLegend(): void {
    if (this.legendOpen) {
      this.closeLegend();
      return;
    }
    this.legendOpen = true;
    this.lastLegendKey = "";
    this.renderLegend();
    this.cb.onTopBarDirty();
  }

  public closeLegend(): void {
    if (!this.legendOpen) return;
    this.legendOpen = false;
    this.legendEl.classList.add("is-hidden");
    this.cb.onTopBarDirty();
  }

  public setCleanHud(cleanHud: boolean): void {
    this.lastCleanHud = cleanHud;
    if (cleanHud && this.introOpen) {
      this.closeIntro(false);
    }
    if (cleanHud) {
      this.closeLegend();
      this.toastEl.classList.add("is-hidden");
      this.toastEl.setAttribute("aria-hidden", "true");
    }
    this.renderAll();
  }

  public setUiState(buildTrayOpen: boolean, activeModal: ModalId | null, curtainActive: boolean): void {
    this.lastBuildTrayOpen = buildTrayOpen;
    this.lastActiveModal = activeModal;
    this.lastCurtainActive = curtainActive;
    if (activeModal !== null) {
      this.closeLegend();
    }
    this.renderAll();
  }

  public syncSnapshot(
    snap: HudSnapshot,
    prev: HudSnapshot | null,
    buildTrayOpen: boolean,
    activeModal: ModalId | null,
    cleanHud: boolean,
    curtainActive: boolean,
  ): void {
    this.lastSnap = snap;
    this.lastBuildTrayOpen = buildTrayOpen;
    this.lastActiveModal = activeModal;
    this.lastCleanHud = cleanHud;
    this.lastCurtainActive = curtainActive;

    const stage = snap.unlock_stage || 1;
    const enteredTitle = snap.phase === "title" && prev !== null && prev.phase !== "title";
    if (this.introOpen && (enteredTitle || stage >= 6 || cleanHud)) {
      this.closeIntro(false);
    }
    if (this.legendOpen && (snap.phase === "title" || isEndgamePhase(snap.phase) || activeModal !== null || cleanHud)) {
      this.closeLegend();
    }

    const nextMask = ((snap.achievements_mask ?? 0) >>> 0) & MASK_16;
    const isReset = prev === null || prev.phase === "title" || snap.tick < prev.tick;
    const prevActive = prev !== null && (prev.phase === "playing" || prev.phase === "endless");
    const samePhase = prev !== null && prev.phase === snap.phase && snap.tick >= prev.tick && snap.phase !== "title";
    const toEndgame = prevActive && isEndgamePhase(snap.phase);

    if (isReset) {
      this.lastRunMask = nextMask;
      const merged = (this.lifetimeMask | nextMask) >>> 0;
      if (merged !== this.lifetimeMask) {
        this.lifetimeMask = merged;
        this.cb.onPersistAchievementsMask(merged);
        this.cb.onTopBarDirty();
        this.cb.onTitleDirty();
      }
      if (snap.phase === "title") {
        this.clearToasts();
      }
    } else if (samePhase || toEndgame) {
      const newly = diffNewAchievements(this.lastRunMask, nextMask);
      this.lastRunMask = nextMask;
      if (newly.length > 0) {
        for (const id of newly) {
          this.toastQueue.push(id);
        }
        const merged = (this.lifetimeMask | nextMask) >>> 0;
        if (merged !== this.lifetimeMask) {
          this.lifetimeMask = merged;
          this.cb.onPersistAchievementsMask(merged);
          this.cb.onTitleDirty();
        }
        this.trophyPulseUntil = performance.now() + TROPHY_PULSE_DURATION_MS;
        this.cb.onAchievementUnlocked();
        this.cb.onTopBarDirty();
        this.cb.onTrophyModalDirty();
        if (this.activeToastId === null && !cleanHud) {
          this.advanceToast(performance.now());
        }
      }
    } else {
      this.lastRunMask = nextMask;
    }

    this.renderAll();
  }

  public tick(now = performance.now()): void {
    if (this.trophyPulseUntil > 0 && now >= this.trophyPulseUntil) {
      this.trophyPulseUntil = 0;
      this.cb.onTopBarDirty();
    }
    if (this.activeToastId !== null && now >= this.activeToastUntil) {
      this.advanceToast(now);
    } else if (this.activeToastId === null && this.toastQueue.length > 0 && !this.lastCleanHud && !this.lastCurtainActive) {
      this.advanceToast(now);
    }
  }

  private closeIntro(allowMarkSeen: boolean): void {
    if (!this.introOpen) return;
    this.introOpen = false;
    if (allowMarkSeen && this.markSeenOnClose && !this.seenIntro) {
      this.seenIntro = true;
      this.cb.onMarkIntroSeen();
    }
    this.renderAll();
    this.cb.onIntroChanged(false);
  }

  private clearToasts(): void {
    this.toastQueue.length = 0;
    this.activeToastId = null;
    this.activeToastUntil = 0;
    this.toastEl.innerHTML = "";
    this.toastEl.classList.add("is-hidden");
    this.toastEl.setAttribute("aria-hidden", "true");
  }

  private advanceToast(now: number): void {
    const next = this.toastQueue.shift();
    if (next === undefined || this.lastCleanHud || this.lastCurtainActive) {
      this.activeToastId = null;
      this.activeToastUntil = 0;
      this.toastEl.innerHTML = "";
      this.toastEl.classList.add("is-hidden");
      this.toastEl.setAttribute("aria-hidden", "true");
      return;
    }
    this.activeToastId = next;
    this.activeToastUntil = now + ACH_TOAST_DURATION_MS;
    this.toastEl.innerHTML = renderAchievementToastHtml(next, this.locale);
    this.toastEl.classList.remove("is-hidden");
    this.toastEl.setAttribute("aria-hidden", "false");
  }

  private renderAll(): void {
    this.renderIntro();
    this.renderTutorial();
    this.renderLegend();
  }

  private renderIntro(): void {
    const visible = this.introOpen && !this.lastCleanHud && !this.lastCurtainActive;
    this.introEl.classList.toggle("is-hidden", !visible);
    if (!visible) return;
    const winTarget = this.lastSnap?.victory_target_eur || 550_000;
    const key = `${this.locale}|${this.introStep}|${winTarget}|${this.isTouchDevice ? 1 : 0}`;
    if (key === this.lastIntroKey) return;
    this.lastIntroKey = key;
    this.introEl.innerHTML = renderIntroOverlayHtml(this.introStep, this.locale, winTarget, this.isTouchDevice);
  }

  private renderTutorial(): void {
    const snap = this.lastSnap;
    const step =
      this.lastCleanHud || this.lastCurtainActive || this.lastBuildTrayOpen || snap === null
        ? null
        : resolveTutorialStep(snap, this.lastBuildTrayOpen, this.lastActiveModal, this.introOpen, this.tutorialDismissed);
    this.currentTutorialStep = step;
    if (step === null || snap === null) {
      this.tutorialEl.classList.add("is-hidden");
      return;
    }
    const stage = snap.unlock_stage || 1;
    const remaining = Math.max(1, (snap.goal_target > 0 && stage === 2 ? snap.goal_target : 3) - snap.player_building_count);
    this.tutorialEl.classList.toggle("has-dock", stage >= 2);
    this.tutorialEl.classList.remove("is-hidden");
    const key = `${this.locale}|${step}|${stage >= 2 ? 1 : 0}|${step === "expand_city" ? remaining : 0}|${this.isTouchDevice ? 1 : 0}`;
    if (key === this.lastTutorialKey) return;
    this.lastTutorialKey = key;
    this.tutorialEl.innerHTML = renderTutorialCoachHtml(step, snap, this.locale, this.isTouchDevice);
  }

  private renderLegend(): void {
    const snap = this.lastSnap;
    const visible =
      this.legendOpen &&
      !this.introOpen &&
      !this.lastCleanHud &&
      !this.lastCurtainActive &&
      this.lastActiveModal === null &&
      snap !== null &&
      snap.phase !== "title" &&
      !isEndgamePhase(snap.phase);
    this.legendEl.classList.toggle("is-hidden", !visible);
    if (!visible || snap === null) return;
    const winTarget = snap.victory_target_eur || 550_000;
    const key = `${this.locale}|${winTarget}`;
    if (key === this.lastLegendKey) return;
    this.lastLegendKey = key;
    this.legendEl.innerHTML = renderLegendPopoverHtml(this.locale, winTarget);
  }
}
