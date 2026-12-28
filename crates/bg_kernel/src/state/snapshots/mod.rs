//! Strongly typed command, VFX event, HUD snapshot, and versioned save DTOs.

use serde::{Deserialize, Serialize};

use crate::{
    events::JudgeQuirk,
    ids::{
        AdvisorId, Archetype, AudioCue, BuildingCondition, BuildingKind, BuildingOwner, CameraMode,
        CourtAppealAction, CourtyardSpec, Difficulty, DisasterKind, FactionId, GamePhase,
        HeatmapMode, KiezId, KiezIdentity, LightingMood, MarketPhase, ProtestMethod, RentTier,
        ScenarioId, TenantGroup, ToastSeverity, ToolMode, WorldPinKind,
    },
};

/// JSON-tagged player command mirroring `docs/CONTRACTS.md` §3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum SimCommand {
    /// Starts a new campaign run with the chosen landlord archetype and seed.
    StartGame {
        /// Selected landlord archetype.
        archetype: Archetype,
        /// Deterministic 64-bit world seed.
        seed: u64,
        /// When `true`, starts in Stage-6 sandbox mode with everything unlocked.
        #[serde(default)]
        sandbox: bool,
        /// Selected replayable Berlin district scenario.
        #[serde(default)]
        scenario: ScenarioId,
        /// Optional replayability run challenge mutator.
        #[serde(default)]
        mutator: crate::ids::RunMutator,
    },
    /// Restarts the current run with the same archetype and incremented seed.
    Restart,
    /// Transitions from [`GamePhase::Victory`] into [`GamePhase::Endless`].
    ContinueEndless,
    /// Sets simulation speed multiplier (`0 = paused`, `1..=3`).
    SetSpeed {
        /// Desired speed (`0..=3`).
        speed: u8,
    },
    /// Selects the active dock interaction tool.
    SetTool {
        /// Desired tool mode.
        tool: ToolMode,
    },
    /// Sets the infrastructure maintenance slider (`40..=120`).
    SetMaintenance {
        /// Maintenance percentage (`40..=120`).
        percent: u8,
    },
    /// Selects an existing building by numeric ID.
    SelectBuilding {
        /// Building ID.
        id: u32,
    },
    /// Clears the current building selection.
    ClearSelection,
    /// Dispatches the active [`ToolMode`] at tile `(x, z)`.
    TileAction {
        /// Tile column (`0..16`).
        x: u8,
        /// Tile row (`0..16`).
        z: u8,
    },
    /// Executes a `2x1` or `2x2` super-block merge anchored at `(x, z)`.
    MergePreviewOrExec {
        /// North-west anchor column.
        x: u8,
        /// North-west anchor row.
        z: u8,
        /// Width (`2`).
        w: u8,
        /// Depth (`1` or `2`).
        h: u8,
    },
    /// Updates the rent pricing tier on a residential building.
    SetRentTier {
        /// Building ID.
        id: u32,
        /// Desired rent tier.
        tier: RentTier,
    },
    /// Initiates `Luxussanierung` renovation on a residential building.
    LuxuryRenovate {
        /// Building ID.
        id: u32,
    },
    /// Toggles the birch-stool `Moebliert` loophole on a residential building.
    ToggleFurnishedLoophole {
        /// Building ID.
        id: u32,
    },
    /// Repairs a `PipeBurst` or clears a `LizardFrozen` stop-work order.
    RepairBuilding {
        /// Building ID.
        id: u32,
    },
    /// Demolishes a building by ID (if demolishable).
    DemolishBuilding {
        /// Building ID.
        id: u32,
    },
    /// Claims an available Berlin Senate subsidy by slug.
    ClaimSubsidy {
        /// Canonical subsidy slug (e.g. `"klima_fassade"`).
        subsidy_id: String,
    },
    /// Enacts or repeals a satirical decree by slug.
    ToggleDecree {
        /// Canonical decree slug (e.g. `"moeblierungs_trick"`).
        decree_id: String,
    },
    /// Opens an *Amtsgericht* eviction lawsuit against a squatted building.
    OpenCourtCase {
        /// Squatted building ID.
        building_id: u32,
    },
    /// Resolves the open courtroom case using claim index `0`, `1`, or `2`.
    ResolveCourtChoice {
        /// Claim index (`0..=2`).
        choice_index: u8,
    },
    /// Disperses an active protest rally with the chosen method.
    ResolveProtest {
        /// Dispersal method.
        method: ProtestMethod,
    },
    /// Resolves the active disaster using choice `0` or `1`.
    ResolveDisaster {
        /// Choice index (`0..=1`).
        choice_index: u8,
    },
    /// Dismisses a ticker toast by ID.
    DismissTickerToast {
        /// Toast ID.
        toast_id: u32,
    },
    /// Toggles *Ferienwohnung* vacation rental on a player residential building (`+85%` revenue, raid risk).
    ToggleVacationRental {
        /// Building ID.
        id: u32,
    },
    /// Toggles *Waerme drosseln* heat throttling (`-50%` upkeep, `+unrest`, `+2.5x` burst risk).
    ToggleThrottleHeat {
        /// Building ID.
        id: u32,
    },
    /// Hostile takeover of a rival *`ImmoRex` AG* building.
    BuyoutRival {
        /// Rival building ID.
        id: u32,
    },
    /// Plants a *Laermgutachten* / *Zauneidechse* rumor on a rival building (`4,500 EUR`, `-30%` buyout).
    SabotageRival {
        /// Rival building ID.
        id: u32,
    },
    /// Sets the three independent infrastructure budget sliders (`40..=120`).
    SetInfraBudgets {
        /// Heating budget percentage (`40..=120`).
        heating: u8,
        /// Transit budget percentage (`40..=120`).
        transit: u8,
        /// Waste/sanitation budget percentage (`40..=120`).
        waste: u8,
    },
    /// Resolves the active branching narrative dilemma using choice `0`, `1`, or `2`.
    ResolveDilemma {
        /// Choice index (`0..=2`).
        choice_index: u8,
    },
    /// Resolves Round 2 of an *Amtsgericht* courtroom duel after a rebuttal.
    CourtAppealOrSettle {
        /// Appeal or settlement action.
        action: CourtAppealAction,
    },
    /// Skims liquid company cash into the personal *Zuerich-Spree* Swiss Bank account (`+scandal`).
    SkimToOffshore {
        /// Amount to skim in EUR (e.g. `10_000`).
        amount_eur: i64,
    },
    /// Triggers the `victory_offshore` (*Goldener Fallschirm*) ending when `offshore_eur >= 250_000`.
    FleeToOffshore,
    /// Reverses the last single building placement within `180` ticks for a full refund.
    UndoLastBuild,
    /// Dismisses the 3-step opening tutorial card (`tutorial_step = 3`).
    DismissTutorial,
    /// Updates the campaign difficulty preset (`relaxed`, `standard`, `berlin_hell`).
    SetDifficulty {
        /// Selected difficulty.
        difficulty: Difficulty,
    },
    /// Idempotent silent `tile_action` for click-drag road/building painting (ignores occupied tiles).
    PaintTile {
        /// Tile column (`0..16`).
        x: u8,
        /// Tile row (`0..16`).
        z: u8,
    },
    /// Buys a `BuildingOwner::Neutral` building (valid from Stage 2 onward).
    BuyNeutral {
        /// Neutral building ID.
        id: u32,
    },
    /// Sells a player-owned building back to `BuildingOwner::Neutral` for `75%` of value.
    SellBuilding {
        /// Player building ID.
        id: u32,
    },
    /// Sets `heating = transit = waste = percent` cleanly in a single stance click.
    SetAllInfraStance {
        /// Target budget percentage (`40..=120`, typically `50`, `85`, or `115`).
        percent: u8,
    },
    /// Assigns the target tenant demographic on a player residential building (Stage 2+).
    SetTenantGroup {
        /// Building ID.
        id: u32,
        /// Target tenant demographic.
        group: TenantGroup,
    },
    /// Picks or switches the courtyard specialization on a merged super-block (Stage 3+).
    SetCourtyardSpec {
        /// Super-block building ID.
        id: u32,
        /// Desired courtyard specialization.
        spec: CourtyardSpec,
    },
    /// Draws `amount_eur` from the bank credit line (Stage 4+).
    TakeLoan {
        /// Amount to borrow in EUR.
        amount_eur: i64,
    },
    /// Repays up to `amount_eur` of the outstanding bank credit line.
    RepayLoan {
        /// Amount to repay in EUR.
        amount_eur: i64,
    },
    /// Raises the bid by `+min_increment_eur` (`+€2k`) in the active *Zwangsversteigerung*.
    AuctionBid,
    /// Passes on the active *Zwangsversteigerung* (conceding the `Altbau` to *`ImmoRex` AG*).
    AuctionPass,
    /// Executes a 1-click Tropico-style Berlin faction lobby action (Stage 4+, 3-month cooldown).
    LobbyFaction {
        /// Target Berlin faction to lobby.
        faction: FactionId,
    },
    /// Irreversibly rezones and annexes the 56-tile protected southern landmark reserve (Stage 4+, `>= 70%` Senate).
    AnnexReserve,
    /// Commissions the 3rd Spree bridge (*Spree-Brücke Ost*, `x = 17`, Stage 5+, `>= 65%` Senate).
    BuildEastBridge,
    /// Enacts the *Stadtentwicklungs-Charta* (Stage 6+ / Endless, `>= 75%` Senate): unlocks park
    /// rezoning and `-35%` Road / U-Bahn civic planning costs.
    ClaimCityCharter,
    /// Expands the player's empire into another Berlin borough carrying war chest & conquered prestige.
    ExpandToBorough {
        /// Target Berlin district scenario.
        scenario: ScenarioId,
    },
    /// Locks in one of the 3 offered annual *Geschäftsmodell* (Boardroom Pivot) strategies.
    SelectBoardroomPivot {
        /// Selected permanent build-defining pivot.
        pivot: crate::ids::BoardroomPivotId,
    },
}

/// Lightweight 3D diorama VFX event emitted by the kernel for `bg_render`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SimVfxEvent {
    /// Cream dust puff emitted when placing a building or road.
    DustBurst {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
        /// Uniform visual scale.
        scale: f32,
    },
    /// Golden sparkle cubes emitted on upgrade completion or subsidy payout.
    GoldBurst {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
        /// Uniform visual scale.
        scale: f32,
    },
    /// Dramatic dust-and-gold burst covering a merged super-block footprint.
    MergeBurst {
        /// World center `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World center `Z` in meters.
        z: f32,
        /// Footprint width in meters.
        w: f32,
        /// Footprint depth in meters.
        h: f32,
    },
    /// Rubble puff emitted on demolition.
    DemolishRubble {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
        /// Uniform visual scale.
        scale: f32,
    },
    /// Rising white steam plume on a burst pipe.
    SteamPlume {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
    },
    /// Courtroom verdict burst above a disputed building.
    CourtConfetti {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
        /// `true` when the landlord won the eviction case.
        won: bool,
    },
    /// Floating signed EUR delta popup.
    FloatingMoney {
        /// World `X` in meters.
        x: f32,
        /// World `Y` in meters.
        y: f32,
        /// World `Z` in meters.
        z: f32,
        /// Signed EUR amount.
        amount_eur: i64,
    },
}

/// Faction approval entry inside [`HudSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FactionSnapshot {
    /// Faction identifier.
    pub id: FactionId,
    /// Current approval (`0.0..=100.0`).
    pub approval_pct: f32,
    /// Most recent monthly delta.
    pub delta: f32,
    /// Remaining lobby cooldown in months (`0` when ready).
    #[serde(default)]
    pub lobby_cooldown_months: u8,
    /// EUR cost for a 1-click lobby action on this faction.
    #[serde(default)]
    pub lobby_cost_eur: i64,
}

/// Senate subsidy entry inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubsidySnapshot {
    /// Canonical `snake_case` identifier.
    pub id: String,
    /// Effective EUR payout (including archetype bonus).
    pub payout_eur: i64,
    /// Remaining cooldown months (`0` when ready).
    pub cooldown_months: u8,
    /// Whether this subsidy has unlocked yet.
    pub unlocked: bool,
    /// Immediate scandal increase upon claiming.
    pub scandal_delta: f32,
    /// `true` when unlocked, off cooldown, and satisfying Senate/venue gates.
    pub available: bool,
}

/// Satirical decree entry inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecreeSnapshot {
    /// Canonical `snake_case` identifier.
    pub id: String,
    /// Upfront activation cost in EUR.
    pub cost_eur: i64,
    /// Monthly recurring cost in EUR.
    pub monthly_cost_eur: i64,
    /// `true` while currently enacted.
    pub active: bool,
    /// `true` once unlocked by month progression.
    pub unlocked: bool,
}

/// Selected building inspector payload inside [`HudSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Matches docs/CONTRACTS.md §4 BuildingSnapshot JSON contract 1:1"
)]
pub struct BuildingSnapshot {
    /// Building numeric ID.
    pub id: u32,
    /// Building category.
    pub kind: BuildingKind,
    /// Anchor column (`0..16`).
    pub x: u8,
    /// Anchor row (`0..16`).
    pub z: u8,
    /// Width in tiles.
    pub w: u8,
    /// Depth in tiles.
    pub h: u8,
    /// Active rent tier.
    pub rent_tier: RentTier,
    /// Whether `Luxussanierung` is complete.
    pub luxury: bool,
    /// Whether `Moebliert` loophole is active on this building.
    pub furnished: bool,
    /// Current condition.
    pub condition: BuildingCondition,
    /// Effective rent rate (`EUR/m^2`).
    pub rent_eur_sqm: f32,
    /// Monthly gross rent in EUR.
    pub monthly_rent_eur: i64,
    /// Monthly upkeep in EUR.
    pub monthly_upkeep_eur: i64,
    /// Local hype score (`0.0..=100.0`).
    pub hype: f32,
    /// Local unrest score (`0.0..=100.0`).
    pub unrest: f32,
    /// Covered by an active `Heizwerk`.
    pub powered: bool,
    /// Connected to the bridge/Rathaus road network.
    pub connected: bool,
    /// Cost to initiate `Luxussanierung` in EUR (`0` if already luxury or non-residential).
    pub renovate_cost_eur: i64,
    /// Cost to repair `PipeBurst` or clear `LizardFrozen` in EUR (`0` otherwise).
    pub repair_cost_eur: i64,
    /// `true` when demolishable.
    pub can_demolish: bool,
    /// Building owner (`player`, `rival`, or `civic`).
    pub owner: BuildingOwner,
    /// Whether *Ferienwohnung* vacation rental mode is active.
    pub vacation_rental: bool,
    /// Whether *Waerme drosseln* heat throttling is active.
    pub heat_throttled: bool,
    /// Hostile takeover cost in EUR (`0` when not rival-owned).
    pub buyout_cost_eur: i64,
    /// Desperate viewing-queue applicant count (`12..=480`).
    pub applicants: u16,
    /// Deterministic per-building listing seed.
    pub listing_seed: u32,
    /// Micro-district owning this building.
    pub kiez: KiezId,
    /// Months since this building was constructed/merged.
    pub age_months: u32,
    /// `true` on *Oma Erna*'s protected 1904 lease block.
    pub has_oma_erna: bool,
    /// Purchase price in EUR when `owner == Neutral` (`0` otherwise).
    #[serde(default)]
    pub buy_price_eur: i64,
    /// Resale refund in EUR when `owner == Player` and sellable (`0` otherwise).
    #[serde(default)]
    pub sell_refund_eur: i64,
    /// Exact monthly gross rent in EUR at `RentTier::Fair`.
    #[serde(default)]
    pub rent_preview_fair: i64,
    /// Exact monthly gross rent in EUR at `RentTier::Greedy`.
    #[serde(default)]
    pub rent_preview_greedy: i64,
    /// Exact monthly gross rent in EUR at `RentTier::Shark`.
    #[serde(default)]
    pub rent_preview_shark: i64,
    /// Exact monthly gross rent in EUR at `RentTier::Ultra`.
    #[serde(default)]
    pub rent_preview_ultra: i64,
    /// Target tenant demographic (`locals`, `creatives`, `expats`).
    #[serde(default)]
    pub tenant_group: TenantGroup,
    /// Courtyard specialization for merged `2x1` / `2x2` super-blocks.
    #[serde(default)]
    pub courtyard_spec: CourtyardSpec,
    /// Current tenant occupancy percentage (`10..=100`).
    #[serde(default = "default_occ_pct")]
    pub occupancy_pct: u8,
    /// Physical building condition percentage (`15..=100`).
    #[serde(default = "default_cond_pct")]
    pub condition_pct: u8,
    /// Computed tenant willingness-to-pay in `EUR/m^2`.
    #[serde(default)]
    pub willingness_eur_sqm: f32,
    /// `true` once the first free courtyard specialization pick has been made.
    #[serde(default)]
    pub spec_chosen: bool,
}

const fn default_occ_pct() -> u8 {
    100
}

const fn default_cond_pct() -> u8 {
    95
}

/// Placement or merge ghost preview readout inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoverPreviewSnapshot {
    /// Anchor column (`0..16`).
    pub x: u8,
    /// Anchor row (`0..16`).
    pub z: u8,
    /// Preview footprint width in tiles.
    pub w: u8,
    /// Preview footprint depth in tiles.
    pub h: u8,
    /// `true` when the action is currently valid and affordable.
    pub valid: bool,
    /// Upfront cost in EUR (negative indicates refund, e.g. demolish).
    pub cost_eur: i64,
    /// Estimated monthly upkeep delta in EUR.
    pub upkeep_delta_eur: i64,
    /// Estimated monthly gross rent delta in EUR.
    pub rent_delta_eur: i64,
    /// Localization reason code (`"ok"` when valid).
    pub reason_code: String,
}

/// Single courtroom legal claim entry inside [`CourtCaseSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CourtClaimSnapshot {
    /// Canonical claim slug.
    pub id: String,
    /// Fee in EUR.
    pub cost_eur: i64,
    /// Win probability (`0..=100`).
    pub win_pct: u8,
    /// Scandal delta on filing.
    pub scandal_delta: f32,
}

/// Open *Amtsgericht* modal payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CourtCaseSnapshot {
    /// Target squatted building ID.
    pub building_id: u32,
    /// Target building display label.
    pub building_label: String,
    /// Three selectable claims.
    pub claims: Vec<CourtClaimSnapshot>,
    /// Current hearing round (`1` or `2`).
    pub round: u8,
    /// Round-2 rebuttal localization key, if present.
    pub rebuttal_key: Option<String>,
    /// Round-1 claim ID, if played.
    pub last_claim_id: Option<String>,
    /// Cost of `appeal_bribe` in Round 2.
    pub appeal_bribe_cost: i64,
    /// Win % of `appeal_bribe` in Round 2.
    pub appeal_win_pct: u8,
    /// Guaranteed settlement cost in Round 2.
    pub settle_cost: i64,
    /// Presiding judge personality quirk.
    #[serde(default)]
    pub judge_quirk: JudgeQuirk,
    /// Prior `eigenbedarf_cousin` claims filed before this hearing.
    #[serde(default)]
    pub cousin_claims_used: u8,
    /// `true` when building condition `< 70%` grants `+10%` to `brandschutz_gutachten`.
    #[serde(default)]
    pub hazard_bonus_active: bool,
}

/// Active disaster banner payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisasterSnapshot {
    /// Disaster category.
    pub kind: DisasterKind,
    /// Remaining months before expiry.
    pub months_left: u8,
    /// Epicenter column.
    pub target_x: u8,
    /// Epicenter row.
    pub target_z: u8,
    /// Intensity (`0.0..=1.0`).
    pub severity: f32,
    /// Costs for choice `0` and choice `1` in EUR.
    pub choice_costs: Vec<i64>,
}

/// Ticker toast entry inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastSnapshot {
    /// Monotonic toast ID.
    pub id: u32,
    /// Localization key.
    pub key: String,
    /// Optional numeric parameter.
    pub param_i64: i64,
    /// Severity tone.
    pub severity: ToastSeverity,
}

/// Unprojected 3D world anchor for a floating alert pin, converted to [`WorldPinSnapshot`] by `bg_render`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldPinAnchor {
    /// Pin category.
    pub kind: WorldPinKind,
    /// Associated building ID (`0` for non-building pins like protests).
    pub building_id: u32,
    /// Short label or key.
    pub label: String,
    /// World `X` in meters.
    pub world_x: f32,
    /// World `Y` anchor height in meters.
    pub world_y: f32,
    /// World `Z` in meters.
    pub world_z: f32,
}

/// Screen-space projected pin entry inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldPinSnapshot {
    /// Normalized screen `X` (`0.0..=1.0`).
    pub sx: f32,
    /// Normalized screen `Y` (`0.0..=1.0`).
    pub sy: f32,
    /// `true` when in front of the camera and inside the viewport.
    pub visible: bool,
    /// Pin category.
    pub kind: WorldPinKind,
    /// Associated building ID (`0` if none).
    pub building_id: u32,
    /// Short label or key.
    pub label: String,
    /// World `X` in meters.
    pub world_x: f32,
    /// World `Z` in meters.
    pub world_z: f32,
}

/// *Berliner Miet-Echo* victory/defeat newspaper front-page payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewspaperSnapshot {
    /// Localization key for the headline.
    pub headline_key: String,
    /// Localization key for the sub-headline.
    pub sub_key: String,
    /// Final net worth in EUR.
    pub final_net_worth: i64,
    /// Final average rent (`EUR/m^2`).
    pub final_rent: f32,
    /// Total elapsed months survived.
    pub months_survived: u32,
    /// Total merged super-blocks standing.
    pub superblocks: u32,
    /// Total Senate subsidies claimed during the run.
    pub subsidies_claimed: u32,
}

/// Renderer/shell metadata injected by `bg_app` when serializing [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewSnapshotMeta {
    /// Active camera mode.
    pub camera_mode: CameraMode,
    /// Active lighting mood.
    pub mood: LightingMood,
    /// Active heatmap overlay.
    pub heatmap: HeatmapMode,
    /// `true` once the renderer has completed its first settled frames.
    pub ready: bool,
    /// Active renderer backend tag (e.g. `"webgpu"`, `"webgl2"`, `"vulkan"`).
    pub renderer_backend: String,
    /// Monotonic rendered frame counter.
    pub frame_count: u64,
    /// Projected screen-space alert pins produced by `bg_render`.
    pub world_pins: Vec<WorldPinSnapshot>,
    /// Current camera azimuth yaw in radians (for minimap frustum wedge).
    pub camera_yaw_rad: f32,
    /// Current camera focus target world `X` in meters.
    pub camera_target_x: f32,
    /// Current camera focus target world `Z` in meters.
    pub camera_target_z: f32,
    /// Projected screen-space floating popups produced by `bg_render`.
    pub floating_popups: Vec<FloatingPopupSnapshot>,
}

/// Selectable choice payload inside [`ActiveDilemmaSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DilemmaChoiceSnapshot {
    /// Choice index (`0..=2`).
    pub index: u8,
    /// Canonical choice key.
    pub id: String,
    /// Upfront cost in EUR (negative = payout received).
    pub cost_eur: i64,
    /// Swiss Bank offshore delta in EUR.
    pub offshore_delta: i64,
    /// Satirical tone tag (`"greedy"`, `"bribe"`, `"pr"`, `"absurd"`, `"fair"`).
    pub tag: String,
}

/// Active branching narrative dilemma payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDilemmaSnapshot {
    /// Canonical dilemma `snake_case` ID.
    pub id: String,
    /// Presenting advisor.
    pub advisor: AdvisorId,
    /// Three selectable choices.
    pub choices: Vec<DilemmaChoiceSnapshot>,
    /// Remaining months before expiry.
    pub expires_months: u8,
}

/// Floating reactive advisor banter payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvisorBanterSnapshot {
    /// Monotonic banter ID.
    pub id: u64,
    /// Speaking advisor.
    pub advisor: AdvisorId,
    /// Localization key.
    pub key: String,
    /// Optional numeric parameter.
    pub param_i64: i64,
    /// Optional string parameter.
    pub param_str: String,
}

/// Active faction demand/mission payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactionDemandSnapshot {
    /// Canonical demand localization key.
    pub id: String,
    /// Sponsoring faction.
    pub faction: FactionId,
    /// Short target label key.
    pub target_label: String,
    /// Completion progress (`0.0..=100.0`).
    pub progress_pct: f32,
    /// Remaining months before expiry.
    pub months_left: u8,
    /// Cash reward in EUR on completion.
    pub reward_eur: i64,
}

/// Per-Kiez district summary inside [`HudSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KiezSnapshot {
    /// District identifier.
    pub id: KiezId,
    /// Emergent dynamic identity.
    pub identity: KiezIdentity,
    /// Average effective rent (`EUR/m^2`).
    pub avg_rent: f32,
    /// Average gentrification hype (`0..=100`).
    pub avg_hype: f32,
    /// Average unrest (`0..=100`).
    pub unrest: f32,
    /// Non-road player buildings in this Kiez.
    pub player_buildings: u16,
    /// Rival *`ImmoRex` AG* buildings in this Kiez.
    pub rival_buildings: u16,
}

/// Monthly sparkline point inside [`HudSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HistoryPointSnapshot {
    /// 1-based absolute month.
    pub month_abs: u32,
    /// Cash balance in EUR.
    pub cash_eur: i64,
    /// Net monthly cash flow in EUR.
    pub net_eur: i64,
    /// Average rent (`EUR/m^2`).
    pub avg_rent: f32,
    /// Referendum meter (`0..=100`).
    pub referendum_pct: f32,
}

/// Rolling *Spree-Kurier* ticker headline item inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickerItemSnapshot {
    /// Monotonic ticker item ID.
    pub id: u64,
    /// Localization key.
    pub key: String,
    /// Optional numeric parameter.
    pub param_i64: i64,
    /// Optional string parameter.
    pub param_str: String,
}

/// Unprojected 3D world anchor for a floating popup, projected into [`FloatingPopupSnapshot`] by `bg_render`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloatingPopupAnchor {
    /// Monotonic popup ID.
    pub id: u64,
    /// World `X` in meters.
    pub world_x: f32,
    /// World `Y` in meters.
    pub world_y: f32,
    /// World `Z` in meters.
    pub world_z: f32,
    /// Normalized lifetime (`0.0..=1.0`).
    pub age_frac: f32,
    /// Display text.
    pub text: String,
    /// Tone tag (`"income" | "expense" | "hype" | "unrest" | "alert" | "offshore"`).
    pub kind: String,
}

/// Screen-space projected floating popup inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloatingPopupSnapshot {
    /// Monotonic popup ID.
    pub id: u64,
    /// Normalized screen `X` (`0.0..=1.0`).
    pub sx: f32,
    /// Normalized screen `Y` (`0.0..=1.0`).
    pub sy: f32,
    /// Normalized lifetime (`0.0..=1.0`).
    pub age_frac: f32,
    /// Display text.
    pub text: String,
    /// Tone tag (`"income" | "expense" | "hype" | "unrest" | "alert" | "offshore"`).
    pub kind: String,
}

/// Complete strongly typed HUD snapshot polled by `web/src/main.ts` (`docs/CONTRACTS.md` §4).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct HudSnapshot {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Current fixed simulation tick.
    pub tick: u64,
    /// Monotonic revision incremented on any UI-visible change.
    pub revision: u64,
    /// First 16 lowercase hex chars of the canonical `BLAKE3` state checksum.
    pub checksum_hex: String,
    /// Current game lifecycle phase.
    pub phase: GamePhase,
    /// Active landlord archetype.
    pub archetype: Archetype,
    /// Current speed multiplier (`0..=3`).
    pub speed: u8,
    /// Current calendar year (`1`-based).
    pub year: u16,
    /// Current calendar month (`1..=12`).
    pub month: u8,
    /// Fraction of the current month elapsed (`0.0..=1.0`).
    pub month_progress: f32,
    /// Progressive disclosure chapter (`1..=3`).
    pub chapter: u8,
    /// Liquid cash balance in EUR.
    pub cash_eur: i64,
    /// Total net worth (cash + property valuation) in EUR.
    pub net_worth_eur: i64,
    /// Gross monthly income in EUR.
    pub monthly_income_eur: i64,
    /// Total monthly upkeep in EUR.
    pub monthly_upkeep_eur: i64,
    /// Net monthly cash flow in EUR.
    pub monthly_net_eur: i64,
    /// Unit-weighted average effective rent (`EUR/m^2`).
    pub avg_rent_eur_sqm: f32,
    /// Total residential apartment units.
    pub total_units: u32,
    /// Total placed buildings (including roads and Rathaus).
    pub building_count: u32,
    /// Total merged super-blocks (`2x1` + `2x2`).
    pub superblock_count: u32,
    /// Effective district unrest (`0.0..=100.0`).
    pub unrest_pct: f32,
    /// `Volksentscheid` expropriation meter (`0.0..=100.0`).
    pub referendum_pct: f32,
    /// Political scandal meter (`0.0..=100.0`).
    pub scandal_pct: f32,
    /// Average gentrification hype (`0.0..=100.0`).
    pub avg_hype_pct: f32,
    /// Infrastructure maintenance slider (`40..=120`).
    pub maintenance_pct: u8,
    /// Victory net worth target in EUR (`500_000`).
    pub victory_target_eur: i64,
    /// Victory average rent threshold (`32.0`).
    pub victory_target_rent: f32,
    /// Active dock tool.
    pub active_tool: ToolMode,
    /// Currently unlocked dock tools.
    pub unlocked_tools: Vec<ToolMode>,
    /// Four Berlin factions.
    pub factions: Vec<FactionSnapshot>,
    /// Six Berlin Senate subsidies.
    pub subsidies: Vec<SubsidySnapshot>,
    /// Six satirical decrees.
    pub decrees: Vec<DecreeSnapshot>,
    /// Currently selected building inspector details.
    pub selected: Option<BuildingSnapshot>,
    /// Hover ghost preview for the currently hovered tile.
    pub hover_preview: Option<HoverPreviewSnapshot>,
    /// Open *Amtsgericht* courtroom case, if any.
    pub active_court: Option<CourtCaseSnapshot>,
    /// Active disaster banner, if any.
    pub active_disaster: Option<DisasterSnapshot>,
    /// Number of active protest rallies.
    pub active_protest_count: u32,
    /// Number of currently squatted buildings.
    pub squatted_count: u32,
    /// Number of buildings with burst pipes.
    pub pipe_burst_count: u32,
    /// Active ticker toasts.
    pub toasts: Vec<ToastSnapshot>,
    /// Audio cues queued since the previous snapshot poll (drained on build).
    pub pending_audio: Vec<AudioCue>,
    /// Projected screen-space alert pins.
    pub world_pins: Vec<WorldPinSnapshot>,
    /// Victory/defeat newspaper front page.
    pub newspaper: Option<NewspaperSnapshot>,
    /// Active camera mode.
    pub camera_mode: CameraMode,
    /// Active lighting mood.
    pub mood: LightingMood,
    /// Active heatmap mode.
    pub heatmap: HeatmapMode,
    /// Renderer readiness flag (lifts loading curtain when `true`).
    pub ready: bool,
    /// Renderer backend identifier.
    pub renderer_backend: String,
    /// Monotonic rendered frame counter.
    pub frame_count: u64,
    /// Campaign act (`1..=3`).
    pub act: u8,
    /// Active difficulty slug (`"relaxed"`, `"standard"`, `"berlin_hell"`).
    pub difficulty: String,
    /// Personal Swiss Bank offshore balance in EUR.
    pub offshore_eur: i64,
    /// Target offshore balance for the `victory_offshore` ending (`250_000`).
    pub offshore_target_eur: i64,
    /// Remaining months before the next offshore transfer is allowed (`0` = ready).
    #[serde(default)]
    pub offshore_cooldown_months: u8,
    /// Live *Finanzamt* audit risk percentage (`18..=75`) for the next offshore transfer.
    #[serde(default)]
    pub offshore_audit_risk_pct: u8,
    /// Independent heating budget slider (`40..=120`).
    pub budget_heating: u8,
    /// Independent transit budget slider (`40..=120`).
    pub budget_transit: u8,
    /// Independent waste budget slider (`40..=120`).
    pub budget_waste: u8,
    /// Total rival *`ImmoRex` AG* buildings.
    pub rival_buildings: u32,
    /// Estimated rival portfolio net worth in EUR.
    pub rival_net_worth_eur: i64,
    /// Active branching narrative dilemma, if any.
    pub active_dilemma: Option<ActiveDilemmaSnapshot>,
    /// Active floating reactive advisor quip, if any.
    pub active_banter: Option<AdvisorBanterSnapshot>,
    /// Active faction mission/demand, if any.
    pub active_demand: Option<FactionDemandSnapshot>,
    /// Rolling last 5 *Spree-Kurier* headline keys (compact list).
    pub ticker_headlines: Vec<String>,
    /// Rolling last 5 *Spree-Kurier* structured ticker items.
    pub ticker_items: Vec<TickerItemSnapshot>,
    /// Six named Berlin micro-districts and emergent identities.
    pub kieze: Vec<KiezSnapshot>,
    /// Last up to 18 monthly sparkline history points.
    pub history: Vec<HistoryPointSnapshot>,
    /// Packed 256-byte row-major minimap color codes.
    pub minimap_codes: Vec<u8>,
    /// Packed 256-byte quantized heatmap overlay (`0..=100`).
    pub minimap_heat: Vec<u8>,
    /// Current camera azimuth yaw in radians.
    pub camera_yaw_rad: f32,
    /// Current camera focus target world `X` in meters.
    pub camera_target_x: f32,
    /// Current camera focus target world `Z` in meters.
    pub camera_target_z: f32,
    /// Projected screen-space floating popups.
    pub floating_popups: Vec<FloatingPopupSnapshot>,
    /// `true` when `undo_last_build` can currently reverse a recent placement.
    pub can_undo: bool,
    /// 3-step opening tutorial (`0` hike rent, `1` merge, `2` subsidy, `3` done/dismissed).
    pub tutorial_step: u8,
    /// Computed campaign score points.
    pub score_points: u64,
    /// Letter grade (`"S"`, `"A"`, `"B"`, `"C"`, `"D"`).
    pub grade: String,
    /// Total branching dilemmas resolved this run.
    pub dilemmas_resolved: u32,
    /// Total courtroom cases won this run.
    pub courts_won: u32,
    /// Total courtroom cases lost this run.
    pub courts_lost: u32,
    /// Total *Zweckentfremdung* raids suffered this run.
    pub raids_suffered: u32,
    /// Total rival *`ImmoRex` AG* buildings bought out this run.
    pub rivals_bought: u32,
    /// Active organic progression stage (`1..=6`).
    #[serde(default = "default_stage_one")]
    pub unlock_stage: u8,
    /// Active stage milestone localization key.
    #[serde(default)]
    pub goal_key: String,
    /// Current progress toward the active stage milestone.
    #[serde(default)]
    pub goal_current: i64,
    /// Target value for the active stage milestone.
    #[serde(default)]
    pub goal_target: i64,
    /// Non-road buildings owned strictly by [`BuildingOwner::Player`].
    #[serde(default)]
    pub player_building_count: u32,
    /// World `X` coordinate of the starter player `Altbau` (`26.0 m`).
    #[serde(default)]
    pub starter_focus_x: f32,
    /// World `Z` coordinate of the starter player `Altbau` (`26.0 m`).
    #[serde(default)]
    pub starter_focus_z: f32,
    /// Building ID currently highlighted by the pulsing golden onboarding beacon.
    #[serde(default)]
    pub beacon_building_id: Option<u32>,
    /// Active replayable Berlin district scenario.
    #[serde(default)]
    pub scenario: ScenarioId,
    /// Active 4-phase macro market cycle phase.
    #[serde(default)]
    pub market_phase: MarketPhase,
    /// Months remaining until the next market phase transition.
    #[serde(default)]
    pub market_months_left: u8,
    /// Outstanding bank credit line balance in EUR.
    #[serde(default)]
    pub loan_balance_eur: i64,
    /// Maximum bank credit line limit in EUR.
    #[serde(default)]
    pub loan_limit_eur: i64,
    /// Active annual loan APR percentage (`5..=25`, `1.8x` during margin call).
    #[serde(default)]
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
    /// Total player residential units drawing power/heat.
    #[serde(default)]
    pub power_used: u32,
    /// Total available power/heat unit capacity.
    #[serde(default)]
    pub power_capacity: u32,
    /// Remaining months until the binding Act III *Volksentscheid* vote, if active.
    #[serde(default)]
    pub referendum_countdown_months: Option<u8>,
    /// Mean tenant occupancy percentage across player residential buildings (`10..=100`).
    #[serde(default = "default_occ_pct")]
    pub avg_occupancy_pct: u8,
    /// Active *Zwangsversteigerung* foreclosure auction for a `Neutral` `Altbau`, if any.
    #[serde(default)]
    pub active_auction: Option<AuctionSnapshot>,
    /// Bitmask of unlocked [`crate::achievements::AchievementId`] variants (bits `0..=15`).
    #[serde(default)]
    pub achievements_mask: u32,
    /// Cumulative run-scoped statistics surfaced for trophies and end-of-run summaries.
    #[serde(default)]
    pub run_stats: RunStatsSnapshot,
    /// Map-specific southern 56-tile landmark reserve (*Tempelhofer Feld* / *Tiergarten* / *Gleisdreieck*) status.
    #[serde(default)]
    pub reserve: LandmarkReserveSnapshot,
}

/// Act IV City Planner persistent civic masterplan and multi-district empire flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CityPlannerState {
    /// `true` once *Spree-Brücke Ost* (`x = 17`) has been commissioned.
    #[serde(default)]
    pub east_bridge_built: bool,
    /// `true` once the Act IV *Stadtentwicklungs-Charta* (City Planner Charter) is active.
    #[serde(default)]
    pub city_charter_active: bool,
    /// Active replayability challenge mutator for this run.
    #[serde(default)]
    pub mutator: crate::ids::RunMutator,
    /// Bitmask of conquered Berlin boroughs (`bit 0 = KreuzKiez, 1 = MitteSpitze, 2 = OstPlatte`).
    #[serde(default)]
    pub boroughs_conquered_mask: u8,
    /// Multi-district empire tier (`0` = first borough, `+1` on each borough expansion).
    #[serde(default)]
    pub empire_tier: u8,
    /// Bitmask of active permanent [`crate::ids::BoardroomPivotId`] run strategies.
    #[serde(default)]
    pub pivots_mask: u8,
    /// Pending 3-card annual Boardroom Pivot draft awaiting player selection (all `None` when closed).
    #[serde(default)]
    pub pending_pivots: [Option<crate::ids::BoardroomPivotId>; 3],
}

/// Status and Senate requirements for the southern landmark reserve and Act IV City Planner projects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct LandmarkReserveSnapshot {
    /// `true` once the protected landmark reserve has been rezoned into buildable `Land`.
    pub annexed: bool,
    /// One-time EUR cost to enact landmark reserve rezoning (after archetype discount).
    pub cost_eur: i64,
    /// Minimum Berlin Senate approval percentage required (`70.0`).
    pub min_senate_pct: f32,
    /// `true` once the 3rd Spree bridge (*Spree-Brücke Ost* at `x = 17`) is built.
    #[serde(default)]
    pub east_bridge_built: bool,
    /// One-time EUR cost to build *Spree-Brücke Ost* (`Stage 5+`, `Senate >= 65%`).
    #[serde(default)]
    pub east_bridge_cost_eur: i64,
    /// `true` once the *Stadtentwicklungs-Charta* (City Planner Charter) is active.
    #[serde(default)]
    pub city_charter_active: bool,
    /// One-time EUR cost to claim the *Stadtentwicklungs-Charta* (`Stage 6+`, `Senate >= 75%`).
    #[serde(default)]
    pub city_charter_cost_eur: i64,
    /// Active replayability challenge mutator (`"none" | "mietendeckel" | "zinsschock" | "rival_blitz"`).
    #[serde(default)]
    pub mutator: crate::ids::RunMutator,
    /// Bitmask of conquered Berlin boroughs (`0..=7`).
    #[serde(default)]
    pub boroughs_conquered_mask: u8,
    /// Multi-district empire tier (`0` = 1st borough).
    #[serde(default)]
    pub empire_tier: u8,
    /// Bitmask of active permanent Boardroom Pivots (`0..=63`).
    #[serde(default)]
    pub pivots_mask: u8,
    /// Pending 3-card annual Boardroom Pivot choices (`None` slots when no draft is active).
    #[serde(default)]
    pub pending_pivots: [Option<crate::ids::BoardroomPivotId>; 3],
}

/// Cumulative run-scoped statistics surfaced inside [`HudSnapshot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct RunStatsSnapshot {
    /// Total bank credit line draws completed during this run.
    pub loans_taken: u32,
    /// Total satirical decrees enacted (toggled on) during this run.
    pub decrees_enacted: u32,
    /// Total super-block merges completed during this run.
    pub merges_completed: u32,
    /// Total Berlin Senate subsidies claimed during this run.
    pub subsidies_claimed: u32,
    /// Number of [`BuildingKind::CityPark`] tiles currently owned by the player.
    pub parks_owned: u32,
    /// Number of [`BuildingKind::Neubau`] blocks currently owned by the player.
    pub neubau_owned: u32,
    /// Peak district average rent observed during this run (`EUR/m^2`).
    pub max_rent_eur_sqm: f32,
    /// Cumulative gross monthly rent collected during active play in EUR.
    pub total_rent_collected_eur: i64,
}

/// Live *Zwangsversteigerung* auction payload inside [`HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuctionSnapshot {
    /// Target `Altbau` building ID.
    pub building_id: u32,
    /// Display label (e.g. `"Altbau (4, 6)"`).
    pub building_label: String,
    /// Kiez containing the building.
    pub kiez: KiezId,
    /// Anchor column (`0..16`).
    pub x: u8,
    /// Anchor row (`0..16`).
    pub z: u8,
    /// Current highest bid in EUR.
    pub current_bid_eur: i64,
    /// Next required bid in EUR (`current_bid_eur + min_increment_eur`).
    pub next_bid_eur: i64,
    /// Minimum raise increment in EUR (`2,000`).
    pub min_increment_eur: i64,
    /// `true` when the player currently holds the high bid.
    pub player_leading: bool,
    /// Remaining bid exchanges before the gavel falls.
    pub rounds_left: u8,
    /// Remaining in-game months before auto-close.
    pub months_left: u8,
}

const fn default_stage_one() -> u8 {
    1
}
