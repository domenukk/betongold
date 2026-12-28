import { getKiezName, getIdentityLabel } from "./i18n_v2.js";
import {
  GRID_SIZE,
  kiezForTile,
  TILE_SIZE_M,
  type HeatmapMode,
  type HudSnapshot,
  type KiezId,
  type Locale,
} from "./types.js";

const MINIMAP_PX = 148;
const TILE_PX = MINIMAP_PX / GRID_SIZE;

// Cohesive architectural palette indexed by CONTRACTS_V5 minimap_codes (0..=15)
const TILE_COLORS: readonly string[] = [
  "#ebe3d5", // 0 empty land (warm paper)
  "#6e9491", // 1 Spree water (muted slate-sage)
  "#9c8e7c", // 2 bridge (warm stone)
  "#8da385", // 3 park (muted sage)
  "#5a5853", // 4 road (warm charcoal asphalt)
  "#8a3a30", // 5 Rotes Rathaus
  "#eab91c", // 6 player residential (vivid U-Bahn gold)
  "#c99a0b", // 7 player luxury/superblock (deep gold)
  "#d9a41a", // 8 player hype (Späti/Matcha/Club)
  "#7b8a82", // 9 player utility/police
  "#c23b2b", // 10 rival ImmoRex AG (crimson)
  "#c23b2b", // 11 squatted (alert crimson)
  "#d46a2a", // 12 pipe burst / hazard
  "#f4c430", // 13 Kaltmiete-Spitze mega-tower
  "#c7beb0", // 14 neutral neighbor building (soft warm gray-tan)
  "#2457a6", // 15 Berlin U-Bahn station (cobalt blue)
  "#b4c494", // 16 protected landmark reserve (Tempelhofer Feld / Tiergarten / Gleisdreieck)
];

function heatColor(mode: HeatmapMode, value0to100: number): string {
  const t = Math.max(0, Math.min(1, value0to100 / 100));
  if (t <= 0.02) return "rgba(0,0,0,0)";
  const alpha = (0.2 + t * 0.62).toFixed(2);
  if (mode === "rent") return `rgba(234, 185, 28, ${alpha})`;
  if (mode === "hype") return `rgba(201, 154, 11, ${alpha})`;
  if (mode === "unrest") return `rgba(194, 59, 43, ${alpha})`;
  return `rgba(77, 124, 93, ${alpha})`;
}

export class MinimapController {
  private readonly canvas: HTMLCanvasElement;
  private readonly ctx: CanvasRenderingContext2D | null;
  private readonly labelEl: HTMLElement;
  private readonly onFocusWorld: (worldX: number, worldZ: number) => void;

  private lastSnap: HudSnapshot | null = null;
  private locale: Locale = "en";
  private hoveredKiez: KiezId | null = null;
  private dragging = false;
  private lastDrawKey = "";

  public constructor(
    canvas: HTMLCanvasElement,
    labelEl: HTMLElement,
    onFocusWorld: (worldX: number, worldZ: number) => void,
  ) {
    this.canvas = canvas;
    this.labelEl = labelEl;
    this.onFocusWorld = onFocusWorld;

    const dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.round(MINIMAP_PX * dpr);
    canvas.height = Math.round(MINIMAP_PX * dpr);
    canvas.style.width = `${MINIMAP_PX}px`;
    canvas.style.height = `${MINIMAP_PX}px`;

    this.ctx = canvas.getContext("2d");
    if (this.ctx !== null) {
      this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    this.bindEvents();
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
    this.updateHoverLabel();
  }

  public update(snap: HudSnapshot): void {
    this.lastSnap = snap;
    const codes = snap.minimap_codes;
    if (codes.length !== GRID_SIZE * GRID_SIZE) {
      return;
    }
    const tx = Math.round(snap.camera_target_x * 2);
    const tz = Math.round(snap.camera_target_z * 2);
    const yaw = Math.round(snap.camera_yaw_rad * 20);
    const pulse = snap.squatted_count > 0 || snap.pipe_burst_count > 0 || snap.active_protest_count > 0
      ? Math.floor(performance.now() / 450) % 2
      : 0;
    const key = `${snap.revision}|${snap.heatmap}|${tx},${tz},${yaw}|${pulse}`;
    if (key === this.lastDrawKey) {
      return;
    }
    this.lastDrawKey = key;
    this.draw(snap, pulse === 1);
    if (this.hoveredKiez !== null) {
      this.updateHoverLabel();
    }
  }

  private draw(snap: HudSnapshot, pulseHigh: boolean): void {
    const ctx = this.ctx;
    if (ctx === null) return;

    ctx.fillStyle = "#dfd5c3";
    ctx.fillRect(0, 0, MINIMAP_PX, MINIMAP_PX);

    const codes = snap.minimap_codes;
    const heat = snap.minimap_heat;
    const showHeat = snap.heatmap !== "none" && heat.length === GRID_SIZE * GRID_SIZE;

    for (let z = 0; z < GRID_SIZE; z += 1) {
      for (let x = 0; x < GRID_SIZE; x += 1) {
        const idx = z * GRID_SIZE + x;
        const code = codes[idx] ?? 0;
        const px = x * TILE_PX;
        const py = z * TILE_PX;
        ctx.fillStyle = TILE_COLORS[code] ?? "#ebe3d5";
        ctx.fillRect(px, py, TILE_PX + 0.35, TILE_PX + 0.35);

        if (showHeat && code !== 1) {
          ctx.fillStyle = heatColor(snap.heatmap, heat[idx] ?? 0);
          ctx.fillRect(px, py, TILE_PX + 0.35, TILE_PX + 0.35);
        }

        // Subtle pulsing crisp ring on squatted / hazard tiles
        if (code === 11 || code === 12) {
          ctx.strokeStyle = pulseHigh ? "#f4efe6" : "#1d1f21";
          ctx.lineWidth = 1.4;
          ctx.strokeRect(px + 1, py + 1, TILE_PX - 2, TILE_PX - 2);
        }
      }
    }

    // Subtle Kiez district border lines (Berlin U-Bahn schematic feel)
    ctx.strokeStyle = "rgba(29, 31, 33, 0.24)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(5 * TILE_PX, 0);
    ctx.lineTo(5 * TILE_PX, MINIMAP_PX);
    ctx.moveTo(10 * TILE_PX, 0);
    ctx.lineTo(10 * TILE_PX, 11 * TILE_PX);
    ctx.moveTo(11 * TILE_PX, 9 * TILE_PX);
    ctx.lineTo(11 * TILE_PX, MINIMAP_PX);
    ctx.stroke();

    // Active disaster / Rathaus protest pip
    if (snap.active_disaster !== null) {
      const dx = (snap.active_disaster.target_x + 0.5) * TILE_PX;
      const dy = (snap.active_disaster.target_z + 0.5) * TILE_PX;
      ctx.beginPath();
      ctx.arc(dx, dy, pulseHigh ? 5.2 : 3.6, 0, Math.PI * 2);
      ctx.strokeStyle = "#eab91c";
      ctx.lineWidth = 2;
      ctx.stroke();
    }

    // Camera target reticle + view direction indicator
    const worldSize = GRID_SIZE * TILE_SIZE_M;
    const cx = Math.max(4, Math.min(MINIMAP_PX - 4, (snap.camera_target_x / worldSize) * MINIMAP_PX));
    const cy = Math.max(4, Math.min(MINIMAP_PX - 4, (snap.camera_target_z / worldSize) * MINIMAP_PX));

    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate(snap.camera_yaw_rad);
    ctx.fillStyle = "rgba(234, 185, 28, 0.24)";
    ctx.beginPath();
    ctx.moveTo(0, 0);
    ctx.lineTo(-10, -14);
    ctx.lineTo(10, -14);
    ctx.closePath();
    ctx.fill();
    ctx.restore();

    ctx.strokeStyle = "#1d1f21";
    ctx.lineWidth = 2.6;
    ctx.strokeRect(cx - 5, cy - 5, 10, 10);
    ctx.strokeStyle = "#f4efe6";
    ctx.lineWidth = 1.2;
    ctx.strokeRect(cx - 5, cy - 5, 10, 10);
  }

  private tileFromEvent(ev: PointerEvent): { readonly x: number; readonly z: number } | null {
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    const nx = (ev.clientX - rect.left) / rect.width;
    const nz = (ev.clientY - rect.top) / rect.height;
    if (nx < 0 || nx > 1 || nz < 0 || nz > 1) return null;
    const x = Math.max(0, Math.min(GRID_SIZE - 1, Math.floor(nx * GRID_SIZE)));
    const z = Math.max(0, Math.min(GRID_SIZE - 1, Math.floor(nz * GRID_SIZE)));
    return { x, z };
  }

  private jumpToEvent(ev: PointerEvent): void {
    const tile = this.tileFromEvent(ev);
    if (tile === null) return;
    this.onFocusWorld((tile.x + 0.5) * TILE_SIZE_M, (tile.z + 0.5) * TILE_SIZE_M);
  }

  private updateHoverLabel(): void {
    if (this.hoveredKiez === null || this.lastSnap === null) {
      this.labelEl.classList.add("is-hidden");
      return;
    }
    const name = getKiezName(this.hoveredKiez, this.locale);
    const kiez = this.lastSnap.kieze.find((k) => k.id === this.hoveredKiez);
    const identity = kiez !== undefined ? getIdentityLabel(kiez.identity, this.locale) : "";
    this.labelEl.textContent = identity.length > 0 ? `${name} · ${identity}` : name;
    this.labelEl.classList.remove("is-hidden");
  }

  private bindEvents(): void {
    this.canvas.addEventListener("pointerdown", (ev: PointerEvent) => {
      if (ev.button !== 0) return;
      ev.stopPropagation();
      this.dragging = true;
      this.jumpToEvent(ev);
    });

    this.canvas.addEventListener("pointermove", (ev: PointerEvent) => {
      const tile = this.tileFromEvent(ev);
      this.hoveredKiez = tile !== null ? kiezForTile(tile.x, tile.z) : null;
      this.updateHoverLabel();
      if (this.dragging) {
        this.jumpToEvent(ev);
      }
    });

    window.addEventListener("pointerup", () => {
      this.dragging = false;
    });

    this.canvas.addEventListener("pointerleave", () => {
      this.hoveredKiez = null;
      this.dragging = false;
      this.labelEl.classList.add("is-hidden");
    });
  }
}
