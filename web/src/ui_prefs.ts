// User UI preferences (persisted font size scaling) and Berlin editorial loading tips.

import { escapeHtml } from "./i18n.js";
import type { Locale } from "./types.js";

export type FontSizePref = "sm" | "md" | "lg";

export const FONT_SIZE_ORDER: readonly FontSizePref[] = ["sm", "md", "lg"];

const KEY_FONT_SIZE = "betongold.font_size.v1";

let memFontSize: FontSizePref = "md";

export function isFontSizePref(raw: unknown): raw is FontSizePref {
  return raw === "sm" || raw === "md" || raw === "lg";
}

export function loadFontSizePref(): FontSizePref {
  try {
    if (typeof window !== "undefined" && window.origin !== "null") {
      const stored = window.localStorage.getItem(KEY_FONT_SIZE);
      if (isFontSizePref(stored)) {
        memFontSize = stored;
        return stored;
      }
    }
  } catch (err: unknown) {
    console.warn("BETONGOLD: reading font size preference failed:", err);
  }
  return memFontSize;
}

export function saveFontSizePref(size: FontSizePref): void {
  memFontSize = size;
  applyFontSizeToDom(size);
  try {
    if (typeof window !== "undefined" && window.origin !== "null") {
      window.localStorage.setItem(KEY_FONT_SIZE, size);
    }
  } catch (err: unknown) {
    console.warn("BETONGOLD: saving font size preference failed:", err);
  }
}

export function applyFontSizeToDom(size: FontSizePref): void {
  if (typeof document !== "undefined") {
    document.documentElement.dataset["fontSize"] = size;
  }
}

export function svgTextSize(): string {
  return `<svg class="ico" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 15 L6.5 6 L10 15 M4.3 12 H8.7"/><path d="M12.5 15 L14.8 9.2 L17.1 15 M13.3 13 H16.3"/></svg>`;
}

export function renderFontSizeRowHtml(current: FontSizePref, locale: Locale): string {
  const de = locale === "de";
  const label = de ? "Schriftgröße" : "Text Size";
  const meta: readonly {
    readonly id: FontSizePref;
    readonly short: string;
    readonly ariaEn: string;
    readonly ariaDe: string;
  }[] = [
    { id: "sm", short: "A−", ariaEn: "Smaller text", ariaDe: "Kleinere Schrift" },
    { id: "md", short: "A", ariaEn: "Normal text", ariaDe: "Normale Schrift" },
    { id: "lg", short: "A+", ariaEn: "Larger text", ariaDe: "Größere Schrift" },
  ];
  const btns = meta
    .map((m) => {
      const active = m.id === current;
      const aria = de ? m.ariaDe : m.ariaEn;
      return `<button type="button" class="seg-inline-btn font-size-btn${active ? " is-active" : ""}" data-action="set-font-size" data-size="${m.id}" aria-pressed="${active}" aria-label="${escapeHtml(aria)}" title="${escapeHtml(aria)}">${escapeHtml(m.short)}</button>`;
    })
    .join("");
  return `
    <div class="settings-row">
      <span class="settings-label">${svgTextSize()}<span>${escapeHtml(label)}</span></span>
      <div class="seg-inline" role="group" aria-label="${escapeHtml(label)}">${btns}</div>
    </div>`;
}

const LOADING_TIPS: readonly { readonly en: string; readonly de: string }[] = [
  {
    en: "One birch folding stool in the hallway legally counts as 'furnished' — goodbye, rent cap.",
    de: "Ein Birken-Klapphocker im Flur reicht rechtlich für ‚voll möbliert‘ — tschüss Mietendeckel.",
  },
  {
    en: "Open the matcha bar first, raise rent second. Oat milk pays for itself.",
    de: "Bau erst das Matcha-Bistro, erhöhe dann die Miete. Hafermilch zahlt sich selbst.",
  },
  {
    en: "Merge adjacent houses into a super-block — turn the courtyard green, or cram in micro-lofts.",
    de: "Vereine Nachbarhäuser zum Großblock — der Hof taugt als Garten oder für noch mehr Mikro-Lofts.",
  },
  {
    en: "Surround your artists with tech startups and the DJs move to Leipzig, taking your hype with them.",
    de: "Umzingelst du deine Künstler mit Tech-Startups, ziehen die DJs nach Leipzig — samt deinem Hype.",
  },
  {
    en: "Evicting for a 'cousin from Munich' works in court — just don't reuse the same cousin three times.",
    de: "Eigenbedarf für den ‚Cousin aus München‘ klappt vor Gericht — nur nicht dreimal derselbe Cousin.",
  },
  {
    en: "'Cash only' at the Späti quietly fills your Zürich vault — until a tax auditor buys a Club-Mate.",
    de: "‚Nur Barzahlung‘ im Späti füllt diskret dein Zürich-Konto — bis die Steuerfahndung ein Bier kauft.",
  },
  {
    en: "Protesters outside? Free oat-matcha calms your conscience; the Police Gala clears the street.",
    de: "Demo vor der Tür? Gratis-Matcha beruhigt das Gewissen, die Polizei-Gala räumt die Straße.",
  },
  {
    en: "ImmoRex AG loves sniping your merge lots. One anonymous protected-lizard tip freezes their crane.",
    de: "ImmoRex AG schnappt dir Fusions-Flächen weg? Ein anonymer Eidechsen-Tipp stoppt deren Kran.",
  },
];

export function pickLoadingTip(step: number, locale: Locale): string {
  const entry = LOADING_TIPS[Math.abs(step) % LOADING_TIPS.length] ?? LOADING_TIPS[0]!;
  return locale === "de" ? entry.de : entry.en;
}

const EDGE_MARGIN_PX = 40;
const EDGE_OUTER_OVERRIDE_PX = 12;
const CORNER_ZONE_PX = 48;

/**
 * Unified desktop window-level edge & corner camera scroller.
 * Works smoothly on all 4 edges and all 4 corners even when corner HUD bars overlap the canvas.
 */
export class EdgeCornerScroller {
  private x = -1;
  private y = -1;
  private inside = false;
  private seenInterior = false;
  private lastMs = 0;

  public constructor() {
    window.addEventListener(
      "mouseout",
      (ev: MouseEvent) => {
        if (ev.relatedTarget === null) {
          this.inside = false;
          this.seenInterior = false;
        }
      },
      { passive: true },
    );
    window.addEventListener(
      "blur",
      () => {
        this.inside = false;
        this.seenInterior = false;
      },
      { passive: true },
    );
  }

  public onPointerMove(clientX: number, clientY: number): void {
    this.x = clientX;
    this.y = clientY;
    this.inside = true;
    const w = window.innerWidth;
    const h = window.innerHeight;
    if (
      clientX >= EDGE_MARGIN_PX &&
      clientX <= w - EDGE_MARGIN_PX &&
      clientY >= EDGE_MARGIN_PX &&
      clientY <= h - EDGE_MARGIN_PX
    ) {
      this.seenInterior = true;
    }
  }

  public reset(): void {
    this.seenInterior = false;
    this.lastMs = 0;
  }

  public step(
    nowMs: number,
    active: boolean,
    overInteractive: boolean,
    cameraDist: number,
  ): { readonly dx: number; readonly dy: number } | null {
    const dt = this.lastMs > 0 ? Math.min(0.05, Math.max(0.001, (nowMs - this.lastMs) / 1000)) : 0.016;
    this.lastMs = nowMs;
    if (!active || !this.inside || !this.seenInterior) return null;
    const w = window.innerWidth;
    const h = window.innerHeight;
    if (w <= EDGE_MARGIN_PX * 2 || h <= EDGE_MARGIN_PX * 2) return null;

    const nearLeft = this.x < EDGE_MARGIN_PX;
    const nearRight = this.x > w - EDGE_MARGIN_PX;
    const nearTop = this.y < EDGE_MARGIN_PX;
    const nearBottom = this.y > h - EDGE_MARGIN_PX;
    if (!nearLeft && !nearRight && !nearTop && !nearBottom) return null;

    const inCorner =
      (this.x < CORNER_ZONE_PX || this.x > w - CORNER_ZONE_PX) &&
      (this.y < CORNER_ZONE_PX || this.y > h - CORNER_ZONE_PX);
    const inOuterBezel =
      this.x < EDGE_OUTER_OVERRIDE_PX ||
      this.x > w - EDGE_OUTER_OVERRIDE_PX ||
      this.y < EDGE_OUTER_OVERRIDE_PX ||
      this.y > h - EDGE_OUTER_OVERRIDE_PX;
    if (overInteractive && !inOuterBezel) return null;

    let right = 0;
    if (nearLeft) right = -((EDGE_MARGIN_PX - this.x) / EDGE_MARGIN_PX);
    else if (nearRight) right = (this.x - (w - EDGE_MARGIN_PX)) / EDGE_MARGIN_PX;
    let forward = 0;
    if (nearTop) forward = (EDGE_MARGIN_PX - this.y) / EDGE_MARGIN_PX;
    else if (nearBottom) forward = -((this.y - (h - EDGE_MARGIN_PX)) / EDGE_MARGIN_PX);

    // Give corners a confident diagonal boost so tucking the cursor into any corner pans smoothly.
    if (inCorner) {
      if (this.x < CORNER_ZONE_PX && right === 0) right = -0.75;
      else if (this.x > w - CORNER_ZONE_PX && right === 0) right = 0.75;
      if (this.y < CORNER_ZONE_PX && forward === 0) forward = 0.75;
      else if (this.y > h - CORNER_ZONE_PX && forward === 0) forward = -0.75;
    }

    const len = Math.hypot(right, forward);
    if (len < 0.02) return null;
    const scale = len > 1 ? 1 / len : 1;
    const speed = Math.max(14, Math.min(48, (Number.isFinite(cameraDist) ? cameraDist : 28) * 0.54));
    return {
      dx: right * scale * speed * dt,
      dy: forward * scale * speed * dt,
    };
  }
}

/** Replaces `host.innerHTML` while preserving `scrollTop` on `host` and matching inner scroll containers. */
export function replaceHtmlPreservingScroll(
  host: HTMLElement,
  html: string,
  preserve: boolean,
  selectors: readonly string[],
): void {
  const hostTop = preserve ? host.scrollTop : 0;
  const saved: readonly (readonly [string, number])[] = preserve
    ? selectors.map((sel) => [sel, host.querySelector<HTMLElement>(sel)?.scrollTop ?? 0] as const)
    : [];
  host.innerHTML = html;
  if (!preserve) return;
  if (hostTop > 0) host.scrollTop = hostTop;
  for (const [sel, top] of saved) {
    if (top > 0) {
      const el = host.querySelector<HTMLElement>(sel);
      if (el !== null) el.scrollTop = top;
    }
  }
}
