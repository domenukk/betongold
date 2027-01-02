// Strict TypeScript contracts matching `docs/CONTRACTS.md` 1:1.

export const GRID_SIZE = 20;
export const TILE_SIZE_M = 4.0;
export const EXPECTED_SCHEMA_VERSION = 1;

export type Locale = "en" | "de";

export type RendererBackend = "webgpu" | "webgl2";

export type Archetype =
  | "rent_shark"
  | "subsidy_baron"
  | "hipster_flipper"
  | "honest_coop";

export type PersonaPresetId =
  | "justus"
  | "gisela"
  | "soeren"
  | "kalle"
  | "dagobert"
  | "mila";

export interface PlayerPersona {
  readonly presetId: PersonaPresetId | "custom";
  readonly name: string;
  readonly hairIdx: number;
  readonly glassesIdx: number;
  readonly outfitIdx: number;
  readonly propIdx: number;
  readonly accentIdx: number;
  readonly backstoryIdx: number;
}

export type TerrainKind = "land" | "water" | "bridge" | "park" | "landmark" | "reserve";

export type BuildingKind =
  | "road"
  | "altbau"
  | "neubau"
  | "plattenbau"
  | "superblock_2x1"
  | "superblock_2x2"
  | "spaeti"
  | "matcha_bistro"
  | "klangwerk_club"
  | "heizwerk"
  | "polizeiwache"
  | "mega_tower"
  | "rathaus"
  | "city_park"
  | "ubahn_station";

export type BuildableKind =
  | "road"
  | "neubau"
  | "city_park"
  | "plattenbau"
  | "spaeti"
  | "heizwerk"
  | "ubahn_station"
  | "matcha_bistro"
  | "polizeiwache"
  | "klangwerk_club"
  | "mega_tower";

export type TenantGroup = "locals" | "creatives" | "expats";

export type CourtyardSpec = "standard" | "garden" | "concierge" | "microlofts";

export type MarketPhase = "boom" | "bubble" | "rate_hike" | "recession";

export type ScenarioId = "kreuz_kiez" | "mitte_spitze" | "ost_platte";

export type SynergyLinkKind = "hype" | "value" | "power" | "smog" | "noise" | "calm";

export type Difficulty = "relaxed" | "standard" | "berlin_hell";

export type AdvisorId =
  | "hebel"
  | "baerbel"
  | "faxmann"
  | "matti"
  | "streng"
  | "quadratmeter";

export type KiezId =
  | "ufer_west"
  | "kreuz_kern"
  | "ost_platte"
  | "industrie_spitze"
  | "spree_sued"
  | "sued_kiez";

export type KiezIdentity =
  | "working_class"
  | "bohemian"
  | "gentrifying"
  | "yuppie_fortress"
  | "rebel_zone"
  | "luxury_enclave";

export type BuildingOwner = "player" | "neutral" | "rival" | "civic";

export type RentTier = "fair" | "greedy" | "shark" | "ultra";

export type BuildingCondition =
  | "normal"
  | "upgrading"
  | "squatted"
  | "pipe_burst"
  | "lizard_frozen";

export type ToolMode =
  | "inspect"
  | "build_road"
  | "build_altbau"
  | "build_neubau"
  | "build_city_park"
  | "build_plattenbau"
  | "build_spaeti"
  | "build_matcha_bistro"
  | "build_klangwerk_club"
  | "build_heizwerk"
  | "build_ubahn"
  | "build_polizeiwache"
  | "build_mega_tower"
  | "merge_block"
  | "demolish";

export type LightingMood = "midday" | "golden" | "night" | "rain";

export type CameraMode = "tactical" | "street_diorama" | "strategic";

export type HeatmapMode = "none" | "rent" | "hype" | "unrest" | "utility";

export type FactionId = "tenants" | "senate" | "investors" | "creatives";

export type GamePhase =
  | "title"
  | "playing"
  | "victory"
  | "victory_offshore"
  | "victory_saint"
  | "defeat_expropriated"
  | "defeat_bankrupt"
  | "endless";

export type DisasterKind =
  | "bvx_strike"
  | "squatter_wave"
  | "expropriation_rally"
  | "rent_freeze"
  | "sand_lizard"
  | "pipe_burst_rain"
  | "street_festival";

export type ProtestMethod = "pr_matcha" | "permit_maze" | "police_gala";

export type AudioCue =
  | "build_place"
  | "road_place"
  | "merge_block"
  | "rent_hike"
  | "rent_lower"
  | "upgrade_start"
  | "upgrade_done"
  | "demolish"
  | "coin_payout"
  | "stamp_decree"
  | "gavel_win"
  | "gavel_lose"
  | "protest_whistle"
  | "police_siren"
  | "disaster_alert"
  | "pipe_burst"
  | "ui_click"
  | "ui_error"
  | "victory_fanfare"
  | "defeat_trombone"
  | "ambience_city"
  | "ambience_rain"
  | "music_loop"
  | "music_tense"
  | "music_night"
  | "dilemma_pop"
  | "advisor_chime"
  | "rival_taunt"
  | "offshore_skim"
  | "raid_siren"
  | "undo_pop";

export type SimSpeed = 0 | 1 | 2 | 3;

export type ModalId = "senate" | "court" | "dilemma" | "auction" | "pivot" | "menu" | "trophies";

export type SenateTabId = "grants" | "decrees" | "empire";

export type CourtRound2Action = "appeal_bribe" | "appeal_loophole" | "settle";

export type JudgeQuirk =
  | "charlottenburg_landlord"
  | "fire_code_stickler"
  | "symposium_fan"
  | "cargo_bike_activist";

export type RunMutator = "none" | "mietendeckel" | "zinsschock" | "rival_blitz";

export type BoardroomPivotId =
  | "jersey_briefkasten"
  | "esg_greenwashing"
  | "eigenbedarf_kanzlei"
  | "airbnb_schattenflotte"
  | "kiez_maezen"
  | "beton_syndikat";

export type SimCommand =
  | {
      readonly cmd: "start_game";
      readonly archetype: Archetype;
      readonly seed: number;
      readonly sandbox?: boolean;
      readonly scenario?: ScenarioId;
      readonly mutator?: RunMutator;
    }
  | { readonly cmd: "restart" }
  | { readonly cmd: "continue_endless" }
  | { readonly cmd: "set_speed"; readonly speed: SimSpeed }
  | { readonly cmd: "set_tool"; readonly tool: ToolMode }
  | { readonly cmd: "set_maintenance"; readonly percent: number }
  | { readonly cmd: "select_building"; readonly id: number }
  | { readonly cmd: "clear_selection" }
  | { readonly cmd: "tile_action"; readonly x: number; readonly z: number }
  | {
      readonly cmd: "merge_preview_or_exec";
      readonly x: number;
      readonly z: number;
      readonly w: number;
      readonly h: number;
    }
  | { readonly cmd: "set_rent_tier"; readonly id: number; readonly tier: RentTier }
  | { readonly cmd: "luxury_renovate"; readonly id: number }
  | { readonly cmd: "toggle_furnished_loophole"; readonly id: number }
  | { readonly cmd: "repair_building"; readonly id: number }
  | { readonly cmd: "demolish_building"; readonly id: number }
  | { readonly cmd: "claim_subsidy"; readonly subsidy_id: string }
  | { readonly cmd: "toggle_decree"; readonly decree_id: string }
  | { readonly cmd: "open_court_case"; readonly building_id: number }
  | { readonly cmd: "resolve_court_choice"; readonly choice_index: 0 | 1 | 2 }
  | { readonly cmd: "resolve_protest"; readonly method: ProtestMethod }
  | { readonly cmd: "resolve_disaster"; readonly choice_index: 0 | 1 }
  | { readonly cmd: "dismiss_ticker_toast"; readonly toast_id: number }
  | { readonly cmd: "toggle_vacation_rental"; readonly id: number }
  | { readonly cmd: "toggle_throttle_heat"; readonly id: number }
  | { readonly cmd: "buyout_rival"; readonly id: number }
  | { readonly cmd: "sabotage_rival"; readonly id: number }
  | {
      readonly cmd: "set_infra_budgets";
      readonly heating: number;
      readonly transit: number;
      readonly waste: number;
    }
  | { readonly cmd: "resolve_dilemma"; readonly choice_index: 0 | 1 | 2 }
  | { readonly cmd: "court_appeal_or_settle"; readonly action: CourtRound2Action }
  | { readonly cmd: "skim_to_offshore"; readonly amount_eur: number }
  | { readonly cmd: "flee_to_offshore" }
  | { readonly cmd: "undo_last_build" }
  | { readonly cmd: "dismiss_tutorial" }
  | { readonly cmd: "set_difficulty"; readonly difficulty: Difficulty }
  | { readonly cmd: "paint_tile"; readonly x: number; readonly z: number }
  | { readonly cmd: "buy_neutral"; readonly id: number }
  | { readonly cmd: "sell_building"; readonly id: number }
  | { readonly cmd: "set_all_infra_stance"; readonly percent: 50 | 85 | 115 }
  | { readonly cmd: "set_tenant_group"; readonly id: number; readonly group: TenantGroup }
  | { readonly cmd: "set_courtyard_spec"; readonly id: number; readonly spec: CourtyardSpec }
  | { readonly cmd: "take_loan"; readonly amount_eur: number }
  | { readonly cmd: "repay_loan"; readonly amount_eur: number }
  | { readonly cmd: "auction_bid" }
  | { readonly cmd: "auction_pass" }
  | { readonly cmd: "lobby_faction"; readonly faction: FactionId }
  | { readonly cmd: "annex_reserve" }
  | { readonly cmd: "build_east_bridge" }
  | { readonly cmd: "claim_city_charter" }
  | { readonly cmd: "expand_to_borough"; readonly scenario: ScenarioId }
  | { readonly cmd: "select_boardroom_pivot"; readonly pivot: BoardroomPivotId }
  | { readonly cmd: "sandbox_action"; readonly action: SandboxActionKind }
  | { readonly cmd: "toggle_cash_front"; readonly id: number };

export type SandboxActionKind =
  | "add_cash"
  | "calm_city"
  | "cycle_market"
  | "unlock_masterplan"
  | "trigger_chaos";

export interface LandmarkReserveSnapshot {
  readonly annexed: boolean;
  readonly cost_eur: number;
  readonly min_senate_pct: number;
  readonly east_bridge_built?: boolean;
  readonly east_bridge_cost_eur?: number;
  readonly city_charter_active?: boolean;
  readonly city_charter_cost_eur?: number;
  readonly mutator?: RunMutator;
  readonly boroughs_conquered_mask?: number;
  readonly empire_tier?: number;
  readonly pivots_mask?: number;
  readonly pending_pivots?: readonly (BoardroomPivotId | null)[];
  readonly sandbox?: boolean;
}

export type LocationTier = "simple" | "medium" | "good" | "prime";

export interface AuctionSnapshot {
  readonly id: number;
  readonly building_id: number;
  readonly building_label: string;
  readonly kiez: KiezId;
  readonly x: number;
  readonly z: number;
  readonly current_bid_eur: number;
  readonly next_bid_eur: number;
  readonly min_increment_eur: number;
  readonly player_leading: boolean;
  readonly rounds_left: number;
  readonly months_left: number;
  readonly building_kind?: BuildingKind;
  readonly luxury?: boolean;
  readonly units?: number;
  readonly market_value_eur?: number;
  readonly est_monthly_rent_eur?: number;
  readonly willingness_eur_sqm?: number;
  readonly lage?: LocationTier;
  readonly lage_flags?: number;
  readonly cash_front?: boolean;
}

export interface FactionSnapshot {
  readonly id: FactionId;
  readonly approval_pct: number;
  readonly delta: number;
  readonly lobby_cooldown_months?: number;
  readonly lobby_cost_eur?: number;
}

export interface SubsidySnapshot {
  readonly id: string;
  readonly payout_eur: number;
  readonly cooldown_months: number;
  readonly unlocked: boolean;
  readonly scandal_delta: number;
  readonly available: boolean;
}

export interface DecreeSnapshot {
  readonly id: string;
  readonly cost_eur: number;
  readonly monthly_cost_eur: number;
  readonly active: boolean;
  readonly unlocked: boolean;
}

export interface BuildingSnapshot {
  readonly id: number;
  readonly kind: BuildingKind;
  readonly x: number;
  readonly z: number;
  readonly w: number;
  readonly h: number;
  readonly rent_tier: RentTier;
  readonly luxury: boolean;
  readonly furnished: boolean;
  readonly condition: BuildingCondition;
  readonly rent_eur_sqm: number;
  readonly monthly_rent_eur: number;
  readonly monthly_upkeep_eur: number;
  readonly hype: number;
  readonly unrest: number;
  readonly powered: boolean;
  readonly connected: boolean;
  readonly renovate_cost_eur: number;
  readonly repair_cost_eur: number;
  readonly can_demolish: boolean;
  readonly owner: BuildingOwner;
  readonly vacation_rental: boolean;
  readonly heat_throttled: boolean;
  readonly buyout_cost_eur: number;
  readonly applicants: number;
  readonly listing_seed: number;
  readonly kiez: KiezId;
  readonly age_months: number;
  readonly has_oma_erna: boolean;
  // v3 additive fields
  readonly buy_price_eur: number;
  readonly sell_refund_eur: number;
  readonly rent_preview_fair: number;
  readonly rent_preview_greedy: number;
  readonly rent_preview_shark: number;
  readonly rent_preview_ultra: number;
  // v5 additive fields
  readonly tenant_group: TenantGroup;
  readonly courtyard_spec: CourtyardSpec;
  readonly occupancy_pct: number;
  readonly condition_pct: number;
  readonly willingness_eur_sqm: number;
  readonly spec_chosen: boolean;
  readonly lage?: LocationTier;
  readonly lage_flags?: number;
  readonly cash_front?: boolean;
}

export interface HoverPreviewSnapshot {
  readonly x: number;
  readonly z: number;
  readonly w: number;
  readonly h: number;
  readonly valid: boolean;
  readonly cost_eur: number;
  readonly upkeep_delta_eur: number;
  readonly rent_delta_eur: number;
  readonly reason_code: string;
}

export interface CourtClaimSnapshot {
  readonly id: string;
  readonly cost_eur: number;
  readonly win_pct: number;
  readonly scandal_delta: number;
}

export interface CourtCaseSnapshot {
  readonly building_id: number;
  readonly building_label: string;
  readonly claims: readonly CourtClaimSnapshot[];
  readonly round: number;
  readonly rebuttal_key: string | null;
  readonly last_claim_id: string | null;
  readonly appeal_bribe_cost: number;
  readonly appeal_win_pct: number;
  readonly settle_cost: number;
  readonly judge_quirk?: JudgeQuirk;
  readonly cousin_claims_used?: number;
  readonly hazard_bonus_active?: boolean;
}

export interface DilemmaChoiceSnapshot {
  readonly index: number;
  readonly id: string;
  readonly cost_eur: number;
  readonly offshore_delta: number;
  readonly tag: string;
}

export interface ActiveDilemmaSnapshot {
  readonly id: string;
  readonly advisor: AdvisorId;
  readonly choices: readonly DilemmaChoiceSnapshot[];
  readonly expires_months: number;
}

export interface AdvisorBanterSnapshot {
  readonly id: number;
  readonly advisor: AdvisorId;
  readonly key: string;
  readonly param_i64: number;
  readonly param_str: string;
}

export interface FactionDemandSnapshot {
  readonly id: string;
  readonly faction: FactionId;
  readonly target_label: string;
  readonly progress_pct: number;
  readonly months_left: number;
  readonly reward_eur: number;
}

export interface TickerItemSnapshot {
  readonly id: number;
  readonly key: string;
  readonly param_i64: number;
  readonly param_str: string;
}

export interface KiezSnapshot {
  readonly id: KiezId;
  readonly identity: KiezIdentity;
  readonly avg_rent: number;
  readonly avg_hype: number;
  readonly unrest: number;
  readonly player_buildings: number;
  readonly rival_buildings: number;
}

export interface HistoryPointSnapshot {
  readonly month_abs: number;
  readonly cash_eur: number;
  readonly net_eur: number;
  readonly avg_rent: number;
  readonly referendum_pct: number;
}

export interface FloatingPopupSnapshot {
  readonly id: number;
  readonly sx: number;
  readonly sy: number;
  readonly age_frac: number;
  readonly text: string;
  readonly kind: string;
}

export interface DisasterSnapshot {
  readonly kind: DisasterKind;
  readonly months_left: number;
  readonly target_x: number;
  readonly target_z: number;
  readonly severity: number;
  readonly choice_costs: readonly number[];
}

export interface ToastSnapshot {
  readonly id: number;
  readonly key: string;
  readonly param_i64: number;
  readonly severity: string;
}

export interface WorldPinSnapshot {
  readonly sx: number;
  readonly sy: number;
  readonly visible: boolean;
  readonly kind: string;
  readonly building_id: number;
  readonly label: string;
  readonly world_x: number;
  readonly world_z: number;
}

export interface NewspaperSnapshot {
  readonly headline_key: string;
  readonly sub_key: string;
  readonly final_net_worth: number;
  readonly final_rent: number;
  readonly months_survived: number;
  readonly superblocks: number;
  readonly subsidies_claimed: number;
}

export interface RunStatsSnapshot {
  readonly loans_taken: number;
  readonly decrees_enacted: number;
  readonly merges_completed: number;
  readonly subsidies_claimed: number;
  readonly parks_owned: number;
  readonly neubau_owned: number;
  readonly max_rent_eur_sqm: number;
  readonly total_rent_collected_eur: number;
}

export interface HudSnapshot {
  readonly schema_version: number;
  readonly tick: number;
  readonly revision: number;
  readonly checksum_hex: string;
  readonly phase: GamePhase;
  readonly archetype: Archetype;
  readonly speed: SimSpeed;
  readonly year: number;
  readonly month: number;
  readonly month_progress: number;
  readonly chapter: number;
  readonly cash_eur: number;
  readonly net_worth_eur: number;
  readonly monthly_income_eur: number;
  readonly monthly_upkeep_eur: number;
  readonly monthly_net_eur: number;
  readonly avg_rent_eur_sqm: number;
  readonly total_units: number;
  readonly building_count: number;
  readonly superblock_count: number;
  readonly unrest_pct: number;
  readonly referendum_pct: number;
  readonly scandal_pct: number;
  readonly avg_hype_pct: number;
  readonly maintenance_pct: number;
  readonly victory_target_eur: number;
  readonly victory_target_rent: number;
  readonly active_tool: ToolMode;
  readonly unlocked_tools: readonly ToolMode[];
  readonly factions: readonly FactionSnapshot[];
  readonly subsidies: readonly SubsidySnapshot[];
  readonly decrees: readonly DecreeSnapshot[];
  readonly selected: BuildingSnapshot | null;
  readonly hover_preview: HoverPreviewSnapshot | null;
  readonly active_court: CourtCaseSnapshot | null;
  readonly active_disaster: DisasterSnapshot | null;
  readonly active_protest_count: number;
  readonly polizeiwache_count?: number;
  readonly squatted_count: number;
  readonly pipe_burst_count: number;
  readonly toasts: readonly ToastSnapshot[];
  readonly pending_audio: readonly AudioCue[];
  readonly world_pins: readonly WorldPinSnapshot[];
  readonly newspaper: NewspaperSnapshot | null;
  readonly camera_mode: CameraMode;
  readonly mood: LightingMood;
  readonly heatmap: HeatmapMode;
  readonly ready: boolean;
  readonly renderer_backend: string;
  readonly frame_count: number;
  // v2 additive fields
  readonly act: number;
  readonly difficulty: string;
  readonly offshore_eur: number;
  readonly offshore_target_eur: number;
  readonly offshore_cooldown_months: number;
  readonly offshore_audit_risk_pct: number;
  readonly budget_heating: number;
  readonly budget_transit: number;
  readonly budget_waste: number;
  readonly rival_buildings: number;
  readonly rival_net_worth_eur: number;
  readonly active_dilemma: ActiveDilemmaSnapshot | null;
  readonly active_banter: AdvisorBanterSnapshot | null;
  readonly active_demand: FactionDemandSnapshot | null;
  readonly ticker_headlines?: readonly string[];
  readonly ticker_items?: readonly TickerItemSnapshot[];
  readonly kieze: readonly KiezSnapshot[];
  readonly history: readonly HistoryPointSnapshot[];
  readonly minimap_codes: readonly number[];
  readonly minimap_heat: readonly number[];
  readonly camera_yaw_rad: number;
  readonly camera_target_x: number;
  readonly camera_target_z: number;
  readonly floating_popups: readonly FloatingPopupSnapshot[];
  readonly can_undo: boolean;
  readonly tutorial_step: number;
  readonly score_points: number;
  readonly grade: string;
  readonly dilemmas_resolved: number;
  readonly courts_won: number;
  readonly courts_lost: number;
  readonly raids_suffered: number;
  readonly rivals_bought: number;
  // v3 additive fields
  readonly unlock_stage: number;
  readonly goal_key: string;
  readonly goal_current: number;
  readonly goal_target: number;
  readonly player_building_count: number;
  readonly starter_focus_x: number;
  readonly starter_focus_z: number;
  readonly beacon_building_id: number | null;
  // v5 additive fields
  readonly scenario: ScenarioId;
  readonly market_phase: MarketPhase;
  readonly market_months_left: number;
  readonly loan_balance_eur: number;
  readonly loan_limit_eur: number;
  readonly loan_apr_pct: number;
  readonly monthly_interest_eur: number;
  readonly monthly_debt_service_eur?: number;
  readonly margin_call_active?: boolean;
  readonly power_used: number;
  readonly power_capacity: number;
  readonly referendum_countdown_months: number | null;
  readonly avg_occupancy_pct: number;
  readonly active_auction: AuctionSnapshot | null;
  // v6 / Wave 13 additive fields
  readonly achievements_mask?: number;
  readonly run_stats?: RunStatsSnapshot;
  readonly reserve?: LandmarkReserveSnapshot;
}

export type BeaconKind = "your_house" | "buy_neighbor" | "merge_target";

export interface BeaconOverlay {
  readonly sx: number;
  readonly sy: number;
  readonly visible: boolean;
  readonly building_id: number;
  readonly kind: BeaconKind;
}

export interface OwnerBadgeOverlay {
  readonly id: number;
  readonly sx: number;
  readonly sy: number;
  readonly owner: "player" | "rival";
  readonly rent_tier: RentTier;
  readonly rent_eur_sqm: number;
  readonly selected: boolean;
  readonly hovered: boolean;
  readonly upgrading: boolean;
  readonly upgrade_pct: number;
  readonly occupancy_pct: number;
}

export interface SynergyLinkOverlay {
  readonly from_sx: number;
  readonly from_sy: number;
  readonly to_sx: number;
  readonly to_sy: number;
  readonly delta_pct: number;
  readonly kind: SynergyLinkKind;
}

export type HoverTagKind =
  | "buy"
  | "buy_locked"
  | "player"
  | "rival"
  | "merge"
  | "demolish";

export interface HoverTagOverlay {
  readonly sx: number;
  readonly sy: number;
  readonly visible: boolean;
  readonly kind: HoverTagKind;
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

export interface OverlayFramePayload {
  readonly camera_distance: number;
  readonly camera_yaw_rad: number;
  readonly camera_target_x: number;
  readonly camera_target_z: number;
  readonly unlock_stage: number;
  readonly clean_hud: boolean;
  readonly world_pins: readonly WorldPinSnapshot[];
  readonly floating_popups: readonly FloatingPopupSnapshot[];
  readonly hovering_interactive?: boolean;
  readonly beacon_pin?: BeaconOverlay | null;
  readonly owner_badges?: readonly OwnerBadgeOverlay[];
  readonly hover_tag?: HoverTagOverlay | null;
  readonly merge_hints?: readonly MergeHintOverlay[];
  readonly synergy_links?: readonly SynergyLinkOverlay[];
  readonly preview_screen_pos?: readonly [number, number] | null;
}

export type WasmCacheSource = "sw-cache" | "cache-storage" | "network";

export interface BetongoldWasmExports {
  default(
    input?:
      | { readonly module_or_path?: string | URL | Response | BufferSource }
      | string
      | URL
      | Response
      | BufferSource,
  ): Promise<unknown>;
  boot_betongold(): void;
  bg_dispatch_cmd(json: string): boolean;
  bg_set_view_options(cameraMode: string, mood: string, heatmap: string): void;
  bg_set_clean_hud(enabled: boolean): void;
  bg_set_pointer_over_ui?(over: boolean): void;
  bg_camera_focus(worldX: number, worldZ: number): void;
  bg_camera_action(action: string, a: number, b: number): void;
  bg_tap_canvas?(x: number, y: number): void;
  bg_preview_canvas?(x: number, y: number): void;
  bg_clear_preview?(): void;
  bg_load_gamestate(slug: string): boolean;
  bg_poll_snapshot_json(): string;
  bg_poll_snapshot_force_json(): string;
  bg_poll_overlays_json?(): string;
  bg_register_overlay_callback?(cb: (json: string) => void): void;
  bg_export_save_json(): string;
  bg_import_save_json(json: string): boolean;
  bg_synth_audio_cue(cueName: string): Float32Array;
  bg_audio_sample_rate(): number;
  bg_step_ticks(count: number): void;
}

export interface SaveSlotMeta {
  readonly houses: number;
  readonly cashEur: number;
  readonly year: number;
  readonly month: number;
  readonly scenario: ScenarioId;
  readonly savedAtMs: number;
  readonly archetype?: Archetype;
  readonly persona?: PlayerPersona;
}

export interface AudioVolumes {
  readonly master: number;
  readonly music: number;
  readonly sfx: number;
  readonly ambience: number;
  readonly ui: number;
}

export interface BuildCatalogItem {
  readonly kind: BuildableKind;
  readonly tool: ToolMode;
  readonly footprint: string;
  readonly unlockStage: number;
  readonly defaultCostEur: number;
  readonly defaultUpkeepEur: number;
  readonly category: "infra" | "housing" | "hype" | "civic";
}

// Synced 1:1 with `crates/bg_kernel/src/ids/catalog/mod.rs` (Wave 11 / CONTRACTS_V5).
export const BUILD_CATALOG: readonly BuildCatalogItem[] = [
  {
    kind: "neubau",
    tool: "build_neubau",
    footprint: "1×1",
    unlockStage: 2,
    defaultCostEur: 13000,
    defaultUpkeepEur: 175,
    category: "housing",
  },
  {
    kind: "city_park",
    tool: "build_city_park",
    footprint: "1×1",
    unlockStage: 2,
    defaultCostEur: 3000,
    defaultUpkeepEur: 60,
    category: "civic",
  },
  {
    kind: "road",
    tool: "build_road",
    footprint: "1×1",
    unlockStage: 3,
    defaultCostEur: 400,
    defaultUpkeepEur: 12,
    category: "infra",
  },
  {
    kind: "spaeti",
    tool: "build_spaeti",
    footprint: "1×1",
    unlockStage: 3,
    defaultCostEur: 4000,
    defaultUpkeepEur: 120,
    category: "hype",
  },
  {
    kind: "plattenbau",
    tool: "build_plattenbau",
    footprint: "1×1",
    unlockStage: 4,
    defaultCostEur: 9500,
    defaultUpkeepEur: 240,
    category: "housing",
  },
  {
    kind: "matcha_bistro",
    tool: "build_matcha_bistro",
    footprint: "1×1",
    unlockStage: 4,
    defaultCostEur: 10500,
    defaultUpkeepEur: 210,
    category: "hype",
  },
  {
    kind: "heizwerk",
    tool: "build_heizwerk",
    footprint: "1×1",
    unlockStage: 4,
    defaultCostEur: 11000,
    defaultUpkeepEur: 420,
    category: "infra",
  },
  {
    kind: "ubahn_station",
    tool: "build_ubahn",
    footprint: "1×1",
    unlockStage: 4,
    defaultCostEur: 18000,
    defaultUpkeepEur: 320,
    category: "infra",
  },
  {
    kind: "polizeiwache",
    tool: "build_polizeiwache",
    footprint: "1×1",
    unlockStage: 5,
    defaultCostEur: 18000,
    defaultUpkeepEur: 520,
    category: "civic",
  },
  {
    kind: "klangwerk_club",
    tool: "build_klangwerk_club",
    footprint: "1×1",
    unlockStage: 5,
    defaultCostEur: 19000,
    defaultUpkeepEur: 440,
    category: "hype",
  },
  {
    kind: "mega_tower",
    tool: "build_mega_tower",
    footprint: "2×2",
    unlockStage: 6,
    defaultCostEur: 280000,
    defaultUpkeepEur: 2400,
    category: "housing",
  },
];

export const ARCHETYPE_ORDER: readonly Archetype[] = [
  "rent_shark",
  "subsidy_baron",
  "hipster_flipper",
  "honest_coop",
];

export const HEATMAP_ORDER: readonly HeatmapMode[] = [
  "none",
  "rent",
  "hype",
  "unrest",
  "utility",
];

export const CAMERA_ORDER: readonly CameraMode[] = [
  "tactical",
  "street_diorama",
  "strategic",
];

export const MOOD_ORDER: readonly LightingMood[] = [
  "midday",
  "golden",
  "night",
  "rain",
];

export function isBuildTool(tool: ToolMode): boolean {
  return tool.startsWith("build_");
}

export function isResidentialKind(kind: BuildingKind): boolean {
  return (
    kind === "altbau" ||
    kind === "neubau" ||
    kind === "plattenbau" ||
    kind === "superblock_2x1" ||
    kind === "superblock_2x2" ||
    kind === "mega_tower"
  );
}

export function canRenovateKind(kind: BuildingKind): boolean {
  return kind === "altbau" || kind === "neubau" || kind === "plattenbau";
}

export function isSuperblockKind(kind: BuildingKind): boolean {
  return kind === "superblock_2x1" || kind === "superblock_2x2";
}

export const SCENARIO_ORDER: readonly ScenarioId[] = [
  "kreuz_kiez",
  "mitte_spitze",
  "ost_platte",
];

export const MARKET_PHASE_ORDER: readonly MarketPhase[] = [
  "boom",
  "bubble",
  "rate_hike",
  "recession",
];

export function kiezForTile(x: number, z: number): KiezId {
  if (x < 5) {
    return z <= 10 ? "ufer_west" : "industrie_spitze";
  }
  if (x < 10) {
    return z <= 10 ? "kreuz_kern" : "spree_sued";
  }
  if (z < 9) {
    return "ost_platte";
  }
  if (x === 10 && z >= 11) {
    return "spree_sued";
  }
  return "sued_kiez";
}

export const DIFFICULTY_ORDER: readonly Difficulty[] = [
  "relaxed",
  "standard",
  "berlin_hell",
];

export { parseHudSnapshot, parseOverlayFramePayload } from "./types_parse.js";

export interface UiSummary {
  readonly stage: number;
  readonly visibleDockButtons: readonly string[];
  readonly visibleTopButtons: readonly string[];
  readonly unlabeledButtons: readonly string[];
  readonly goalText: string;
  readonly modal: ModalId | null;
  readonly tickerVisible: boolean;
  readonly minimapVisible: boolean;
  readonly cash: number;
  readonly monthlyNet: number;
  readonly playerBuildings: number;
  readonly phase: GamePhase | null;
  readonly maxDilemmaWords: number;
}

export interface BetongoldDebugApi {
  readonly backend: RendererBackend;
  readonly wasmCacheSource: WasmCacheSource;
  readonly ready: boolean;
  readonly curtainActive: boolean;
  readonly cleanHud: boolean;
  readonly locale: Locale;
  readonly activeModal: ModalId | null;
  readonly buildTrayOpen: boolean;
  readonly pointerOverUi: boolean;
  readonly contextLostCount: number;
  readonly storageAvailable: boolean;
  readonly lastSnapshot: HudSnapshot | null;
  readonly lastOverlay: OverlayFramePayload | null;
  readonly lastError: string | null;
  dispatch(cmd: SimCommand): boolean;
  setLocale(locale: Locale): void;
  setCleanHud(enabled: boolean): void;
  openModal(modal: ModalId | null): void;
  loadGamestate(slug: string): boolean;
  setViewOptions(camera: CameraMode, mood: LightingMood, heatmap: HeatmapMode): void;
  stepTicks(count: number): void;
  pollForce(): HudSnapshot | null;
  getUiSummary(): UiSummary;
  skipIntro(): void;
  isIntroOpen(): boolean;
  getAchievementsMask(): number;
  getTutorialStep(): string | null;
  tapCanvas?(x: number, y: number): void;
  previewCanvas?(x: number, y: number): void;
  clearPreview?(): void;
}
