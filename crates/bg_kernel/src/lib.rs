//! Ring-0 deterministic `60 Hz` simulation kernel for `BETONGOLD`.
//!
//! Strictly `#![forbid(unsafe_code)]`, zero Bevy dependencies, with self-contained deterministic
//! RNG (`Xoshiro256PlusPlus`, `derive_sub_seed`), identifiers (`SimTick`, `ActorId`),
//! 2D spatial hash (`FlatSpatialHash2d`), and `BLAKE3` lockstep hashing (`LockstepHasher`).

#![forbid(unsafe_code)]

pub mod achievements;
pub mod agents;
pub mod balance;
pub mod core;
pub mod dilemmas;
pub mod economy;
pub mod events;
pub mod grid;
pub mod history;
pub mod ids;
pub mod kiez;
pub mod market;
mod numeric;
pub mod politics;
pub mod presets;
pub mod rival;
pub mod scenarios;
pub mod state;
#[cfg(test)]
mod tests;

pub use crate::core::{ActorId, SimTick, Xoshiro256PlusPlus, derive_sub_seed};
pub use achievements::{AchievementId, AchievementProgress};
pub use agents::{AgentPool, AgentRenderSample, CrowdTarget, MAX_AGENTS, compute_crowd_target};
pub use balance::{
    BotKind, BotStats, TOURNAMENT_MAX_MONTHS, TournamentReport, run_balance_tournament,
};
pub use dilemmas::{
    ActiveDilemma, DILEMMA_COUNT, DILEMMAS, DelayedSpec, DilemmaChoiceDef, DilemmaDef,
    PendingDelayedEffect, dilemma_def,
};
pub use economy::{
    BASE_CITY_GRID_CAPACITY, EconomyContext, EconomySummary, OccupancyStepOutcome,
    demolish_refund_eur, neutral_buy_price_eur, player_sell_refund_eur, preview_monthly_rent_eur,
    recompute_economy, renovate_cost_eur, renovate_cost_with_decrees, repair_cost_eur,
};
pub use events::{
    AUCTION_MIN_INCREMENT_EUR, ActiveAuction, ActiveCourtCase, ActiveDisaster, ActiveFactionDemand,
    AppealSpec, CourtCaseInput, CourtClaim, JudgeQuirk, ToastItem, judge_quirk_for_case,
};
pub use grid::{
    Building, CityGrid, MergePlan, PlacementCheck, TileCell, building_facing_yaw, is_bridge_tile,
    is_spree_channel, spree_north_row,
};
pub use history::{
    AdvisorBanter, FloatingPopup, HistoryPoint, MAX_HISTORY_POINTS, MAX_TICKER_ITEMS, TickerItem,
    UndoRecord, encode_minimap_codes, quantize_heatmap,
};
pub use ids::{
    AdvisorId, AgentKind, Archetype, AudioCue, BANKRUPTCY_QUARTERS_LIMIT, BANKRUPTCY_THRESHOLD_EUR,
    BUILDING_SPECS, BoardroomPivotId, BuildingCondition, BuildingId, BuildingKind, BuildingOwner,
    BuildingSpec, COPING_Y_M, COURTYARD_SPEC_SWITCH_COST_EUR, CameraMode, CourtAppealAction,
    CourtyardSpec, DEFAULT_MAINTENANCE_PCT, Difficulty, DisasterKind, FactionId, Footprint,
    GRID_SIZE, GRID_SIZE_U8, GROUND_Y_M, GamePhase, HEIZWERK_CAPACITY_UNITS, HEIZWERK_RADIUS,
    HERO_BRIDGE_X, HeatmapMode, KiezId, KiezIdentity, LightingMood, LocationTier,
    MAX_MAINTENANCE_PCT, MEGA_TOWER_NET_WORTH_UNLOCK, MIN_MAINTENANCE_PCT, MONTHS_PER_QUARTER,
    MONTHS_PER_YEAR, MarketPhase, OFFSHORE_TARGET_EUR, OMA_ERNA_RENT_EUR_SQM, ProtestMethod,
    RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, REFERENDUM_COOLDOWN_MONTHS, REFERENDUM_COUNTDOWN_MONTHS,
    REFERENDUM_RALLY_BONUS_EUR, RIVERBED_Y_M, RentTier, RunMutator, SABOTAGE_RIVAL_COST_EUR,
    SAINT_VICTORY_MONTHS, SCHEMA_VERSION, SIDEWALK_CURB_M, SIM_DT, SIM_HZ, SQM_PER_UNIT,
    STARTER_TILE_X, STARTER_TILE_Z, SandboxActionKind, ScenarioId, SimError, TICKS_PER_MONTH,
    TILE_COUNT, TILE_SIZE_M, TRAM_BRIDGE_X, TenantGroup, TerrainKind, TileCoord, ToastSeverity,
    ToolMode, UNDO_WINDOW_TICKS, UPGRADE_DURATION_TICKS, VACANCY_FINE_EUR, VACANCY_THRESHOLD_PCT,
    VACATION_RAID_FINE_EUR, VICTORY_TARGET_EUR, VICTORY_TARGET_RENT, WATER_Y_M, WORLD_SIZE_M,
    WorldPinKind, WorldPos2, building_spec, tile_center_world, tile_index,
};
pub use kiez::{
    KiezModifiers, KiezMonthEffects, KiezState, identity_modifiers, kiez_for_building,
    kiez_for_tile, kiez_world_center,
};
pub use market::{
    DEFAULT_MARKET_PHASE_MONTHS, LOAN_AMORTIZATION_BPS, MAX_SYNERGY_LINKS, SynergyPreviewItem,
    apply_margin_call_apr, compute_loan_limit_eur, compute_loan_limit_for_phase,
    compute_monthly_amortization_eur, compute_monthly_interest_eur, compute_synergy_links,
    effective_loan_apr_pct, is_margin_call_active,
};
pub use politics::{
    DECREE_COUNT, DECREES, DecreeDef, DecreeFlags, FACTION_LOBBY_COOLDOWN_MONTHS, FactionState,
    PoliticsState, SUBSIDIES, SUBSIDY_COUNT, SubsidyDef, chapter_for_month, faction_lobby_cost_eur,
    is_building_unlocked, is_building_unlocked_for_stage, is_tool_unlocked_for_stage,
    unlocked_tools, unlocked_tools_for_stage,
};
pub use presets::{ALL_PRESET_SLUGS, load_preset};
pub use rival::{RivalSummary, RivalTurnOutcome, rival_buyout_cost_eur, summarize_rival};
pub use scenarios::{ScenarioConfig, build_scenario_grid, scenario_config};
pub use state::{
    ActiveDilemmaSnapshot, AdvisorBanterSnapshot, AuctionSnapshot, BuildingSnapshot,
    CourtCaseSnapshot, CourtClaimSnapshot, DecreeSnapshot, DilemmaChoiceSnapshot, DisasterSnapshot,
    FactionDemandSnapshot, FactionSnapshot, FloatingPopupAnchor, FloatingPopupSnapshot,
    HistoryPointSnapshot, HoverPreviewSnapshot, HudSnapshot, KiezSnapshot, NewspaperSnapshot,
    RunStatsSnapshot, SimCommand, SimState, SimVfxEvent, SubsidySnapshot, TickerItemSnapshot,
    ToastSnapshot, ViewSnapshotMeta, WorldPinAnchor, WorldPinSnapshot,
};
