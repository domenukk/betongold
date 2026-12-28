import { defaultPersona, normalizePersona } from "./personas.js";
import type { Archetype, AudioVolumes, Locale, PlayerPersona, SaveSlotMeta, ScenarioId } from "./types.js";

const KEY_AUTOSAVE = "betongold_save_autosave";
const KEY_AUTOSAVE_LEGACY = "betongold.autosave.v1";
const KEY_SLOT_PREFIX = "betongold_save_slot_";
const KEY_ACTIVE_SLOT = "betongold.active_slot.v1";
const KEY_PERSONA = "betongold.persona.v1";
const KEY_LOCALE = "betongold.locale.v1";
const KEY_AUDIO = "betongold.audio.v1";
const KEY_EDGE_SCROLL = "betongold.edge_scroll.v1";
const KEY_ACHIEVEMENTS = "betongold.achievements.v1";
const KEY_INTRO_SEEN = "betongold.intro_seen.v1";
const KEY_TUTORIAL_DISMISSED = "betongold.tutorial_dismissed.v1";

export type SaveSlotIndex = 1 | 2 | 3;

interface StoredSaveEnvelope {
  readonly version: 2;
  readonly meta: SaveSlotMeta | null;
  readonly json: string;
}

function normalizeScenario(raw: unknown): ScenarioId {
  if (raw === "mitte_spitze" || raw === "ost_platte") return raw;
  return "kreuz_kiez";
}

function parseEnvelope(raw: string | null): StoredSaveEnvelope | null {
  if (raw === null || raw.length <= 2) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed === "object" && parsed !== null) {
      const rec = parsed as Record<string, unknown>;
      if (rec["version"] === 2 && typeof rec["json"] === "string" && rec["json"].length > 2) {
        const m = rec["meta"];
        let meta: SaveSlotMeta | null = null;
        if (typeof m === "object" && m !== null) {
          const mr = m as Record<string, unknown>;
          if (typeof mr["houses"] === "number" && typeof mr["cashEur"] === "number") {
            const archRaw = mr["archetype"];
            const archetype: Archetype | undefined =
              archRaw === "rent_shark" ||
              archRaw === "subsidy_baron" ||
              archRaw === "hipster_flipper" ||
              archRaw === "honest_coop"
                ? archRaw
                : undefined;
            meta = {
              houses: Math.max(0, Math.round(mr["houses"])),
              cashEur: Math.round(mr["cashEur"]),
              year: typeof mr["year"] === "number" ? Math.max(1, Math.round(mr["year"])) : 1,
              month: typeof mr["month"] === "number" ? Math.max(1, Math.min(12, Math.round(mr["month"]))) : 1,
              scenario: normalizeScenario(mr["scenario"]),
              savedAtMs: typeof mr["savedAtMs"] === "number" ? mr["savedAtMs"] : 0,
              ...(archetype !== undefined ? { archetype } : {}),
              ...(mr["persona"] !== undefined ? { persona: normalizePersona(mr["persona"]) } : {}),
            };
          }
        }
        return { version: 2, meta, json: rec["json"] };
      }
      // Legacy raw save JSON
      const cash = typeof rec["cash_eur"] === "number" ? Math.round(rec["cash_eur"]) : 0;
      const houses = typeof rec["player_building_count"] === "number"
        ? Math.max(0, Math.round(rec["player_building_count"]))
        : 0;
      const meta: SaveSlotMeta | null =
        cash !== 0 || houses > 0
          ? {
              houses,
              cashEur: cash,
              year: typeof rec["year"] === "number" ? Math.max(1, Math.round(rec["year"])) : 1,
              month: typeof rec["month"] === "number" ? Math.max(1, Math.round(rec["month"])) : 1,
              scenario: normalizeScenario(rec["scenario"]),
              savedAtMs: 0,
            }
          : null;
      return { version: 2, meta, json: raw };
    }
  } catch {
    return null;
  }
  return null;
}

export interface StoredAudioPrefs {
  readonly volumes: AudioVolumes;
  readonly muted: boolean;
}

export const DEFAULT_AUDIO_VOLUMES: AudioVolumes = {
  master: 0.78,
  music: 0.42,
  sfx: 0.82,
  ambience: 0.55,
  ui: 0.75,
};

function clamp01(value: unknown, fallback: number): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    return fallback;
  }
  return Math.max(0, Math.min(1, value));
}

/**
 * Safe persistence layer that degrades cleanly to an in-memory Map under
 * sandboxed CSP (`origin === "null"`) or strict privacy modes without throwing.
 */
export class SafeStorage {
  private readonly memory = new Map<string, string>();
  private persistent = false;
  private warned = false;

  public constructor() {
    this.persistent = this.probeLocalStorage();
  }

  public isPersistent(): boolean {
    return this.persistent;
  }

  private probeLocalStorage(): boolean {
    try {
      if (typeof window === "undefined") {
        return false;
      }
      if (window.origin === "null") {
        return false;
      }
      const probeKey = "betongold.__probe__";
      window.localStorage.setItem(probeKey, "1");
      window.localStorage.removeItem(probeKey);
      return true;
    } catch (err: unknown) {
      this.warnOnce("localStorage unavailable; using session-only memory store:", err);
      return false;
    }
  }

  private warnOnce(message: string, err: unknown): void {
    if (!this.warned) {
      this.warned = true;
      console.warn(`BETONGOLD: ${message}`, err);
    }
  }

  public getItem(key: string): string | null {
    if (this.persistent) {
      try {
        return window.localStorage.getItem(key);
      } catch (err: unknown) {
        this.persistent = false;
        this.warnOnce("localStorage read failed; switching to memory store:", err);
      }
    }
    return this.memory.get(key) ?? null;
  }

  public setItem(key: string, value: string): void {
    this.memory.set(key, value);
    if (this.persistent) {
      try {
        window.localStorage.setItem(key, value);
      } catch (err: unknown) {
        this.warnOnce("localStorage write failed; keeping value in memory:", err);
      }
    }
  }

  public removeItem(key: string): void {
    this.memory.delete(key);
    if (this.persistent) {
      try {
        window.localStorage.removeItem(key);
      } catch (err: unknown) {
        this.warnOnce("localStorage remove failed:", err);
      }
    }
  }

  private readAutosaveEnvelope(): StoredSaveEnvelope | null {
    return parseEnvelope(this.getItem(KEY_AUTOSAVE)) ?? parseEnvelope(this.getItem(KEY_AUTOSAVE_LEGACY));
  }

  public hasSave(): boolean {
    return this.readAutosaveEnvelope() !== null;
  }

  public loadSave(): string | null {
    return this.readAutosaveEnvelope()?.json ?? null;
  }

  public getAutosaveMeta(): SaveSlotMeta | null {
    return this.readAutosaveEnvelope()?.meta ?? null;
  }

  public saveAutosave(json: string, meta: SaveSlotMeta | null = null): void {
    if (json.length <= 2) return;
    const envelope: StoredSaveEnvelope = { version: 2, meta, json };
    this.setItem(KEY_AUTOSAVE, JSON.stringify(envelope));
  }

  public saveSlot(slot: SaveSlotIndex, json: string, meta: SaveSlotMeta): void {
    if (json.length <= 2) return;
    const envelope: StoredSaveEnvelope = { version: 2, meta, json };
    this.setItem(`${KEY_SLOT_PREFIX}${slot}`, JSON.stringify(envelope));
  }

  public loadSlot(slot: SaveSlotIndex): string | null {
    return parseEnvelope(this.getItem(`${KEY_SLOT_PREFIX}${slot}`))?.json ?? null;
  }

  public listSaveSlots(): readonly (SaveSlotMeta | null)[] {
    return [1, 2, 3].map((s) => parseEnvelope(this.getItem(`${KEY_SLOT_PREFIX}${s}`))?.meta ?? null);
  }

  public loadPersona(): PlayerPersona {
    const raw = this.getItem(KEY_PERSONA);
    if (raw === null) return defaultPersona();
    try {
      return normalizePersona(JSON.parse(raw));
    } catch {
      return defaultPersona();
    }
  }

  public savePersona(persona: PlayerPersona): void {
    this.setItem(KEY_PERSONA, JSON.stringify(persona));
  }

  public loadActiveSlot(): SaveSlotIndex | null {
    const raw = this.getItem(KEY_ACTIVE_SLOT);
    if (raw === "1") return 1;
    if (raw === "2") return 2;
    if (raw === "3") return 3;
    return null;
  }

  public saveActiveSlot(slot: SaveSlotIndex | null): void {
    if (slot === null) {
      this.removeItem(KEY_ACTIVE_SLOT);
    } else {
      this.setItem(KEY_ACTIVE_SLOT, String(slot));
    }
  }

  public loadLocale(): Locale {
    const raw = this.getItem(KEY_LOCALE);
    if (raw === "de" || raw === "en") {
      return raw;
    }
    return "en";
  }

  public saveLocale(locale: Locale): void {
    this.setItem(KEY_LOCALE, locale);
  }

  public loadEdgeScroll(): boolean {
    const raw = this.getItem(KEY_EDGE_SCROLL);
    return raw === null ? true : raw === "1";
  }

  public saveEdgeScroll(enabled: boolean): void {
    this.setItem(KEY_EDGE_SCROLL, enabled ? "1" : "0");
  }

  public loadAchievementsMask(): number {
    const raw = this.getItem(KEY_ACHIEVEMENTS);
    if (raw === null) return 0;
    const parsed = Number(raw);
    return Number.isFinite(parsed) && parsed > 0 ? parsed >>> 0 : 0;
  }

  public saveAchievementsMask(mask: number): void {
    this.setItem(KEY_ACHIEVEMENTS, String(mask >>> 0));
  }

  public hasSeenIntro(): boolean {
    return this.getItem(KEY_INTRO_SEEN) === "1";
  }

  public markIntroSeen(): void {
    this.setItem(KEY_INTRO_SEEN, "1");
  }

  public isTutorialDismissed(): boolean {
    return this.getItem(KEY_TUTORIAL_DISMISSED) === "1";
  }

  public setTutorialDismissed(dismissed: boolean): void {
    this.setItem(KEY_TUTORIAL_DISMISSED, dismissed ? "1" : "0");
  }

  public loadAudioPrefs(): StoredAudioPrefs {
    const raw = this.getItem(KEY_AUDIO);
    if (raw === null) {
      return { volumes: { ...DEFAULT_AUDIO_VOLUMES }, muted: false };
    }
    try {
      const parsed: unknown = JSON.parse(raw);
      if (typeof parsed !== "object" || parsed === null) {
        return { volumes: { ...DEFAULT_AUDIO_VOLUMES }, muted: false };
      }
      const rec = parsed as Record<string, unknown>;
      const vols =
        typeof rec["volumes"] === "object" && rec["volumes"] !== null
          ? (rec["volumes"] as Record<string, unknown>)
          : {};
      return {
        muted: rec["muted"] === true,
        volumes: {
          master: clamp01(vols["master"], DEFAULT_AUDIO_VOLUMES.master),
          music: clamp01(vols["music"], DEFAULT_AUDIO_VOLUMES.music),
          sfx: clamp01(vols["sfx"], DEFAULT_AUDIO_VOLUMES.sfx),
          ambience: clamp01(vols["ambience"], DEFAULT_AUDIO_VOLUMES.ambience),
          ui: clamp01(vols["ui"], DEFAULT_AUDIO_VOLUMES.ui),
        },
      };
    } catch (err: unknown) {
      console.warn("BETONGOLD: ignoring malformed stored audio prefs:", err);
      return { volumes: { ...DEFAULT_AUDIO_VOLUMES }, muted: false };
    }
  }

  public saveAudioPrefs(prefs: StoredAudioPrefs): void {
    try {
      this.setItem(KEY_AUDIO, JSON.stringify(prefs));
    } catch (err: unknown) {
      console.warn("BETONGOLD: failed to serialize audio prefs:", err);
    }
  }

  public downloadJsonFile(json: string, filename: string): void {
    try {
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = filename;
      anchor.style.display = "none";
      document.body.appendChild(anchor);
      anchor.click();
      document.body.removeChild(anchor);
      window.setTimeout(() => {
        URL.revokeObjectURL(url);
      }, 1000);
    } catch (err: unknown) {
      console.warn("BETONGOLD: could not trigger JSON download:", err);
    }
  }
}
