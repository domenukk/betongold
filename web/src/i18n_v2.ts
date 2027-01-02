import { DILEMMAS_DE } from "./dilemma_data_de.js";
import { DILEMMAS_EN, type DilemmaCopy } from "./dilemma_data_en.js";
import { escapeHtml, formatSignedEur, humanizeCode } from "./i18n.js";
import { SATIRE_DE } from "./satire_data_de.js";
import { SATIRE_EN, type SatireBundle } from "./satire_data_en.js";
import type { AdvisorId, KiezId, KiezIdentity, Locale } from "./types.js";

export function getSatire(locale: Locale): SatireBundle {
  return locale === "de" ? SATIRE_DE : SATIRE_EN;
}

export function getDilemma(id: string, locale: Locale): DilemmaCopy | null {
  const map = locale === "de" ? DILEMMAS_DE : DILEMMAS_EN;
  return map[id] ?? null;
}

export function getKiezName(id: KiezId, locale: Locale): string {
  return getSatire(locale).kieze[id];
}

export function getIdentityLabel(id: KiezIdentity, locale: Locale): string {
  return getSatire(locale).identities[id].label;
}

export function getArtVersionTag(): string {
  const artMeta = document.querySelector<HTMLMetaElement>('meta[name="bg-art-version"]');
  const artVal = artMeta?.content?.trim();
  if (artVal !== undefined && artVal.length > 0 && artVal !== "dev") {
    return artVal;
  }
  const meta = document.querySelector<HTMLMetaElement>('meta[name="bg-build-version"]');
  return meta?.content?.trim() || "dev";
}

export function portraitUrl(id: AdvisorId): string {
  return `./art/portrait_${id}.webp?v=${encodeURIComponent(getArtVersionTag())}`;
}

export function renderPortraitHtml(
  id: AdvisorId,
  locale: Locale,
  size: "xs" | "sm" | "md" | "lg" = "md",
): string {
  const adv = getSatire(locale).advisors[id];
  return `
    <span class="portrait-frame portrait-${size} portrait-tone-${id}" data-initials="${escapeHtml(adv.initials)}">
      <img class="portrait-img" src="${escapeHtml(portraitUrl(id))}" alt="${escapeHtml(adv.name)}" loading="eager" decoding="sync" />
      <span class="portrait-fallback" aria-hidden="true">${escapeHtml(adv.initials)}</span>
    </span>`;
}

export function formatBanterText(
  key: string,
  paramI64: number,
  paramStr: string,
  locale: Locale,
): string {
  const sat = getSatire(locale);
  const map = sat.banter;
  const stripped = key.replace(/^banter_/, "");
  let text =
    map[key] ??
    map[stripped] ??
    sat.delays[key] ??
    sat.rebuttals[key] ??
    sat.rebuttals[stripped];
  if (text === undefined) {
    const dil = getDilemma(key, locale) ?? getDilemma(stripped, locale);
    if (dil !== null) {
      text = `${dil.title}.`;
    }
  }
  if (text === undefined) {
    for (const [k, v] of Object.entries(map)) {
      if (stripped.startsWith(k)) {
        text = v;
        break;
      }
    }
  }
  if (text === undefined) {
    text = paramStr.length > 0 ? `${humanizeCode(stripped)}: ${humanizeCode(paramStr)}` : humanizeCode(stripped);
  }
  if (paramStr.length > 0 && text.includes("{s}")) {
    text = text.replaceAll("{s}", paramStr);
  }
  if (paramI64 !== 0 && text.includes("{n}")) {
    text = text.replaceAll("{n}", formatSignedEur(paramI64, locale));
  }
  return text;
}

export function tagLabel(tag: string, locale: Locale): string {
  return getSatire(locale).tags[tag.toLowerCase()] ?? humanizeCode(tag);
}

export function countWords(text: string): number {
  const trimmed = text.trim();
  if (trimmed.length === 0) return 0;
  return trimmed.split(/\s+/).filter((w) => /[A-Za-z0-9ÄÖÜäöüß€]/.test(w)).length;
}

let cachedMaxDilemmaWords: number | null = null;

export function computeMaxDilemmaWords(): number {
  if (cachedMaxDilemmaWords !== null) return cachedMaxDilemmaWords;
  let max = 0;
  for (const map of [DILEMMAS_EN, DILEMMAS_DE]) {
    for (const item of Object.values(map)) {
      const n = countWords(item.body);
      if (n > max) max = n;
    }
  }
  cachedMaxDilemmaWords = max;
  return max;
}
