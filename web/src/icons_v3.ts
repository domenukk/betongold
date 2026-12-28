// Wave 13 editorial SVG art: 16 achievement enamel medals, 3 animated intro scenes, and compact UI icons.
// Strict 5-token palette: paper (#F4EFE6), ink (#1D1F21), yellow (#EAB91C), crimson (#C23B2B), sage (#4D7C5D).
// All SVGs are aria-hidden; surrounding interactive controls supply visible labels or aria-label.

export type AchievementId =
  | "first_rent_hike"
  | "greenwashing"
  | "kiez_collector"
  | "loophole_builder"
  | "first_merge"
  | "oat_milk_wave"
  | "grant_hunter"
  | "lawmaker"
  | "leveraged"
  | "debt_free"
  | "courtroom_star"
  | "mega_block"
  | "rent_shark_25"
  | "swiss_bunker"
  | "berlin_mogul"
  | "bankrupt_saint";

function wrapIcon(body: string, cls: string, viewBox = "0 0 24 24"): string {
  return `<svg class="${cls}" viewBox="${viewBox}" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">${body}</svg>`;
}

function wrapMedal(bg: string, rim: string, body: string, cls: string): string {
  return (
    `<svg class="${cls}" viewBox="0 0 40 40" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">` +
    `<circle cx="20" cy="20" r="18.2" fill="${bg}" stroke="${rim}" stroke-width="1.9"/>` +
    `<circle cx="20" cy="20" r="15.3" stroke="${rim}" stroke-opacity="0.24" stroke-width="1"/>` +
    `${body}</svg>`
  );
}

/** 16 distinct editorial Berlin-enamel achievement badges (40×40). */
export function svgAchievementMedal(id: AchievementId, cls = "ach-medal-svg"): string {
  switch (id) {
    case "first_rent_hike":
      return wrapMedal(
        "var(--yellow-soft)",
        "var(--ink)",
        `<circle cx="20" cy="23.5" r="8.2" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.6"/>
        <circle cx="20" cy="23.5" r="5.6" stroke="var(--yellow-deep)" stroke-width="1" stroke-dasharray="1.6 1.2"/>
        <path d="M22.2 21.1a3 3 0 1 0 0 4.8M17.2 22.5h3.8M17.2 24.5h3.3" stroke="var(--ink)" stroke-width="1.5" stroke-linecap="round"/>
        <path d="M14.5 13.8 20 8.2l5.5 5.6" stroke="var(--crimson)" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
        <path d="M20 9.4v5.2" stroke="var(--crimson)" stroke-width="2.2" stroke-linecap="round"/>
        <path d="M30.5 10.5l.9 2.3 2.3.9-2.3.9-.9 2.3-.9-2.3-2.3-.9 2.3-.9.9-2.3Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="0.9"/>`,
        cls,
      );

    case "greenwashing":
      return wrapMedal(
        "var(--sage-soft)",
        "var(--ink)",
        `<path d="M20 7.5 30.5 11.4v8.2c0 6.2-4.4 10.5-10.5 12.9-6.1-2.4-10.5-6.7-10.5-12.9v-8.2L20 7.5Z" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.65" stroke-linejoin="round"/>
        <circle cx="20" cy="17.2" r="5.6" fill="var(--sage)" stroke="var(--ink)" stroke-width="1.4"/>
        <circle cx="16.4" cy="18.8" r="3" fill="var(--sage)"/>
        <circle cx="23.6" cy="18.8" r="3" fill="var(--sage)"/>
        <path d="M20 20.5v7.6M17.4 28.1h5.2M20 21.8l-2-1.8M20 23.2l2.1-1.7" stroke="var(--ink)" stroke-width="1.6" stroke-linecap="round"/>
        <path d="M28.8 7.4l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8.8-2Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="0.85"/>`,
        cls,
      );

    case "kiez_collector":
      return wrapMedal(
        "var(--paper)",
        "var(--ink)",
        `<path d="M7.8 28.6v-9.2l4.8-3.5 3.4 2.5v10.2H7.8Z" fill="var(--paper-2)" stroke="var(--ink)" stroke-width="1.45" stroke-linejoin="round"/>
        <path d="M24 28.6V17.4l4-3 4.2 3v11.2H24Z" fill="var(--sage-soft)" stroke="var(--ink)" stroke-width="1.45" stroke-linejoin="round"/>
        <path d="M14.2 28.6V15.2l5.8-4.5 5.8 4.5v13.4H14.2Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.65" stroke-linejoin="round"/>
        <rect x="16.8" y="17.2" width="2.2" height="2.6" rx="0.3" fill="var(--paper)" stroke="var(--ink)" stroke-width="0.9"/>
        <rect x="21" y="17.2" width="2.2" height="2.6" rx="0.3" fill="var(--paper)" stroke="var(--ink)" stroke-width="0.9"/>
        <rect x="16.8" y="21.6" width="2.2" height="2.6" rx="0.3" fill="var(--paper)" stroke="var(--ink)" stroke-width="0.9"/>
        <rect x="21" y="21.6" width="2.2" height="2.6" rx="0.3" fill="var(--paper)" stroke="var(--ink)" stroke-width="0.9"/>
        <rect x="10" y="21" width="2" height="2.6" fill="var(--ink)" fill-opacity="0.45"/>
        <rect x="27.2" y="20.4" width="2.2" height="2.8" fill="var(--sage)" stroke="var(--ink)" stroke-width="0.8"/>
        <path d="M6.8 28.6h26.4" stroke="var(--ink)" stroke-width="1.8" stroke-linecap="round"/>`,
        cls,
      );

    case "loophole_builder":
      return wrapMedal(
        "var(--paper-2)",
        "var(--ink)",
        `<rect x="10" y="11" width="16.5" height="19" rx="1" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.6"/>
        <path d="M10 16h16.5M10 21h16.5M10 25.5h16.5M15.5 11v19M21 11v19" stroke="var(--ink)" stroke-width="1.15" stroke-opacity="0.65"/>
        <rect x="11.2" y="12.2" width="3.2" height="2.6" fill="var(--yellow-soft)"/>
        <rect x="16.7" y="17.2" width="3.2" height="2.6" fill="var(--yellow-soft)"/>
        <circle cx="27" cy="14" r="6.8" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.6"/>
        <text x="27" y="17.8" text-anchor="middle" font-family="Georgia, serif" font-size="11.5" font-weight="700" fill="var(--ink)">§</text>
        <path d="M8 30h23" stroke="var(--ink)" stroke-width="1.8" stroke-linecap="round"/>`,
        cls,
      );

    case "first_merge":
      return wrapMedal(
        "var(--yellow-soft)",
        "var(--ink)",
        `<rect x="15.2" y="8.2" width="9.6" height="21.4" rx="1" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.65"/>
        <path d="M17.8 12.2h4.4M17.8 15.8h4.4M17.8 19.4h4.4M17.8 23h4.4" stroke="var(--ink)" stroke-width="1.35" stroke-linecap="round"/>
        <rect x="7.4" y="17.5" width="5.4" height="12.1" rx="0.8" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.35"/>
        <rect x="27.2" y="17.5" width="5.4" height="12.1" rx="0.8" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.35"/>
        <path d="M9.6 13.8h3.4m-1.5-1.6 1.6 1.6-1.6 1.6" stroke="var(--sage)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
        <path d="M30.4 13.8H27m1.5-1.6-1.6 1.6 1.6 1.6" stroke="var(--sage)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
        <path d="M6.8 29.6h26.4" stroke="var(--ink)" stroke-width="1.8" stroke-linecap="round"/>`,
        cls,
      );

    case "oat_milk_wave":
      return wrapMedal(
        "var(--sage-soft)",
        "var(--ink)",
        `<path d="M15.8 11.4c0-1.5 1.4-1.6 1.4-3.1M20.2 10.8c0-1.5 1.4-1.6 1.4-3.1M24.2 11.6c0-1.3 1.2-1.5 1.2-2.8" stroke="var(--ink-muted)" stroke-width="1.5" stroke-linecap="round"/>
        <path d="M11.6 15.2h16.8l-2 15.4a1 1 0 0 1-1 .9H14.6a1 1 0 0 1-1-.9l-2-15.4Z" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.65" stroke-linejoin="round"/>
        <rect x="10.4" y="12.6" width="19.2" height="3.1" rx="1" fill="var(--ink)"/>
        <path d="M12.5 20.4h15l-.8 6h-13.4l-.8-6Z" fill="var(--yellow-soft)" stroke="var(--ink)" stroke-width="1.2"/>
        <path d="M17.2 25.1c0-2.6 2.1-4.3 5.2-4.4-.2 2.9-2.2 4.4-5.2 4.4Z" fill="var(--sage)" stroke="var(--ink)" stroke-width="1.1"/>
        <path d="M17.1 25.2 20.6 22" stroke="var(--ink)" stroke-width="1" stroke-linecap="round"/>`,
        cls,
      );

    case "grant_hunter":
      return wrapMedal(
        "var(--paper)",
        "var(--ink)",
        `<circle cx="20" cy="14" r="6" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.55"/>
        <path d="M21.6 12.2a2.2 2.2 0 1 0 0 3.6M17.9 13.3h2.8M17.9 14.7h2.4" stroke="var(--ink)" stroke-width="1.35" stroke-linecap="round"/>
        <rect x="8.6" y="17.2" width="22.8" height="13.2" rx="1.4" fill="var(--paper-2)" stroke="var(--ink)" stroke-width="1.65"/>
        <path d="M9.2 17.8 20 25l10.8-7.2" stroke="var(--ink)" stroke-width="1.55" stroke-linejoin="round"/>
        <circle cx="20" cy="24.2" r="2.9" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.25"/>
        <path d="M11 11.4l1.8 2M29 11.4l-1.8 2M20 5.6v1.6" stroke="var(--yellow-deep)" stroke-width="1.7" stroke-linecap="round"/>`,
        cls,
      );

    case "lawmaker":
      return wrapMedal(
        "var(--crimson-soft)",
        "var(--ink)",
        `<rect x="8.5" y="25.2" width="23" height="5.4" rx="1" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.4"/>
        <path d="M11.5 27.9h11" stroke="var(--crimson)" stroke-width="2" stroke-linecap="round"/>
        <g transform="rotate(-16 20 19)">
          <rect x="11.5" y="19.5" width="17" height="4.4" rx="1" fill="var(--ink)"/>
          <path d="M14 19.5c.6-2.4 2.8-3.2 3.2-5.4a2.8 2.8 0 1 1 5.6 0c.4 2.2 2.6 3 3.2 5.4H14Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.55" stroke-linejoin="round"/>
        </g>
        <path d="M27.8 22.8l2.4-1.2M28.6 25l2.5.4" stroke="var(--crimson)" stroke-width="1.5" stroke-linecap="round"/>`,
        cls,
      );

    case "leveraged":
      return wrapMedal(
        "var(--paper-2)",
        "var(--ink)",
        `<path d="M10.5 29.8h10M11.5 14.5h8M15.5 10.6l5.2 3.9H10.3l5.2-3.9Z" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.5" stroke-linejoin="round"/>
        <rect x="13.2" y="14.5" width="4.6" height="15.3" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.5"/>
        <path d="M15.5 16.5v11.3" stroke="var(--ink-muted)" stroke-width="1.1"/>
        <path d="M12 24.8 29.6 13.4" stroke="var(--yellow)" stroke-width="4.4" stroke-linecap="round"/>
        <path d="M12 24.8 29.6 13.4" stroke="var(--ink)" stroke-width="1.6" stroke-linecap="round"/>
        <path d="M25.2 12.1 30.8 12.6 28.9 17.9" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.5" stroke-linejoin="round"/>`,
        cls,
      );

    case "debt_free":
      return wrapMedal(
        "var(--sage-soft)",
        "var(--ink)",
        `<g transform="rotate(-24 14 14)">
          <rect x="8.2" y="11" width="9.5" height="5.4" rx="2.7" stroke="var(--ink)" stroke-width="2.1"/>
        </g>
        <g transform="rotate(-24 26 14)">
          <rect x="22.3" y="11" width="9.5" height="5.4" rx="2.7" stroke="var(--ink)" stroke-width="2.1"/>
        </g>
        <path d="M19.8 8.2v3M16.8 10.4l1.6 1.8M23.2 10.4l-1.6 1.8" stroke="var(--yellow-deep)" stroke-width="1.6" stroke-linecap="round"/>
        <circle cx="20" cy="24.2" r="7.4" fill="var(--sage)" stroke="var(--ink)" stroke-width="1.6"/>
        <path d="M16.4 24.2 19 26.8l4.8-5.1" stroke="var(--paper)" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`,
        cls,
      );

    case "courtroom_star":
      return wrapMedal(
        "var(--yellow-soft)",
        "var(--ink)",
        `<rect x="9" y="27.2" width="14.5" height="3.2" rx="1" fill="var(--ink)"/>
        <g transform="rotate(-38 20 18)">
          <rect x="13.5" y="10.2" width="13" height="6.8" rx="1.3" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.6"/>
          <rect x="11.8" y="9.4" width="2.6" height="8.4" rx="0.8" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.3"/>
          <rect x="25.6" y="9.4" width="2.6" height="8.4" rx="0.8" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.3"/>
          <path d="M20 17v12.5" stroke="var(--ink)" stroke-width="3" stroke-linecap="round"/>
        </g>
        <path d="M12.2 18.6l1.3 3.4 3.4 1.3-3.4 1.3-1.3 3.4-1.3-3.4-3.4-1.3 3.4-1.3 1.3-3.4Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.15" stroke-linejoin="round"/>`,
        cls,
      );

    case "mega_block":
      return wrapMedal(
        "var(--paper)",
        "var(--ink)",
        `<rect x="9" y="20" width="22" height="10.6" rx="0.8" fill="var(--paper-2)" stroke="var(--ink)" stroke-width="1.55"/>
        <rect x="12.2" y="14.2" width="15.6" height="16.4" rx="0.8" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.6"/>
        <rect x="15.6" y="11" width="8.8" height="4" rx="0.6" fill="var(--yellow-soft)" stroke="var(--ink)" stroke-width="1.3"/>
        <path d="M15 17.6h3.2M21.8 17.6H25M15 21.2h3.2M21.8 21.2H25M15 24.8h3.2M21.8 24.8H25M18.6 30.6v-3.2h2.8v3.2" stroke="var(--ink)" stroke-width="1.35" stroke-linecap="round"/>
        <path d="M14.6 10.6 13.6 6.4l3.3 2.1L20 5.2l3.1 3.3 3.3-2.1-1 4.2H14.6Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.3" stroke-linejoin="round"/>`,
        cls,
      );

    case "rent_shark_25":
      return wrapMedal(
        "var(--crimson-soft)",
        "var(--ink)",
        `<path d="M12.5 23.8c1-7.4 6.2-12.5 13-13.6-2.4 4.2-2.2 8.7.6 13.6H12.5Z" fill="var(--ink)" stroke="var(--ink)" stroke-width="1.4" stroke-linejoin="round"/>
        <path d="M7 24.5c2.8-2.2 5.6-2.2 8.4 0s5.6 2.2 8.4 0 5.6-2.2 9.2 0v5.8H7v-5.8Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.55" stroke-linejoin="round"/>
        <path d="M8.5 27.9c2.5-1.4 5-1.4 7.5 0s5 1.4 7.5 0 5-1.4 8 0" stroke="var(--yellow-deep)" stroke-width="1.25" stroke-linecap="round"/>
        <text x="11.2" y="15.8" font-family="var(--font-display)" font-size="9" font-weight="700" fill="var(--crimson)">€</text>`,
        cls,
      );

    case "swiss_bunker":
      return wrapMedal(
        "var(--paper-2)",
        "var(--ink)",
        `<circle cx="20" cy="20" r="11.6" fill="var(--paper)" stroke="var(--ink)" stroke-width="2"/>
        <circle cx="20" cy="20" r="8.2" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.45"/>
        <path d="M20 14.8v10.4M14.8 20h10.4" stroke="var(--paper)" stroke-width="3.4" stroke-linecap="square"/>
        <path d="M20 8.4v3M20 28.6v3M8.4 20h3M28.6 20h3M11.8 11.8l2 2M26.2 26.2l2 2M28.2 11.8l-2 2M13.8 26.2l-2 2" stroke="var(--ink)" stroke-width="1.9" stroke-linecap="round"/>`,
        cls,
      );

    case "berlin_mogul":
      return wrapMedal(
        "var(--ink)",
        "var(--yellow)",
        `<path d="M11.8 29.2c-4.2-4-4.8-11.2-1.4-16.2M28.2 29.2c4.2-4 4.8-11.2 1.4-16.2" stroke="var(--sage-soft)" stroke-width="1.7" stroke-linecap="round"/>
        <path d="M9.6 23.8l-2.3-1.4M8.7 19.6l-2.4-.7M9.6 15.6l-1.9-1.7M30.4 23.8l2.3-1.4M31.3 19.6l2.4-.7M30.4 15.6l1.9-1.7" stroke="var(--sage-soft)" stroke-width="1.6" stroke-linecap="round"/>
        <path d="M20 6.8v19" stroke="var(--paper)" stroke-width="1.9" stroke-linecap="round"/>
        <circle cx="20" cy="14" r="2.8" fill="var(--yellow)" stroke="var(--paper)" stroke-width="1.1"/>
        <path d="M13 28.8h14l1.4-7.6-4 3.1L20 18.8l-4.4 5.5-4-3.1 1.4 7.6Z" fill="var(--yellow)" stroke="var(--paper)" stroke-width="1.2" stroke-linejoin="round"/>`,
        cls,
      );

    case "bankrupt_saint":
      return wrapMedal(
        "var(--paper)",
        "var(--ink)",
        `<ellipse cx="20" cy="11.4" rx="7.6" ry="2.6" fill="var(--yellow-soft)" stroke="var(--yellow-deep)" stroke-width="2.1"/>
        <path d="M10.4 20.4 20 16.4l9.6 4v8.2a1.4 1.4 0 0 1-1.4 1.4H11.8a1.4 1.4 0 0 1-1.4-1.4v-8.2Z" fill="var(--paper-2)" stroke="var(--ink)" stroke-width="1.65" stroke-linejoin="round"/>
        <path d="M10.4 20.4h19.2" stroke="var(--ink)" stroke-width="1.45"/>
        <rect x="23.8" y="23" width="5.8" height="3.8" rx="1" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.25"/>
        <circle cx="26.2" cy="24.9" r="0.9" fill="var(--ink)"/>
        <path d="M25.6 15.6c1.5-1.2 3.1-.8 2.8.8-.8.6-1.9.4-2.8-.8ZM29.4 15.6c-1.5-1.2-3.1-.8-2.8.8.8.6 1.9.4 2.8-.8Z" fill="var(--crimson)" fill-opacity="0.72" stroke="var(--ink)" stroke-width="0.9"/>`,
        cls,
      );
  }
}

/** 3 crisp animated Berlin-poster SVG illustrations for the onboarding intro (320×148). */
export function svgIntroScene(
  step: 0 | 1 | 2,
  winTargetLabel = "€550k",
  voteLabel = "100% Vote",
): string {
  if (step === 0) {
    return (
      `<svg class="intro-scene-svg" viewBox="0 0 320 148" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">` +
      `<rect x="0" y="0" width="320" height="148" rx="6" fill="var(--paper)"/>` +
      `<rect x="0" y="18" width="320" height="24" fill="var(--yellow-soft)" fill-opacity="0.65"/>` +
      `<circle cx="268" cy="30" r="10" fill="var(--yellow)" fill-opacity="0.8"/>` +
      // Desaturated flanking neighbor silhouettes
      `<g fill="var(--paper-2)" stroke="var(--paper-4)" stroke-width="1.3">` +
      `<rect x="22" y="64" width="44" height="62" rx="1"/>` +
      `<path d="M66 54h44v72H66V54Z"/>` +
      `<path d="M210 58h44v68h-44V58Z"/>` +
      `<rect x="254" y="70" width="44" height="56" rx="1"/>` +
      `</g>` +
      `<g fill="var(--paper)" fill-opacity="0.8">` +
      `<rect x="30" y="76" width="8" height="10"/><rect x="46" y="76" width="8" height="10"/>` +
      `<rect x="76" y="66" width="9" height="11"/><rect x="92" y="66" width="9" height="11"/>` +
      `<rect x="76" y="84" width="9" height="11"/><rect x="92" y="84" width="9" height="11"/>` +
      `<rect x="220" y="70" width="9" height="11"/><rect x="236" y="70" width="9" height="11"/>` +
      `<rect x="220" y="88" width="9" height="11"/><rect x="236" y="88" width="9" height="11"/>` +
      `<rect x="264" y="82" width="8" height="10"/><rect x="280" y="82" width="8" height="10"/>` +
      `</g>` +
      // Small sage street trees
      `<circle cx="106" cy="112" r="9" fill="var(--sage-soft)" stroke="var(--sage)" stroke-width="1.4"/>` +
      `<path d="M106 118v8" stroke="var(--ink-muted)" stroke-width="1.8"/>` +
      `<circle cx="215" cy="113" r="8" fill="var(--sage-soft)" stroke="var(--sage)" stroke-width="1.4"/>` +
      `<path d="M215 119v7" stroke="var(--ink-muted)" stroke-width="1.8"/>` +
      // Golden glowing selection ring around starter Altbau base (matches 3D starter ring)
      `<ellipse cx="160" cy="127" rx="58" ry="10" fill="var(--yellow)" fill-opacity="0.24" stroke="var(--yellow)" stroke-width="2.4"/>` +
      `<ellipse cx="160" cy="127" rx="48" ry="6.5" stroke="var(--yellow-deep)" stroke-width="1.2" stroke-dasharray="4 3"/>` +
      // Hero warm-ochre/sandstone & terracotta Gründerzeit Altbau (matching 3D model)
      `<path d="M118 52 130 34h60l12 18H118Z" fill="#C86D4A" stroke="var(--ink)" stroke-width="2" stroke-linejoin="round"/>` +
      `<rect x="142" y="38" width="12" height="9" rx="1" fill="var(--yellow-soft)" stroke="var(--ink)" stroke-width="1.4"/>` +
      `<rect x="166" y="38" width="12" height="9" rx="1" fill="var(--yellow-soft)" stroke="var(--ink)" stroke-width="1.4"/>` +
      `<rect x="120" y="52" width="80" height="74" fill="#DFC69B" stroke="var(--ink)" stroke-width="2"/>` +
      `<path d="M116 52h88M120 76h80M120 100h80" stroke="var(--ink)" stroke-width="1.4"/>` +
      `<g fill="var(--paper)" stroke="var(--ink)" stroke-width="1.35">` +
      `<rect x="130" y="59" width="12" height="12" rx="0.8"/><rect x="154" y="59" width="12" height="12" rx="0.8"/><rect x="178" y="59" width="12" height="12" rx="0.8"/>` +
      `<rect x="130" y="83" width="12" height="12" rx="0.8"/><rect x="154" y="83" width="12" height="12" rx="0.8"/><rect x="178" y="83" width="12" height="12" rx="0.8"/>` +
      `<rect x="130" y="106" width="14" height="12" rx="0.8"/><rect x="176" y="106" width="14" height="12" rx="0.8"/>` +
      `</g>` +
      `<path d="M153 126v-16a7 7 0 0 1 14 0v16h-14Z" fill="var(--ink)"/>` +
      // Pulsing tap ring & floating € coins
      `<circle class="intro-pulse-ring" cx="160" cy="88" r="18" stroke="var(--yellow)" stroke-width="2.2"/>` +
      `<circle class="intro-pulse-ring is-delay" cx="160" cy="88" r="28" stroke="var(--yellow-deep)" stroke-width="1.6"/>` +
      `<g class="intro-float-a">` +
      `<circle cx="118" cy="28" r="10.5" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.7"/>` +
      `<text x="118" y="32.2" text-anchor="middle" font-family="var(--font-display)" font-size="12.5" font-weight="700" fill="var(--ink)">€</text>` +
      `</g>` +
      `<g class="intro-float-b">` +
      `<circle cx="206" cy="26" r="8.8" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.6"/>` +
      `<text x="206" y="29.6" text-anchor="middle" font-family="var(--font-display)" font-size="10.5" font-weight="700" fill="var(--ink)">€</text>` +
      `</g>` +
      `<path d="M12 126h296" stroke="var(--ink)" stroke-width="2.2" stroke-linecap="round"/>` +
      `</svg>`
    );
  }

  if (step === 1) {
    return (
      `<svg class="intro-scene-svg" viewBox="0 0 320 148" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">` +
      `<rect x="0" y="0" width="320" height="148" rx="6" fill="var(--paper)"/>` +
      `<rect x="0" y="22" width="320" height="22" fill="var(--sage-soft)" fill-opacity="0.55"/>` +
      // Rising golden 2×1 penthouse silhouette in center
      `<g class="intro-rise">` +
      `<rect x="138" y="28" width="64" height="98" rx="2" fill="var(--yellow-soft)" stroke="var(--yellow-deep)" stroke-width="1.8" stroke-dasharray="4 3"/>` +
      `<rect x="150" y="18" width="40" height="10" rx="1" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.4"/>` +
      `<text x="170" y="52" text-anchor="middle" font-family="var(--font-display)" font-size="13" font-weight="700" fill="var(--ink)">2×1</text>` +
      `</g>` +
      // Two 1×1 warm-ochre Altbauten gliding inward
      `<g class="intro-m-left">` +
      `<path d="M110 70 118 58h24l8 12h-40Z" fill="#C86D4A" stroke="var(--ink)" stroke-width="1.7" stroke-linejoin="round"/>` +
      `<rect x="112" y="70" width="36" height="56" fill="#DFC69B" stroke="var(--ink)" stroke-width="1.8"/>` +
      `<rect x="119" y="78" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="133" y="78" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="119" y="94" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="133" y="94" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `</g>` +
      `<g class="intro-m-right">` +
      `<path d="M190 70 198 58h24l8 12h-40Z" fill="#C86D4A" stroke="var(--ink)" stroke-width="1.7" stroke-linejoin="round"/>` +
      `<rect x="192" y="70" width="36" height="56" fill="#DFC69B" stroke="var(--ink)" stroke-width="1.8"/>` +
      `<rect x="199" y="78" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="213" y="78" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="199" y="94" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `<rect x="213" y="94" width="8" height="9" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.2"/>` +
      `</g>` +
      // Linden park + dashed sage +18% synergy arc
      `<rect x="24" y="114" width="58" height="12" rx="3" fill="var(--sage)" fill-opacity="0.28" stroke="var(--sage)" stroke-width="1.4"/>` +
      `<circle cx="46" cy="94" r="15" fill="var(--sage)" stroke="var(--ink)" stroke-width="1.7"/>` +
      `<circle cx="65" cy="100" r="10.5" fill="var(--sage-soft)" stroke="var(--ink)" stroke-width="1.5"/>` +
      `<path d="M46 104v20M65 107v17" stroke="var(--ink)" stroke-width="2" stroke-linecap="round"/>` +
      `<path d="M52 76 Q 84 34 124 62" stroke="var(--sage)" stroke-width="2" stroke-dasharray="4 3" fill="none" stroke-linecap="round"/>` +
      `<rect x="64" y="34" width="44" height="19" rx="9.5" fill="var(--sage)" stroke="var(--paper)" stroke-width="1.6"/>` +
      `<text x="86" y="47" text-anchor="middle" font-family="var(--font-display)" font-size="11" font-weight="700" fill="var(--paper)">+18%</text>` +
      // Golden Senate grant envelope (+€) on right
      `<g class="intro-float-a">` +
      `<rect x="248" y="62" width="54" height="36" rx="3" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.8"/>` +
      `<path d="M250 64 275 82l25-18" stroke="var(--ink)" stroke-width="1.6" stroke-linejoin="round"/>` +
      `<circle cx="275" cy="82" r="6" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.3"/>` +
      `<rect x="257" y="38" width="36" height="18" rx="9" fill="var(--ink)"/>` +
      `<text x="275" y="50.5" text-anchor="middle" font-family="var(--font-display)" font-size="11" font-weight="700" fill="var(--yellow)">+€</text>` +
      `</g>` +
      `<path d="M12 126h296" stroke="var(--ink)" stroke-width="2.2" stroke-linecap="round"/>` +
      `</svg>`
    );
  }

  return (
    `<svg class="intro-scene-svg" viewBox="0 0 320 148" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">` +
    `<rect x="0" y="0" width="160" height="148" fill="var(--yellow-soft)"/>` +
    `<rect x="160" y="0" width="160" height="148" fill="var(--crimson-soft)"/>` +
    `<path d="M160 12v124" stroke="var(--ink)" stroke-width="1.4" stroke-dasharray="3 4" stroke-opacity="0.35"/>` +
    // Left: Empire victory — Fernsehturm + crown + €550k
    `<path d="M78 24v78" stroke="var(--ink)" stroke-width="2.6" stroke-linecap="round"/>` +
    `<circle cx="78" cy="48" r="7.5" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.8"/>` +
    `<rect x="34" y="68" width="24" height="34" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.6"/>` +
    `<rect x="98" y="62" width="28" height="40" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.6"/>` +
    `<path d="M56 102h44l3.5-19-10 7.6L78 76l-15.5 14.6-10-7.6 3.5 19Z" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.9" stroke-linejoin="round"/>` +
    `<rect x="36" y="110" width="84" height="22" rx="11" fill="var(--ink)"/>` +
    `<text x="78" y="125" text-anchor="middle" font-family="var(--font-display)" font-size="12" font-weight="700" fill="var(--yellow)">${winTargetLabel.replace(/[<>&]/g, "")}</text>` +
    // Right: Expropriation vote — megaphone + pulsing waves + gavel + 100% Vote
    `<path d="M204 60v16h12l24 14V46l-24 14h-12Z" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.9" stroke-linejoin="round"/>` +
    `<path d="M214 76l5 16" stroke="var(--ink)" stroke-width="2.6" stroke-linecap="round"/>` +
    `<path class="intro-wave-1" d="M248 58a14 14 0 0 1 0 20" stroke="var(--crimson)" stroke-width="2.4" stroke-linecap="round"/>` +
    `<path class="intro-wave-2" d="M256 51a24 24 0 0 1 0 34" stroke="var(--crimson)" stroke-width="2.1" stroke-linecap="round"/>` +
    `<g transform="translate(262 24) rotate(24)">` +
    `<rect x="0" y="0" width="16" height="8" rx="1.5" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.6"/>` +
    `<path d="M8 8v15" stroke="var(--ink)" stroke-width="2.4" stroke-linecap="round"/>` +
    `</g>` +
    `<rect x="196" y="110" width="92" height="22" rx="11" fill="var(--crimson)"/>` +
    `<text x="242" y="125" text-anchor="middle" font-family="var(--font-display)" font-size="11.5" font-weight="700" fill="var(--paper)">${voteLabel.replace(/[<>&]/g, "")}</text>` +
    // Center animated balance beam
    `<path d="M160 58v50M146 108h28" stroke="var(--ink)" stroke-width="2.4" stroke-linecap="round"/>` +
    `<g class="intro-scale-beam">` +
    `<path d="M132 66h56" stroke="var(--ink)" stroke-width="2.8" stroke-linecap="round"/>` +
    `<circle cx="132" cy="66" r="5" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.6"/>` +
    `<circle cx="188" cy="66" r="5" fill="var(--crimson)" stroke="var(--ink)" stroke-width="1.6"/>` +
    `</g>` +
    `<circle cx="160" cy="66" r="4" fill="var(--paper)" stroke="var(--ink)" stroke-width="1.8"/>` +
    `</svg>`
  );
}

/** Enamel lock medallion for secret or locked achievements (40×40). */
export function svgLockMedal(cls = "ach-medal-svg is-locked"): string {
  return wrapMedal(
    "var(--paper-2)",
    "var(--ink-soft)",
    `<rect x="12.5" y="18.5" width="15" height="11.2" rx="2" fill="var(--paper)" stroke="var(--ink-muted)" stroke-width="1.8"/>
    <path d="M15.4 18.5v-3.2a4.6 4.6 0 0 1 9.2 0v3.2" stroke="var(--ink-muted)" stroke-width="1.9" stroke-linecap="round"/>
    <circle cx="20" cy="23.4" r="1.4" fill="var(--ink-muted)"/>
    <path d="M20 24.6v2.1" stroke="var(--ink-muted)" stroke-width="1.5" stroke-linecap="round"/>`,
    cls,
  );
}

/** Compact editorial trophy cup icon. */
export function svgTrophy(cls = "ico ico-trophy"): string {
  return wrapIcon(
    `<path d="M7.2 4.5h9.6v5.2a4.8 4.8 0 0 1-9.6 0V4.5Z" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.85" stroke-linejoin="round"/>
    <path d="M7.2 6.5H4.4a2.4 2.4 0 0 0 2.8 4.3M16.8 6.5h2.8a2.4 2.4 0 0 1-2.8 4.3M12 14.5v4.3M8.2 19.5h7.6" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Question-mark inside crisp circle for icon legend / help. */
export function svgHelpCircle(cls = "ico ico-help"): string {
  return wrapIcon(
    `<circle cx="12" cy="12" r="8.8" stroke="currentColor" stroke-width="1.85"/>
    <path d="M9.6 9.3a2.5 2.5 0 0 1 4.8.9c0 1.6-2.4 2-2.4 3.5" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>
    <circle cx="12" cy="17" r="1.05" fill="currentColor"/>`,
    cls,
  );
}

/** Open editorial guidebook icon. */
export function svgBookGuide(cls = "ico ico-book"): string {
  return wrapIcon(
    `<path d="M12 6.2c-2-1.4-4.8-1.7-7.5-1.1v13c2.7-.6 5.5-.3 7.5 1.1m0-13c2-1.4 4.8-1.7 7.5-1.1v13c-2.7-.6-5.5-.3-7.5 1.1m0-13v13" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Clean globe icon for EN/DE locale switch. */
export function svgGlobe(cls = "ico ico-globe"): string {
  return wrapIcon(
    `<circle cx="12" cy="12" r="8.8" stroke="currentColor" stroke-width="1.8"/>
    <ellipse cx="12" cy="12" rx="4" ry="8.8" stroke="currentColor" stroke-width="1.6"/>
    <path d="M3.6 9.5h16.8M3.6 14.5h16.8" stroke="currentColor" stroke-width="1.6"/>`,
    cls,
  );
}

/** Crisp sun icon for lighting mood selector. */
export function svgSun(cls = "ico ico-sun"): string {
  return wrapIcon(
    `<circle cx="12" cy="12" r="4" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.85"/>
    <path d="M12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M18.4 5.6l-1.8 1.8M7.4 16.6l-1.8 1.8" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>`,
    cls,
  );
}

/** Camera icon for view-angle toggle. */
export function svgCamera(cls = "ico ico-camera"): string {
  return wrapIcon(
    `<path d="M3.6 8.4h3.6l1.6-2.4h6.4l1.6 2.4h3.6a1 1 0 0 1 1 1v8.6a1 1 0 0 1-1 1H3.6a1 1 0 0 1-1-1V9.4a1 1 0 0 1 1-1Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <circle cx="12" cy="13.5" r="3" stroke="currentColor" stroke-width="1.8"/>`,
    cls,
  );
}

/** Mouse with scroll wheel glyph for zoom shortcut hints. */
export function svgMouseScroll(cls = "ico ico-mouse-scroll"): string {
  return wrapIcon(
    `<rect x="6.8" y="3.5" width="10.4" height="17" rx="5.2" stroke="currentColor" stroke-width="1.85"/>
    <path d="M12 7.2v3.6" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>`,
    cls,
  );
}

/** Save floppy-disk icon. */
export function svgSave(cls = "ico ico-save"): string {
  return wrapIcon(
    `<path d="M4.8 4h11.4l3 3v12.2a.8.8 0 0 1-.8.8H4.8a.8.8 0 0 1-.8-.8V4.8a.8.8 0 0 1 .8-.8Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <path d="M8 4v4.8h7.2V4M8 20v-6.2h8V20" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Load folder-open icon. */
export function svgLoad(cls = "ico ico-load"): string {
  return wrapIcon(
    `<path d="M3.6 7.4a1 1 0 0 1 1-1h4.6l1.8 2h8.4a1 1 0 0 1 1 1v1.4H6.2l-2.2 6.8h-.4V7.4Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>
    <path d="M4 17.6 6.2 10.8h14.4l-2.1 6.8a1 1 0 0 1-.95.7H4.9a.9.9 0 0 1-.9-.7Z" fill="currentColor" fill-opacity="0.14" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Fullscreen expand corners icon. */
export function svgFullscreen(cls = "ico ico-fullscreen"): string {
  return wrapIcon(
    `<path d="M4.5 9V4.5H9M19.5 9V4.5H15M4.5 15v4.5H9M19.5 15v4.5H15" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Export tray with upward arrow. */
export function svgExport(cls = "ico ico-export"): string {
  return wrapIcon(
    `<path d="M12 14.5V4.5m0 0-3.8 3.8M12 4.5l3.8 3.8M4.8 14.8v3.7a1 1 0 0 0 1 1h12.4a1 1 0 0 0 1-1v-3.7" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Import tray with downward arrow. */
export function svgImport(cls = "ico ico-import"): string {
  return wrapIcon(
    `<path d="M12 4.5v10m0 0-3.8-3.8M12 14.5l3.8-3.8M4.8 14.8v3.7a1 1 0 0 0 1 1h12.4a1 1 0 0 0 1-1v-3.7" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Crisp upward arrow icon. */
export function svgArrowUp(cls = "ico ico-arrow-up"): string {
  return wrapIcon(
    `<path d="M12 19V5m0 0-5.2 5.2M12 5l5.2 5.2" stroke="currentColor" stroke-width="2.15" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Crisp left arrow icon for intro Back button. */
export function svgArrowLeft(cls = "ico ico-arrow-left"): string {
  return wrapIcon(
    `<path d="M19.5 12H5m5.2-5L4.8 12l5.4 5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Crisp downward arrow icon. */
export function svgArrowDown(cls = "ico ico-arrow-down"): string {
  return wrapIcon(
    `<path d="M12 5v14m0 0-5.2-5.2M12 19l5.2-5.2" stroke="currentColor" stroke-width="2.15" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Celebratory multi-point sparkle burst for achievement ribbons. */
export function svgSparkBurst(cls = "ico ico-spark-burst"): string {
  return wrapIcon(
    `<path d="M12 2.6l1.7 5.6 5.6 1.7-5.6 1.7-1.7 5.6-1.7-5.6-5.6-1.7 5.6-1.7L12 2.6Z" fill="var(--yellow)" stroke="currentColor" stroke-width="1.15" stroke-linejoin="round"/>
    <path d="M18.6 15.2l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2Z" fill="var(--yellow)"/>
    <circle cx="5.8" cy="17.8" r="1.35" fill="var(--yellow)"/>`,
    cls,
  );
}

/** Concentric pulsing tap ripple glyph for tutorial coachmark. */
export function svgTapRipple(cls = "ico ico-tap-ripple"): string {
  return wrapIcon(
    `<circle class="svg-tap-ring r2" cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.5" stroke-opacity="0.55"/>
    <circle class="svg-tap-ring r1" cx="12" cy="12" r="5.1" stroke="currentColor" stroke-width="1.8"/>
    <circle cx="12" cy="12" r="2.2" fill="currentColor"/>`,
    cls,
  );
}
