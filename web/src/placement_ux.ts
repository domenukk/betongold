// Build-tray drag-and-drop (desktop & mobile), mobile tap-to-preview + drag-to-nudge with
// explicit Confirm / Cancel bar, and touch swipe-down dismissal for sheets and modals.

import { escapeHtml, formatCompactEur, getCopy, lookupReason, toolLabel } from "./i18n.js";
import { buildingIcon, ICONS, toolIcon } from "./icons.js";
import { svgCheck, svgClose, svgCoin, svgLock, svgMergeAnim, svgTrash } from "./icons_v2.js";
import {
  BUILD_CATALOG,
  isBuildTool,
  type HoverPreviewSnapshot,
  type HudSnapshot,
  type Locale,
  type OverlayFramePayload,
  type SimCommand,
  type ToolMode,
} from "./types.js";

const TRAY_DRAG_UP_THRESHOLD_PX = 16;
const TRAY_DRAG_MOUSE_THRESHOLD_PX = 8;
const TOUCH_LIFT_OFFSET_PX = 56;
const GHOST_NUDGE_LIFT_PX = 44;
const GHOST_NUDGE_RADIUS_PX = 54;
const INSPECTOR_SWIPE_CLOSE_PX = 56;
const MODAL_SWIPE_CLOSE_PX = 64;

export interface PlacementUxCallbacks {
  readonly getSnapshot: () => HudSnapshot | null;
  readonly getOverlay: () => OverlayFramePayload | null;
  readonly getLocale: () => Locale;
  readonly isTouchDevice: () => boolean;
  readonly isModalOpen: () => boolean;
  readonly isCurtainActive: () => boolean;
  readonly isBuildTrayOpen: () => boolean;
  readonly closeBuildTray: () => void;
  readonly closeModal: () => void;
  readonly dispatch: (cmd: SimCommand) => boolean;
  readonly previewCanvas: (lx: number, ly: number) => void;
  readonly clearPreview: () => void;
  readonly onUiClick: () => void;
  readonly refreshDock: () => void;
}

export function needsConfirmPreview(tool: ToolMode, isTouch: boolean): boolean {
  if (!isTouch) return false;
  return isBuildTool(tool) || tool === "demolish" || tool === "merge_block";
}

function toolBaseCost(tool: ToolMode): number | null {
  const item = BUILD_CATALOG.find((entry) => entry.tool === tool);
  return item !== undefined ? item.defaultCostEur : null;
}

function toolIconHtml(tool: ToolMode): string {
  const item = BUILD_CATALOG.find((entry) => entry.tool === tool);
  if (item !== undefined) return buildingIcon(item.kind);
  if (tool === "demolish") return svgTrash();
  if (tool === "merge_block") return svgMergeAnim();
  return toolIcon(tool);
}

export function renderDragGhostPillHtml(
  tool: ToolMode,
  hp: HoverPreviewSnapshot | null,
  locale: Locale,
): string {
  const c = getCopy(locale);
  const name = toolLabel(tool, locale);
  const cost = hp !== null && hp.cost_eur > 0 ? hp.cost_eur : toolBaseCost(tool);
  const statusText =
    hp === null
      ? cost !== null
        ? formatCompactEur(cost, locale)
        : ""
      : hp.valid
        ? hp.cost_eur > 0
          ? formatCompactEur(hp.cost_eur, locale)
          : name
        : lookupReason(hp.reason_code, locale) || c.preview.invalid;
  const ico = hp !== null && !hp.valid ? (hp.reason_code === "locked" ? svgLock() : ICONS.warning()) : toolIconHtml(tool);
  return `${ico}<span class="dgp-name">${escapeHtml(name)}</span>${
    statusText.length > 0 && statusText !== name
      ? `<span class="dgp-meta tabular">${escapeHtml(statusText)}</span>`
      : ""
  }`;
}

export function renderPlacementConfirmBarHtml(
  snap: HudSnapshot,
  hasLockedTile: boolean,
  locale: Locale,
): string {
  const de = locale === "de";
  const c = getCopy(locale);
  const tool = snap.active_tool;
  const name = toolLabel(tool, locale);
  const hp = hasLockedTile ? snap.hover_preview : null;
  const baseCost = toolBaseCost(tool);

  let statusHtml: string;
  let valid = false;
  let stateClass = "is-waiting";

  if (hp === null) {
    const costBit =
      baseCost !== null && baseCost > 0
        ? ` · ${formatCompactEur(baseCost, locale)}`
        : "";
    const hint = de
      ? "Tippe auf ein Grundstück (oder ziehe)"
      : "Tap a lot to preview (or drag)";
    statusHtml = `<div class="pcb-title">${escapeHtml(name)}${escapeHtml(costBit)}</div><div class="pcb-sub">${escapeHtml(hint)}</div>`;
  } else if (hp.valid) {
    valid = true;
    stateClass = "is-valid";
    const parts: string[] = [];
    if (hp.cost_eur > 0) parts.push(formatCompactEur(hp.cost_eur, locale));
    if (hp.rent_delta_eur > 0) {
      parts.push(`+${formatCompactEur(hp.rent_delta_eur, locale)}${c.top.perMonth}`);
    }
    const sub =
      parts.length > 0
        ? parts.join(" · ")
        : de
          ? "Bereit zum Platzieren"
          : "Ready to place";
    statusHtml = `<div class="pcb-title">${escapeHtml(name)}</div><div class="pcb-sub is-good tabular">${svgCoin()}<span>${escapeHtml(sub)}</span></div>`;
  } else {
    stateClass = "is-invalid";
    const isBroke =
      hp.reason_code === "insufficient_funds" || hp.reason_code === "not_enough_cash";
    const reason =
      isBroke && hp.cost_eur > 0
        ? de
          ? `Zu wenig Geld (${formatCompactEur(hp.cost_eur, locale)})`
          : `Need ${formatCompactEur(hp.cost_eur, locale)}`
        : lookupReason(hp.reason_code, locale) || c.preview.invalid;
    statusHtml = `<div class="pcb-title">${escapeHtml(name)}</div><div class="pcb-sub is-danger">${ICONS.warning()}<span>${escapeHtml(reason)}</span></div>`;
  }

  const confirmLabel =
    tool === "demolish"
      ? de
        ? "Abriss"
        : "Clear"
      : tool === "merge_block"
        ? de
          ? "Vereinen"
          : "Merge"
        : de
          ? "Bauen"
          : "Build";

  const showConfirmBtn = hp !== null;
  return `
    <div class="pcb-card ${stateClass}">
      <div class="pcb-lead">
        <span class="pcb-ico">${toolIconHtml(tool)}</span>
        <div class="pcb-text">${statusHtml}</div>
      </div>
      <div class="pcb-actions">
        <button type="button" class="pcb-btn pcb-cancel" data-action="cancel-placement" aria-label="${escapeHtml(c.cancel)}" title="${escapeHtml(c.cancel)}">
          ${svgClose()}
          ${showConfirmBtn ? "" : `<span>${escapeHtml(c.cancel)}</span>`}
        </button>
        ${
          showConfirmBtn
            ? `<button type="button" class="pcb-btn pcb-confirm" data-action="confirm-placement" ${valid ? "" : "disabled"} aria-label="${escapeHtml(confirmLabel)}">
                ${svgCheck()}
                <span>${escapeHtml(confirmLabel)}</span>
              </button>`
            : ""
        }
      </div>
    </div>`;
}

interface TrayDragState {
  readonly pointerId: number;
  readonly pointerType: string;
  readonly tool: ToolMode;
  readonly startX: number;
  readonly startY: number;
  active: boolean;
  cancelled: boolean;
  lastClientX: number;
  lastClientY: number;
}

export class PlacementUxController {
  private readonly cb: PlacementUxCallbacks;
  private readonly canvasEl: HTMLCanvasElement;
  private readonly buildTrayEl: HTMLElement;
  private readonly confirmBarEl: HTMLElement;
  private readonly dragPillEl: HTMLElement;

  private trayDrag: TrayDragState | null = null;
  private nudgePointerId: number | null = null;
  private suppressNextTrayClick = false;
  private suppressClickTimer: number | null = null;
  private hasLockedTile = false;
  private lastConfirmKey = "";
  private lastPillKey = "";

  public constructor(
    canvasEl: HTMLCanvasElement,
    buildTrayEl: HTMLElement,
    confirmBarEl: HTMLElement,
    dragPillEl: HTMLElement,
    cb: PlacementUxCallbacks,
  ) {
    this.canvasEl = canvasEl;
    this.buildTrayEl = buildTrayEl;
    this.confirmBarEl = confirmBarEl;
    this.dragPillEl = dragPillEl;
    this.cb = cb;
    this.bindEvents();
  }

  public isDraggingOrNudging(): boolean {
    return (this.trayDrag !== null && this.trayDrag.active) || this.nudgePointerId !== null;
  }

  public isLockedPreviewActive(): boolean {
    return this.hasLockedTile;
  }

  public clearLockedPreview(): void {
    if (!this.hasLockedTile) return;
    this.hasLockedTile = false;
    this.cb.clearPreview();
    this.syncConfirmBar(this.cb.getSnapshot());
  }

  public shouldInterceptTap(snap: HudSnapshot | null): boolean {
    if (snap === null || !this.cb.isTouchDevice()) return false;
    return needsConfirmPreview(snap.active_tool, true);
  }

  public handleCanvasPreviewTap(nx: number, ny: number): void {
    this.hasLockedTile = true;
    this.cb.previewCanvas(nx, ny);
    this.syncConfirmBar(this.cb.getSnapshot());
  }

  public confirmPlacement(): void {
    const snap = this.cb.getSnapshot();
    const hp = snap?.hover_preview;
    if (snap === null || !this.hasLockedTile || hp === null || hp === undefined || !hp.valid) {
      return;
    }
    this.cb.onUiClick();
    this.cb.dispatch({ cmd: "tile_action", x: hp.x, z: hp.z });
    this.hasLockedTile = false;
    this.cb.clearPreview();
    this.syncConfirmBar(this.cb.getSnapshot());
  }

  public cancelPlacement(): void {
    this.cb.onUiClick();
    this.hasLockedTile = false;
    this.cb.clearPreview();
    this.cb.dispatch({ cmd: "set_tool", tool: "inspect" });
    this.cb.refreshDock();
    this.syncConfirmBar(this.cb.getSnapshot());
  }

  public tryStartGhostNudge(
    ev: PointerEvent,
    snap: HudSnapshot | null,
    overlay: OverlayFramePayload | null,
  ): boolean {
    if (
      ev.pointerType !== "touch" ||
      !this.hasLockedTile ||
      snap === null ||
      overlay === null ||
      !needsConfirmPreview(snap.active_tool, true)
    ) {
      return false;
    }
    const pos = overlay.preview_screen_pos;
    if (pos === null || pos === undefined) return false;
    const rect = this.canvasEl.getBoundingClientRect();
    const gx = rect.left + pos[0] * rect.width;
    const gy = rect.top + pos[1] * rect.height;
    if (Math.hypot(ev.clientX - gx, ev.clientY - gy) <= GHOST_NUDGE_RADIUS_PX) {
      this.nudgePointerId = ev.pointerId;
      return true;
    }
    return false;
  }

  private clearSuppressClickTimer(): void {
    if (this.suppressClickTimer !== null) {
      window.clearTimeout(this.suppressClickTimer);
      this.suppressClickTimer = null;
    }
  }

  private scheduleClearSuppressClick(): void {
    this.clearSuppressClickTimer();
    this.suppressClickTimer = window.setTimeout(() => {
      this.suppressNextTrayClick = false;
      this.suppressClickTimer = null;
    }, 0);
  }

  private toNormalized(clientX: number, clientY: number): readonly [number, number] | null {
    const rect = this.canvasEl.getBoundingClientRect();
    if (rect.width <= 1 || rect.height <= 1) return null;
    const nx = (clientX - rect.left) / rect.width;
    const ny = (clientY - rect.top) / rect.height;
    if (nx < 0 || ny < 0 || nx > 1 || ny > 1) return null;
    return [nx, ny];
  }

  public handleGhostNudgeMove(ev: PointerEvent): boolean {
    if (this.nudgePointerId === null || ev.pointerId !== this.nudgePointerId) return false;
    const rect = this.canvasEl.getBoundingClientRect();
    if (rect.width <= 1 || rect.height <= 1) return false;
    const targetY = Math.max(92, ev.clientY - GHOST_NUDGE_LIFT_PX);
    const nx = Math.max(0, Math.min(1, (ev.clientX - rect.left) / rect.width));
    const ny = Math.max(0, Math.min(1, (targetY - rect.top) / rect.height));
    this.cb.previewCanvas(nx, ny);
    return true;
  }

  public handleGhostNudgeEnd(ev: PointerEvent): boolean {
    if (this.nudgePointerId === null || ev.pointerId !== this.nudgePointerId) return false;
    this.nudgePointerId = null;
    this.syncConfirmBar(this.cb.getSnapshot());
    return true;
  }

  public syncConfirmBar(snap: HudSnapshot | null): void {
    const visible =
      snap !== null &&
      !this.cb.isCurtainActive() &&
      !this.cb.isModalOpen() &&
      (snap.phase === "playing" || snap.phase === "endless") &&
      needsConfirmPreview(snap.active_tool, this.cb.isTouchDevice()) &&
      !(this.trayDrag !== null && this.trayDrag.active);

    if (snap !== null && snap.active_tool === "inspect" && this.hasLockedTile) {
      this.hasLockedTile = false;
    }

    this.confirmBarEl.classList.toggle("is-hidden", !visible);
    if (!visible || snap === null) {
      if (this.lastConfirmKey !== "") {
        this.lastConfirmKey = "";
        this.confirmBarEl.innerHTML = "";
      }
      return;
    }

    const hp = this.hasLockedTile ? snap.hover_preview : null;
    const key = [
      this.cb.getLocale(),
      snap.active_tool,
      this.hasLockedTile ? 1 : 0,
      hp?.x ?? -1,
      hp?.z ?? -1,
      hp?.valid ? 1 : 0,
      hp?.cost_eur ?? 0,
      hp?.rent_delta_eur ?? 0,
      hp?.reason_code ?? "",
    ].join("|");
    if (key === this.lastConfirmKey) return;
    this.lastConfirmKey = key;
    this.confirmBarEl.innerHTML = renderPlacementConfirmBarHtml(
      snap,
      this.hasLockedTile,
      this.cb.getLocale(),
    );
  }

  public syncDragGhostPill(): void {
    const drag = this.trayDrag;
    if (drag === null || !drag.active) {
      this.dragPillEl.classList.add("is-hidden");
      return;
    }
    const snap = this.cb.getSnapshot();
    const hp = snap?.hover_preview ?? null;
    const isTouch = drag.pointerType === "touch";
    const targetY = isTouch ? Math.max(92, drag.lastClientY - TOUCH_LIFT_OFFSET_PX) : drag.lastClientY;
    const px = Math.max(8, Math.min(window.innerWidth - 196, drag.lastClientX - 72));
    const py = Math.max(92, Math.min(window.innerHeight - 60, targetY - 46));
    this.dragPillEl.style.transform = `translate3d(${Math.round(px)}px, ${Math.round(py)}px, 0)`;
    this.dragPillEl.classList.remove("is-hidden");
    this.dragPillEl.classList.toggle("is-valid", hp !== null && hp.valid);
    this.dragPillEl.classList.toggle("is-invalid", hp !== null && !hp.valid);

    const key = `${this.cb.getLocale()}|${drag.tool}|${hp?.valid ? 1 : 0}|${hp?.cost_eur ?? 0}|${hp?.reason_code ?? ""}`;
    if (key !== this.lastPillKey) {
      this.lastPillKey = key;
      this.dragPillEl.innerHTML = renderDragGhostPillHtml(drag.tool, hp, this.cb.getLocale());
    }
  }

  private bindEvents(): void {
    this.buildTrayEl.addEventListener("pointerdown", (ev: PointerEvent) => {
      if (ev.pointerType !== "touch" && ev.button !== 0) return;
      if (this.cb.isModalOpen() || this.cb.isCurtainActive()) return;
      this.clearSuppressClickTimer();
      this.suppressNextTrayClick = false;
      const target = ev.target;
      if (!(target instanceof Element)) return;
      const tile = target.closest<HTMLElement>(".build-tile[data-tool]");
      if (tile === null) return;
      const tool = tile.dataset["tool"] as ToolMode | undefined;
      if (tool === undefined || !isBuildTool(tool)) return;
      this.trayDrag = {
        pointerId: ev.pointerId,
        pointerType: ev.pointerType,
        tool,
        startX: ev.clientX,
        startY: ev.clientY,
        active: false,
        cancelled: false,
        lastClientX: ev.clientX,
        lastClientY: ev.clientY,
      };
    });

    this.buildTrayEl.addEventListener(
      "click",
      (ev: MouseEvent) => {
        if (!this.suppressNextTrayClick) return;
        this.clearSuppressClickTimer();
        this.suppressNextTrayClick = false;
        ev.preventDefault();
        ev.stopPropagation();
      },
      true,
    );

    window.addEventListener(
      "touchmove",
      (ev: TouchEvent) => {
        if ((this.trayDrag !== null && this.trayDrag.active) || this.nudgePointerId !== null) {
          ev.preventDefault();
        }
      },
      { passive: false },
    );

    window.addEventListener(
      "pointermove",
      (ev: PointerEvent) => {
        const drag = this.trayDrag;
        if (drag === null || ev.pointerId !== drag.pointerId || drag.cancelled) return;
        drag.lastClientX = ev.clientX;
        drag.lastClientY = ev.clientY;
        const dx = ev.clientX - drag.startX;
        const dy = ev.clientY - drag.startY;
        if (!drag.active) {
          if (drag.pointerType === "touch") {
            if (Math.abs(dx) > 12 && Math.abs(dx) > Math.abs(dy) && dy > -TRAY_DRAG_UP_THRESHOLD_PX) {
              drag.cancelled = true;
              return;
            }
            if (!(dy < -TRAY_DRAG_UP_THRESHOLD_PX && Math.abs(dy) >= Math.abs(dx) * 0.85)) {
              return;
            }
          } else if (Math.hypot(dx, dy) < TRAY_DRAG_MOUSE_THRESHOLD_PX) {
            return;
          }
          drag.active = true;
          this.suppressNextTrayClick = true;
          this.cb.closeBuildTray();
          this.cb.dispatch({ cmd: "clear_selection" });
          this.cb.dispatch({ cmd: "set_tool", tool: drag.tool });
          this.cb.refreshDock();
          this.syncConfirmBar(this.cb.getSnapshot());
        }
        const targetY =
          drag.pointerType === "touch"
            ? Math.max(92, ev.clientY - TOUCH_LIFT_OFFSET_PX)
            : ev.clientY;
        const norm = this.toNormalized(ev.clientX, targetY);
        if (norm !== null) {
          this.cb.previewCanvas(norm[0], norm[1]);
        }
        this.syncDragGhostPill();
      },
      { passive: true },
    );

    const finishDrag = (ev: PointerEvent, cancelled: boolean): void => {
      const drag = this.trayDrag;
      if (drag === null || ev.pointerId !== drag.pointerId) return;
      this.trayDrag = null;
      this.dragPillEl.classList.add("is-hidden");
      this.lastPillKey = "";
      if (!drag.active) return;

      // Clear on next macrotask because #build-tray is already hidden before pointerup, so no
      // click may fire on #build-tray to reset the capture-phase guard.
      this.scheduleClearSuppressClick();

      const targetY =
        drag.pointerType === "touch"
          ? Math.max(92, ev.clientY - TOUCH_LIFT_OFFSET_PX)
          : ev.clientY;
      const norm = cancelled ? null : this.toNormalized(ev.clientX, targetY);

      if (norm === null) {
        this.hasLockedTile = false;
        this.cb.clearPreview();
        this.syncConfirmBar(this.cb.getSnapshot());
        return;
      }

      if (drag.pointerType === "touch") {
        this.hasLockedTile = true;
        this.cb.previewCanvas(norm[0], norm[1]);
        this.syncConfirmBar(this.cb.getSnapshot());
      } else {
        const hp = this.cb.getSnapshot()?.hover_preview;
        if (hp !== null && hp !== undefined && hp.valid) {
          this.cb.dispatch({ cmd: "tile_action", x: hp.x, z: hp.z });
        }
        this.hasLockedTile = false;
        this.cb.clearPreview();
        this.syncConfirmBar(this.cb.getSnapshot());
      }
    };

    window.addEventListener("pointerup", (ev: PointerEvent) => finishDrag(ev, false));
    window.addEventListener("pointercancel", (ev: PointerEvent) => finishDrag(ev, true));
  }
}

export interface TouchDismissTargets {
  readonly inspectorEl: HTMLElement;
  readonly modalHostEl: HTMLElement;
  readonly onCloseInspector: () => void;
  readonly onCloseModal: () => void;
}

/** Wires swipe-down touch gestures on mobile bottom Inspector sheets and open modals. */
export function bindTouchDismissGestures(t: TouchDismissTargets): void {
  let inspStartY: number | null = null;
  let inspStartX = 0;

  t.inspectorEl.addEventListener(
    "touchstart",
    (ev: TouchEvent) => {
      if (ev.touches.length !== 1) return;
      const card = t.inspectorEl.querySelector<HTMLElement>(".insp-card");
      if (card !== null && card.scrollTop > 2) return;
      const pt = ev.touches[0];
      if (pt === undefined) return;
      inspStartY = pt.clientY;
      inspStartX = pt.clientX;
    },
    { passive: true },
  );

  t.inspectorEl.addEventListener(
    "touchend",
    (ev: TouchEvent) => {
      if (inspStartY === null) return;
      const pt = ev.changedTouches[0];
      const dy = pt !== undefined ? pt.clientY - inspStartY : 0;
      const dx = pt !== undefined ? pt.clientX - inspStartX : 0;
      inspStartY = null;
      if (dy > INSPECTOR_SWIPE_CLOSE_PX && dy > Math.abs(dx) * 1.4) {
        t.onCloseInspector();
      }
    },
    { passive: true },
  );

  let modalStartY: number | null = null;
  let modalStartX = 0;

  t.modalHostEl.addEventListener(
    "touchstart",
    (ev: TouchEvent) => {
      if (ev.touches.length !== 1) return;
      const target = ev.target;
      if (!(target instanceof Element)) return;
      const sheet = target.closest<HTMLElement>(".modal-sheet");
      if (sheet === null) return;
      const inHeader = target.closest(".modal-header, .trophy-header") !== null;
      const body = sheet.querySelector<HTMLElement>(".modal-body, .trophy-grid");
      if (!inHeader && body !== null && body.scrollTop > 2) return;
      const pt = ev.touches[0];
      if (pt === undefined) return;
      modalStartY = pt.clientY;
      modalStartX = pt.clientX;
    },
    { passive: true },
  );

  t.modalHostEl.addEventListener(
    "touchend",
    (ev: TouchEvent) => {
      if (modalStartY === null) return;
      const pt = ev.changedTouches[0];
      const dy = pt !== undefined ? pt.clientY - modalStartY : 0;
      const dx = pt !== undefined ? pt.clientX - modalStartX : 0;
      modalStartY = null;
      if (dy > MODAL_SWIPE_CLOSE_PX && dy > Math.abs(dx) * 1.5) {
        t.onCloseModal();
      }
    },
    { passive: true },
  );
}
