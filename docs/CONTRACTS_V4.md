# BETONGOLD — Contracts v4 (Wave 10: Exact 3D Roof Picking, Architectural-Model Contrast & SVG-First UX)

Additive extensions to `OverlayFramePayload` (already pushed synchronously every frame from Bevy's `Last` schedule via `window.__BG_SYNC_OVERLAYS__` and `bg_poll_overlays_json()`). Zero breaking changes to `bg_kernel`, `bg_forge`, `bg_audio`, or existing WASM exports.

## 1. Exact 3D Ray-AABB Picking (`bg_render::picking`)

- When `sim.active_tool` is `Inspect`, `MergeBlock`, or `Demolish`:
  - Intersect `camera.viewport_to_world(global_tf, cursor)` against the **exact world-space 3D AABB** of every non-road `Building` (computed from `ForgeMeshCatalog` `aabb_min`/`aabb_max` + `building_facing_yaw`, `y` from `0.0` to `max_y`, plus `0.08 m` horizontal forgiveness padding).
  - Select the closest hit with `t_enter >= 0.0` (branch-safe slab method). Return `PickHit { tile: TileCoord::new(bldg.x, bldg.z), building_id: Some(bldg.id), is_building_hit: true }`.
  - Only if the ray misses every building AABB, fall back to intersecting `y = GROUND_Y_M`.
- When `sim.active_tool` is a placement tool (`Build*`): intersect `y = GROUND_Y_M` directly so the player can place on empty lots behind tall buildings.
- Track `RenderViewState::hovered_building_id: Option<u32>` and `RenderViewState::hovering_interactive: bool`.
- On `short_left_click` (`<= 6 px` drag): if `Inspect` and `building_id` is `Some(bid)`, dispatch `SelectBuilding { id: bid.0 }` (never re-lookup from ground tile!). For `MergeBlock`/`Demolish`, dispatch `TileAction { x: tile.x, z: tile.z }` using the hit building's origin tile.

## 2. Additive `OverlayFramePayload` Fields (all `#[serde(default)]` / optional on TS side)

All screen coordinates `(sx, sy)` are normalized `[0.0, 1.0]` projected in `PostUpdate` strictly `.after(TransformSystems::Propagate).after(CameraUpdateSystems)` using the exact rendered frame camera. Every coordinate is checked finite; hidden items omitted or `visible: false`. All new arrays are empty (`[]` / `null`) when `clean_hud == true` or `phase == Title` (except during `Playing`/`Endless`).

```ts
export interface BeaconOverlay {
  readonly sx: number;
  readonly sy: number;
  readonly visible: boolean;
  readonly building_id: number;
  readonly kind: "your_house" | "buy_neighbor" | "merge_target";
}

export interface OwnerBadgeOverlay {
  readonly id: number;
  readonly sx: number;
  readonly sy: number;
  readonly owner: "player" | "rival";
  readonly rent_tier: "fair" | "greedy" | "shark" | "ultra";
  readonly rent_eur_sqm: number; // rounded integer €/m²
  readonly selected: boolean;
  readonly hovered: boolean;
  readonly upgrading: boolean;
  readonly upgrade_pct: number; // 0..100
}

export interface HoverTagOverlay {
  readonly sx: number;
  readonly sy: number;
  readonly visible: boolean;
  readonly kind: "buy" | "buy_locked" | "player" | "rival" | "merge" | "demolish";
  readonly amount_eur: number;
  readonly building_id: number;
}

export interface MergeHintOverlay {
  readonly x: number;
  readonly z: number;
  readonly w: number;
  readonly h: number;
  readonly sx: number;
  readonly sy: number;
  readonly cost_eur: number;
  readonly rent_delta_eur: number;
}
```

Added to `OverlayFramePayload`:
- `hovering_interactive: bool` (drives `cursor: pointer` on `#betongold-canvas`)
- `beacon_pin: Option<BeaconOverlay>` (projected from `roof_y + 0.55 m` of `sim.beacon_building_id`)
- `owner_badges: Vec<OwnerBadgeOverlay>` (projected from `roof_y + 0.40 m` of each `Player` & `Rival` non-road building when `!clean_hud`)
- `hover_tag: Option<HoverTagOverlay>` (projected from `roof_y + 1.05 m` of currently hovered interactive building when `!clean_hud`)
- `merge_hints: Vec<MergeHintOverlay>` (up to 6 valid non-overlapping mergeable `2×1`/`2×2` player clusters when `active_tool == MergeBlock` and `!clean_hud`)
