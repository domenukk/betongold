//! Root deterministic `SimState`, fixed-timestep stepping, command execution, hover preview,
//! `BLAKE3` state checksumming, and validated save/load serialization.

mod commands;
mod commands_v2;
mod empire;
mod monthly_v2;
mod persistence;
mod progression;
mod queries;
pub mod snapshots;
mod v5;

use crate::core::{SimTick, Xoshiro256PlusPlus, derive_sub_seed};
use serde::{Deserialize, Serialize};

pub use self::snapshots::{
    ActiveDilemmaSnapshot, AdvisorBanterSnapshot, AuctionSnapshot, BuildingSnapshot,
    CourtCaseSnapshot, CourtClaimSnapshot, DecreeSnapshot, DilemmaChoiceSnapshot, DisasterSnapshot,
    FactionDemandSnapshot, FactionSnapshot, FloatingPopupAnchor, FloatingPopupSnapshot,
    HistoryPointSnapshot, HoverPreviewSnapshot, HudSnapshot, KiezSnapshot, NewspaperSnapshot,
    RunStatsSnapshot, SimCommand, SimVfxEvent, SubsidySnapshot, TickerItemSnapshot, ToastSnapshot,
    ViewSnapshotMeta, WorldPinAnchor, WorldPinSnapshot,
};
use crate::{
    achievements::AchievementProgress,
    agents::{AgentPool, AgentRenderSample, CrowdTarget, compute_crowd_target},
    dilemmas::{ActiveDilemma, PendingDelayedEffect},
    economy::{
        EconomyContext, EconomySummary, apply_power_capacity_overload, compute_power_stats,
        recompute_economy,
    },
    events::{
        ActiveAuction, ActiveCourtCase, ActiveDisaster, ActiveFactionDemand, DisasterRollInput,
        ToastItem, make_disaster, roll_monthly_disaster,
    },
    grid::CityGrid,
    history::{
        AdvisorBanter, FloatingPopup, HistoryPoint, MAX_HISTORY_POINTS, MAX_TICKER_ITEMS,
        TickerItem, UndoRecord,
    },
    ids::{
        AdvisorId, Archetype, AudioCue, BANKRUPTCY_QUARTERS_LIMIT, BuildingCondition, BuildingId,
        BuildingKind, BuildingOwner, DEFAULT_MAINTENANCE_PCT, Difficulty, DisasterKind, FactionId,
        GamePhase, MONTHS_PER_QUARTER, MONTHS_PER_YEAR, MarketPhase, OFFSHORE_TARGET_EUR,
        RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, SAINT_VICTORY_MONTHS, ScenarioId, TICKS_PER_MONTH,
        TileCoord, ToastSeverity, ToolMode, tile_center_world,
    },
    kiez::{KiezState, default_kieze, recompute_kieze, step_kiez_displacement},
    market::{DEFAULT_MARKET_PHASE_MONTHS, compute_monthly_amortization_eur},
    numeric::u32_to_f32,
    politics::{PoliticsMonthInput, PoliticsState},
    rival::summarize_rival,
    scenarios::{build_scenario_grid, scenario_config},
};

const TOAST_TTL_TICKS: u32 = 300;
const MAX_TOASTS: usize = 5;

/// Complete Ring-0 deterministic simulation state for `BETONGOLD`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimState {
    /// Root 64-bit deterministic seed for this run.
    pub seed: u64,
    /// Monotonic `60 Hz` simulation tick counter.
    pub tick: SimTick,
    /// Monotonic revision bumped whenever HUD-visible state mutates.
    pub revision: u64,
    /// Monotonic revision bumped whenever the building set or visual tags mutate.
    pub building_revision: u64,
    /// Current lifecycle phase.
    pub phase: GamePhase,
    /// Selected landlord archetype.
    pub archetype: Archetype,
    /// Active speed multiplier (`0..=3`).
    pub speed: u8,
    /// Elapsed completed months (`0` = Year 1, Month 1).
    pub elapsed_months: u32,
    /// Ticks elapsed within the current month (`0..TICKS_PER_MONTH`).
    pub month_tick: u32,
    /// Liquid cash balance in EUR.
    pub cash_eur: i64,
    /// Consecutive completed quarters with cash `< -30,000 EUR`.
    pub bankrupt_quarters: u8,
    /// Infrastructure maintenance slider (`40..=120`).
    pub maintenance_pct: u8,
    /// Currently selected dock tool.
    pub active_tool: ToolMode,
    /// Currently selected building ID, if any.
    pub selected_building: Option<BuildingId>,
    /// Currently hovered tile coordinate (set by `bg_render` picking).
    pub hover_tile: Option<TileCoord>,
    /// `16x16` Berlin map and placed buildings.
    pub grid: CityGrid,
    /// Cached district economic summary.
    pub economy: EconomySummary,
    /// Factions, subsidies, decrees, referendum, and scandal.
    pub politics: PoliticsState,
    /// Currently active Berlin disaster/event.
    pub active_disaster: Option<ActiveDisaster>,
    /// Currently open *Amtsgericht* courtroom case.
    pub active_court: Option<ActiveCourtCase>,
    /// Number of active protest rallies around the district.
    pub active_protest_count: u32,
    /// Remaining calm cooldown months before another disaster may fire.
    pub disaster_cooldown_months: u8,
    /// Total Senate subsidies claimed in this run.
    pub subsidies_claimed_total: u32,
    /// Newspaper front-page summary populated on victory or defeat.
    pub newspaper: Option<NewspaperSnapshot>,
    /// Transient ticker toasts.
    pub toasts: Vec<ToastItem>,
    next_toast_id: u32,
    /// Pending audio cues drained by `build_hud_snapshot` or `drain_audio`.
    #[serde(skip)]
    pub pending_audio: Vec<AudioCue>,
    /// Pending 3D VFX events drained by `bg_render`.
    #[serde(skip)]
    pub pending_vfx: Vec<SimVfxEvent>,
    /// Gameplay RNG stream (isolated from visual agents).
    pub(super) rng: Xoshiro256PlusPlus,
    /// Autonomous `SoA` diorama agent pool.
    pub agents: AgentPool,
    /// Active campaign difficulty (`relaxed`, `standard`, `berlin_hell`).
    #[serde(default)]
    pub difficulty: Difficulty,
    /// Personal Swiss Bank offshore account balance in EUR.
    #[serde(default)]
    pub offshore_eur: i64,
    /// Remaining cooldown months before the next offshore transfer (`0` = ready).
    #[serde(default)]
    pub offshore_cooldown_months: u8,
    /// Consecutive months rival *`ImmoRex` AG* has owned `>= 14` buildings.
    #[serde(default)]
    pub rival_dominance_months: u8,
    /// Independent heating budget slider (`40..=120`).
    #[serde(default = "default_budget_pct")]
    pub budget_heating: u8,
    /// Independent transit budget slider (`40..=120`).
    #[serde(default = "default_budget_pct")]
    pub budget_transit: u8,
    /// Independent waste budget slider (`40..=120`).
    #[serde(default = "default_budget_pct")]
    pub budget_waste: u8,
    /// Rival *`ImmoRex` AG* cash reserve in EUR.
    #[serde(default)]
    pub rival_cash_eur: i64,
    /// Cached rival building count.
    #[serde(default)]
    pub rival_buildings: u32,
    /// Cached rival estimated net worth in EUR.
    #[serde(default)]
    pub rival_net_worth_eur: i64,
    /// Six named Berlin micro-districts and emergent identities.
    #[serde(default = "default_kieze")]
    pub kieze: [KiezState; 6],
    /// Transient bonus hype from recent dilemmas.
    #[serde(default)]
    pub bonus_hype: f32,
    /// Active branching narrative dilemma.
    #[serde(default)]
    pub active_dilemma: Option<ActiveDilemma>,
    /// Bitmask of dilemmas already shown this run (24 bits).
    #[serde(default)]
    pub dilemma_seen_mask: u32,
    /// Remaining months before the next dilemma fires.
    #[serde(default)]
    pub dilemma_cooldown_months: u8,
    /// Queued delayed boomerang consequences from past dilemmas.
    #[serde(default)]
    pub delayed_effects: Vec<PendingDelayedEffect>,
    /// Active floating reactive advisor quip.
    #[serde(default)]
    pub active_banter: Option<AdvisorBanter>,
    /// Active faction mission/demand.
    #[serde(default)]
    pub active_demand: Option<ActiveFactionDemand>,
    /// Remaining months before the next faction demand fires.
    #[serde(default)]
    pub demand_cooldown_months: u8,
    /// Rolling last 5 *Spree-Kurier* ticker headlines.
    #[serde(default)]
    pub ticker_items: Vec<TickerItem>,
    /// Last up to 18 monthly sparkline history points.
    #[serde(default)]
    pub history: Vec<HistoryPoint>,
    /// Most recent single placement record eligible for `undo_last_build`.
    #[serde(default)]
    pub last_undo: Option<UndoRecord>,
    /// 3-step opening tutorial progress (`0..=3`, `3` = done/dismissed).
    #[serde(default)]
    pub tutorial_step: u8,
    /// Lifetime dilemma resolution counter.
    #[serde(default)]
    pub dilemmas_resolved: u32,
    /// Lifetime courtroom wins counter.
    #[serde(default)]
    pub courts_won: u32,
    /// Lifetime courtroom losses counter.
    #[serde(default)]
    pub courts_lost: u32,
    /// Lifetime *Zweckentfremdung* raids suffered.
    #[serde(default)]
    pub raids_suffered: u32,
    /// Lifetime rival buildings bought out.
    #[serde(default)]
    pub rivals_bought: u32,
    #[serde(default = "default_seq")]
    next_event_seq: u64,
    /// Live transient floating world-space popups (skipped in saves).
    #[serde(skip)]
    pub floating_popups: Vec<FloatingPopup>,
    /// Organic six-stage progression gate (`1..=6`).
    #[serde(default = "default_stage_six")]
    pub unlock_stage: u8,
    /// `true` when this run was launched in Stage-6 sandbox mode.
    #[serde(default)]
    pub sandbox: bool,
    /// Building ID highlighted by the pulsing 3D golden beacon (`Stage 1..=2` only).
    #[serde(default)]
    pub beacon_building_id: Option<u32>,
    /// Active replayable Berlin district scenario.
    #[serde(default)]
    pub scenario: ScenarioId,
    /// Active macro real-estate market phase (`Boom` during Stages 1..=3).
    #[serde(default)]
    pub market_phase: MarketPhase,
    /// Months remaining until the next macro market phase shift.
    #[serde(default = "default_market_months")]
    pub market_months_left: u8,
    /// Outstanding bank credit line balance in EUR.
    #[serde(default)]
    pub loan_balance_eur: i64,
    /// Maximum bank credit line limit in EUR (`60%` of property assets, rounded to `€10k`).
    #[serde(default)]
    pub loan_limit_eur: i64,
    /// Active annual bank loan interest rate percentage (`5..=25`, `1.8x` during margin call).
    #[serde(default = "default_loan_apr")]
    pub loan_apr_pct: u8,
    /// Monthly bank loan interest payment in EUR (interest only).
    #[serde(default)]
    pub monthly_interest_eur: i64,
    /// Total monthly bank debt service in EUR (interest + `3%` principal amortization).
    #[serde(default)]
    pub monthly_debt_service_eur: i64,
    /// `true` when `loan_balance_eur > loan_limit_eur * 115 / 100` (`1.8x` penalty APR).
    #[serde(default)]
    pub margin_call_active: bool,
    /// Total player residential units consuming power/heat.
    #[serde(default)]
    pub power_used: u32,
    /// Total available power/heat unit capacity (`>= power_used` in Stages 1..=3).
    #[serde(default)]
    pub power_capacity: u32,
    /// Remaining months until the binding Act III *Volksentscheid* vote, if active.
    #[serde(default)]
    pub referendum_countdown_months: Option<u8>,
    /// Remaining cooldown months after surviving a *Volksentscheid* vote.
    #[serde(default)]
    pub referendum_cooldown_months: u8,
    /// Active *Zwangsversteigerung* foreclosure auction for a `Neutral` `Altbau`, if any.
    #[serde(default)]
    pub active_auction: Option<ActiveAuction>,
    /// Remaining months before the next *Zwangsversteigerung* auction may trigger.
    #[serde(default = "default_auction_cooldown")]
    pub auction_cooldown_months: u8,
    /// Run-scoped achievement bitmask and lifetime milestone counters.
    #[serde(default)]
    pub achievements: AchievementProgress,
    /// Cumulative `eigenbedarf_cousin` courtroom claims filed this run.
    #[serde(default)]
    pub cousin_claims_used: u8,
    /// `true` once the 56-tile southern landmark reserve (*Tempelhofer Feld* / *Tiergarten* / *Gleisdreieck*) is rezoned.
    #[serde(default)]
    pub reserve_annexed: bool,
    /// Act IV City Planner flags (*Spree-Brücke Ost*, *Stadtentwicklungs-Charta*).
    #[serde(default)]
    pub planner: snapshots::CityPlannerState,
}

const fn default_auction_cooldown() -> u8 {
    12
}

const fn default_market_months() -> u8 {
    DEFAULT_MARKET_PHASE_MONTHS
}

const fn default_loan_apr() -> u8 {
    MarketPhase::Boom.apr_pct()
}

const fn default_stage_six() -> u8 {
    6
}

const fn default_budget_pct() -> u8 {
    DEFAULT_MAINTENANCE_PCT
}

const fn default_seq() -> u64 {
    1
}

impl SimState {
    /// Creates a live animated title-screen diorama state.
    #[must_use]
    pub fn new_title(seed: u64) -> Self {
        let mut state = Self::new_game(Archetype::RentShark, seed);
        state.phase = GamePhase::Title;
        state.speed = 1;
        state.beacon_building_id = None;
        state
    }

    /// Starts a fresh deterministic campaign run for `archetype` and `seed` (`kreuz_kiez`).
    #[must_use]
    pub fn new_game(archetype: Archetype, seed: u64) -> Self {
        Self::new_game_with_scenario(archetype, seed, ScenarioId::KreuzKiez)
    }

    /// Starts a fresh deterministic campaign run for `archetype`, `seed`, and `scenario`.
    #[must_use]
    pub fn new_game_with_scenario(archetype: Archetype, seed: u64, scenario: ScenarioId) -> Self {
        let mut grid = build_scenario_grid(scenario);
        crate::scenarios::apply_seed_variation(&mut grid, seed);
        let mut politics = PoliticsState::new_for_archetype(archetype);
        politics.referendum_pct = 0.0;
        politics.scandal_pct = 0.0;
        let agents = AgentPool::new(seed);
        let initial_stage = u8::from(archetype == Archetype::HonestCoop) + 1;
        let mut state = Self {
            seed,
            tick: SimTick::ZERO,
            revision: 1,
            building_revision: 1,
            phase: GamePhase::Playing,
            archetype,
            speed: 1,
            elapsed_months: 0,
            month_tick: 0,
            cash_eur: archetype.starting_cash_eur(),
            bankrupt_quarters: 0,
            maintenance_pct: DEFAULT_MAINTENANCE_PCT,
            active_tool: ToolMode::Inspect,
            selected_building: None,
            hover_tile: None,
            grid,
            economy: EconomySummary::default(),
            politics,
            active_disaster: None,
            active_court: None,
            active_protest_count: 0,
            disaster_cooldown_months: 2,
            subsidies_claimed_total: 0,
            newspaper: None,
            toasts: Vec::with_capacity(MAX_TOASTS),
            next_toast_id: 1,
            pending_audio: Vec::with_capacity(16),
            pending_vfx: Vec::with_capacity(16),
            rng: Xoshiro256PlusPlus::from_seed(derive_sub_seed(seed, "bg_gameplay", 0)),
            agents,
            difficulty: Difficulty::Standard,
            offshore_eur: 0,
            offshore_cooldown_months: 0,
            rival_dominance_months: 0,
            budget_heating: DEFAULT_MAINTENANCE_PCT,
            budget_transit: DEFAULT_MAINTENANCE_PCT,
            budget_waste: DEFAULT_MAINTENANCE_PCT,
            rival_cash_eur: 18_000,
            rival_buildings: 0,
            rival_net_worth_eur: 0,
            kieze: default_kieze(),
            bonus_hype: 0.0,
            active_dilemma: None,
            dilemma_seen_mask: 0,
            dilemma_cooldown_months: 2,
            delayed_effects: Vec::with_capacity(8),
            active_banter: None,
            active_demand: None,
            demand_cooldown_months: 2,
            ticker_items: Vec::with_capacity(MAX_TICKER_ITEMS),
            history: Vec::with_capacity(MAX_HISTORY_POINTS),
            last_undo: None,
            tutorial_step: 0,
            dilemmas_resolved: 0,
            courts_won: 0,
            courts_lost: 0,
            raids_suffered: 0,
            rivals_bought: 0,
            next_event_seq: 1,
            floating_popups: Vec::with_capacity(24),
            unlock_stage: initial_stage,
            sandbox: false,
            beacon_building_id: None,
            scenario,
            market_phase: MarketPhase::Boom,
            market_months_left: DEFAULT_MARKET_PHASE_MONTHS,
            loan_balance_eur: 0,
            loan_limit_eur: 0,
            loan_apr_pct: MarketPhase::Boom.apr_pct(),
            monthly_interest_eur: 0,
            monthly_debt_service_eur: 0,
            margin_call_active: false,
            power_used: 0,
            power_capacity: 0,
            referendum_countdown_months: None,
            referendum_cooldown_months: 0,
            active_auction: None,
            auction_cooldown_months: default_auction_cooldown(),
            achievements: AchievementProgress::default(),
            cousin_claims_used: 0,
            reserve_annexed: false,
            planner: snapshots::CityPlannerState::default(),
        };
        state.emit_ticker("ticker_welcome", 0, "");
        state.emit_banter(AdvisorId::Hebel, "banter_welcome", 0, "");
        state.recompute_derived();
        let target = state.desired_crowd_target();
        state.agents.populate_for_target(&state.grid, target);
        state
    }

    /// Constructs a `SimState` from a custom [`CityGrid`] (used by presets).
    #[must_use]
    pub(crate) fn from_custom_grid(
        grid: CityGrid,
        archetype: Archetype,
        seed: u64,
        phase: GamePhase,
        elapsed_months: u32,
        cash_eur: i64,
    ) -> Self {
        let politics = PoliticsState::new_for_archetype(archetype);
        let mut state = Self {
            seed,
            tick: SimTick::ZERO,
            revision: 1,
            building_revision: 1,
            phase,
            archetype,
            speed: 1,
            elapsed_months,
            month_tick: 0,
            cash_eur,
            bankrupt_quarters: 0,
            maintenance_pct: DEFAULT_MAINTENANCE_PCT,
            active_tool: ToolMode::Inspect,
            selected_building: None,
            hover_tile: None,
            grid,
            economy: EconomySummary::default(),
            politics,
            active_disaster: None,
            active_court: None,
            active_protest_count: 0,
            disaster_cooldown_months: 2,
            subsidies_claimed_total: 0,
            newspaper: None,
            toasts: Vec::with_capacity(MAX_TOASTS),
            next_toast_id: 1,
            pending_audio: Vec::with_capacity(16),
            pending_vfx: Vec::with_capacity(16),
            rng: Xoshiro256PlusPlus::from_seed(derive_sub_seed(seed, "bg_gameplay", 0)),
            agents: AgentPool::new(seed),
            difficulty: Difficulty::Standard,
            offshore_eur: 0,
            offshore_cooldown_months: 0,
            rival_dominance_months: 0,
            budget_heating: DEFAULT_MAINTENANCE_PCT,
            budget_transit: DEFAULT_MAINTENANCE_PCT,
            budget_waste: DEFAULT_MAINTENANCE_PCT,
            rival_cash_eur: 24_000,
            rival_buildings: 0,
            rival_net_worth_eur: 0,
            kieze: default_kieze(),
            bonus_hype: 0.0,
            active_dilemma: None,
            dilemma_seen_mask: 0,
            dilemma_cooldown_months: 1,
            delayed_effects: Vec::with_capacity(8),
            active_banter: None,
            active_demand: None,
            demand_cooldown_months: 1,
            ticker_items: Vec::with_capacity(MAX_TICKER_ITEMS),
            history: Vec::with_capacity(MAX_HISTORY_POINTS),
            last_undo: None,
            tutorial_step: 3,
            dilemmas_resolved: 0,
            courts_won: 0,
            courts_lost: 0,
            raids_suffered: 0,
            rivals_bought: 0,
            next_event_seq: 1,
            floating_popups: Vec::with_capacity(24),
            unlock_stage: 6,
            sandbox: false,
            beacon_building_id: None,
            scenario: ScenarioId::KreuzKiez,
            market_phase: MarketPhase::Boom,
            market_months_left: DEFAULT_MARKET_PHASE_MONTHS,
            loan_balance_eur: 0,
            loan_limit_eur: 0,
            loan_apr_pct: MarketPhase::Boom.apr_pct(),
            monthly_interest_eur: 0,
            monthly_debt_service_eur: 0,
            margin_call_active: false,
            power_used: 0,
            power_capacity: 0,
            referendum_countdown_months: None,
            referendum_cooldown_months: 0,
            active_auction: None,
            auction_cooldown_months: default_auction_cooldown(),
            achievements: AchievementProgress::default(),
            cousin_claims_used: 0,
            reserve_annexed: false,
            planner: snapshots::CityPlannerState::default(),
        };
        state.recompute_derived();
        let target = state.desired_crowd_target();
        state.agents.populate_for_target(&state.grid, target);
        state
    }

    /// Returns the 1-based month number since run start (`1` on Year 1 Month 1).
    #[inline]
    #[must_use]
    pub const fn month_number(&self) -> u32 {
        self.elapsed_months.saturating_add(1)
    }

    /// Returns the 1-based calendar year.
    #[inline]
    #[must_use]
    pub fn year(&self) -> u16 {
        let y = self.elapsed_months / u32::from(MONTHS_PER_YEAR) + 1;
        u16::try_from(y).unwrap_or(u16::MAX)
    }

    /// Returns the 1-based calendar month (`1..=12`).
    #[inline]
    #[must_use]
    pub fn month_of_year(&self) -> u8 {
        let m = self.elapsed_months % u32::from(MONTHS_PER_YEAR) + 1;
        u8::try_from(m).unwrap_or(1)
    }

    /// Returns effective district unrest (`0.0..=100.0`) combining structural and transient unrest.
    #[inline]
    #[must_use]
    pub fn effective_unrest_pct(&self) -> f32 {
        (self.economy.avg_unrest_pct + self.politics.transient_unrest).clamp(0.0, 100.0)
    }

    /// Returns `true` when `bvx_strike` is currently active.
    #[inline]
    #[must_use]
    pub fn is_strike_active(&self) -> bool {
        self.active_disaster
            .as_ref()
            .is_some_and(|d| d.kind == DisasterKind::BvxStrike)
    }

    /// Returns the current autonomous agent render samples.
    #[inline]
    #[must_use]
    pub fn agent_samples(&self) -> &[AgentRenderSample] {
        self.agents.samples()
    }

    /// Drains and returns all queued audio cues.
    pub fn drain_audio(&mut self) -> Vec<AudioCue> {
        core::mem::take(&mut self.pending_audio)
    }

    /// Drains and returns all queued 3D VFX events.
    pub fn drain_vfx(&mut self) -> Vec<SimVfxEvent> {
        core::mem::take(&mut self.pending_vfx)
    }

    /// Updates the hovered tile coordinate and bumps `revision` when it changes.
    pub fn set_hover_tile(&mut self, tile: Option<TileCoord>) {
        let clamped = tile.filter(|t| t.in_bounds());
        if self.hover_tile != clamped {
            self.hover_tile = clamped;
            self.bump_revision();
        }
    }

    /// Advances the simulation by exactly one fixed `60 Hz` tick.
    pub fn step_tick(&mut self) {
        self.tick = self.tick.next();
        self.decay_toasts();
        self.decay_v2_ephemeral();

        if self.phase == GamePhase::Title {
            self.agents.step_tick(false);
            return;
        }

        if !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            self.agents.step_tick(self.is_strike_active());
            return;
        }

        let upgrade_step = self.upgrade_tick_increment();
        let upgrades_changed = self.advance_upgrades(upgrade_step);
        if upgrades_changed {
            self.recompute_derived();
            self.advance_progression();
            self.bump_building_revision();
        }

        self.month_tick = self.month_tick.saturating_add(1);
        if self.month_tick >= TICKS_PER_MONTH {
            self.month_tick = 0;
            self.complete_month(true);
        } else if self.month_tick.is_multiple_of(12) {
            self.bump_revision();
        }

        if self.tick.0.is_multiple_of(45) {
            self.emit_pipe_burst_steam();
        }

        self.agents.step_tick(self.is_strike_active());
    }

    /// Advances one full month directly without stepping visual agent physics.
    ///
    /// Used by headless balance tournaments; produces identical economic and political outcomes
    /// because [`AgentPool`] uses a strictly isolated RNG sub-seed.
    pub fn step_fast_month(&mut self) {
        if !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            return;
        }
        let ticks_needed = TICKS_PER_MONTH.saturating_sub(self.month_tick);
        self.tick = self.tick.advance(u64::from(ticks_needed));
        let upgrade_step = self.upgrade_tick_increment().saturating_mul(ticks_needed);
        let _changed = self.advance_upgrades(upgrade_step);
        self.month_tick = 0;
        self.complete_month(false);
    }

    fn upgrade_tick_increment(&self) -> u32 {
        let turbo = self.politics.decree_flags().buerokratie_turbo;
        let strike = self.is_strike_active();
        if turbo && !strike {
            2
        } else if strike && !turbo {
            u32::from((self.tick.0 & 1) == 1)
        } else {
            1
        }
    }

    fn advance_upgrades(&mut self, step: u32) -> bool {
        if step == 0 {
            return false;
        }
        let mut completed = Vec::new();
        for bldg in &mut self.grid.buildings {
            if bldg.condition == BuildingCondition::Upgrading {
                bldg.upgrade_ticks_left = bldg.upgrade_ticks_left.saturating_sub(step);
                if bldg.upgrade_ticks_left == 0 {
                    bldg.condition = BuildingCondition::Normal;
                    bldg.luxury = true;
                    bldg.condition_pct = 100;
                    completed.push(tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h));
                }
            }
        }
        if completed.is_empty() {
            return false;
        }
        for pos in completed {
            self.pending_vfx.push(SimVfxEvent::GoldBurst {
                x: pos.x,
                y: 5.5,
                z: pos.z,
                scale: 1.15,
            });
        }
        self.push_audio(AudioCue::UpgradeDone);
        self.push_toast("renovation_done", 0, ToastSeverity::Success);
        true
    }

    fn complete_month(&mut self, sync_agents: bool) {
        self.recompute_derived();
        let net = self.economy.monthly_net_eur;
        crate::achievements::record_monthly_progress(self);
        let amort = compute_monthly_amortization_eur(self.loan_balance_eur);
        let audio_start = self.pending_audio.len();
        self.cash_eur = self.cash_eur.saturating_add(net);
        if amort > 0 {
            self.loan_balance_eur = self.loan_balance_eur.saturating_sub(amort);
        }

        for bldg in &mut self.grid.buildings {
            if matches!(
                bldg.condition,
                BuildingCondition::Squatted
                    | BuildingCondition::PipeBurst
                    | BuildingCondition::LizardFrozen
            ) {
                bldg.condition_age_months = bldg.condition_age_months.saturating_add(1);
            } else {
                bldg.condition_age_months = 0;
            }
        }

        self.elapsed_months = self.elapsed_months.saturating_add(1);
        let month_num = self.month_number();
        self.step_monthly_politics(month_num);
        if self.unlock_stage >= 5 {
            self.step_disasters(month_num);
        }
        self.step_v5_month(month_num);
        self.step_v2_month(month_num, sync_agents);
        self.step_cash_front_laundering();
        self.recompute_derived();

        if self
            .elapsed_months
            .is_multiple_of(u32::from(MONTHS_PER_QUARTER))
        {
            self.step_quarterly_settlement(sync_agents);
        }
        self.maybe_roll_annual_boardroom_pivot(false);

        self.advance_progression();
        self.evaluate_end_conditions();
        let _unlocked = crate::achievements::evaluate_achievements(self);
        self.emit_monthly_payday_feedback(net, audio_start);

        if sync_agents {
            let target = self.desired_crowd_target();
            self.agents.sync_counts(&self.grid, target);
        }
        self.bump_revision();
    }

    fn step_monthly_politics(&mut self, month_num: u32) {
        if self.unlock_stage < 4 {
            for cd in &mut self.politics.subsidy_cooldowns {
                *cd = cd.saturating_sub(1);
            }
            self.politics.referendum_pct = self.politics.referendum_pct.clamp(0.0, 25.0);
            self.politics.scandal_pct = 0.0;
            self.politics.transient_unrest = 0.0;
            self.active_protest_count = 0;
            return;
        }
        let squatted_count = self
            .grid
            .count_player_condition(BuildingCondition::Squatted);
        let creative_count = self.grid.count_player_creative_venues();
        let vacation_count = u32::try_from(
            self.grid
                .buildings
                .iter()
                .filter(|b| b.owner == BuildingOwner::Player && b.vacation_rental)
                .count(),
        )
        .unwrap_or(0);
        let kultur_shield = self.politics.subsidy_cooldowns[3] > 0;
        let kiez_fx = step_kiez_displacement(&mut self.kieze, kultur_shield);
        let has_oma = self.has_oma_erna();
        let tier_ref = 1.0 + f32::from(self.planner.empire_tier) * 0.10;
        let ref_mult = if self.unlock_stage == 4 {
            self.difficulty.referendum_mult() * 0.5 * tier_ref
        } else {
            self.difficulty.referendum_mult() * tier_ref
        };
        let vac_scandal_per = if self.has_pivot(crate::ids::BoardroomPivotId::AirbnbSchattenflotte)
        {
            4.5
        } else {
            2.5
        };
        let microlofts_count = self.count_player_microlofts();
        self.politics.step_month(PoliticsMonthInput {
            archetype: self.archetype,
            month_number: month_num,
            avg_unrest_pct: self.economy.avg_unrest_pct,
            avg_hype_pct: self.economy.avg_hype_pct,
            avg_rent_eur_sqm: self.economy.avg_rent_eur_sqm,
            squatted_count,
            active_protest_count: self.active_protest_count,
            creative_venue_count: creative_count,
            vacation_scandal_delta: u32_to_f32(vacation_count)
                .mul_add(vac_scandal_per, u32_to_f32(microlofts_count) * 2.0),
            referendum_mult: ref_mult,
            kiez_creatives_drain: kiez_fx.creatives_drain,
            kiez_investors_delta: kiez_fx.investors_delta,
            has_oma_erna: has_oma,
        });
        if self.has_pivot(crate::ids::BoardroomPivotId::EigenbedarfKanzlei) {
            let ten = self.politics.approval(FactionId::Tenants);
            if ten > 50.0 {
                self.politics
                    .adjust_approval(FactionId::Tenants, 50.0 - ten);
            }
        }
    }

    fn step_disasters(&mut self, month_num: u32) {
        if let Some(disaster) = &mut self.active_disaster {
            if disaster.months_left <= 1 {
                self.active_disaster = None;
                self.disaster_cooldown_months = self.next_disaster_cooldown();
            } else {
                disaster.months_left = disaster.months_left.saturating_sub(1);
            }
            return;
        }

        if self.disaster_cooldown_months > 0 {
            self.disaster_cooldown_months = self.disaster_cooldown_months.saturating_sub(1);
            return;
        }

        let has_target = self.pick_normal_residential_id(false).is_some();
        let has_upgrading = self
            .grid
            .count_player_condition(BuildingCondition::Upgrading)
            > 0;
        let unrest_pct = self.effective_unrest_pct();
        let rolled = roll_monthly_disaster(
            &mut self.rng,
            DisasterRollInput {
                month_number: month_num,
                maintenance_pct: self.maintenance_pct,
                unrest_pct,
                hype_pct: self.economy.avg_hype_pct,
                avg_rent_eur_sqm: self.economy.avg_rent_eur_sqm,
                has_target_residential: has_target,
                has_upgrading,
            },
        );
        if let Some(kind) = rolled {
            self.trigger_disaster(kind);
        }
    }

    /// Triggers a specific [`DisasterKind`] deterministically (used by monthly pacing, presets, and tests).
    pub fn trigger_disaster(&mut self, kind: DisasterKind) {
        let mut target_x = RATHAUS_ORIGIN_X;
        let mut target_z = RATHAUS_ORIGIN_Z + 2;

        match kind {
            DisasterKind::SquatterWave => {
                if let Some(id) = self.pick_normal_residential_id(true)
                    && let Some(bldg) = self.grid.building_mut(id)
                {
                    bldg.condition = BuildingCondition::Squatted;
                    target_x = bldg.x;
                    target_z = bldg.z;
                    self.bump_building_revision();
                }
            }
            DisasterKind::PipeBurstRain => {
                if let Some(id) = self.pick_normal_residential_id(false)
                    && let Some(bldg) = self.grid.building_mut(id)
                {
                    bldg.condition = BuildingCondition::PipeBurst;
                    target_x = bldg.x;
                    target_z = bldg.z;
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.pending_vfx.push(SimVfxEvent::SteamPlume {
                        x: pos.x,
                        y: 1.5,
                        z: pos.z,
                    });
                    self.bump_building_revision();
                }
                self.push_audio(AudioCue::PipeBurst);
            }
            DisasterKind::SandLizard => {
                if let Some(id) = self.pick_normal_residential_id(false)
                    && let Some(bldg) = self.grid.building_mut(id)
                {
                    bldg.condition = BuildingCondition::LizardFrozen;
                    target_x = bldg.x;
                    target_z = bldg.z;
                    self.bump_building_revision();
                }
            }
            DisasterKind::ExpropriationRally => {
                self.active_protest_count = self.active_protest_count.saturating_add(1).min(4);
                self.politics.transient_unrest = (self.politics.transient_unrest + 8.0).min(60.0);
                self.push_audio(AudioCue::ProtestWhistle);
            }
            DisasterKind::BvxStrike => {
                self.politics.transient_unrest = (self.politics.transient_unrest + 4.0).min(60.0);
            }
            DisasterKind::RentFreeze => {
                self.politics.adjust_approval(FactionId::Tenants, 5.0);
                self.politics.adjust_approval(FactionId::Investors, -6.0);
            }
            DisasterKind::StreetFestival => {
                self.politics.adjust_approval(FactionId::Creatives, 6.0);
            }
        }

        self.active_disaster = Some(make_disaster(kind, target_x, target_z, self.archetype));
        self.push_audio(AudioCue::DisasterAlert);
        self.push_toast("disaster_started", 0, ToastSeverity::Warning);
        self.bump_revision();
    }

    fn pick_normal_residential_id(&mut self, exclude_kiez_maezen: bool) -> Option<BuildingId> {
        let kiez_maezen =
            exclude_kiez_maezen && self.has_pivot(crate::ids::BoardroomPivotId::KiezMaezen);
        let mut candidates = Vec::new();
        for bldg in &self.grid.buildings {
            if bldg.kind.is_residential()
                && bldg.owner == BuildingOwner::Player
                && bldg.kind != BuildingKind::MegaTower
                && !bldg.has_oma_erna
                && !(kiez_maezen && bldg.tenant_group == crate::ids::TenantGroup::Locals)
                && bldg.condition == BuildingCondition::Normal
            {
                candidates.push(bldg.id);
            }
        }
        if candidates.is_empty() {
            return None;
        }
        let idx = self.rng.range_usize(0, candidates.len() - 1);
        candidates.get(idx).copied()
    }

    pub(super) fn evaluate_end_conditions(&mut self) {
        if self.phase != GamePhase::Playing {
            return;
        }
        let has_mega = self.grid.count_player_kind(BuildingKind::MegaTower) > 0;
        let (target_eur, target_rent) = self.victory_targets();
        let financial_win = self.economy.net_worth_eur >= target_eur
            && self.economy.avg_rent_eur_sqm >= target_rent;
        if has_mega || financial_win {
            self.mark_current_borough_conquered();
            self.phase = GamePhase::Victory;
            self.newspaper = Some(self.build_newspaper(
                if has_mega {
                    "victory_tower"
                } else {
                    "victory_wealth"
                },
                "victory",
            ));
            self.push_audio(AudioCue::VictoryFanfare);
            self.bump_revision();
            return;
        }

        if self.archetype == Archetype::HonestCoop
            && self.unlock_stage >= 5
            && self.elapsed_months >= SAINT_VICTORY_MONTHS
            && self.politics.approval(FactionId::Tenants) >= 85.0
            && self.cash_eur >= 0
        {
            self.mark_current_borough_conquered();
            self.phase = GamePhase::VictorySaint;
            self.newspaper = Some(self.build_newspaper("victory_saint", "victory_saint"));
            self.push_audio(AudioCue::VictoryFanfare);
            self.bump_revision();
            return;
        }

        if self.politics.referendum_pct >= 100.0 {
            if self.offshore_eur >= OFFSHORE_TARGET_EUR {
                self.trigger_offshore_victory();
                return;
            }
            self.phase = GamePhase::DefeatExpropriated;
            self.newspaper =
                Some(self.build_newspaper("defeat_expropriated", "defeat_expropriated"));
            self.push_audio(AudioCue::DefeatTrombone);
            self.bump_revision();
            return;
        }

        if self.rival_dominance_months >= 6 {
            self.phase = GamePhase::DefeatExpropriated;
            self.newspaper =
                Some(self.build_newspaper("defeat_expropriated", "defeat_expropriated"));
            self.push_toast("rival_takeover", 0, ToastSeverity::Danger);
            self.push_audio(AudioCue::DefeatTrombone);
            self.bump_revision();
            return;
        }

        if self.bankrupt_quarters >= BANKRUPTCY_QUARTERS_LIMIT {
            self.phase = GamePhase::DefeatBankrupt;
            let key = if self.archetype == Archetype::HonestCoop {
                "defeat_bankrupt_coop"
            } else {
                "defeat_bankrupt"
            };
            self.newspaper = Some(self.build_newspaper(key, key));
            self.push_audio(AudioCue::DefeatTrombone);
            self.bump_revision();
        }
    }

    pub(super) fn build_newspaper(&self, headline_key: &str, sub_key: &str) -> NewspaperSnapshot {
        NewspaperSnapshot {
            headline_key: String::from(headline_key),
            sub_key: String::from(sub_key),
            final_net_worth: self.economy.net_worth_eur,
            final_rent: self.economy.avg_rent_eur_sqm,
            months_survived: self.elapsed_months,
            superblocks: self.grid.count_player_superblocks(),
            subsidies_claimed: self.subsidies_claimed_total,
        }
    }

    /// Returns `true` when the player currently owns *Oma Erna*'s protected 1904 lease block.
    #[must_use]
    pub fn has_oma_erna(&self) -> bool {
        self.grid
            .buildings
            .iter()
            .any(|b| b.owner == BuildingOwner::Player && b.has_oma_erna)
    }

    /// Returns the 3-act campaign chapter (`1`: M1..=6, `2`: M7..=16, `3`: M17+).
    #[inline]
    #[must_use]
    pub const fn act(&self) -> u8 {
        let m = self.month_number();
        if m <= 6 {
            1
        } else if m <= 16 {
            2
        } else {
            3
        }
    }

    /// Builds the current [`EconomyContext`] snapshot for valuation and rent preview queries.
    #[must_use]
    pub(super) fn economy_context(&self) -> EconomyContext {
        let cfg = scenario_config(self.scenario);
        EconomyContext {
            archetype: self.archetype,
            maintenance_pct: self.maintenance_pct,
            budget_heating: self.budget_heating,
            budget_transit: self.budget_transit,
            budget_waste: self.budget_waste,
            elapsed_months: self.elapsed_months,
            active_disaster: self.active_disaster.as_ref().map(|d| d.kind),
            decrees: self.politics.decree_flags(),
            cash_eur: self.cash_eur,
            decree_monthly_cost_eur: self.politics.decree_monthly_cost_eur(self.archetype),
            kieze: self.kieze,
            bonus_hype: self.bonus_hype,
            has_oma_erna: self.has_oma_erna(),
            difficulty_upkeep_bps: self.difficulty.upkeep_bps(),
            difficulty_rent_mult: self.difficulty.rent_mult(),
            difficulty_unrest_mult: self.difficulty.unrest_mult(),
            market_phase: if self.unlock_stage >= 4 {
                self.market_phase
            } else {
                MarketPhase::Boom
            },
            scenario_hype_offset: cfg.base_hype_offset,
            scenario_unrest_mult: cfg.unrest_mult,
            unlock_stage: self.unlock_stage,
            kultur_shield_active: self.politics.subsidy_cooldowns[3] > 0,
            loan_balance_eur: self.loan_balance_eur,
            monthly_interest_eur: self.monthly_interest_eur,
            mutator: self.planner.mutator,
            boroughs_conquered_mask: self.planner.boroughs_conquered_mask,
            pivots_mask: self.planner.pivots_mask,
        }
    }

    /// Recomputes road connectivity, utility coverage, Kiez identities, hype, unrest, and totals.
    pub fn recompute_derived(&mut self) {
        self.grid.recompute_networks();
        let (power_used, power_capacity) = compute_power_stats(&self.grid, self.unlock_stage);
        self.power_used = power_used;
        self.power_capacity = power_capacity;
        if self.unlock_stage < 4 {
            // City grid covers Stage 1..=3 so new players never see unpowered warnings early.
            for cell in &mut self.grid.tiles {
                cell.powered = true;
            }
            for bldg in &mut self.grid.buildings {
                bldg.powered = true;
            }
        } else {
            apply_power_capacity_overload(&mut self.grid, self.unlock_stage, power_capacity);
        }
        let mut ctx = self.economy_context();
        ctx.monthly_interest_eur = 0;
        self.economy = recompute_economy(&mut self.grid, ctx);
        self.refresh_loan_metrics();
        recompute_kieze(&mut self.kieze, &self.grid);
        let rival = summarize_rival(&self.grid, self.rival_cash_eur);
        self.rival_buildings = rival.count;
        self.rival_net_worth_eur = rival.net_worth_eur;
        self.refresh_beacon();
    }

    /// Computes desired autonomous crowd sizes from the current district state.
    #[must_use]
    pub fn desired_crowd_target(&self) -> CrowdTarget {
        compute_crowd_target(
            &self.grid,
            self.active_protest_count,
            self.is_strike_active(),
        )
    }

    fn emit_pipe_burst_steam(&mut self) {
        for bldg in &self.grid.buildings {
            if bldg.condition == BuildingCondition::PipeBurst {
                let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                self.pending_vfx.push(SimVfxEvent::SteamPlume {
                    x: pos.x,
                    y: 1.6,
                    z: pos.z,
                });
            }
        }
    }

    fn decay_toasts(&mut self) {
        let mut changed = false;
        self.toasts.retain_mut(|t| {
            if t.ttl_ticks <= 1 {
                changed = true;
                false
            } else {
                t.ttl_ticks = t.ttl_ticks.saturating_sub(1);
                true
            }
        });
        if changed {
            self.bump_revision();
        }
    }

    pub(super) fn push_toast(&mut self, key: &str, param_i64: i64, severity: ToastSeverity) {
        let id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.saturating_add(1);
        if self.toasts.len() >= MAX_TOASTS {
            self.toasts.remove(0);
        }
        self.toasts.push(ToastItem {
            id,
            key: String::from(key),
            param_i64,
            severity,
            ttl_ticks: TOAST_TTL_TICKS,
        });
    }

    pub(super) fn push_audio(&mut self, cue: AudioCue) {
        if self.pending_audio.len() < 32 {
            self.pending_audio.push(cue);
        }
    }

    pub(super) const fn bump_revision(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    pub(super) const fn bump_building_revision(&mut self) {
        self.building_revision = self.building_revision.saturating_add(1);
        self.revision = self.revision.saturating_add(1);
    }

    /// Returns `true` when all key numeric fields and agent positions are strictly finite.
    #[must_use]
    pub fn is_finite_and_valid(&self) -> bool {
        self.grid.is_consistent()
            && self.politics.is_valid()
            && self.agents.is_valid()
            && self.economy.avg_rent_eur_sqm.is_finite()
            && self.economy.avg_hype_pct.is_finite()
            && self.economy.avg_unrest_pct.is_finite()
    }
}
