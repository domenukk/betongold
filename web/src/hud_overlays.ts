import { escapeHtml, formatCompactEur, formatEur, humanizeCode } from "./i18n.js";
import { computeMaxDilemmaWords } from "./i18n_v2.js";
import { ICONS } from "./icons.js";
import {
  svgArrowUpBounce,
  svgClickHand,
  svgCoin,
  svgCrane,
  svgFaceShark,
  svgGavel,
  svgHouseFilled,
  svgHouseMini,
  svgKey,
  svgLock,
  svgMegaphone,
  svgMergeAnim,
  svgPlus,
  svgSuitcase,
  svgTopHat,
  svgTrash,
  svgWaterDrop,
  svgWrench,
} from "./icons_v2.js";
import type {
  BeaconOverlay,
  FloatingPopupSnapshot,
  HoverTagOverlay,
  HudSnapshot,
  Locale,
  MergeHintOverlay,
  ModalId,
  OverlayFramePayload,
  OwnerBadgeOverlay,
  SynergyLinkOverlay,
  UiSummary,
  WorldPinSnapshot,
} from "./types.js";

const COMPACT_BADGE_DISTANCE_M = 46;
const UPGRADE_RING_CIRCUMFERENCE = 2 * Math.PI * 5.2; // r=5.2 -> ~32.67

function overlayScaleForDistance(distance: number): number {
  const safe = Number.isFinite(distance) && distance > 0 ? distance : 28;
  return Math.max(0.68, Math.min(1.12, 28 / Math.max(10, safe)));
}

function isInViewport(sx: number, sy: number, padX = 0.02, padTop = 0.07, padBot = 0.89): boolean {
  return (
    Number.isFinite(sx) &&
    Number.isFinite(sy) &&
    sx >= padX &&
    sx <= 1 - padX &&
    sy >= padTop &&
    sy <= padBot
  );
}

function fallbackPinLabel(kind: string, locale: Locale): string {
  const k = kind.toLowerCase();
  if (k.includes("squat")) return locale === "de" ? "Besetzt" : "Squat";
  if (k.includes("pipe") || k.includes("burst")) return locale === "de" ? "Rohr" : "Repair";
  if (k.includes("lizard")) return locale === "de" ? "Stopp" : "Halt";
  if (k.includes("protest") || k.includes("rally")) return "Protest";
  if (k.includes("upgrad")) return locale === "de" ? "Bau" : "Work";
  const h = humanizeCode(kind);
  return h.length > 0 ? h : "Alert";
}

function crisisPinSvg(kind: string): string {
  const k = kind.toLowerCase();
  if (k.includes("squat")) return svgGavel(true);
  if (k.includes("pipe") || k.includes("burst")) return svgWrench();
  if (k.includes("water")) return svgWaterDrop();
  if (k.includes("lizard")) return ICONS.lizard();
  if (k.includes("protest") || k.includes("rally")) return svgMegaphone(true);
  if (k.includes("upgrad") || k.includes("crane")) return svgCrane();
  return ICONS.warning();
}

function popupIconSvg(kind: string, rawText: string): string {
  const k = kind.toLowerCase();
  const t = rawText.toLowerCase();
  if (t.includes("vacancy") || t.includes("leerstand")) return svgSuitcase();
  if (t.includes("angry") || t.includes("wütend") || t.includes("wuetend")) return svgFaceShark();
  if (t.includes("miete +") || t.includes("rent +")) return svgArrowUpBounce();
  if (t.includes("geraeumt") || t.includes("geräumt") || t.includes("evict") || k.includes("court")) {
    return svgGavel(false);
  }
  if (
    t.includes("zusammengelegt") ||
    t.includes("merged") ||
    t.includes("haus") ||
    t.includes("house") ||
    k.includes("build") ||
    k.includes("merge")
  ) {
    return svgHouseFilled();
  }
  if (t.includes("rohr") || t.includes("pipe")) return svgWaterDrop();
  if (t.includes("eidechse") || t.includes("lizard")) return ICONS.lizard();
  if (k.includes("unrest") || k.includes("alert")) return svgMegaphone(false);
  if (k.includes("hype")) return svgArrowUpBounce();
  return svgCoin();
}

const POPUP_EN_MAP: readonly (readonly [string, string])[] = [
  ["ZUSAMMENGELEGT!", "MERGED!"],
  ["ZAUNEIDECHSE!", "LIZARD HALT!"],
  ["HEIZUNG -50%", "HEAT −50%"],
  ["ROHRBRUCH!", "PIPE BURST!"],
  ["BESETZT!", "SQUATTED!"],
  ["FEWO +85%", "TOURISTS +85%"],
  ["GERAEUMT!", "EVICTED!"],
  ["MIETE +", "RENT +"],
  ["MIETE -", "RENT −"],
  ["STEUER", "TAX"],
];

function formatPopupText(raw: string, locale: Locale): string {
  let text = raw.trim();
  if (locale === "en") {
    for (const [de, en] of POPUP_EN_MAP) {
      if (text.includes(de)) {
        text = text.replaceAll(de, en);
      }
    }
    text = text.replace(/\bVACANCY\s*-/g, "VACANCY −");
  } else {
    if (text.includes("GERAEUMT!")) text = text.replaceAll("GERAEUMT!", "GERÄUMT!");
    text = text.replace(/\bVACANCY\s*[-−]/g, "LEERSTAND −").replace(/\bVACANCY\b/g, "LEERSTAND");
    if (text === "ANGRY" || text === "ANGRY!") text = "WÜTEND";
  }
  const sep = locale === "de" ? "." : ",";
  text = text.replace(/([+-]?)€(\d{4,})\b/g, (_m, sign: string, digits: string) => {
    const grouped = digits.replace(/\B(?=(\d{3})+(?!\d))/g, sep);
    const s = sign === "-" ? "−" : sign;
    return `${s}€${grouped}`;
  });
  return text.replace(/(^|\s)-€(\d)/g, "$1−€$2");
}

function normalizePinTone(kind: string): string {
  const k = kind.toLowerCase();
  if (k.includes("squat") || k.includes("protest") || k.includes("rally")) return "danger";
  if (k.includes("pipe") || k.includes("lizard")) return "warn";
  return "info";
}

function beaconAriaLabel(kind: BeaconOverlay["kind"], locale: Locale): string {
  if (kind === "your_house") return locale === "de" ? "Dein Haus auswählen" : "Select your house";
  if (kind === "buy_neighbor") return locale === "de" ? "Nachbarhaus kaufen" : "Buy neighbor house";
  return locale === "de" ? "Häuser vereinen" : "Merge houses";
}

function ownerAriaLabel(b: OwnerBadgeOverlay, locale: Locale): string {
  if (b.owner === "rival") {
    return locale === "de" ? "Rivalen-Haus auswählen" : "Select rival house";
  }
  return locale === "de"
    ? `Dein Haus, ${b.rent_eur_sqm} Euro pro Quadratmeter`
    : `Your house, €${b.rent_eur_sqm} per sqm`;
}

function buildOwnerBadgeInnerHtml(b: OwnerBadgeOverlay, compact: boolean): string {
  if (b.owner === "rival") {
    const stateCls = `${b.selected ? " is-selected" : ""}${b.hovered ? " is-hovered" : ""}`;
    return `<span class="owner-badge-inner is-rival${stateCls}">${svgTopHat()}</span>`;
  }
  const ringCls = `tier-${b.rent_tier}`;
  const lowOcc = b.occupancy_pct < 65;
  const stateCls = `${compact ? " is-compact" : ""}${b.selected ? " is-selected" : ""}${b.hovered ? " is-hovered" : ""}${lowOcc ? " is-low-occ" : ""}`;
  const icon = compact ? svgHouseMini() : svgCoin();
  const rentText = !compact && b.rent_eur_sqm > 0 ? `<span class="owner-badge-rent">€${b.rent_eur_sqm}/m²</span>` : "";
  const occDot = lowOcc ? `<span class="owner-occ-dot" aria-hidden="true"></span>` : "";
  const dash = UPGRADE_RING_CIRCUMFERENCE.toFixed(2);
  const offset = (UPGRADE_RING_CIRCUMFERENCE * (1 - b.upgrade_pct / 100)).toFixed(2);
  const upgradeRing = b.upgrading
    ? `<svg class="owner-upgrade-ring" viewBox="0 0 14 14" aria-hidden="true">
        <circle class="ring-bg" cx="7" cy="7" r="5.2"/>
        <circle class="ring-fg" cx="7" cy="7" r="5.2" stroke-dasharray="${dash}" stroke-dashoffset="${offset}"/>
      </svg>`
    : "";
  return `<span class="owner-badge-inner is-player ${ringCls}${stateCls}">${icon}${rentText}${upgradeRing}${occDot}</span>`;
}

function buildBeaconInnerHtml(beacon: BeaconOverlay): string {
  let content: string;
  if (beacon.kind === "buy_neighbor") {
    content = `${svgKey()}<span class="beacon-plus-badge">${svgPlus()}</span>`;
  } else if (beacon.kind === "merge_target") {
    content = svgMergeAnim();
  } else {
    content = `${svgClickHand()}${svgHouseFilled()}`;
  }
  return `
    <span class="beacon-pin-wrap">
      <span class="beacon-pin-inner">
        <span class="beacon-ripple r1" aria-hidden="true"></span>
        <span class="beacon-ripple r2" aria-hidden="true"></span>
        <span class="beacon-head">${content}</span>
        <span class="beacon-tail" aria-hidden="true"></span>
      </span>
    </span>`;
}

function buildHoverTagInnerHtml(tag: HoverTagOverlay, locale: Locale): string {
  let body: string;
  switch (tag.kind) {
    case "buy":
      body = `${svgKey()}<span>${escapeHtml(formatCompactEur(tag.amount_eur, locale))}</span>`;
      break;
    case "buy_locked":
      body = svgLock();
      break;
    case "merge":
      body = `${svgMergeAnim()}<span>${escapeHtml(formatCompactEur(tag.amount_eur, locale))}</span>`;
      break;
    case "demolish":
      body = svgTrash();
      break;
    case "rival":
      body = `${svgTopHat()}<span>${escapeHtml(formatCompactEur(tag.amount_eur, locale))}</span>`;
      break;
    case "player":
      body = `${svgHouseFilled()}<span>${escapeHtml(formatEur(tag.amount_eur, locale))}</span>`;
      break;
  }
  return `<span class="hover-tag-wrap"><span class="hover-tag-inner kind-${tag.kind}">${body}</span></span>`;
}

export interface OverlayLayerHosts {
  readonly synergySvgEl: SVGSVGElement;
  readonly ownerBadgesEl: HTMLElement;
  readonly mergeHintsEl: HTMLElement;
  readonly pinsEl: HTMLElement;
  readonly popupsEl: HTMLElement;
  readonly beaconEl: HTMLElement;
  readonly hoverTagEl: HTMLElement;
}

const SVG_NS = "http://www.w3.org/2000/svg";

interface SynergyNodeEntry {
  readonly g: SVGGElement;
  readonly halo: SVGPathElement;
  readonly path: SVGPathElement;
  readonly dotFrom: SVGCircleElement;
  readonly dotTo: SVGCircleElement;
  readonly pillRect: SVGRectElement;
  readonly pillText: SVGTextElement;
  toneKey: string;
}

interface OwnerNodeEntry {
  readonly el: HTMLButtonElement;
  stateKey: string;
  ringFg: SVGCircleElement | null;
}

interface MergeHintEntry {
  readonly el: HTMLButtonElement;
  stateKey: string;
}

interface PinNodeEntry {
  readonly el: HTMLButtonElement;
  stateKey: string;
}

/**
 * Manages keyed DOM nodes for all projected world-space overlays.
 * Updates existing elements in-place via GPU-composited `translate3d(...) scale(...)`
 * with zero CSS transitions so overlays stay locked during zoom/pan/orbit (#63 / Wave 10).
 */
export class WorldOverlayLayer {
  private readonly hosts: OverlayLayerHosts;
  private readonly synergyNodes: SynergyNodeEntry[] = [];
  private lastSynergyViewBox = "";
  private readonly ownerNodes = new Map<number, OwnerNodeEntry>();
  private readonly mergeNodes = new Map<string, MergeHintEntry>();
  private readonly pinNodes = new Map<string, PinNodeEntry>();
  private readonly popupNodes = new Map<number, HTMLDivElement>();
  private beaconNode: HTMLButtonElement | null = null;
  private beaconStateKey = "";
  private hoverTagNode: HTMLDivElement | null = null;
  private hoverTagStateKey = "";
  private hoverTagVisible = false;
  private locale: Locale = "en";

  public constructor(hosts: OverlayLayerHosts, locale: Locale = "en") {
    this.hosts = hosts;
    this.locale = locale;
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
  }

  public isHoverTagVisible(): boolean {
    return this.hoverTagVisible;
  }

  public clearAll(): void {
    this.clearSynergyLinks();
    this.clearOwnerBadges();
    this.clearMergeHints();
    this.clearPins();
    this.clearPopups();
    this.clearBeacon();
    this.clearHoverTag();
  }

  private clearSynergyLinks(): void {
    if (this.synergyNodes.length === 0) return;
    for (const entry of this.synergyNodes) entry.g.remove();
    this.synergyNodes.length = 0;
  }

  private clearOwnerBadges(): void {
    if (this.ownerNodes.size === 0) return;
    for (const entry of this.ownerNodes.values()) entry.el.remove();
    this.ownerNodes.clear();
  }

  private clearMergeHints(): void {
    if (this.mergeNodes.size === 0) return;
    for (const entry of this.mergeNodes.values()) entry.el.remove();
    this.mergeNodes.clear();
  }

  public clearPins(): void {
    if (this.pinNodes.size === 0) return;
    for (const entry of this.pinNodes.values()) entry.el.remove();
    this.pinNodes.clear();
  }

  public clearPopups(): void {
    if (this.popupNodes.size === 0) return;
    for (const node of this.popupNodes.values()) node.remove();
    this.popupNodes.clear();
  }

  private clearBeacon(): void {
    if (this.beaconNode !== null) {
      this.beaconNode.remove();
      this.beaconNode = null;
      this.beaconStateKey = "";
    }
  }

  private clearHoverTag(): void {
    if (this.hoverTagNode !== null) {
      this.hoverTagNode.remove();
      this.hoverTagNode = null;
      this.hoverTagStateKey = "";
    }
    this.hoverTagVisible = false;
  }

  public sync(
    payload: OverlayFramePayload,
    selectedBuildingId: number | null,
    isMergeToolActive: boolean,
    suppressSynergy = false,
  ): void {
    const scale = overlayScaleForDistance(payload.camera_distance);
    const scaleStr = scale.toFixed(4);
    const w = window.innerWidth;
    const h = window.innerHeight;

    const links = suppressSynergy ? [] : (payload.synergy_links ?? []);
    if (links.length > 0) {
      this.renderSynergyLinks(links, w, h);
    } else {
      this.clearSynergyLinks();
    }

    const hints = payload.merge_hints ?? [];
    const showingMergeHints = isMergeToolActive && hints.length > 0;
    const mergeCenters: readonly { readonly px: number; readonly py: number }[] = showingMergeHints
      ? hints
          .filter((hint) => isInViewport(hint.sx, hint.sy, 0.03, 0.09, 0.86))
          .map((hint) => ({ px: hint.sx * w, py: hint.sy * h }))
      : [];

    const badges = payload.owner_badges ?? [];
    const visibleOwnerIds = this.renderOwnerBadges(
      badges,
      payload.camera_distance,
      scale,
      scaleStr,
      w,
      h,
      mergeCenters,
    );

    if (showingMergeHints) {
      this.renderMergeHints(hints, scaleStr, w, h);
    } else {
      this.clearMergeHints();
    }

    const rawHoverTag = payload.hover_tag ?? null;
    const suppressMergeTag = showingMergeHints && rawHoverTag?.kind === "merge";
    const hoverTag = suppressMergeTag ? null : rawHoverTag;
    this.renderHoverTag(hoverTag, selectedBuildingId, scaleStr, w, h);

    const beacon = payload.beacon_pin ?? null;
    const hideBeaconForMerge = showingMergeHints && beacon?.kind === "merge_target";
    const hoverTagBuildingId =
      this.hoverTagVisible && hoverTag !== null ? hoverTag.building_id : null;
    this.renderBeacon(
      hideBeaconForMerge ? null : beacon,
      selectedBuildingId,
      visibleOwnerIds,
      hoverTagBuildingId,
      scaleStr,
      w,
      h,
    );

    if (payload.unlock_stage < 4) {
      this.clearPins();
    } else {
      this.renderPins(payload.world_pins, scaleStr, w, h);
    }
    const ownerAnchors = badges
      .filter((b) => visibleOwnerIds.has(b.id))
      .map((b) => ({ px: b.sx * w, py: b.sy * h }));
    this.renderPopups(payload.floating_popups, scale, scaleStr, w, h, ownerAnchors);
  }

  private renderSynergyLinks(
    links: readonly SynergyLinkOverlay[],
    w: number,
    h: number,
  ): void {
    const vb = `0 0 ${w} ${h}`;
    if (this.lastSynergyViewBox !== vb) {
      this.lastSynergyViewBox = vb;
      this.hosts.synergySvgEl.setAttribute("viewBox", vb);
    }

    let used = 0;
    for (const link of links) {
      if (used >= 12) break;
      if (
        !isInViewport(link.from_sx, link.from_sy, -0.15, -0.15, 1.15) ||
        !isInViewport(link.to_sx, link.to_sy, -0.15, -0.15, 1.15)
      ) {
        continue;
      }
      const x1 = link.from_sx * w;
      const y1 = link.from_sy * h;
      const x2 = link.to_sx * w;
      const y2 = link.to_sy * h;
      const dx = x2 - x1;
      const dy = y2 - y1;
      const dist = Math.hypot(dx, dy);
      if (dist < 4) continue;

      let entry = this.synergyNodes[used];
      if (entry === undefined) {
        const g = document.createElementNS(SVG_NS, "g");
        const halo = document.createElementNS(SVG_NS, "path");
        halo.setAttribute("class", "syn-arc-halo");
        const path = document.createElementNS(SVG_NS, "path");
        path.setAttribute("class", "syn-arc-path");
        const dotFrom = document.createElementNS(SVG_NS, "circle");
        dotFrom.setAttribute("class", "syn-dot");
        dotFrom.setAttribute("r", "3");
        const dotTo = document.createElementNS(SVG_NS, "circle");
        dotTo.setAttribute("class", "syn-dot");
        dotTo.setAttribute("r", "3.4");
        const pillRect = document.createElementNS(SVG_NS, "rect");
        pillRect.setAttribute("class", "syn-pill-bg");
        pillRect.setAttribute("height", "18");
        pillRect.setAttribute("rx", "9");
        const pillText = document.createElementNS(SVG_NS, "text");
        pillText.setAttribute("class", "syn-pill-text");
        g.append(halo, path, dotFrom, dotTo, pillRect, pillText);
        this.hosts.synergySvgEl.appendChild(g);
        entry = { g, halo, path, dotFrom, dotTo, pillRect, pillText, toneKey: "" };
        this.synergyNodes.push(entry);
      }

      const isNeg = link.kind === "smog" || link.kind === "noise" || link.delta_pct < 0;
      const absDelta = Math.abs(Math.round(link.delta_pct));
      const label = isNeg ? `−${absDelta}%` : `+${absDelta}%`;
      const toneKey = `${isNeg ? "neg" : "pos"}|${label}`;
      if (entry.toneKey !== toneKey) {
        entry.toneKey = toneKey;
        entry.g.setAttribute("class", `syn-arc ${isNeg ? "is-neg" : "is-pos"}`);
        entry.pillText.textContent = label;
      }

      let nx = -dy / dist;
      let ny = dx / dist;
      if (ny > 0 || (ny === 0 && nx < 0)) {
        nx = -nx;
        ny = -ny;
      }
      const normalOffset = 38;
      const lift = Math.max(40, Math.min(104, dist * 0.30));
      const bowX = Math.abs(dx) < 32 ? (y2 >= y1 ? -1 : 1) * (32 - Math.abs(dx)) * 0.65 : 0;
      const cx = (x1 + x2) * 0.5 + bowX + nx * normalOffset;
      const cy = (y1 + y2) * 0.5 - lift + ny * normalOffset;
      const d = `M ${x1.toFixed(1)} ${y1.toFixed(1)} Q ${cx.toFixed(1)} ${cy.toFixed(1)} ${x2.toFixed(1)} ${y2.toFixed(1)}`;
      entry.halo.setAttribute("d", d);
      entry.path.setAttribute("d", d);
      entry.dotFrom.setAttribute("cx", x1.toFixed(1));
      entry.dotFrom.setAttribute("cy", y1.toFixed(1));
      entry.dotTo.setAttribute("cx", x2.toFixed(1));
      entry.dotTo.setAttribute("cy", y2.toFixed(1));

      const shiftX = Math.abs(dx) < 60 ? (y2 >= y1 ? -1 : 1) * (60 - Math.abs(dx)) * 0.45 : 0;
      const mx = 0.25 * x1 + 0.5 * cx + 0.25 * x2 + nx * (normalOffset * 0.5) + shiftX;
      const my = Math.max(
        68,
        0.25 * y1 + 0.5 * cy + 0.25 * y2 + Math.min(-18, ny * (normalOffset * 0.5)),
      );
      const pillW = Math.max(34, label.length * 6.8 + 12);
      entry.pillRect.setAttribute("width", pillW.toFixed(1));
      entry.pillRect.setAttribute("x", (mx - pillW * 0.5).toFixed(1));
      entry.pillRect.setAttribute("y", (my - 9).toFixed(1));
      entry.pillText.setAttribute("x", mx.toFixed(1));
      entry.pillText.setAttribute("y", my.toFixed(1));

      used += 1;
    }

    while (this.synergyNodes.length > used) {
      this.synergyNodes.pop()?.g.remove();
    }
  }

  private renderOwnerBadges(
    badges: readonly OwnerBadgeOverlay[],
    cameraDistance: number,
    scale: number,
    scaleStr: string,
    w: number,
    h: number,
    mergeCenters: readonly { readonly px: number; readonly py: number }[],
  ): Set<number> {
    const activeIds = new Set<number>();
    const compact = cameraDistance >= COMPACT_BADGE_DISTANCE_M;
    const hideRx = 92 * scale;
    const hideRy = 70 * scale;

    for (const b of badges) {
      if (!isInViewport(b.sx, b.sy, 0.01, 0.06, 0.92)) continue;
      const rawPx = b.sx * w;
      const rawPy = b.sy * h;
      if (mergeCenters.length > 0) {
        let overlaps = false;
        for (const mc of mergeCenters) {
          if (Math.abs(rawPx - mc.px) < hideRx && Math.abs(rawPy - mc.py) < hideRy) {
            overlaps = true;
            break;
          }
        }
        if (overlaps) continue;
      }
      activeIds.add(b.id);

      const lowOcc = b.owner === "player" && b.occupancy_pct < 65 ? 1 : 0;
      const stateKey = `${this.locale}|${b.owner}|${b.rent_tier}|${b.rent_eur_sqm}|${compact ? 1 : 0}|${b.selected ? 1 : 0}|${b.hovered ? 1 : 0}|${b.upgrading ? 1 : 0}|${lowOcc}`;
      let entry = this.ownerNodes.get(b.id);
      if (entry === undefined) {
        const el = document.createElement("button");
        el.type = "button";
        el.className = "owner-badge ui-interactive";
        el.dataset["action"] = "select-building-overlay";
        el.dataset["id"] = String(b.id);
        this.hosts.ownerBadgesEl.appendChild(el);
        entry = { el, stateKey: "", ringFg: null };
        this.ownerNodes.set(b.id, entry);
      }
      if (entry.stateKey !== stateKey) {
        entry.stateKey = stateKey;
        const label = ownerAriaLabel(b, this.locale);
        entry.el.setAttribute("aria-label", label);
        entry.el.title = label;
        entry.el.innerHTML = buildOwnerBadgeInnerHtml(b, compact);
        entry.ringFg = b.upgrading
          ? entry.el.querySelector<SVGCircleElement>(".ring-fg")
          : null;
      } else if (b.upgrading && entry.ringFg !== null) {
        const offset = (UPGRADE_RING_CIRCUMFERENCE * (1 - b.upgrade_pct / 100)).toFixed(2);
        entry.ringFg.setAttribute("stroke-dashoffset", offset);
      }

      const px = (b.sx * w).toFixed(2);
      const py = (b.sy * h).toFixed(2);
      entry.el.style.transform = `translate3d(${px}px, ${py}px, 0) translate(-50%, -100%) scale(${scaleStr})`;
    }

    for (const [id, entry] of this.ownerNodes.entries()) {
      if (!activeIds.has(id)) {
        entry.el.remove();
        this.ownerNodes.delete(id);
      }
    }
    return activeIds;
  }

  private renderBeacon(
    beacon: BeaconOverlay | null,
    selectedBuildingId: number | null,
    visibleOwnerIds: ReadonlySet<number>,
    hoverTagBuildingId: number | null,
    scaleStr: string,
    w: number,
    h: number,
  ): void {
    if (
      beacon === null ||
      !beacon.visible ||
      beacon.building_id === selectedBuildingId ||
      !isInViewport(beacon.sx, beacon.sy, 0.02, 0.09, 0.9)
    ) {
      this.clearBeacon();
      return;
    }

    const hasOwnerBadge = visibleOwnerIds.has(beacon.building_id);
    const hasHoverTag = hoverTagBuildingId === beacon.building_id;
    const stateKey = `${this.locale}|${beacon.kind}|${beacon.building_id}|${hasOwnerBadge ? 1 : 0}|${hasHoverTag ? 1 : 0}`;
    if (this.beaconNode === null) {
      const el = document.createElement("button");
      el.type = "button";
      el.dataset["action"] = "select-building-overlay";
      this.hosts.beaconEl.appendChild(el);
      this.beaconNode = el;
      this.beaconStateKey = "";
    }
    if (this.beaconStateKey !== stateKey) {
      this.beaconStateKey = stateKey;
      this.beaconNode.className = `beacon-pin ui-interactive kind-${beacon.kind}${hasOwnerBadge ? " has-owner-badge" : ""}${hasHoverTag ? " has-hover-tag" : ""}`;
      this.beaconNode.dataset["id"] = String(beacon.building_id);
      const label = beaconAriaLabel(beacon.kind, this.locale);
      this.beaconNode.setAttribute("aria-label", label);
      this.beaconNode.title = label;
      this.beaconNode.innerHTML = buildBeaconInnerHtml(beacon);
    }

    const px = (beacon.sx * w).toFixed(2);
    const py = (beacon.sy * h).toFixed(2);
    this.beaconNode.style.transform = `translate3d(${px}px, ${py}px, 0) translate(-50%, -100%) scale(${scaleStr})`;
  }

  private renderHoverTag(
    tag: HoverTagOverlay | null,
    selectedBuildingId: number | null,
    scaleStr: string,
    w: number,
    h: number,
  ): void {
    if (
      tag === null ||
      !tag.visible ||
      (tag.kind === "player" && tag.building_id === selectedBuildingId) ||
      !isInViewport(tag.sx, tag.sy, 0.01, 0.05, 0.95)
    ) {
      this.clearHoverTag();
      return;
    }

    this.hoverTagVisible = true;
    const stateKey = `${this.locale}|${tag.kind}|${tag.amount_eur}|${tag.building_id}`;
    if (this.hoverTagNode === null) {
      const el = document.createElement("div");
      el.className = "hover-tag";
      this.hosts.hoverTagEl.appendChild(el);
      this.hoverTagNode = el;
      this.hoverTagStateKey = "";
    }
    if (this.hoverTagStateKey !== stateKey) {
      this.hoverTagStateKey = stateKey;
      this.hoverTagNode.innerHTML = buildHoverTagInnerHtml(tag, this.locale);
    }

    const px = (tag.sx * w).toFixed(2);
    const py = (tag.sy * h).toFixed(2);
    this.hoverTagNode.style.transform = `translate3d(${px}px, ${py}px, 0) translate(-50%, -100%) scale(${scaleStr})`;
  }

  private renderMergeHints(
    hints: readonly MergeHintOverlay[],
    scaleStr: string,
    w: number,
    h: number,
  ): void {
    const activeKeys = new Set<string>();
    const actionLabel = this.locale === "de" ? "Block vereinen" : "Merge block";

    for (const hint of hints) {
      if (!isInViewport(hint.sx, hint.sy, 0.03, 0.09, 0.86)) continue;
      const key = `${hint.x},${hint.z},${hint.w},${hint.h}`;
      activeKeys.add(key);

      const stateKey = `${this.locale}|${hint.cost_eur}|${hint.rent_delta_eur}`;
      let entry = this.mergeNodes.get(key);
      if (entry === undefined) {
        const el = document.createElement("button");
        el.type = "button";
        el.className = "merge-hint ui-interactive";
        el.dataset["action"] = "merge-hint";
        el.dataset["tx"] = String(hint.x);
        el.dataset["tz"] = String(hint.z);
        this.hosts.mergeHintsEl.appendChild(el);
        entry = { el, stateKey: "" };
        this.mergeNodes.set(key, entry);
      }
      if (entry.stateKey !== stateKey) {
        entry.stateKey = stateKey;
        const costText = formatCompactEur(hint.cost_eur, this.locale);
        const aria = `${actionLabel} (${costText})`;
        entry.el.setAttribute("aria-label", aria);
        entry.el.title = aria;
        entry.el.innerHTML = `
          <span class="merge-hint-inner">
            <span class="merge-hint-circle">${svgMergeAnim()}</span>
            <span class="merge-hint-cost">${escapeHtml(costText)}</span>
          </span>`;
      }

      const px = (hint.sx * w).toFixed(2);
      const py = (hint.sy * h).toFixed(2);
      entry.el.style.transform = `translate3d(${px}px, ${py}px, 0) translate(-50%, -50%) scale(${scaleStr})`;
    }

    for (const [key, entry] of this.mergeNodes.entries()) {
      if (!activeKeys.has(key)) {
        entry.el.remove();
        this.mergeNodes.delete(key);
      }
    }
  }

  private renderPins(
    pins: readonly WorldPinSnapshot[],
    scaleStr: string,
    w: number,
    h: number,
  ): void {
    const activeKeys = new Set<string>();

    for (const pin of pins) {
      if (!pin.visible || !isInViewport(pin.sx, pin.sy, 0.02, 0.08, 0.88)) continue;
      const key = `${pin.kind}:${pin.building_id}`;
      activeKeys.add(key);

      const label = pin.label.trim().length > 0 ? pin.label.trim() : fallbackPinLabel(pin.kind, this.locale);
      const stateKey = `${this.locale}|${pin.kind}|${label}`;
      let entry = this.pinNodes.get(key);
      if (entry === undefined) {
        const el = document.createElement("button");
        el.type = "button";
        el.className = `world-pin ui-interactive pin-${normalizePinTone(pin.kind)}`;
        el.dataset["action"] = "world-pin";
        el.dataset["id"] = String(pin.building_id);
        this.hosts.pinsEl.appendChild(el);
        entry = { el, stateKey: "" };
        this.pinNodes.set(key, entry);
      }
      entry.el.dataset["wx"] = String(pin.world_x);
      entry.el.dataset["wz"] = String(pin.world_z);
      if (entry.stateKey !== stateKey) {
        entry.stateKey = stateKey;
        entry.el.setAttribute("aria-label", label);
        entry.el.title = label;
        entry.el.innerHTML = `
          <span class="world-pin-inner">
            <span class="world-pin-circle">${crisisPinSvg(pin.kind)}</span>
            <span class="world-pin-tag">${escapeHtml(label)}</span>
          </span>`;
      }

      const px = (pin.sx * w).toFixed(2);
      const py = (pin.sy * h).toFixed(2);
      entry.el.style.transform = `translate3d(${px}px, ${py}px, 0) translate(-50%, -100%) scale(${scaleStr})`;
    }

    for (const [key, entry] of this.pinNodes.entries()) {
      if (!activeKeys.has(key)) {
        entry.el.remove();
        this.pinNodes.delete(key);
      }
    }
  }

  private renderPopups(
    popups: readonly FloatingPopupSnapshot[],
    scale: number,
    scaleStr: string,
    w: number,
    h: number,
    ownerAnchors: readonly { readonly px: number; readonly py: number }[],
  ): void {
    const active = new Set<number>();
    const valid = popups
      .filter(
        (pop) =>
          Number.isFinite(pop.sx) &&
          Number.isFinite(pop.sy) &&
          pop.age_frac >= 0 &&
          pop.age_frac <= 1 &&
          pop.sx >= -0.05 &&
          pop.sx <= 1.05 &&
          pop.sy >= -0.05 &&
          pop.sy <= 1.05,
      )
      .sort((a, b) => a.id - b.id);
    const placed: { readonly px: number; readonly py: number }[] = [];

    for (const pop of valid) {
      active.add(pop.id);
      let node = this.popupNodes.get(pop.id);
      if (node === undefined) {
        node = document.createElement("div");
        const safeKind = pop.kind.toLowerCase().replace(/[^a-z]/g, "");
        const lowerText = pop.text.toLowerCase();
        const toneKind =
          lowerText.includes("vacancy") || lowerText.includes("leerstand")
            ? "vacancy"
            : lowerText.includes("angry") || lowerText.includes("wütend") || lowerText.includes("wuetend")
              ? "unrest"
              : lowerText.includes("miete +") || lowerText.includes("rent +")
                ? "hype"
                : safeKind || "income";
        node.className = `float-popup pop-${toneKind}`;
        const formatted = formatPopupText(pop.text, this.locale);
        node.innerHTML = `<span class="float-popup-inner">${popupIconSvg(pop.kind, pop.text)}<span>${escapeHtml(formatted)}</span></span>`;
        this.hosts.popupsEl.appendChild(node);
        this.popupNodes.set(pop.id, node);
      }
      const pxNum = pop.sx * w;
      let pyNum = pop.sy * h - pop.age_frac * 44;
      for (const ob of ownerAnchors) {
        if (Math.abs(ob.px - pxNum) < 48 * scale && Math.abs(ob.py - pyNum) < 38 * scale) {
          pyNum = Math.min(pyNum - 18 * scale, ob.py - 30 * scale);
          break;
        }
      }
      for (let guard = 0; guard < 8; guard += 1) {
        let hit = false;
        for (const p of placed) {
          if (Math.abs(p.px - pxNum) < 40 && Math.abs(p.py - pyNum) < 24) {
            pyNum -= 24;
            hit = true;
            break;
          }
        }
        if (!hit) break;
      }
      placed.push({ px: pxNum, py: pyNum });
      const opacity = pop.age_frac > 0.65 ? Math.max(0, 1 - (pop.age_frac - 0.65) / 0.35) : 1;
      node.style.transform = `translate3d(${pxNum.toFixed(2)}px, ${pyNum.toFixed(2)}px, 0) translate(-50%, -100%) scale(${scaleStr})`;
      node.style.opacity = opacity.toFixed(2);
    }

    for (const [id, node] of this.popupNodes.entries()) {
      if (!active.has(id)) {
        node.remove();
        this.popupNodes.delete(id);
      }
    }
  }
}

function isElementVisible(el: HTMLElement): boolean {
  if (el.closest(".is-hidden") !== null) return false;
  const style = window.getComputedStyle(el);
  if (style.display === "none" || style.visibility === "hidden" || style.opacity === "0") {
    return false;
  }
  const rect = el.getBoundingClientRect();
  return rect.width > 0 && rect.height > 0;
}

function cleanText(el: HTMLElement): string {
  return (el.textContent ?? "").replace(/\s+/g, " ").trim();
}

export function collectUiSummary(
  hudRoot: HTMLElement,
  topBarEl: HTMLElement,
  dockWrapEl: HTMLElement,
  minimapWrapEl: HTMLElement,
  snap: HudSnapshot | null,
  activeModal: ModalId | null,
  cleanHud: boolean,
): UiSummary {
  const dockButtons = Array.from(dockWrapEl.querySelectorAll<HTMLButtonElement>("button"))
    .filter((b) => isElementVisible(b))
    .map((b) => cleanText(b) || (b.getAttribute("aria-label") ?? "").trim());
  const topButtons = Array.from(topBarEl.querySelectorAll<HTMLButtonElement>("button"))
    .filter((b) => isElementVisible(b))
    .map((b) => cleanText(b) || (b.getAttribute("aria-label") ?? "").trim());
  const unlabeled: string[] = [];
  if (!cleanHud) {
    for (const btn of hudRoot.querySelectorAll<HTMLButtonElement>("button")) {
      if (!isElementVisible(btn)) continue;
      const aria = (btn.getAttribute("aria-label") ?? "").trim();
      if (cleanText(btn).length === 0 && aria.length === 0) {
        unlabeled.push(btn.dataset["action"] ?? btn.className ?? "button");
      }
    }
  }
  const goalEl = topBarEl.querySelector<HTMLElement>(".goal-pill");
  const goalText = goalEl !== null && isElementVisible(goalEl) ? cleanText(goalEl) : "";
  const tickerEl = document.getElementById("news-ticker");
  const tickerVisible = tickerEl !== null && isElementVisible(tickerEl);
  const minimapVisible = isElementVisible(minimapWrapEl);

  return {
    stage: snap?.unlock_stage ?? 1,
    visibleDockButtons: dockButtons,
    visibleTopButtons: topButtons,
    unlabeledButtons: unlabeled,
    goalText,
    modal: activeModal,
    tickerVisible,
    minimapVisible,
    cash: snap?.cash_eur ?? 0,
    monthlyNet: snap?.monthly_net_eur ?? 0,
    playerBuildings: snap?.player_building_count ?? snap?.building_count ?? 0,
    phase: snap?.phase ?? null,
    maxDilemmaWords: computeMaxDilemmaWords(),
  };
}
