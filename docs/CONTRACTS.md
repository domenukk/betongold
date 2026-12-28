# BETONGOLD — Inter-Crate & Web Bridge Contracts (SSoT)

All workers implement against these exact types, coordinates, and JSON shapes so `bg_kernel`, `bg_forge`, `bg_audio`, `bg_render`, `bg_app`, and `web/` integrate cleanly on the first merge.

## 1. World Coordinate & Scale Contract

- Playable grid: `GRID_SIZE = 16` (`x` in `0..16`, `z` in `0..16`).
- Tile world size: `TILE_SIZE_M = 4.0` meters (`0.0..64.0` m playable footprint; center at `(32.0, 0.0, 32.0)`).
- Ground elevation: `GROUND_Y_M = 0.0` m. Sidewalk curb: `+0.14` m. Water surface: `WATER_Y_M = -0.85` m. Riverbed: `-2.6` m.
- Embankment wall drops from `0.0` to `-2.6` m with stone coping at `+0.25` m.
- Tile center helper: `world_x = (tx as f32 + footprint_w as f32 * 0.5) * TILE_SIZE_M`, `world_z = (tz as f32 + footprint_h as f32 * 0.5) * TILE_SIZE_M`.
- Spree river crosses the map organically along a gentle S-curve roughly `z = 11..12` (west) curving to `z = 9..10` (east), 2 tiles wide (`TerrainKind::Water`), spanned by **2 stone/brick bridges** (`x = 5` twin-tower hero *Spree-Brücke*, `x = 12` tram bridge) connecting the main north *Kreuz-Kiez* (`z = 0..10`) and south *Ufer-Viertel* (`z = 12..15`).
- Coordinate system: `+Y` up, `-Z` forward, `1 unit = 1 m`. Every procedural `.glb` or `Mesh` rests flush on `y = 0.0` (origin at bottom center of footprint).
- Simulation rate: `SIM_HZ = 60`, `SIM_DT = 1.0 / 60.0`. One in-game **month** = `240` ticks (`4.0 s` at `1×` speed, `2.0 s` at `2×`, `1.33 s` at `3×`). One **quarter** = `3` months.

## 2. Canonical Enums (Serialized as `snake_case` via `#[serde(rename_all = "snake_case")]`)

### `Archetype`
`rent_shark` | `subsidy_baron` | `hipster_flipper` | `honest_coop`

### `TerrainKind`
`land` | `water` | `bridge` | `park` | `landmark`

### `BuildingKind`
- `road` (1×1 Berlin asphalt street + tram wire/lamps)
- `altbau` (1×1 Gründerzeit tenement, variants `0..3`, plaster palette)
- `plattenbau` (1×1 prefabricated slab block, higher units, lower base hype)
- `superblock_2x1` (2×1 merged *Luxus-Quartier*)
- `superblock_2x2` (2×2 merged grand courtyard *Luxus-Quartier*)
- `spaeti` (1×1 corner kiosk — `+hype`, `+creatives`, `-unrest` nearby)
- `matcha_bistro` (1×1 hipster café — `++hype`, unlocks Month 4)
- `klangwerk_club` (1×1 industrial techno club — `+++hype`, `+noise unrest`, unlocks Month 7)
- `heizwerk` (1×1 brick power/heat & water plant — serves utility radius `6` tiles)
- `polizeiwache` (1×1 precinct — enables faster protest dispersal, raises scandal slightly, unlocks Month 4)
- `mega_tower` (2×2 golden *Kaltmiete-Spitze* — win condition landmark, unlocks Month 10 or `€350k` net worth)
- `rathaus` (2×2 pre-placed non-demolishable red-brick *Rotes Rathaus* civic landmark)

### `RentTier`
`fair` (`1.0×` base, calm) | `greedy` (`1.65×` base, moderate unrest) | `shark` (`2.45×` base, heavy unrest)

### `BuildingCondition`
`normal` | `upgrading` | `squatted` | `pipe_burst` | `lizard_frozen`

### `ToolMode`
`inspect` | `build_road` | `build_altbau` | `build_plattenbau` | `build_spaeti` | `build_matcha_bistro` | `build_klangwerk_club` | `build_heizwerk` | `build_polizeiwache` | `build_mega_tower` | `merge_block` | `demolish`

### `LightingMood`
`midday` | `golden` | `night` | `rain`

### `CameraMode`
`tactical` | `street_diorama` | `strategic`

### `HeatmapMode`
`none` | `rent` | `hype` | `unrest` | `utility`

### `FactionId`
`tenants` | `senate` | `investors` | `creatives`

### `GamePhase`
`title` | `playing` | `victory` | `defeat_expropriated` | `defeat_bankrupt` | `endless`

### `DisasterKind`
`bvx_strike` | `squatter_wave` | `expropriation_rally` | `rent_freeze` | `sand_lizard` | `pipe_burst_rain` | `street_festival`

### `AudioCue` (exact names shared between `bg_kernel`, `bg_audio`, `bg_app`, `web/src/audio.ts`)
`build_place` | `road_place` | `merge_block` | `rent_hike` | `rent_lower` | `upgrade_start` | `upgrade_done` | `demolish` | `coin_payout` | `stamp_decree` | `gavel_win` | `gavel_lose` | `protest_whistle` | `police_siren` | `disaster_alert` | `pipe_burst` | `ui_click` | `ui_error` | `victory_fanfare` | `defeat_trombone` | `ambience_city` | `ambience_rain` | `music_loop`

### `AssetMeshId` (shared between `bg_forge` and `bg_render`)
`altbau_a`, `altbau_b`, `altbau_c`, `altbau_lux`, `plattenbau`, `plattenbau_lux`, `superblock_2x1`, `superblock_2x2`, `spaeti`, `matcha_bistro`, `klangwerk_club`, `heizwerk`, `polizeiwache`, `mega_tower`, `rathaus`, `alex_turm`, `spree_bridge`, `linden_tree`, `street_lamp`, `tower_crane`, `scaffold`, `squat_banner`, `tram_car`, `police_van`, `spree_barge`, `citizen`, `protester`, `horizon_block`

## 3. `SimCommand` (JSON-tagged `#[serde(tag = "cmd", rename_all = "snake_case")]`)

- `{"cmd": "start_game", "archetype": "rent_shark", "seed": 2027}`
- `{"cmd": "restart"}`
- `{"cmd": "continue_endless"}`
- `{"cmd": "set_speed", "speed": 0 | 1 | 2 | 3}`
- `{"cmd": "set_tool", "tool": "<ToolMode>"}`
- `{"cmd": "set_maintenance", "percent": 40..=120}`
- `{"cmd": "select_building", "id": 12}` / `{"cmd": "clear_selection"}`
- `{"cmd": "tile_action", "x": 4, "z": 5}` (dispatches active `ToolMode` at `(x, z)`)
- `{"cmd": "merge_preview_or_exec", "x": 4, "z": 5, "w": 2, "h": 2}` (also triggered automatically by `tile_action` when `ToolMode::MergeBlock` finds the best `2×2` or `2×1` mergeable cluster anchored at `(x, z)`)
- `{"cmd": "set_rent_tier", "id": 12, "tier": "greedy"}`
- `{"cmd": "luxury_renovate", "id": 12}`
- `{"cmd": "toggle_furnished_loophole", "id": 12}`
- `{"cmd": "repair_building", "id": 12}`
- `{"cmd": "demolish_building", "id": 12}`
- `{"cmd": "claim_subsidy", "subsidy_id": "klima_fassade"}`
- `{"cmd": "toggle_decree", "decree_id": "moeblierungs_trick"}`
- `{"cmd": "open_court_case", "building_id": 12}`
- `{"cmd": "resolve_court_choice", "choice_index": 0 | 1 | 2}`
- `{"cmd": "resolve_protest", "method": "pr_matcha" | "permit_maze" | "police_gala"}`
- `{"cmd": "resolve_disaster", "choice_index": 0 | 1}`
- `{"cmd": "dismiss_ticker_toast", "toast_id": 3}`

## 4. `HudSnapshot` (JSON polled by `web/src/main.ts` at ~15 Hz or on state revision change)

Top-level struct (all fields strongly typed, no `serde_json::Value`):
- `schema_version: u32` (`1`)
- `tick: u64`
- `revision: u64`
- `checksum_hex: String` (first 16 hex chars of `BLAKE3`)
- `phase: GamePhase`
- `archetype: Archetype`
- `speed: u8` (`0..=3`)
- `year: u16`, `month: u8` (`1..=12`), `month_progress: f32` (`0.0..=1.0`), `chapter: u8` (`1..=3`)
- `cash_eur: i64`, `net_worth_eur: i64`, `monthly_income_eur: i64`, `monthly_upkeep_eur: i64`, `monthly_net_eur: i64`
- `avg_rent_eur_sqm: f32`, `total_units: u32`, `building_count: u32`, `superblock_count: u32`
- `unrest_pct: f32`, `referendum_pct: f32`, `scandal_pct: f32`, `avg_hype_pct: f32`, `maintenance_pct: u8`
- `victory_target_eur: i64` (`500_000`), `victory_target_rent: f32` (`32.0`)
- `active_tool: ToolMode`
- `unlocked_tools: Vec<ToolMode>`
- `factions: Vec<FactionSnapshot>` (`id`, `approval_pct: f32`, `delta: f32`)
- `subsidies: Vec<SubsidySnapshot>` (`id`, `payout_eur`, `cooldown_months`, `unlocked`, `scandal_delta`, `available`)
- `decrees: Vec<DecreeSnapshot>` (`id`, `cost_eur`, `monthly_cost_eur`, `active`, `unlocked`)
- `selected: Option<BuildingSnapshot>` (`id`, `kind`, `x`, `z`, `w`, `h`, `rent_tier`, `luxury`, `furnished`, `condition`, `rent_eur_sqm`, `monthly_rent_eur`, `monthly_upkeep_eur`, `hype`, `unrest`, `powered`, `connected`, `renovate_cost_eur`, `repair_cost_eur`, `can_demolish`)
- `hover_preview: Option<HoverPreviewSnapshot>` (`x`, `z`, `w`, `h`, `valid`, `cost_eur`, `upkeep_delta_eur`, `rent_delta_eur`, `reason_code`)
- `active_court: Option<CourtCaseSnapshot>` (`building_id`, `building_label`, `claims: Vec<CourtClaimSnapshot>` with `id`, `cost_eur`, `win_pct`, `scandal_delta`)
- `active_disaster: Option<DisasterSnapshot>` (`kind`, `months_left`, `target_x`, `target_z`, `severity`, `choice_costs: Vec<i64>`)
- `active_protest_count: u32`, `squatted_count: u32`, `pipe_burst_count: u32`
- `toasts: Vec<ToastSnapshot>` (`id`, `key`, `param_i64`, `severity`)
- `pending_audio: Vec<AudioCue>` (drained on poll)
- `world_pins: Vec<WorldPinSnapshot>` (projected screen coords `sx`, `sy` in `0.0..=1.0`, `visible`, `kind`, `building_id`, `label`, `world_x`, `world_z`)
- `newspaper: Option<NewspaperSnapshot>` (`headline_key`, `sub_key`, `final_net_worth`, `final_rent`, `months_survived`, `superblocks`, `subsidies_claimed`)
- `camera_mode: CameraMode`, `mood: LightingMood`, `heatmap: HeatmapMode`
- `ready: bool`, `renderer_backend: String`, `frame_count: u64`

## 5. `bg_app` WASM Exports (`wasm_bindgen`)

- `start_betongold()` (`#[wasm_bindgen(start)]` — or explicit `pub fn boot_betongold(canvas_selector: &str)` called from `web/src/main.ts` so `main.ts` controls fallback cleanly without auto-start panic; let's use explicit `pub fn boot_betongold()` returning nothing after setting `console_error_panic_hook`!)
- `bg_dispatch_cmd(json: &str) -> bool`
- `bg_set_view_options(camera_mode: &str, mood: &str, heatmap: &str)`
- `bg_set_clean_hud(enabled: bool)`
- `bg_camera_focus(world_x: f32, world_z: f32)`
- `bg_camera_action(action: &str, a: f32, b: f32)` (actions: `pan`, `orbit`, `zoom`, `cycle_mode`, `reset`)
- `bg_load_gamestate(slug: &str) -> bool`
- `bg_poll_snapshot_json() -> String` (returns empty string if unchanged and `force == false`)
- `bg_poll_snapshot_force_json() -> String`
- `bg_export_save_json() -> String`
- `bg_import_save_json(json: &str) -> bool`
- `bg_synth_audio_cue(cue_name: &str) -> js_sys::Float32Array` (interleaved stereo `48 kHz` PCM `[-1.0, 1.0]`, sample rate constant `bg_audio_sample_rate() -> u32`)
- `bg_step_ticks(count: u32)` (for deterministic automated test verification)
