// Custom Bauhaus-style animated SVG library (Wave 10).
// Strict 5-token palette: paper (#F4EFE6), ink (#1D1F21), gold (#EAB91C), crimson (#C23B2B), sage (#4D7C5D).
// All SVGs are aria-hidden; surrounding interactive controls supply visible labels / aria-label.

function wrap(body: string, cls: string, viewBox = "0 0 24 24"): string {
  return `<svg class="${cls}" viewBox="${viewBox}" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">${body}</svg>`;
}

/** Clean Bauhaus pointing hand with animated concentric tap/ripple rings. */
export function svgClickHand(cls = "ico ico-click-hand"): string {
  return wrap(
    `<g class="svg-tap-rings">
      <circle class="svg-tap-ring r1" cx="11" cy="5.5" r="2.2" stroke="currentColor" stroke-width="1.6"/>
      <circle class="svg-tap-ring r2" cx="11" cy="5.5" r="4.4" stroke="currentColor" stroke-width="1.2"/>
    </g>
    <g class="svg-hand-body">
      <path d="M9.6 12.2V6.3a1.4 1.4 0 0 1 2.8 0v4.3l4.6 1.6a2.1 2.1 0 0 1 1.4 2.2l-.5 4.2a2.6 2.6 0 0 1-2.6 2.3H10.5a2.6 2.6 0 0 1-2.2-1.2l-2.6-4.1a1.4 1.4 0 0 1 2.2-1.7l1.7 1.6V12.2Z" fill="var(--paper)" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>
      <path d="M12.4 10.6v2.8M14.8 11.4v2.4" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/>
    </g>`,
    cls,
  );
}

/** Crisp golden silhouette Altbau house with pitched mansard roof and warm windows. */
export function svgHouseFilled(cls = "ico ico-house-filled"): string {
  return wrap(
    `<path d="M3.5 10.2 12 3.8l8.5 6.4v10.1a.7.7 0 0 1-.7.7H4.2a.7.7 0 0 1-.7-.7V10.2Z" fill="currentColor" stroke="var(--ink)" stroke-width="1.6" stroke-linejoin="round"/>
    <path d="M2.4 10.6 12 3.2l9.6 7.4" stroke="var(--ink)" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
    <rect x="7" y="11" width="2.8" height="2.8" rx="0.4" fill="var(--paper)" stroke="var(--ink)" stroke-width="1"/>
    <rect x="14.2" y="11" width="2.8" height="2.8" rx="0.4" fill="var(--paper)" stroke="var(--ink)" stroke-width="1"/>
    <rect x="10.2" y="15.4" width="3.6" height="5.6" rx="0.4" fill="var(--ink)"/>`,
    cls,
  );
}

/** Minimal solid house glyph (inherits currentColor cleanly for compact owner pips). */
export function svgHouseMini(cls = "ico ico-house-mini"): string {
  return wrap(
    `<path d="M3.5 10.8 12 4l8.5 6.8V20H14.5v-5.2h-5V20H3.5v-9.2Z" fill="currentColor"/>`,
    cls,
  );
}

/** Dashed empty house slot outline for Stage 2 goal slots and neutral for-sale cards. */
export function svgHouseDashed(cls = "ico ico-house-dashed"): string {
  return wrap(
    `<path d="M3.8 10.4 12 4l8.2 6.4V20a.6.6 0 0 1-.6.6H4.4a.6.6 0 0 1-.6-.6v-9.6Z" fill="rgba(29,31,33,0.05)" stroke="currentColor" stroke-width="1.7" stroke-dasharray="2.8 2.2" stroke-linejoin="round"/>
    <rect x="10.2" y="14.6" width="3.6" height="6" stroke="currentColor" stroke-width="1.3" stroke-dasharray="2 1.8"/>`,
    cls,
  );
}

/** Clean brass landlord key for ownership, Buy, and Sell. */
export function svgKey(cls = "ico ico-key"): string {
  return wrap(
    `<circle cx="7.8" cy="12" r="4.1" stroke="currentColor" stroke-width="2.1"/>
    <circle cx="7.8" cy="12" r="1.2" fill="currentColor"/>
    <path d="M11.9 12h9.1M17.2 12v3.3M20.2 12v2.4" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Sleek minimalist crown for the player's rent empire. */
export function svgCrown(cls = "ico ico-crown"): string {
  return wrap(
    `<path d="M3 18.2h18l-1.6-9.4-4.4 3.8L12 5.4l-3 7.2-4.4-3.8L3 18.2Z" fill="currentColor" stroke="var(--ink)" stroke-width="1.65" stroke-linejoin="round"/>
    <circle cx="12" cy="4.4" r="1.2" fill="var(--ink)"/>
    <circle cx="4.1" cy="7.9" r="1" fill="var(--ink)"/>
    <circle cx="19.9" cy="7.9" r="1" fill="var(--ink)"/>
    <path d="M4.2 18.2h15.6" stroke="var(--ink)" stroke-width="1.8" stroke-linecap="round"/>`,
    cls,
  );
}

/** Aristocratic rival top-hat (Graf Quadratmeter / ImmoRex AG). */
export function svgTopHat(cls = "ico ico-top-hat"): string {
  return wrap(
    `<path d="M6.2 15.8 7.4 5.4h9.2l1.2 10.4H6.2Z" fill="currentColor"/>
    <rect x="6.6" y="13" width="10.8" height="2.4" fill="var(--yellow)"/>
    <rect x="2.8" y="15.8" width="18.4" height="2.6" rx="1.2" fill="currentColor"/>`,
    cls,
  );
}

/** Crisp gold Euro coin. */
export function svgCoin(cls = "ico ico-coin"): string {
  return wrap(
    `<circle cx="12" cy="12" r="9.2" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1.75"/>
    <circle cx="12" cy="12" r="6.7" stroke="var(--yellow-deep)" stroke-width="1" stroke-dasharray="1.5 1.2"/>
    <path d="M15 9.1a4 4 0 1 0 0 5.8M8.3 10.7h5.2M8.3 13.3h4.6" stroke="var(--ink)" stroke-width="1.85" stroke-linecap="round"/>`,
    cls,
  );
}

/** Two architectural blocks with CSS-animated inward convergence into one gold block. */
export function svgMergeAnim(cls = "ico ico-merge-anim"): string {
  return wrap(
    `<g class="svg-merge-left">
      <rect x="2.4" y="6.2" width="7.2" height="11.6" rx="1" fill="var(--yellow)" stroke="currentColor" stroke-width="1.65"/>
      <path d="M5 9.4h2M5 12.6h2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
    </g>
    <g class="svg-merge-right">
      <rect x="14.4" y="6.2" width="7.2" height="11.6" rx="1" fill="var(--yellow)" stroke="currentColor" stroke-width="1.65"/>
      <path d="M17 9.4h2M17 12.6h2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
    </g>
    <path class="svg-merge-arrow-l" d="M10.4 12h1.6m-.8-1.4L12 12l-.8 1.4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
    <path class="svg-merge-arrow-r" d="M13.6 12H12m.8-1.4L12 12l.8 1.4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Calm smiling tenant face (Fair rent, sage accent). */
export function svgFaceFair(cls = "ico ico-face ico-face-fair"): string {
  return wrap(
    `<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.85"/>
    <circle cx="9" cy="10.2" r="1.25" fill="currentColor"/>
    <circle cx="15" cy="10.2" r="1.25" fill="currentColor"/>
    <path d="M8.4 14.3a4.3 4.3 0 0 0 7.2 0" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>`,
    cls,
  );
}

/** Side-eye skeptical tenant face (Greedy rent, gold accent). */
export function svgFaceGreedy(cls = "ico ico-face ico-face-greedy"): string {
  return wrap(
    `<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.85"/>
    <path d="M7.4 8.6h3.2M13.4 9.1l3.2-.6" stroke="currentColor" stroke-width="1.55" stroke-linecap="round"/>
    <circle cx="9.8" cy="10.9" r="1.15" fill="currentColor"/>
    <circle cx="15.8" cy="10.9" r="1.15" fill="currentColor"/>
    <path d="M8.6 15.2 15.4 14.5" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>`,
    cls,
  );
}

/** Grumpy furrowed-brow tenant face (Shark rent, crimson accent). */
export function svgFaceShark(cls = "ico ico-face ico-face-shark"): string {
  return wrap(
    `<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.85"/>
    <path d="M7.2 8.4 10.6 10M16.8 8.4 13.4 10" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>
    <circle cx="9" cy="11.4" r="1.2" fill="currentColor"/>
    <circle cx="15" cy="11.4" r="1.2" fill="currentColor"/>
    <path d="M8.4 16a4.2 4.2 0 0 1 7.2 0" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>`,
    cls,
  );
}

/** Sharp shark-fin / fire emblem (Ultra rent, crimson/ink accent). */
export function svgFaceUltra(cls = "ico ico-face ico-face-ultra"): string {
  return wrap(
    `<path d="M4.2 18.4c2.8-5.4 6.6-10.8 11.4-13.6-1.4 4.2-.8 8.6 1.8 11.2 1 .9 2 .9 2.8.8-1 1.1-2.4 1.6-4.2 1.6H4.2Z" fill="currentColor" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>
    <path d="M3 18.8c2.2 1.1 4.2 1.1 6.2 0s4-1.1 6 0 3.8 1.1 5.8 0" stroke="currentColor" stroke-width="1.65" stroke-linecap="round"/>`,
    cls,
  );
}

/** Iconic 3-leg birch stool (furnished loophole tactic). */
export function svgStool(cls = "ico ico-stool"): string {
  return wrap(
    `<rect x="5" y="6.2" width="14" height="3.2" rx="1.2" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.8"/>
    <path d="M8 9.4 5.8 19.6M12 9.4v10.2M16 9.4l2.2 10.2M7.3 14.5h9.4" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>`,
    cls,
  );
}

/** Rolling tourist suitcase (short-term vacation rental tactic). */
export function svgSuitcase(cls = "ico ico-suitcase"): string {
  return wrap(
    `<path d="M9.2 7V4.6A1.1 1.1 0 0 1 10.3 3.5h3.4a1.1 1.1 0 0 1 1.1 1.1V7" stroke="currentColor" stroke-width="1.75"/>
    <rect x="5.4" y="7" width="13.2" height="12.2" rx="2" fill="currentColor" fill-opacity="0.14" stroke="currentColor" stroke-width="1.8"/>
    <path d="M9.5 7v12.2M14.5 7v12.2" stroke="currentColor" stroke-width="1.4"/>
    <circle cx="8" cy="20.2" r="1.2" fill="currentColor"/>
    <circle cx="16" cy="20.2" r="1.2" fill="currentColor"/>`,
    cls,
  );
}

/** Cast-iron Berlin radiator (heating). */
export function svgRadiator(cls = "ico ico-radiator"): string {
  return wrap(
    `<rect x="4" y="6" width="3" height="12" rx="1" stroke="currentColor" stroke-width="1.65"/>
    <rect x="8.3" y="6" width="3" height="12" rx="1" stroke="currentColor" stroke-width="1.65"/>
    <rect x="12.7" y="6" width="3" height="12" rx="1" stroke="currentColor" stroke-width="1.65"/>
    <rect x="17" y="6" width="3" height="12" rx="1" stroke="currentColor" stroke-width="1.65"/>
    <path d="M2.6 10h1.4M20 14h1.4M7 12h1.3M11.3 12h1.4M15.7 12H17" stroke="currentColor" stroke-width="1.65" stroke-linecap="round"/>`,
    cls,
  );
}

/** Crisp snowflake (cut heat tactic). */
export function svgSnowflake(cls = "ico ico-snowflake"): string {
  return wrap(
    `<path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>
    <path d="M9.5 5 12 7.3 14.5 5M9.5 19l2.5-2.3 2.5 2.3M5 10.6l2.4-.7-.5-2.5M19 13.4l-2.4.7.5 2.5M16.9 7.4l-.5 2.5 2.4.7M7.1 16.6l.5-2.5-2.4-.7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Tower crane for luxury renovation and active upgrades. */
export function svgCrane(cls = "ico ico-crane"): string {
  return wrap(
    `<path d="M3.5 20h10M6.8 20V4.4L9.2 3v17M3 6.8h17.8M6.8 6.8 9.2 4.4l7.4 2.4M6.8 11.4l2.4-2.2M6.8 15.8l2.4-2.2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
    <g class="svg-crane-hook">
      <path d="M18.2 6.8v5.2" stroke="currentColor" stroke-width="1.5"/>
      <path d="M16.8 12.2a1.6 1.6 0 1 0 2.6 1.3" stroke="currentColor" stroke-width="1.65" stroke-linecap="round"/>
    </g>`,
    cls,
  );
}

/** Courtroom gavel with optional CSS swing animation. */
export function svgGavel(animated = false, cls = "ico ico-gavel"): string {
  const fullCls = animated ? `${cls} is-swing` : cls;
  return wrap(
    `<g class="svg-gavel-arm">
      <path d="M10.2 5.4 13.4 2.2l3.8 3.8-3.2 3.2-3.8-3.8Z" fill="currentColor"/>
      <path d="M14 9.2 17.2 6l3.8 3.8-3.2 3.2-3.8-3.8Z" fill="currentColor"/>
      <path d="M12.2 7.4 15.8 11" stroke="var(--paper)" stroke-width="1.3"/>
      <path d="M12.8 10.6 5.2 18.2" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>
    </g>
    <path d="M11 20.4h9.8" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>`,
    fullCls,
  );
}

/** Mechanic wrench for repairs. */
export function svgWrench(cls = "ico ico-wrench"): string {
  return wrap(
    `<path d="M14.7 6.3a4.2 4.2 0 0 0-5.2 5.6l-5.2 5.2a1.8 1.8 0 1 0 2.6 2.6l5.2-5.2a4.2 4.2 0 0 0 5.6-5.2l-2.5 2.5-2.8-2.8 2.3-2.7Z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Protest megaphone with optional CSS pulsing sound-wave arcs. */
export function svgMegaphone(animated = true, cls = "ico ico-megaphone"): string {
  const fullCls = animated ? `${cls} is-wave` : cls;
  return wrap(
    `<path d="M3.2 10.2v3.6h3.2l8.2 4V6.2l-8.2 4H3.2Z" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <path d="M6.6 13.8 8.2 19h2.2l-1.3-4.6" stroke="currentColor" stroke-width="1.65" stroke-linejoin="round"/>
    <path class="svg-wave w1" d="M17.3 9.2a4 4 0 0 1 0 5.6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>
    <path class="svg-wave w2" d="M19.8 6.8a7.4 7.4 0 0 1 0 10.4" stroke="currentColor" stroke-width="1.55" stroke-linecap="round"/>`,
    fullCls,
  );
}

/** Pipe burst water droplet. */
export function svgWaterDrop(cls = "ico ico-water-drop"): string {
  return wrap(
    `<path d="M12 3.2S6 9.8 6 14.3a6 6 0 1 0 12 0C18 9.8 12 3.2 12 3.2Z" fill="currentColor" fill-opacity="0.22" stroke="currentColor" stroke-width="1.85" stroke-linejoin="round"/>
    <path d="M9.4 14.2a2.7 2.7 0 0 0 2.1 2.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>`,
    cls,
  );
}

/** Animated bouncing upward arrow for rent-hike CTA and income gains. */
export function svgArrowUpBounce(cls = "ico ico-arrow-up"): string {
  return wrap(
    `<g class="svg-bounce-up">
      <path d="M12 19V5.4M6.5 10.8 12 5.2l5.5 5.6" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
    </g>`,
    cls,
  );
}

/** Compact solid up/down delta triangle for top-bar cashflow. */
export function svgDeltaArrow(up: boolean, cls = "ico ico-delta"): string {
  return up
    ? wrap(`<path d="M12 5.5 19 16.5H5L12 5.5Z" fill="currentColor"/>`, cls)
    : wrap(`<path d="M12 18.5 5 7.5h14L12 18.5Z" fill="currentColor"/>`, cls);
}

/** Sleek right arrow connector for visual storyboard goal chip. */
export function svgArrowRight(cls = "ico ico-arrow-right"): string {
  return wrap(
    `<path d="M4.5 12h14.5M13.8 7l5.4 5-5.4 5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

export function svgPlay(cls = "ico ico-speed"): string {
  return wrap(`<path d="M7.5 5.5 18.5 12l-11 6.5V5.5Z" fill="currentColor"/>`, cls);
}

export function svgPause(cls = "ico ico-speed"): string {
  return wrap(
    `<rect x="6.5" y="5.5" width="3.8" height="13" rx="1" fill="currentColor"/>
    <rect x="13.7" y="5.5" width="3.8" height="13" rx="1" fill="currentColor"/>`,
    cls,
  );
}

export function svgFastForward(cls = "ico ico-speed"): string {
  return wrap(
    `<path d="M4 6 12.2 12 4 18V6ZM12.4 6l8.2 6-8.2 6V6Z" fill="currentColor"/>`,
    cls,
  );
}

export function svgTurbo(cls = "ico ico-speed"): string {
  return wrap(
    `<path d="M2.2 6.8 8.9 12l-6.7 5.2V6.8ZM9 6.8 15.7 12 9 17.2V6.8ZM15.8 6.8 22.2 12l-6.4 5.2V6.8Z" fill="currentColor"/>`,
    cls,
  );
}

export function svgSoundOn(cls = "ico"): string {
  return wrap(
    `<path d="M4 9.2h3.8l4.9-4.1v13.8l-4.9-4.1H4V9.2Z" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <path d="M16.2 8.7a4.6 4.6 0 0 1 0 6.6M19 6.1a8.2 8.2 0 0 1 0 11.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgSoundOff(cls = "ico"): string {
  return wrap(
    `<path d="M4 9.2h3.8l4.9-4.1v13.8l-4.9-4.1H4V9.2Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <path d="M16.2 9.2 21 14.8M21 9.2l-4.8 5.6" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgMenu(cls = "ico"): string {
  return wrap(
    `<path d="M4 6.5h16M4 12h16M4 17.5h16" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgSenate(cls = "ico"): string {
  return wrap(
    `<path d="M3 19.6h18M4.2 9.8h15.6M12 3.4 20 8.4H4l8-5ZM6.5 9.8v9.8M10.2 9.8v9.8M13.8 9.8v9.8M17.5 9.8v9.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

export function svgBuild(cls = "ico"): string {
  return wrap(
    `<path d="M3.5 20h17M5.5 20V9.5L12 4.6l6.5 4.9V20" stroke="currentColor" stroke-width="1.85" stroke-linejoin="round"/>
    <path d="M12 11.2v5.6M9.2 14h5.6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgCursor(cls = "ico"): string {
  return wrap(
    `<path d="M5.2 3.8 18.6 10.6l-5.7 1.7-2.2 6.2L5.2 3.8Z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.85" stroke-linejoin="round"/>`,
    cls,
  );
}

export function svgLock(cls = "ico ico-lock"): string {
  return wrap(
    `<rect x="5" y="10.8" width="14" height="9.4" rx="1.8" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.8"/>
    <path d="M8.2 10.8V7.8a3.8 3.8 0 0 1 7.6 0v3" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
    <circle cx="12" cy="15.4" r="1.2" fill="currentColor"/>`,
    cls,
  );
}

export function svgTrash(cls = "ico ico-trash"): string {
  return wrap(
    `<path d="M4.2 7h15.6M9.2 7V4.4h5.6V7M6.8 7l1 12.8h8.4L17.2 7M10.2 10.8v5.6M13.8 10.8v5.6" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

export function svgPerson(cls = "ico ico-person"): string {
  return wrap(
    `<circle cx="12" cy="8" r="3.2" fill="currentColor"/>
    <path d="M5.5 19.2c0-3.4 2.9-5.6 6.5-5.6s6.5 2.2 6.5 5.6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgPlus(cls = "ico ico-plus"): string {
  return wrap(
    `<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>`,
    cls,
  );
}

export function svgMinus(cls = "ico ico-minus"): string {
  return wrap(
    `<path d="M5 12h14" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>`,
    cls,
  );
}

/** Market boom upward-right arrow. */
export function svgTrendUp(cls = "ico ico-trend"): string {
  return wrap(
    `<path d="M4.5 16.5 10 11l3.6 3.6L19.5 8.5M14.5 8.5h5v5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Market bubble double-chevron upward badge. */
export function svgTrendBubble(cls = "ico ico-trend"): string {
  return wrap(
    `<path d="M5.5 16.5 12 10l6.5 6.5M5.5 11.2 12 4.7l6.5 6.5" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Market recession downward-right arrow. */
export function svgTrendDown(cls = "ico ico-trend"): string {
  return wrap(
    `<path d="M4.5 7.5 10 13l3.6-3.6L19.5 15.5M14.5 15.5h5v-5" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Compact lightning bolt for power capacity & rate-hike shock. */
export function svgBolt(cls = "ico ico-bolt"): string {
  return wrap(
    `<path d="M13.2 2.8 5.4 13.2h5.8L10 21.2l8.6-11.2h-5.8l.4-7.2Z" fill="currentColor"/>`,
    cls,
  );
}

/** Ballot box for Act III Volksentscheid countdown. */
export function svgBallot(cls = "ico ico-ballot"): string {
  return wrap(
    `<rect x="3.5" y="10.5" width="17" height="9.5" rx="1.6" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.85"/>
    <path d="M8.2 10.5V4.8h7.6v5.7M7 10.5h10M10.2 7.6l1.3 1.3 2.5-2.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Palette glyph for Creatives tenant group. */
export function svgPalette(cls = "ico ico-palette"): string {
  return wrap(
    `<path d="M12 3.8a8.2 8.2 0 1 0 0 16.4h1.4a2.2 2.2 0 0 0 1.6-3.7 1.8 1.8 0 0 1 1.3-3h1.3A2.8 2.8 0 0 0 20.2 10.7 8.1 8.1 0 0 0 12 3.8Z" fill="currentColor" fill-opacity="0.14" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>
    <circle cx="8.2" cy="10.4" r="1.15" fill="currentColor"/>
    <circle cx="11.4" cy="7.8" r="1.15" fill="currentColor"/>
    <circle cx="15.2" cy="8.6" r="1.15" fill="currentColor"/>`,
    cls,
  );
}

/** Sleek laptop glyph for Tech / Expats tenant group. */
export function svgLaptop(cls = "ico ico-laptop"): string {
  return wrap(
    `<rect x="5" y="5.5" width="14" height="9.8" rx="1.4" fill="currentColor" fill-opacity="0.14" stroke="currentColor" stroke-width="1.8"/>
    <path d="M2.6 18.2h18.8" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>`,
    cls,
  );
}

/** Botanical leaf for Garden courtyard specialization. */
export function svgLeaf(cls = "ico ico-leaf"): string {
  return wrap(
    `<path d="M5.5 18.5C5.5 10.5 11.2 5 19 4.8c-.2 7.8-5.7 13.7-13.5 13.7Z" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>
    <path d="M5 19 13.5 10.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>`,
    cls,
  );
}

/** Compact architectural grid for Micro-Lofts courtyard specialization. */
export function svgGrid(cls = "ico ico-grid"): string {
  return wrap(
    `<rect x="4" y="4" width="6.8" height="6.8" rx="1" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.7"/>
    <rect x="13.2" y="4" width="6.8" height="6.8" rx="1" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.7"/>
    <rect x="4" y="13.2" width="6.8" height="6.8" rx="1" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.7"/>
    <rect x="13.2" y="13.2" width="6.8" height="6.8" rx="1" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.7"/>`,
    cls,
  );
}

/** Classical bank vault facade for Spree-Bank credit line. */
export function svgBank(cls = "ico ico-bank"): string {
  return wrap(
    `<path d="M3 19.6h18M4.2 10h15.6M12 3.8 20 8.5H4L12 3.8ZM6.5 10v9.6M12 10v9.6M17.5 10v9.6" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Crisp X mark for cancelling active tools. */
export function svgClose(cls = "ico ico-close"): string {
  return wrap(
    `<path d="M6.5 6.5 17.5 17.5M17.5 6.5 6.5 17.5" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>`,
    cls,
  );
}

/** Heritage sparkle for finite Altbau-Charme buildings. */
export function svgSparkle(cls = "ico ico-sparkle"): string {
  return wrap(
    `<path d="M12 3l1.9 6.1L20 11l-6.1 1.9L12 19l-1.9-6.1L4 11l6.1-1.9L12 3Z" fill="currentColor" stroke="currentColor" stroke-width="1.1" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Compact flame for scandal stat chips. */
export function svgFlame(cls = "ico ico-flame"): string {
  return wrap(
    `<path d="M12.2 3c2 3.2 5.8 5.2 5.8 9.8a6 6 0 1 1-12 0c0-2.3 1-4.1 2.4-5.5.2 1.7 1.1 2.6 2 2.6.8-2 .9-4.2 1.8-6.9Z" fill="currentColor"/>`,
    cls,
  );
}

/** Legal paragraph § glyph for rent-cap exemptions & decrees. */
export function svgSection(cls = "ico ico-section"): string {
  return wrap(
    `<text x="12" y="16.5" text-anchor="middle" font-family="Georgia, serif" font-size="16" font-weight="700" fill="currentColor">§</text>`,
    cls,
  );
}

/** Balance scale glyph for courtroom legal claim role chips. */
export function svgScale(cls = "ico ico-scale"): string {
  return wrap(
    `<path d="M12 4v15M6.5 19h11M4.5 7.5h15" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>
    <path d="M6.5 7.5 4 12.6a2.6 2.6 0 0 0 5 0L6.5 7.5ZM17.5 7.5 15 12.6a2.6 2.6 0 0 0 5 0L17.5 7.5Z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.55" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Compact downward chevron for the goal chip stage roadmap toggle. */
export function svgChevronDown(cls = "ico ico-chevron"): string {
  return wrap(
    `<path d="M6.5 9.2 12 14.8l5.5-5.6" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Crisp checkmark for completed roadmap steps. */
export function svgCheck(cls = "ico ico-check"): string {
  return wrap(
    `<path d="M5.2 12.5 9.8 17l9-9.4" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`,
    cls,
  );
}

/** Five-point star for the finale step of the progression roadmap. */
export function svgStar(cls = "ico ico-star"): string {
  return wrap(
    `<path d="M12 3.2 14.6 8.6l5.9.8-4.3 4.1 1 5.8L12 16.5l-5.2 2.8 1-5.8-4.3-4.1 5.9-.8L12 3.2Z" fill="currentColor" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/>`,
    cls,
  );
}
