import { DEFAULT_AUDIO_VOLUMES } from "./storage.js";
import type { AudioCue, AudioVolumes, GamePhase, LightingMood } from "./types.js";

const DEFAULT_SAMPLE_RATE = 48_000;
const GAIN_RAMP_SECS = 0.06;
const AMBIENCE_CROSSFADE_SECS = 0.9;
const MUSIC_CROSSFADE_SECS = 1.6;
const MUSIC_LOOP_SECS = 16.0;
const MAX_ACTIVE_VOICES = 14;
const MAX_SAME_CUE_VOICES = 3;
const RETRIGGER_MIN_MS = 45;

export interface AudioSynthSource {
  bg_synth_audio_cue(cueName: string): Float32Array;
  bg_audio_sample_rate(): number;
}

type BusName = "music" | "sfx" | "ambience" | "ui";

interface ActiveVoice {
  readonly cue: AudioCue;
  readonly source: AudioBufferSourceNode;
  readonly gain: GainNode;
  readonly startedAt: number;
}

interface LoopingLayer {
  readonly cue: AudioCue;
  readonly source: AudioBufferSourceNode;
  readonly gain: GainNode;
}

export interface AudioSyncState {
  readonly mood: LightingMood;
  readonly phase: GamePhase;
  readonly paused: boolean;
  readonly tense?: boolean;
}

function classifyBus(cue: AudioCue): BusName {
  if (cue === "music_loop" || cue === "music_tense" || cue === "music_night") return "music";
  if (cue === "ambience_city" || cue === "ambience_rain") return "ambience";
  if (
    cue === "ui_click" ||
    cue === "ui_error" ||
    cue === "dilemma_pop" ||
    cue === "advisor_chime" ||
    cue === "undo_pop"
  ) {
    return "ui";
  }
  return "sfx";
}

function clamp01(v: number): number {
  if (!Number.isFinite(v)) return 0;
  return Math.max(0, Math.min(1, v));
}

function rampGain(param: AudioParam, now: number, target: number, duration: number): void {
  const safeTarget = clamp01(target);
  const safeDur = Math.max(0.005, duration);
  param.cancelScheduledValues(now);
  param.setValueAtTime(param.value, now);
  param.linearRampToValueAtTime(safeTarget, now + safeDur);
}

/**
 * WebAudio controller for BETONGOLD.
 * - Unlocks strictly on first user gesture (`pointerdown` / `keydown` / `touchstart`).
 * - Lazily caches interleaved stereo `AudioBuffer`s from WASM (`bg_synth_audio_cue`).
 * - Separate `master` / `music` / `sfx` / `ambience` / `ui` gain buses.
 * - Smooth `linearRampToValueAtTime` fading (never `setValueCurveAtTime`).
 * - Bounded voice stealing on rapid retriggers and smooth mood-aware ambience switching.
 */
export class AudioController {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private buses: Record<BusName, GainNode> | null = null;
  private synth: AudioSynthSource | null = null;
  private sampleRate = DEFAULT_SAMPLE_RATE;

  private readonly cache = new Map<AudioCue, AudioBuffer>();
  private readonly failedCues = new Set<AudioCue>();
  private readonly activeVoices: ActiveVoice[] = [];
  private readonly lastCueMs = new Map<AudioCue, number>();

  private musicLayer: LoopingLayer | null = null;
  private musicTenseLayer: LoopingLayer | null = null;
  private musicNightLayer: LoopingLayer | null = null;
  private musicOriginTime = 0;
  private desiredTense = false;
  private desiredNight = false;
  private ambienceLayer: LoopingLayer | null = null;
  private desiredAmbience: "ambience_city" | "ambience_rain" = "ambience_city";
  private desiredMusicDuck = 1.0;

  private volumes: AudioVolumes = { ...DEFAULT_AUDIO_VOLUMES };
  private muted = false;
  private unlocked = false;
  private disposed = false;

  private readonly onGestureBound: () => void;
  private readonly onVisibilityBound: () => void;

  public constructor(initialVolumes?: AudioVolumes, initialMuted?: boolean) {
    if (initialVolumes !== undefined) {
      this.volumes = { ...initialVolumes };
    }
    if (initialMuted !== undefined) {
      this.muted = initialMuted;
    }

    this.onGestureBound = () => {
      this.unlockFromGesture();
    };
    this.onVisibilityBound = () => {
      this.syncContextSuspended();
    };

    window.addEventListener("pointerdown", this.onGestureBound, { passive: true });
    window.addEventListener("keydown", this.onGestureBound, { passive: true });
    window.addEventListener("touchstart", this.onGestureBound, { passive: true });
    document.addEventListener("visibilitychange", this.onVisibilityBound);
  }

  public attachSynth(source: AudioSynthSource): void {
    this.synth = source;
    try {
      const rate = source.bg_audio_sample_rate();
      if (Number.isFinite(rate) && rate >= 8_000 && rate <= 192_000) {
        this.sampleRate = Math.round(rate);
      }
    } catch (err: unknown) {
      console.warn("BETONGOLD: failed reading bg_audio_sample_rate:", err);
    }
    if (this.unlocked && !this.disposed) {
      this.ensureLoopsStarted();
    }
  }

  public isUnlocked(): boolean {
    return this.unlocked;
  }

  public isMuted(): boolean {
    return this.muted;
  }

  public getVolumes(): AudioVolumes {
    return { ...this.volumes };
  }

  public setMuted(muted: boolean): void {
    if (this.muted === muted) return;
    this.muted = muted;
    this.applyAllBusGains(GAIN_RAMP_SECS);
  }

  public setVolumes(partial: Partial<AudioVolumes>): void {
    this.volumes = {
      master: partial.master !== undefined ? clamp01(partial.master) : this.volumes.master,
      music: partial.music !== undefined ? clamp01(partial.music) : this.volumes.music,
      sfx: partial.sfx !== undefined ? clamp01(partial.sfx) : this.volumes.sfx,
      ambience: partial.ambience !== undefined ? clamp01(partial.ambience) : this.volumes.ambience,
      ui: partial.ui !== undefined ? clamp01(partial.ui) : this.volumes.ui,
    };
    this.applyAllBusGains(GAIN_RAMP_SECS);
  }

  public syncState(state: AudioSyncState): void {
    const nextAmbience: "ambience_city" | "ambience_rain" =
      state.mood === "rain" ? "ambience_rain" : "ambience_city";
    const nextDuck =
      state.phase === "victory" ||
      state.phase === "victory_offshore" ||
      state.phase === "victory_saint" ||
      state.phase === "defeat_expropriated" ||
      state.phase === "defeat_bankrupt"
        ? 0.25
        : state.paused
          ? 0.48
          : state.phase === "title"
            ? 0.72
            : 1.0;

    const nextTense = state.tense === true && state.phase !== "title";
    const nextNight =
      !nextTense && (state.mood === "night" || state.mood === "golden" || state.mood === "rain");
    const ambienceChanged = nextAmbience !== this.desiredAmbience;
    const musicMixChanged =
      Math.abs(nextDuck - this.desiredMusicDuck) > 0.01 ||
      nextTense !== this.desiredTense ||
      nextNight !== this.desiredNight;
    this.desiredAmbience = nextAmbience;
    this.desiredMusicDuck = nextDuck;
    this.desiredTense = nextTense;
    this.desiredNight = nextNight;

    if (!this.unlocked || this.ctx === null || this.synth === null) {
      return;
    }
    this.ensureLoopsStarted();
    if (ambienceChanged) {
      this.crossfadeAmbience(nextAmbience);
    }
    if (musicMixChanged) {
      this.syncMusicMix(MUSIC_CROSSFADE_SECS);
    }
  }

  public playCue(cue: AudioCue, playbackRate = 1.0): void {
    if (
      cue === "music_loop" ||
      cue === "music_tense" ||
      cue === "music_night" ||
      cue === "ambience_city" ||
      cue === "ambience_rain"
    ) {
      return;
    }
    if (!this.unlocked || this.disposed || this.ctx === null || this.buses === null) {
      return;
    }
    if (document.hidden || this.ctx.state !== "running") {
      return;
    }

    const nowMs = performance.now();
    const prevMs = this.lastCueMs.get(cue);
    if (prevMs !== undefined && nowMs - prevMs < RETRIGGER_MIN_MS) {
      return;
    }
    this.lastCueMs.set(cue, nowMs);

    const buffer = this.getOrSynthBuffer(cue);
    if (buffer === null) {
      return;
    }

    this.pruneStoppedVoices();
    this.enforceVoiceLimits(cue);

    const ctx = this.ctx;
    const now = ctx.currentTime;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    if (Number.isFinite(playbackRate) && playbackRate !== 1.0) {
      source.playbackRate.setValueAtTime(Math.max(0.5, Math.min(2.0, playbackRate)), now);
    }

    const voiceGain = ctx.createGain();
    voiceGain.gain.setValueAtTime(1.0, now);

    const bus = this.buses[classifyBus(cue)];
    source.connect(voiceGain);
    voiceGain.connect(bus);

    const voice: ActiveVoice = { cue, source, gain: voiceGain, startedAt: nowMs };
    this.activeVoices.push(voice);

    source.onended = () => {
      const idx = this.activeVoices.indexOf(voice);
      if (idx >= 0) {
        this.activeVoices.splice(idx, 1);
      }
      source.disconnect();
      voiceGain.disconnect();
    };

    try {
      source.start(now);
    } catch (err: unknown) {
      console.warn(`BETONGOLD: failed starting audio cue ${cue}:`, err);
    }
  }

  public dispose(): void {
    this.disposed = true;
    window.removeEventListener("pointerdown", this.onGestureBound);
    window.removeEventListener("keydown", this.onGestureBound);
    window.removeEventListener("touchstart", this.onGestureBound);
    document.removeEventListener("visibilitychange", this.onVisibilityBound);

    for (const v of this.activeVoices) {
      try {
        v.source.stop();
      } catch (err: unknown) {
        console.warn("BETONGOLD: audio voice stop warning:", err);
      }
    }
    this.activeVoices.length = 0;

    if (this.musicLayer !== null) {
      try {
        this.musicLayer.source.stop();
      } catch (err: unknown) {
        console.warn("BETONGOLD: music loop stop warning:", err);
      }
      this.musicLayer = null;
    }
    if (this.musicTenseLayer !== null) {
      try {
        this.musicTenseLayer.source.stop();
      } catch (err: unknown) {
        console.warn("BETONGOLD: music_tense loop stop warning:", err);
      }
      this.musicTenseLayer = null;
    }
    if (this.musicNightLayer !== null) {
      try {
        this.musicNightLayer.source.stop();
      } catch (err: unknown) {
        console.warn("BETONGOLD: music_night loop stop warning:", err);
      }
      this.musicNightLayer = null;
    }
    if (this.ambienceLayer !== null) {
      try {
        this.ambienceLayer.source.stop();
      } catch (err: unknown) {
        console.warn("BETONGOLD: ambience loop stop warning:", err);
      }
      this.ambienceLayer = null;
    }

    if (this.ctx !== null) {
      void this.ctx.close().catch((err: unknown) => {
        console.warn("BETONGOLD: AudioContext close warning:", err);
      });
      this.ctx = null;
      this.masterGain = null;
      this.buses = null;
    }
    this.cache.clear();
  }

  private unlockFromGesture(): void {
    if (this.disposed || this.unlocked) {
      return;
    }
    const AudioCtor = window.AudioContext;
    if (typeof AudioCtor !== "function") {
      return;
    }
    try {
      const ctx = new AudioCtor({ sampleRate: this.sampleRate });
      const master = ctx.createGain();
      const music = ctx.createGain();
      const sfx = ctx.createGain();
      const ambience = ctx.createGain();
      const ui = ctx.createGain();

      music.connect(master);
      sfx.connect(master);
      ambience.connect(master);
      ui.connect(master);
      master.connect(ctx.destination);

      this.ctx = ctx;
      this.masterGain = master;
      this.buses = { music, sfx, ambience, ui };
      this.unlocked = true;

      const now = ctx.currentTime;
      master.gain.setValueAtTime(this.muted ? 0 : this.volumes.master, now);
      music.gain.setValueAtTime(this.volumes.music, now);
      sfx.gain.setValueAtTime(this.volumes.sfx, now);
      ambience.gain.setValueAtTime(this.volumes.ambience, now);
      ui.gain.setValueAtTime(this.volumes.ui, now);
    } catch (err: unknown) {
      console.warn("BETONGOLD: AudioContext initialization failed:", err);
      return;
    }

    window.removeEventListener("pointerdown", this.onGestureBound);
    window.removeEventListener("keydown", this.onGestureBound);
    window.removeEventListener("touchstart", this.onGestureBound);

    this.syncContextSuspended();
    if (this.synth !== null) {
      this.ensureLoopsStarted();
    }
  }

  private syncContextSuspended(): void {
    const ctx = this.ctx;
    if (ctx === null || this.disposed) return;
    if (document.hidden) {
      if (ctx.state === "running") {
        void ctx.suspend().catch((err: unknown) => {
          console.warn("BETONGOLD: AudioContext suspend warning:", err);
        });
      }
    } else if (ctx.state === "suspended") {
      void ctx.resume().catch((err: unknown) => {
        console.warn("BETONGOLD: AudioContext resume warning:", err);
      });
    }
  }

  private applyAllBusGains(duration: number): void {
    const ctx = this.ctx;
    const master = this.masterGain;
    const buses = this.buses;
    if (ctx === null || master === null || buses === null) return;
    const now = ctx.currentTime;
    try {
      rampGain(master.gain, now, this.muted ? 0 : this.volumes.master, duration);
      rampGain(buses.music.gain, now, this.volumes.music, duration);
      rampGain(buses.sfx.gain, now, this.volumes.sfx, duration);
      rampGain(buses.ambience.gain, now, this.volumes.ambience, duration);
      rampGain(buses.ui.gain, now, this.volumes.ui, duration);
    } catch (err: unknown) {
      console.warn("BETONGOLD: gain ramp error:", err);
    }
  }

  private getOrSynthBuffer(cue: AudioCue): AudioBuffer | null {
    const cached = this.cache.get(cue);
    if (cached !== undefined) {
      return cached;
    }
    if (this.failedCues.has(cue) || this.ctx === null || this.synth === null) {
      return null;
    }
    let interleaved: Float32Array;
    try {
      interleaved = this.synth.bg_synth_audio_cue(cue);
    } catch (err: unknown) {
      console.warn(`BETONGOLD: bg_synth_audio_cue(${cue}) failed:`, err);
      this.failedCues.add(cue);
      return null;
    }
    const frames = Math.floor(interleaved.length / 2);
    if (frames <= 0) {
      this.failedCues.add(cue);
      return null;
    }
    const buffer = this.ctx.createBuffer(2, frames, this.sampleRate);
    const left = buffer.getChannelData(0);
    const right = buffer.getChannelData(1);
    for (let i = 0; i < frames; i += 1) {
      const l = interleaved[i * 2] ?? 0;
      const r = interleaved[i * 2 + 1] ?? 0;
      left[i] = Number.isFinite(l) ? Math.max(-1, Math.min(1, l)) : 0;
      right[i] = Number.isFinite(r) ? Math.max(-1, Math.min(1, r)) : 0;
    }
    this.cache.set(cue, buffer);
    return buffer;
  }

  private startLoop(
    cue: AudioCue,
    bus: BusName,
    targetGain: number,
    fadeSecs: number,
    syncToMusicClock = false,
  ): LoopingLayer | null {
    if (this.ctx === null || this.buses === null) return null;
    const buffer = this.getOrSynthBuffer(cue);
    if (buffer === null) return null;
    const ctx = this.ctx;
    const now = ctx.currentTime;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    const gain = ctx.createGain();
    gain.gain.setValueAtTime(0.0, now);
    gain.gain.linearRampToValueAtTime(clamp01(targetGain), now + Math.max(0.02, fadeSecs));
    source.connect(gain);
    gain.connect(this.buses[bus]);
    const dur = buffer.duration > 0 ? buffer.duration : MUSIC_LOOP_SECS;
    // Compute phase offset strictly AFTER synchronous synthesis so stems stay sample-locked.
    const rawOffset = syncToMusicClock ? Math.max(0, now - this.musicOriginTime) : 0;
    const safeOffset = ((rawOffset % dur) + dur) % dur;
    source.start(now, safeOffset);
    return { cue, source, gain };
  }

  private fadeOutLoop(layer: LoopingLayer, fadeSecs: number): void {
    const ctx = this.ctx;
    if (ctx === null) return;
    const now = ctx.currentTime;
    try {
      rampGain(layer.gain.gain, now, 0.0, fadeSecs);
      layer.source.stop(now + fadeSecs + 0.08);
    } catch (err: unknown) {
      console.warn(`BETONGOLD: fadeOutLoop(${layer.cue}) warning:`, err);
    }
  }

  private ensureLoopsStarted(): void {
    if (this.ctx === null) return;
    if (this.musicLayer === null) {
      const playDay = !this.desiredTense && !this.desiredNight;
      this.musicLayer = this.startLoop("music_loop", "music", playDay ? this.desiredMusicDuck : 0, 0.8);
      if (this.musicLayer !== null) {
        this.musicOriginTime = this.ctx.currentTime;
      }
    }
    if (this.desiredTense && this.musicTenseLayer === null) {
      this.musicTenseLayer = this.startLoop(
        "music_tense",
        "music",
        this.desiredMusicDuck,
        MUSIC_CROSSFADE_SECS,
        true,
      );
      if (this.musicTenseLayer !== null) this.syncMusicMix(MUSIC_CROSSFADE_SECS);
    }
    if (this.desiredNight && this.musicNightLayer === null) {
      this.musicNightLayer = this.startLoop(
        "music_night",
        "music",
        this.desiredMusicDuck,
        MUSIC_CROSSFADE_SECS,
        true,
      );
      if (this.musicNightLayer !== null) this.syncMusicMix(MUSIC_CROSSFADE_SECS);
    }
    if (this.ambienceLayer === null) {
      this.ambienceLayer = this.startLoop(this.desiredAmbience, "ambience", 1.0, 0.8);
    }
  }

  private syncMusicMix(fadeSecs: number): void {
    if (this.ctx === null) return;
    const now = this.ctx.currentTime;
    const useTense = this.desiredTense && this.musicTenseLayer !== null;
    const useNight = !useTense && this.desiredNight && this.musicNightLayer !== null;
    const useDay = !useTense && !useNight;
    if (this.musicLayer !== null) {
      rampGain(this.musicLayer.gain.gain, now, useDay ? this.desiredMusicDuck : 0, fadeSecs);
    }
    if (this.musicTenseLayer !== null) {
      rampGain(this.musicTenseLayer.gain.gain, now, useTense ? this.desiredMusicDuck : 0, fadeSecs);
    }
    if (this.musicNightLayer !== null) {
      rampGain(this.musicNightLayer.gain.gain, now, useNight ? this.desiredMusicDuck : 0, fadeSecs);
    }
  }

  private crossfadeAmbience(nextCue: "ambience_city" | "ambience_rain"): void {
    if (this.ambienceLayer !== null && this.ambienceLayer.cue === nextCue) {
      return;
    }
    const previous = this.ambienceLayer;
    const incoming = this.startLoop(nextCue, "ambience", 1.0, AMBIENCE_CROSSFADE_SECS);
    if (incoming !== null) {
      this.ambienceLayer = incoming;
      if (previous !== null) {
        this.fadeOutLoop(previous, AMBIENCE_CROSSFADE_SECS);
      }
    }
  }

  private pruneStoppedVoices(): void {
    // Active voices remove themselves on `onended`; guard against runaway arrays.
    while (this.activeVoices.length > MAX_ACTIVE_VOICES * 2) {
      const oldest = this.activeVoices.shift();
      if (oldest !== undefined) {
        this.stealVoice(oldest);
      }
    }
  }

  private enforceVoiceLimits(cue: AudioCue): void {
    let sameCount = 0;
    for (const v of this.activeVoices) {
      if (v.cue === cue) sameCount += 1;
    }
    while (sameCount >= MAX_SAME_CUE_VOICES) {
      const idx = this.activeVoices.findIndex((v) => v.cue === cue);
      if (idx < 0) break;
      const [victim] = this.activeVoices.splice(idx, 1);
      if (victim !== undefined) this.stealVoice(victim);
      sameCount -= 1;
    }
    while (this.activeVoices.length >= MAX_ACTIVE_VOICES) {
      const oldest = this.activeVoices.shift();
      if (oldest !== undefined) this.stealVoice(oldest);
    }
  }

  private stealVoice(voice: ActiveVoice): void {
    const ctx = this.ctx;
    if (ctx === null) return;
    const now = ctx.currentTime;
    try {
      rampGain(voice.gain.gain, now, 0.0, 0.02);
      voice.source.stop(now + 0.03);
    } catch (err: unknown) {
      console.warn(`BETONGOLD: stealVoice(${voice.cue}) warning:`, err);
    }
  }
}
