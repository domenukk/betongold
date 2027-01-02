import { AudioController } from "./audio.js";
import { dailyBerlinSeed, rollRunSeed } from "./empire_ui.js";
import { HudController } from "./hud.js";
import { getCopy } from "./i18n.js";
import { SafeStorage, type SaveSlotIndex } from "./storage.js";
import { EdgeCornerScroller } from "./ui_prefs.js";
import { bindTouchDismissGestures, PlacementUxController } from "./placement_ux.js";
import { createAsyncWebGpuFallbackGuard, isMobileClient, isWinitControlFlowError, loadWasmBundle, probeWebGpu, readAssetVersions, registerAssetServiceWorker } from "./webgpu_boot.js";
import {
  CAMERA_ORDER, HEATMAP_ORDER, MOOD_ORDER, parseHudSnapshot, parseOverlayFramePayload, TILE_SIZE_M,
  type Archetype, type BetongoldDebugApi, type BetongoldWasmExports, type CameraMode, type Difficulty,
  type HeatmapMode, type HudSnapshot, type LightingMood, type Locale, type OverlayFramePayload,
  type PlayerPersona, type RendererBackend, type RunMutator, type SaveSlotMeta, type ScenarioId,
  type SimCommand, type SimSpeed, type WasmCacheSource,
} from "./types.js";

const SNAPSHOT_POLL_INTERVAL_MS = 66; // ~15 Hz steady poll
const RIGHT_CLICK_DRAG_LIMIT_PX = 6;
const TOUCH_TAP_SLOP_PX = 10;
const DEFAULT_SEED = 2027;

interface BootParams {
  readonly requestedRenderer: RendererBackend | null;
  readonly webgpuFallback: boolean;
  readonly gamestate: string | null;
  readonly mood: LightingMood | null;
  readonly cleanHud: boolean;
  readonly seedOverride: number | null;
}

function parseBootParams(): BootParams {
  const params = new URLSearchParams(window.location.search);
  const rawRenderer = params.get("renderer") ?? params.get("backend");
  const requestedRenderer: RendererBackend | null = rawRenderer === "webgpu" || rawRenderer === "webgl2" ? rawRenderer : null;
  const rawGamestate = params.get("gamestate");
  const rawMood = params.get("mood");
  const mood: LightingMood | null = rawMood === "midday" || rawMood === "golden" || rawMood === "night" || rawMood === "rain" ? rawMood : null;
  const cleanParam = params.get("clean_hud");
  const rawSeed = params.get("seed")?.trim().toLowerCase() ?? "";
  let seedOverride: number | null = null;
  if (rawSeed === "daily") {
    seedOverride = dailyBerlinSeed();
  } else if (rawSeed.length > 0) {
    const n = Number(rawSeed);
    if (Number.isFinite(n) && n > 0) seedOverride = Math.floor(n) >>> 0;
  }
  return {
    requestedRenderer,
    webgpuFallback: params.get("webgpu_fallback") === "1",
    gamestate: rawGamestate !== null && rawGamestate.trim().length > 0 ? rawGamestate.trim() : null,
    mood,
    cleanHud: cleanParam === "1" || cleanParam === "true",
    seedOverride,
  };
}

function nextInCycle<T>(list: readonly T[], current: T): T {
  const idx = list.indexOf(current);
  return list[idx < 0 ? 0 : (idx + 1) % list.length] ?? list[0]!;
}

function startWasmApp(exportsObj: BetongoldWasmExports): void {
  if (typeof exportsObj.boot_betongold !== "function") return;
  try { exportsObj.boot_betongold(); } catch (err: unknown) { if (!isWinitControlFlowError(err)) throw err; }
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT" || target.isContentEditable;
}

async function boot(): Promise<void> {
  const canvasEl = document.getElementById("betongold-canvas");
  if (!(canvasEl instanceof HTMLCanvasElement)) {
    throw new Error("Missing #betongold-canvas element");
  }

  const params = parseBootParams();
  const versions = readAssetVersions();
  registerAssetServiceWorker();
  const storage = new SafeStorage();
  const savedLocale = storage.loadLocale();
  const savedAudio = storage.loadAudioPrefs();

  document.documentElement.lang = savedLocale;

  const audio = new AudioController(savedAudio.volumes, savedAudio.muted);

  let wasm: BetongoldWasmExports | null = null;
  let activeBackend: RendererBackend = "webgl2";
  let wasmCacheSource: WasmCacheSource = "network";
  let lastSnapshot: HudSnapshot | null = null;
  let lastOverlay: OverlayFramePayload | null = null;
  let hoveringInteractive = false;
  let lastNonZeroSpeed: SimSpeed = 1;
  let trackedSpeed: SimSpeed = 1;
  let pausedByModal = false;
  let speedBeforeModal: SimSpeed = 1;
  let hasReceivedOverlayPush = false;
  let lastAutosaveMonth = -1;
  let lastPollMs = 0;
  let forcePollNext = true;
  let pointerOverUi = true;
  let isTouchDevice =
    typeof window.matchMedia === "function" && window.matchMedia("(pointer: coarse)").matches;
  let edgeScrollEnabled = isTouchDevice ? false : storage.loadEdgeScroll();
  let activePersona: PlayerPersona = storage.loadPersona();
  let activeSlot: SaveSlotIndex | null = storage.loadActiveSlot();
  let contextLostCount = 0;
  let lastError: string | null = null;
  let bootDone = false;

  const heldKeys = new Set<string>();
  let rightDownPos: { readonly x: number; readonly y: number } | null = null;
  let paintingActive = false;
  let lastPaintedKey = "";
  let paintStreak = 0;
  let alertCycleIndex = 0;

  interface TouchPoint {
    startX: number;
    startY: number;
    x: number;
    y: number;
    moved: boolean;
  }
  const activeTouches = new Map<number, TouchPoint>();
  let prevPinch: { dist: number; angle: number; mx: number; my: number } | null = null;
  let multiTouchInGesture = false;

  const edgeScroller = new EdgeCornerScroller();

  const syncEdgeScroll = (): void => {
    // Web owns unified desktop edge & corner scrolling via `EdgeCornerScroller` so all 4 corners
    // pan smoothly even when corner HUD bars overlap the canvas; keep Bevy's canvas-only scroller off.
    if (wasm !== null) {
      try {
        wasm.bg_camera_action("edge_scroll", 0.0, 0.0);
      } catch (err: unknown) {
        console.warn("BETONGOLD: bg_camera_action(edge_scroll) failed:", err);
      }
    }
  };

  let currentCamera: CameraMode = "tactical";
  let currentMood: LightingMood = params.mood ?? "midday";
  let currentHeatmap: HeatmapMode = "none";

  const syncCanvasCursor = (): void => {
    const active = hoveringInteractive && !pointerOverUi && !hud.isCleanHud();
    canvasEl.classList.toggle("is-interactive", active);
  };

  const pushPointerOverUi = (over: boolean): void => {
    const blocked =
      over ||
      hud.isCurtainActive() ||
      hud.getActiveModal() !== null ||
      hud.isTitleVisible() ||
      hud.isEndgameVisible() ||
      hud.isIntroOpen();
    if (blocked === pointerOverUi) return;
    pointerOverUi = blocked;
    syncCanvasCursor();
    if (wasm !== null && typeof wasm.bg_set_pointer_over_ui === "function") {
      try {
        wasm.bg_set_pointer_over_ui(blocked);
      } catch (err: unknown) {
        console.warn("BETONGOLD: bg_set_pointer_over_ui error:", err);
      }
    }
    publishDebug();
  };

  const dispatchCommand = (cmd: SimCommand): boolean => {
    if (wasm === null) return false;
    if (cmd.cmd === "set_speed") {
      trackedSpeed = cmd.speed;
      if (cmd.speed !== 0) {
        lastNonZeroSpeed = cmd.speed;
      }
    } else if (cmd.cmd === "restart" || cmd.cmd === "start_game") {
      pausedByModal = false;
      trackedSpeed = 1;
      lastNonZeroSpeed = 1;
    }
    try {
      const ok = wasm.bg_dispatch_cmd(JSON.stringify(cmd));
      forcePollNext = true;
      return ok;
    } catch (err: unknown) {
      console.warn("BETONGOLD: bg_dispatch_cmd failed:", err);
      return false;
    }
  };

  const applyViewOptions = (
    camera: CameraMode,
    mood: LightingMood,
    heatmap: HeatmapMode,
  ): void => {
    currentCamera = camera;
    currentMood = mood;
    currentHeatmap = heatmap;
    if (wasm !== null) {
      try {
        wasm.bg_set_view_options(camera, mood, heatmap);
        forcePollNext = true;
      } catch (err: unknown) {
        console.warn("BETONGOLD: bg_set_view_options failed:", err);
      }
    }
  };

  const buildSaveMeta = (): SaveSlotMeta => ({
    houses: lastSnapshot?.player_building_count ?? lastSnapshot?.building_count ?? 0,
    cashEur: Math.round(lastSnapshot?.cash_eur ?? 0),
    year: lastSnapshot?.year ?? 1,
    month: lastSnapshot?.month ?? 1,
    scenario: lastSnapshot?.scenario ?? "kreuz_kiez",
    savedAtMs: Date.now(),
    ...(lastSnapshot?.archetype !== undefined ? { archetype: lastSnapshot.archetype } : {}),
    persona: activePersona,
  });

  const refreshHudSaves = (): void => {
    hud.setSaveState(storage.hasSave(), storage.getAutosaveMeta(), storage.listSaveSlots(), activeSlot);
  };

  const persistSaveNow = (): boolean => {
    if (wasm === null) return false;
    if (lastSnapshot !== null && lastSnapshot.phase === "title") return false;
    try {
      const json = wasm.bg_export_save_json();
      if (json.length <= 2) return false;
      const meta = buildSaveMeta();
      storage.saveAutosave(json, meta);
      if (activeSlot !== null) storage.saveSlot(activeSlot, json, meta);
      refreshHudSaves();
      return true;
    } catch (err: unknown) {
      console.warn("BETONGOLD: bg_export_save_json failed:", err);
      return false;
    }
  };

  const saveToSlot = (slot: 1 | 2 | 3): boolean => {
    if (wasm === null) return false;
    try {
      const json = wasm.bg_export_save_json();
      if (json.length <= 2) return false;
      activeSlot = slot;
      storage.saveActiveSlot(slot);
      const meta = buildSaveMeta();
      storage.saveSlot(slot, json, meta);
      storage.saveAutosave(json, meta);
      refreshHudSaves();
      return true;
    } catch (err: unknown) {
      console.warn("BETONGOLD: saveToSlot failed:", err);
      return false;
    }
  };

  const restorePersonaFromMeta = (meta: SaveSlotMeta | null | undefined): void => {
    if (meta?.persona !== undefined) {
      activePersona = meta.persona;
      storage.savePersona(activePersona);
      hud.setPersona(activePersona);
    }
  };

  const loadFromSlot = (slot: 1 | 2 | 3): boolean => {
    if (wasm === null) return false;
    const saved = storage.loadSlot(slot);
    if (saved === null) return false;
    try {
      pausedByModal = false;
      const ok = wasm.bg_import_save_json(saved);
      if (ok) {
        activeSlot = slot;
        storage.saveActiveSlot(slot);
        restorePersonaFromMeta(storage.listSaveSlots()[slot - 1]);
        refreshHudSaves();
        forcePollNext = true;
        canvasEl.focus();
      }
      return ok;
    } catch (err: unknown) {
      console.warn("BETONGOLD: loadFromSlot failed:", err);
      return false;
    }
  };

  const saveAudioPrefs = (): void => {
    storage.saveAudioPrefs({ volumes: audio.getVolumes(), muted: audio.isMuted() });
  };

  const applySnapshot = (snap: HudSnapshot): void => {
    lastSnapshot = snap;
    if (!pausedByModal) {
      trackedSpeed = snap.speed;
      if (snap.speed !== 0) {
        lastNonZeroSpeed = snap.speed;
      }
    }
    currentCamera = snap.camera_mode;
    currentMood = snap.mood;
    currentHeatmap = snap.heatmap;

    for (const cue of snap.pending_audio) {
      audio.playCue(cue);
    }

    audio.syncState({
      mood: snap.mood,
      phase: snap.phase,
      paused: snap.speed === 0 || hud.getActiveModal() !== null || hud.isIntroOpen(),
      tense: snap.referendum_pct >= 62 || snap.active_disaster !== null,
    });

    if (hud.isCurtainActive() && snap.ready && snap.frame_count >= 1) {
      hud.setCurtainProgress(100, "");
      hud.dismissCurtain();
      pushPointerOverUi(false);
    }

    hud.applySnapshot(snap);
    placementUx.syncConfirmBar(snap);
    placementUx.syncDragGhostPill();

    // Autosave every single completed month during active gameplay (#88).
    if (snap.phase === "playing" || snap.phase === "endless") {
      const totalMonths = (snap.year - 1) * 12 + snap.month;
      if (totalMonths !== lastAutosaveMonth) {
        lastAutosaveMonth = totalMonths;
        persistSaveNow();
      }
    }

    publishDebug();
  };

  const pollSnapshot = (force: boolean): HudSnapshot | null => {
    if (wasm === null) return null;
    try {
      const raw = force ? wasm.bg_poll_snapshot_force_json() : wasm.bg_poll_snapshot_json();
      if (raw.length === 0) return null;
      const snap = parseHudSnapshot(raw);
      if (snap !== null) {
        applySnapshot(snap);
      }
      return snap;
    } catch (err: unknown) {
      console.warn("BETONGOLD: snapshot poll error:", err);
      return null;
    }
  };

  const syncOverlayPause = (): void => {
    const blocked = hud.getActiveModal() !== null || hud.isIntroOpen();
    const activePlay =
      lastSnapshot !== null &&
      (lastSnapshot.phase === "playing" || lastSnapshot.phase === "endless");
    if (blocked && !pausedByModal && activePlay && trackedSpeed !== 0) {
      speedBeforeModal = trackedSpeed;
      pausedByModal = true;
      dispatchCommand({ cmd: "set_speed", speed: 0 });
    } else if (!blocked && pausedByModal) {
      pausedByModal = false;
      if (activePlay || lastSnapshot?.phase === "title") {
        dispatchCommand({ cmd: "set_speed", speed: speedBeforeModal });
      }
    }
    pushPointerOverUi(false);
    if (lastSnapshot !== null) {
      audio.syncState({
        mood: lastSnapshot.mood,
        phase: lastSnapshot.phase,
        paused: lastSnapshot.speed === 0 || blocked,
      });
    }
    publishDebug();
  };

  const beginNewRun = (
    archetype: Archetype,
    difficulty: Difficulty,
    sandbox: boolean,
    scenario: ScenarioId,
    mutator: RunMutator,
    dailySeed: boolean,
  ): void => {
    lastAutosaveMonth = -1;
    pausedByModal = false;
    trackedSpeed = 1;
    lastNonZeroSpeed = 1;
    dispatchCommand({ cmd: "set_difficulty", difficulty });
    dispatchCommand({
      cmd: "start_game",
      archetype,
      seed: rollRunSeed(params.seedOverride, dailySeed),
      sandbox,
      scenario,
      mutator,
    });
    if (hud.maybeOpenIntro(sandbox)) {
      speedBeforeModal = 1;
      pausedByModal = true;
      dispatchCommand({ cmd: "set_speed", speed: 0 });
    }
    canvasEl.focus();
  };

  const hud = new HudController(
    {
      onCommand: (cmd) => {
        if (cmd.cmd === "set_speed" && hud.getActiveModal() === null && !hud.isIntroOpen()) {
          pausedByModal = false;
        }
        dispatchCommand(cmd);
      },
      onStartGame: (archetype, difficulty, sandbox, scenario, mutator, dailySeed) => {
        activeSlot = null;
        storage.saveActiveSlot(null);
        refreshHudSaves();
        beginNewRun(archetype, difficulty, sandbox, scenario, mutator, dailySeed);
      },
      onStartInSlot: (slot, archetype, difficulty, sandbox, scenario, mutator, dailySeed) => {
        activeSlot = slot;
        storage.saveActiveSlot(slot);
        refreshHudSaves();
        beginNewRun(archetype, difficulty, sandbox, scenario, mutator, dailySeed);
      },
      onPersonaChanged: (persona) => {
        activePersona = persona;
        storage.savePersona(persona);
      },
      onContinueGame: () => {
        pausedByModal = false;
        const saved = storage.loadSave();
        if (saved !== null && wasm !== null) {
          const ok = wasm.bg_import_save_json(saved);
          if (ok) {
            restorePersonaFromMeta(storage.getAutosaveMeta());
            forcePollNext = true;
            canvasEl.focus();
            return;
          }
        }
        dispatchCommand({ cmd: "start_game", archetype: "rent_shark", seed: DEFAULT_SEED, sandbox: false });
        canvasEl.focus();
      },
      onCycleHeatmap: () => {
        applyViewOptions(currentCamera, currentMood, nextInCycle(HEATMAP_ORDER, currentHeatmap));
      },
      onSetMood: (mood) => {
        applyViewOptions(currentCamera, mood, currentHeatmap);
      },
      onSetCamera: (camera) => {
        applyViewOptions(camera, currentMood, currentHeatmap);
      },
      onSetHeatmap: (heatmap) => {
        applyViewOptions(currentCamera, currentMood, heatmap);
      },
      onFocusWorld: (worldX, worldZ) => {
        if (wasm !== null) {
          try {
            wasm.bg_camera_focus(worldX, worldZ);
          } catch (err: unknown) {
            console.warn("BETONGOLD: bg_camera_focus failed:", err);
          }
        }
      },
      onSetLocale: (locale: Locale) => {
        storage.saveLocale(locale);
        hud.setLocale(locale);
        publishDebug();
      },
      onToggleMute: () => {
        audio.setMuted(!audio.isMuted());
        hud.setAudioDisplay(audio.getVolumes(), audio.isMuted());
        saveAudioPrefs();
      },
      onVolumeChange: (channel, value) => {
        audio.setVolumes({ [channel]: value });
        if (channel === "master" && value > 0 && audio.isMuted()) {
          audio.setMuted(false);
        }
        hud.setAudioDisplay(audio.getVolumes(), audio.isMuted());
        saveAudioPrefs();
      },
      onSaveNow: () => persistSaveNow(),
      onSaveSlot: (slot) => saveToSlot(slot),
      onLoadSlot: (slot) => loadFromSlot(slot),
      onExportSave: () => {
        if (wasm === null) return;
        try {
          const json = wasm.bg_export_save_json();
          if (json.length > 2) {
            const stamp = lastSnapshot !== null ? `y${lastSnapshot.year}m${lastSnapshot.month}` : "save";
            storage.downloadJsonFile(json, `betongold-${stamp}.json`);
          }
        } catch (err: unknown) {
          console.warn("BETONGOLD: export save failed:", err);
        }
      },
      onImportSaveText: (json) => {
        if (wasm === null) return false;
        try {
          const ok = wasm.bg_import_save_json(json);
          if (ok) {
            storage.saveAutosave(json, buildSaveMeta());
            refreshHudSaves();
            forcePollNext = true;
          }
          return ok;
        } catch (err: unknown) {
          console.warn("BETONGOLD: import save failed:", err);
          return false;
        }
      },
      onToggleFullscreen: () => {
        if (document.fullscreenElement === null) {
          void document.documentElement.requestFullscreen?.().catch((err: unknown) => console.warn("BETONGOLD: fullscreen failed:", err));
        } else {
          void document.exitFullscreen?.().catch((err: unknown) => console.warn("BETONGOLD: exitFullscreen failed:", err));
        }
      },
      onSetEdgeScroll: (enabled: boolean) => {
        edgeScrollEnabled = enabled; storage.saveEdgeScroll(enabled);
        hud.setEdgeScrollDisplay(edgeScrollEnabled, isTouchDevice); syncEdgeScroll();
      },
      onUiClick: () => { audio.playCue("ui_click"); },
      onConfirmPlacement: () => placementUx.confirmPlacement(),
      onCancelPlacement: () => placementUx.cancelPlacement(),
      onModalChanged: () => { syncOverlayPause(); placementUx.syncConfirmBar(lastSnapshot); },
      onPersistAchievementsMask: (mask) => storage.saveAchievementsMask(mask),
      onMarkIntroSeen: () => storage.markIntroSeen(),
      onPersistTutorialDismissed: (dismissed) => storage.setTutorialDismissed(dismissed),
      onAchievementUnlocked: () => audio.playCue("upgrade_done"),
      onIntroChanged: () => syncOverlayPause(),
    },
    {
      locale: savedLocale,
      cleanHud: params.cleanHud,
      hasSave: storage.hasSave(),
      autosaveMeta: storage.getAutosaveMeta(),
      saveSlots: storage.listSaveSlots(),
      activeSlot,
      persona: activePersona,
      persistentStorage: storage.isPersistent(),
      volumes: savedAudio.volumes,
      muted: savedAudio.muted,
      edgeScrollEnabled,
      isTouchDevice,
      seenIntro: storage.hasSeenIntro(),
      tutorialDismissed: storage.isTutorialDismissed(),
      lifetimeMask: storage.loadAchievementsMask(),
    },
  );

  const mobileRenderCapDpr = 1.5;
  let dprMediaQuery: MediaQueryList | null = null;
  const applyMobileCanvasDprCap = (): void => {
    const dpr = window.devicePixelRatio || 1;
    const isMobileViewport = isMobileClient() || isTouchDevice || window.innerWidth <= 900;
    if (isMobileViewport && dpr > mobileRenderCapDpr) {
      const scale = dpr / mobileRenderCapDpr;
      const pct = 100 / scale;
      canvasEl.style.setProperty("--bg-canvas-w", `${pct.toFixed(4)}%`);
      canvasEl.style.setProperty("--bg-canvas-h", `${pct.toFixed(4)}%`);
      canvasEl.style.setProperty("--bg-canvas-scale", scale.toFixed(6));
    } else {
      canvasEl.style.removeProperty("--bg-canvas-w");
      canvasEl.style.removeProperty("--bg-canvas-h");
      canvasEl.style.removeProperty("--bg-canvas-scale");
    }
    dprMediaQuery?.removeEventListener("change", applyMobileCanvasDprCap);
    dprMediaQuery = typeof window.matchMedia === "function" ? window.matchMedia(`(resolution: ${dpr}dppx)`) : null;
    dprMediaQuery?.addEventListener("change", applyMobileCanvasDprCap, { once: true });
  };
  applyMobileCanvasDprCap();
  window.addEventListener("resize", applyMobileCanvasDprCap, { passive: true });
  const toNormCanvas = (nx: number, ny: number): readonly [number, number] | null => {
    if (!Number.isFinite(nx) || !Number.isFinite(ny) || nx < 0 || ny < 0 || nx > 1 || ny > 1) return null;
    return [nx, ny];
  };

  const placementUx = new PlacementUxController(
    canvasEl,
    document.getElementById("build-tray")!,
    document.getElementById("placement-confirm-bar")!,
    document.getElementById("drag-ghost-pill")!,
    {
      getSnapshot: () => lastSnapshot, getOverlay: () => lastOverlay, getLocale: () => hud.getLocale(),
      isTouchDevice: () => isTouchDevice, isModalOpen: () => hud.getActiveModal() !== null,
      isCurtainActive: () => hud.isCurtainActive(), isBuildTrayOpen: () => hud.isBuildTrayOpen(),
      closeBuildTray: () => hud.closeBuildTray(), closeModal: () => hud.openModal(null),
      dispatch: (cmd) => dispatchCommand(cmd),
      previewCanvas: (nx, ny) => {
        const pt = toNormCanvas(nx, ny);
        if (pt !== null && wasm !== null && typeof wasm.bg_preview_canvas === "function") {
          wasm.bg_preview_canvas(pt[0], pt[1]);
          forcePollNext = true;
        }
      },
      clearPreview: () => { if (wasm !== null && typeof wasm.bg_clear_preview === "function") { wasm.bg_clear_preview(); forcePollNext = true; } },
      onUiClick: () => audio.playCue("ui_click"),
      refreshDock: () => { if (lastSnapshot !== null) hud.applySnapshot(lastSnapshot); },
    },
  );
  bindTouchDismissGestures({
    inspectorEl: document.getElementById("inspector-panel")!,
    modalHostEl: document.getElementById("modal-host")!,
    onCloseInspector: () => { dispatchCommand({ cmd: "clear_selection" }); },
    onCloseModal: () => { hud.openModal(null); },
  });

  const debugApi: BetongoldDebugApi = {
    get backend(): RendererBackend { return activeBackend; },
    get wasmCacheSource(): WasmCacheSource { return wasmCacheSource; },
    get ready(): boolean { return bootDone && (lastSnapshot?.ready ?? false); },
    get curtainActive(): boolean { return hud.isCurtainActive(); },
    get cleanHud(): boolean { return hud.isCleanHud(); },
    get locale(): Locale { return hud.getLocale(); },
    get activeModal() { return hud.getActiveModal(); },
    get buildTrayOpen(): boolean { return hud.isBuildTrayOpen(); },
    get pointerOverUi(): boolean { return pointerOverUi; },
    get contextLostCount(): number { return contextLostCount; },
    get storageAvailable(): boolean { return storage.isPersistent(); },
    get lastSnapshot(): HudSnapshot | null { return lastSnapshot; },
    get lastOverlay(): OverlayFramePayload | null { return lastOverlay; },
    get lastError(): string | null { return lastError; },
    dispatch: (cmd) => dispatchCommand(cmd),
    setLocale: (loc) => { storage.saveLocale(loc); hud.setLocale(loc); },
    setCleanHud: (enabled) => { hud.setCleanHud(enabled); if (wasm !== null) { try { wasm.bg_set_clean_hud(enabled); } catch (err: unknown) { console.warn("BETONGOLD: bg_set_clean_hud failed:", err); } } },
    openModal: (modal) => hud.openModal(modal),
    loadGamestate: (slug) => { if (wasm === null) return false; try { pausedByModal = false; const ok = wasm.bg_load_gamestate(slug); forcePollNext = true; return ok; } catch (err: unknown) { console.warn("BETONGOLD: bg_load_gamestate failed:", err); return false; } },
    setViewOptions: (c, m, h) => applyViewOptions(c, m, h),
    stepTicks: (count) => { if (wasm === null) return; try { wasm.bg_step_ticks(count); forcePollNext = true; } catch (err: unknown) { console.warn("BETONGOLD: bg_step_ticks failed:", err); } },
    pollForce: () => pollSnapshot(true),
    getUiSummary: () => hud.getUiSummary(),
    skipIntro: () => hud.skipIntro(),
    isIntroOpen: () => hud.isIntroOpen(),
    getAchievementsMask: () => hud.getAchievementsMask(),
    getTutorialStep: () => hud.getTutorialStep(),
    tapCanvas: (nx, ny) => {
      const pt = toNormCanvas(nx, ny);
      if (pt !== null && wasm !== null && typeof wasm.bg_tap_canvas === "function") {
        wasm.bg_tap_canvas(pt[0], pt[1]);
        forcePollNext = true;
      }
    },
    previewCanvas: (nx, ny) => {
      const pt = toNormCanvas(nx, ny);
      if (pt !== null && wasm !== null && typeof wasm.bg_preview_canvas === "function") {
        wasm.bg_preview_canvas(pt[0], pt[1]);
        forcePollNext = true;
      }
    },
    clearPreview: () => { placementUx.clearLockedPreview(); },
  };

  const applyOverlayPayload = (payload: OverlayFramePayload): void => {
    lastOverlay = payload;
    hoveringInteractive = payload.hovering_interactive === true;
    syncCanvasCursor();
    hud.syncOverlays(payload);
  };

  // Same-rAF lockstep overlay hook invoked from Bevy's `Last` schedule (#63/#64 / Wave 10).
  window.__BG_SYNC_OVERLAYS__ = (json: string): void => {
    hasReceivedOverlayPush = true;
    const payload = parseOverlayFramePayload(json);
    if (payload !== null) {
      applyOverlayPayload(payload);
    }
  };

  const publishDebug = (): void => {
    window.__BETONGOLD__ = debugApi;
  };
  publishDebug();

  const isPaintableTool = (): boolean => {
    const t = lastSnapshot?.active_tool;
    return t === "build_road" || t === "build_neubau" || t === "build_plattenbau";
  };

  const tryPaintHoveredTile = (): void => {
    if (!paintingActive || !isPaintableTool() || pointerOverUi) return;
    const hp = lastSnapshot?.hover_preview;
    if (hp === null || hp === undefined) return;
    const key = `${hp.x},${hp.z}`;
    if (key === lastPaintedKey) return;
    lastPaintedKey = key;
    if (!hp.valid) return;
    if (dispatchCommand({ cmd: "paint_tile", x: hp.x, z: hp.z })) {
      paintStreak += 1;
      const cue = lastSnapshot?.active_tool === "build_road" ? "road_place" : "build_place";
      const pitch = 1.0 + Math.min(paintStreak, 8) * 0.045;
      audio.playCue(cue, pitch);
    }
  };

  // Pointer & hover tracking (plus 1-finger pan / 2-finger pinch-zoom & orbit on touch)
  const readPinchState = (): { dist: number; angle: number; mx: number; my: number } | null => {
    if (activeTouches.size < 2) return null;
    const iter = activeTouches.values();
    const a = iter.next().value;
    const b = iter.next().value;
    if (a === undefined || b === undefined) return null;
    return {
      dist: Math.hypot(b.x - a.x, b.y - a.y),
      angle: Math.atan2(b.y - a.y, b.x - a.x),
      mx: (a.x + b.x) * 0.5,
      my: (a.y + b.y) * 0.5,
    };
  };

  window.addEventListener(
    "pointermove",
    (ev: PointerEvent) => {
      if (ev.pointerType === "touch") {
        if (placementUx.handleGhostNudgeMove(ev)) return;
        const pt = activeTouches.get(ev.pointerId);
        if (pt === undefined) return;
        const dx = ev.clientX - pt.x;
        const dy = ev.clientY - pt.y;
        pt.x = ev.clientX;
        pt.y = ev.clientY;
        if (!pt.moved && Math.hypot(pt.x - pt.startX, pt.y - pt.startY) > TOUCH_TAP_SLOP_PX) {
          pt.moved = true;
        }
        if (wasm === null || hud.getActiveModal() !== null || hud.isCurtainActive()) return;
        if (activeTouches.size === 1) {
          if (pt.moved && !paintingActive) {
            const distM = lastOverlay?.camera_distance ?? 28;
            const scale = (distM / Math.max(480, window.innerHeight)) * 1.15;
            wasm.bg_camera_action("pan", -dx * scale, dy * scale);
          } else if (paintingActive) {
            tryPaintHoveredTile();
          }
        } else if (activeTouches.size >= 2) {
          paintingActive = false;
          const cur = readPinchState();
          if (cur !== null && prevPinch !== null) {
            const dDist = cur.dist - prevPinch.dist;
            if (Math.abs(dDist) > 1.2) {
              wasm.bg_camera_action("zoom", dDist * 0.015, 0);
            }
            let dAngle = cur.angle - prevPinch.angle;
            while (dAngle > Math.PI) dAngle -= Math.PI * 2;
            while (dAngle < -Math.PI) dAngle += Math.PI * 2;
            const yaw = dAngle * 0.9 + (cur.mx - prevPinch.mx) * 0.0045;
            const pitch = (cur.my - prevPinch.my) * 0.003;
            if (Math.abs(yaw) > 0.002 || Math.abs(pitch) > 0.002) {
              wasm.bg_camera_action("orbit", yaw, pitch);
            }
          }
          prevPinch = cur;
        }
        return;
      }
      edgeScroller.onPointerMove(ev.clientX, ev.clientY);
      const target = ev.target;
      const overInteractive =
        target instanceof Element && target.closest(".ui-interactive") !== null;
      pushPointerOverUi(overInteractive);
      if (overInteractive || hud.isCurtainActive()) {
        hud.clearCursor();
      } else {
        hud.setCursorScreenPos(ev.clientX, ev.clientY);
        if (paintingActive) {
          tryPaintHoveredTile();
        }
      }
    },
    { passive: true },
  );

  canvasEl.addEventListener("pointerleave", () => {
    hud.clearCursor();
  });

  canvasEl.addEventListener("pointerdown", (ev: PointerEvent) => {
    if (ev.pointerType === "touch") {
      if (!isTouchDevice) {
        isTouchDevice = true;
        hud.setEdgeScrollDisplay(false, true);
        syncEdgeScroll();
      }
      if (hud.isBuildTrayOpen()) hud.closeBuildTray();
      if (placementUx.tryStartGhostNudge(ev, lastSnapshot, lastOverlay)) {
        pushPointerOverUi(false);
        return;
      }
      activeTouches.set(ev.pointerId, {
        startX: ev.clientX,
        startY: ev.clientY,
        x: ev.clientX,
        y: ev.clientY,
        moved: false,
      });
      prevPinch = readPinchState();
      if (activeTouches.size >= 2) {
        multiTouchInGesture = true;
        paintingActive = false;
      }
      pushPointerOverUi(false);
      return;
    }
    if (ev.button === 2) {
      rightDownPos = { x: ev.clientX, y: ev.clientY };
    } else if (ev.button === 0 && isPaintableTool() && hud.getActiveModal() === null && !hud.isCurtainActive()) {
      paintingActive = true;
      paintStreak = 0;
      const hp = lastSnapshot?.hover_preview;
      // Record initial tile (handled by Bevy's own click handler) so dragging onto neighbors paints cleanly.
      lastPaintedKey = hp !== null && hp !== undefined ? `${hp.x},${hp.z}` : "";
    }
    pushPointerOverUi(false);
  });

  const endTouchPointer = (ev: PointerEvent, allowTap: boolean): void => {
    if (ev.pointerType !== "touch") return;
    if (placementUx.handleGhostNudgeEnd(ev)) return;
    const pt = activeTouches.get(ev.pointerId);
    const wasSingleShortTap =
      allowTap &&
      pt !== undefined &&
      !pt.moved &&
      !multiTouchInGesture &&
      activeTouches.size === 1;
    activeTouches.delete(ev.pointerId);
    prevPinch = readPinchState();
    if (activeTouches.size === 0) {
      multiTouchInGesture = false;
    }
    if (
      wasSingleShortTap &&
      wasm !== null &&
      !hud.isCurtainActive() &&
      hud.getActiveModal() === null &&
      !hud.isTitleVisible() &&
      !hud.isEndgameVisible() &&
      !hud.isIntroOpen()
    ) {
      const rect = canvasEl.getBoundingClientRect();
      if (rect.width > 1 && rect.height > 1) {
        const lx = ev.clientX - rect.left;
        const ly = ev.clientY - rect.top;
        if (lx >= 0 && ly >= 0 && lx <= rect.width && ly <= rect.height) {
          const nx = lx / rect.width;
          const ny = ly / rect.height;
          if (placementUx.shouldInterceptTap(lastSnapshot)) {
            placementUx.handleCanvasPreviewTap(nx, ny);
          } else if (typeof wasm.bg_tap_canvas === "function") {
            wasm.bg_tap_canvas(nx, ny);
            forcePollNext = true;
          }
        }
      }
    }
  };

  window.addEventListener("pointerup", (ev: PointerEvent) => {
    endTouchPointer(ev, true);
    if (ev.button === 0) {
      paintingActive = false;
      lastPaintedKey = "";
      paintStreak = 0;
    }
    if (ev.button === 2 && rightDownPos !== null) {
      const dx = ev.clientX - rightDownPos.x;
      const dy = ev.clientY - rightDownPos.y;
      rightDownPos = null;
      if (Math.hypot(dx, dy) <= RIGHT_CLICK_DRAG_LIMIT_PX) {
        hud.handleCanvasRightClick();
      }
    }
  });
  window.addEventListener("pointercancel", (ev: PointerEvent) => {
    endTouchPointer(ev, false);
  });

  canvasEl.addEventListener("contextmenu", (ev: MouseEvent) => {
    ev.preventDefault();
  });

  // Prevent browser pinch-zoom so trackpad zoom drives only the 3D camera (#63).
  canvasEl.addEventListener(
    "wheel",
    (ev: WheelEvent) => {
      if (ev.ctrlKey) {
        ev.preventDefault();
      }
    },
    { passive: false },
  );

  // Reset held keys on blur / visibilitychange
  const clearHeldKeys = (): void => {
    heldKeys.clear();
    rightDownPos = null;
    paintingActive = false;
    lastPaintedKey = "";
    paintStreak = 0;
    hud.clearCursor();
  };
  window.addEventListener("blur", clearHeldKeys);
  window.addEventListener("beforeunload", () => {
    if (lastSnapshot !== null && (lastSnapshot.phase === "playing" || lastSnapshot.phase === "endless")) {
      persistSaveNow();
    }
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      clearHeldKeys();
      if (lastSnapshot !== null && (lastSnapshot.phase === "playing" || lastSnapshot.phase === "endless")) {
        persistSaveNow();
      }
    }
  });

  document.addEventListener("fullscreenchange", () => {
    if (lastSnapshot !== null) {
      hud.applySnapshot(lastSnapshot);
    }
  });

  // WebGL2 context recovery listeners
  canvasEl.addEventListener("webglcontextlost", (ev: Event) => {
    ev.preventDefault();
    contextLostCount += 1;
    clearHeldKeys();
    hud.showRecoveryBanner(getCopy(hud.getLocale()).loading.contextLost);
    publishDebug();
  });

  canvasEl.addEventListener("webglcontextrestored", () => {
    hud.hideRecoveryBanner();
    publishDebug();
  });

  // Keyboard shortcuts (strictly guarded behind loading curtain!)
  window.addEventListener("keydown", (ev: KeyboardEvent) => {
    if (hud.isCurtainActive()) {
      return;
    }
    if (isEditableTarget(ev.target)) {
      if (ev.key === "Escape") {
        hud.handleEscape();
      }
      return;
    }
    heldKeys.add(ev.code);

    if (ev.key === "Escape") {
      ev.preventDefault();
      hud.handleEscape();
      return;
    }

    if (hud.isIntroOpen()) {
      if (ev.key === "ArrowRight" || ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        hud.nextIntro();
      } else if (ev.key === "ArrowLeft") {
        ev.preventDefault();
        hud.prevIntro();
      }
      return;
    }

    if (hud.isTitleVisible() || hud.isEndgameVisible()) {
      return;
    }

    const stage = lastSnapshot?.unlock_stage ?? 1;

    if (ev.key === "Tab") {
      ev.preventDefault();
      if (stage >= 4) {
        hud.toggleModal("senate");
      }
      return;
    }

    if ((ev.ctrlKey || ev.metaKey) && !ev.altKey && ev.key.toLowerCase() === "z") {
      ev.preventDefault();
      if (lastSnapshot?.can_undo === true) {
        dispatchCommand({ cmd: "undo_last_build" });
      }
      return;
    }

    if (ev.ctrlKey || ev.metaKey || ev.altKey) {
      return;
    }

    if (hud.getActiveModal() !== null) {
      return;
    }

    const lower = ev.key.toLowerCase();
    if (ev.code === "Space") {
      ev.preventDefault();
      pausedByModal = false;
      const cur = trackedSpeed;
      dispatchCommand({ cmd: "set_speed", speed: cur === 0 ? lastNonZeroSpeed : 0 });
    } else if (ev.key === "1") {
      pausedByModal = false;
      dispatchCommand({ cmd: "set_speed", speed: 1 });
    } else if (ev.key === "2") {
      pausedByModal = false;
      dispatchCommand({ cmd: "set_speed", speed: 2 });
    } else if (ev.key === "3") {
      pausedByModal = false;
      dispatchCommand({ cmd: "set_speed", speed: 3 });
    } else if (lower === "b" && stage >= 2) {
      hud.toggleBuildTray();
    } else if (lower === "r" && stage >= 3) {
      const next = lastSnapshot?.active_tool === "build_road" ? "inspect" : "build_road";
      hud.closeBuildTray();
      dispatchCommand({ cmd: "set_tool", tool: next });
    } else if (lower === "m" && stage >= 3) {
      const next = lastSnapshot?.active_tool === "merge_block" ? "inspect" : "merge_block";
      hud.closeBuildTray();
      if (next === "merge_block" && lastSnapshot?.selected !== null) {
        dispatchCommand({ cmd: "clear_selection" });
      }
      dispatchCommand({ cmd: "set_tool", tool: next });
    } else if (lower === "x" && stage >= 3) {
      const next = lastSnapshot?.active_tool === "demolish" ? "inspect" : "demolish";
      hud.closeBuildTray();
      dispatchCommand({ cmd: "set_tool", tool: next });
    } else if (lower === "f") {
      const fx = lastSnapshot?.starter_focus_x ?? 6.5 * TILE_SIZE_M;
      const fz = lastSnapshot?.starter_focus_z ?? 6.5 * TILE_SIZE_M;
      if (wasm !== null) wasm.bg_camera_focus(fx, fz);
    } else if (lower === "n") {
      const targets: { readonly wx: number; readonly wz: number; readonly id: number }[] = [];
      if (lastSnapshot !== null) {
        for (const pin of lastSnapshot.world_pins) {
          targets.push({ wx: pin.world_x, wz: pin.world_z, id: pin.building_id });
        }
        if (lastSnapshot.active_disaster !== null) {
          targets.push({
            wx: (lastSnapshot.active_disaster.target_x + 0.5) * TILE_SIZE_M,
            wz: (lastSnapshot.active_disaster.target_z + 0.5) * TILE_SIZE_M,
            id: 0,
          });
        }
      }
      if (targets.length > 0 && wasm !== null) {
        const pick = targets[alertCycleIndex % targets.length]!;
        alertCycleIndex = (alertCycleIndex + 1) % targets.length;
        wasm.bg_camera_focus(pick.wx, pick.wz);
        if (pick.id > 0) dispatchCommand({ cmd: "select_building", id: pick.id });
      }
    } else if (lower === "h" && stage >= 5) {
      applyViewOptions(currentCamera, currentMood, nextInCycle(HEATMAP_ORDER, currentHeatmap));
    } else if (lower === "c") {
      applyViewOptions(nextInCycle(CAMERA_ORDER, currentCamera), currentMood, currentHeatmap);
    } else if (lower === "l") {
      applyViewOptions(currentCamera, nextInCycle(MOOD_ORDER, currentMood), currentHeatmap);
    }
  });

  window.addEventListener("keyup", (ev: KeyboardEvent) => {
    heldKeys.delete(ev.code);
  });

  // Boot seamlessly (WebGPU-first with silent automatic WebGL2 fallback; zero tech jargon in UI)
  const copy = getCopy(hud.getLocale());
  hud.setCurtainProgress(12, copy.loading.probing);

  let tryWebGpu = false;
  if (params.requestedRenderer === "webgpu" || (params.requestedRenderer !== "webgl2" && !isMobileClient())) {
    tryWebGpu = await probeWebGpu();
  }

  const webGpuFallbackGuard = createAsyncWebGpuFallbackGuard(() => lastSnapshot?.ready === true);
  const onDownloadProgress = (frac: number): void => {
    hud.setCurtainProgress(18 + frac * 56, copy.loading.downloading);
  };

  let loaded: BetongoldWasmExports | null = null;
  if (tryWebGpu) {
    try {
      hud.setCurtainProgress(18, copy.loading.downloading);
      const res = await loadWasmBundle("webgpu", versions.webgpu, onDownloadProgress);
      hud.setCurtainProgress(80, copy.loading.booting);
      webGpuFallbackGuard.arm();
      startWasmApp(res.exports);
      activeBackend = "webgpu";
      wasmCacheSource = res.cacheSource;
      loaded = res.exports;
    } catch (err: unknown) {
      webGpuFallbackGuard.disarm();
      console.warn("BETONGOLD: primary boot failed; retrying fallback:", err);
    }
  }

  if (loaded === null) {
    try {
      hud.setCurtainProgress(18, copy.loading.downloading);
      const res = await loadWasmBundle("webgl2", versions.webgl2, onDownloadProgress);
      hud.setCurtainProgress(82, copy.loading.booting);
      startWasmApp(res.exports);
      activeBackend = "webgl2";
      wasmCacheSource = res.cacheSource;
      loaded = res.exports;
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : String(err);
      lastError = msg;
      console.warn("BETONGOLD: engine bundle unavailable:", err);
      hud.setCurtainProgress(100, copy.loading.missingWasm);
      publishDebug();
      return;
    }
  }

  wasm = loaded;
  bootDone = true;
  audio.attachSynth(wasm);
  syncEdgeScroll();
  hud.setCurtainProgress(92, copy.loading.waitingFrame);

  // Apply URL query overrides
  if (params.cleanHud) {
    wasm.bg_set_clean_hud(true);
    hud.setCleanHud(true);
  }
  if (params.gamestate !== null) {
    wasm.bg_load_gamestate(params.gamestate);
  }
  if (params.mood !== null) {
    applyViewOptions(currentCamera, params.mood, currentHeatmap);
  }

  forcePollNext = true;
  publishDebug();

  // Check whether any active pointer gesture should pause edge-pan.
  const frameLoop = (nowMs: number): void => {
    const canEdgePan =
      wasm !== null && edgeScrollEnabled && !isTouchDevice && !hud.isCurtainActive() &&
      hud.getActiveModal() === null && !hud.isTitleVisible() && !hud.isEndgameVisible() &&
      !hud.isIntroOpen() && !hud.isPopoverOpen() && !paintingActive && !placementUx.isDraggingOrNudging() &&
      activeTouches.size === 0;
    const edgePan = edgeScroller.step(nowMs, canEdgePan, pointerOverUi, lastOverlay?.camera_distance ?? 28);
    if (edgePan !== null && wasm !== null) {
      wasm.bg_camera_action("pan", edgePan.dx, edgePan.dy);
    }
    // 60 Hz fallback overlay poll if Bevy hasn't pushed via `__BG_SYNC_OVERLAYS__`.
    if (!hasReceivedOverlayPush && wasm !== null && typeof wasm.bg_poll_overlays_json === "function") {
      try {
        const rawOverlays = wasm.bg_poll_overlays_json();
        if (rawOverlays.length > 0) {
          const parsed = parseOverlayFramePayload(rawOverlays);
          if (parsed !== null) applyOverlayPayload(parsed);
        }
      } catch (err: unknown) {
        console.warn("BETONGOLD: bg_poll_overlays_json error:", err);
      }
    }
    if (forcePollNext || nowMs - lastPollMs >= SNAPSHOT_POLL_INTERVAL_MS) {
      const shouldForce = forcePollNext || hud.isCurtainActive();
      forcePollNext = false;
      lastPollMs = nowMs;
      pollSnapshot(shouldForce);
      if (lastSnapshot?.ready === true) {
        webGpuFallbackGuard.disarm();
      }
      hud.tickUi();
    }
    window.requestAnimationFrame(frameLoop);
  };
  window.requestAnimationFrame(frameLoop);
}

void boot().catch((err: unknown) => {
  console.error("BETONGOLD: unexpected fatal boot error:", err);
  const status = document.getElementById("curtain-status");
  if (status !== null) {
    status.textContent = err instanceof Error ? err.message : String(err);
  }
});
