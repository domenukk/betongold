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
    en: "Tip: Placing a folding birch stool inside counts as 'furnished' under § 556d.",
    de: "Tipp: Ein Birken-Klapphocker gilt rechtlich bereits als ‚voll möbliert‘.",
  },
  {
    en: "Tip: Parks, Spätis, and U-Bahn stops raise neighborhood rent willingness before you hike.",
    de: "Tipp: Parks, Spätis und U-Bahn-Stationen heben die Zahlungsbereitschaft im Kiez.",
  },
  {
    en: "Tip: Merge adjacent houses into 2×1 or 2×2 super-blocks to unlock courtyard perks.",
    de: "Tipp: Vereine Nachbarhäuser zu 2×1- oder 2×2-Großblöcken für Innenhof-Boni.",
  },
  {
    en: "Tip: Vacant flats still bleed § 2 BetrKV heating & upkeep — watch occupancy after hikes.",
    de: "Tipp: Leerstand frisst trotzdem §-2-BetrKV-Nebenkosten — achte auf die Belegung.",
  },
  {
    en: "Tip: Spree-Bank slashes credit limits in Recessions. Keep cash before Margin Calls hit.",
    de: "Tipp: Die Spree-Bank kürzt Kreditlinien in Krisen — halte Liquidität vor dem Margin Call.",
  },
  {
    en: "Tip: Too many Tech blocks next to Creatives kill their hype aura (Gentrification Paradox).",
    de: "Tipp: Zu viele Tech-Blöcke neben Kreativen zerstören deren Hype-Aura.",
  },
];

export function pickLoadingTip(step: number, locale: Locale): string {
  const entry = LOADING_TIPS[Math.abs(step) % LOADING_TIPS.length] ?? LOADING_TIPS[0]!;
  return locale === "de" ? entry.de : entry.en;
}
