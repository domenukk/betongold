//! Canonical constants, identifiers, enums, errors, and building catalog metadata.

mod catalog;
mod v2;

use core::fmt;

pub use self::catalog::{BUILDING_SPECS, building_spec};
pub use self::v2::{
    AdvisorId, BoardroomPivotId, BuildingOwner, COURTYARD_SPEC_SWITCH_COST_EUR, CourtAppealAction,
    CourtyardSpec, Difficulty, HEIZWERK_CAPACITY_UNITS, KiezId, KiezIdentity, LocationTier,
    MarketPhase, OFFSHORE_TARGET_EUR, OMA_ERNA_RENT_EUR_SQM, REFERENDUM_COOLDOWN_MONTHS,
    REFERENDUM_COUNTDOWN_MONTHS, REFERENDUM_RALLY_BONUS_EUR, RunMode, RunMutator,
    SABOTAGE_RIVAL_COST_EUR, SAINT_VICTORY_MONTHS, SandboxActionKind, ScenarioId, TenantGroup,
    UNDO_WINDOW_TICKS, VACANCY_FINE_EUR, VACANCY_THRESHOLD_PCT, VACATION_RAID_FINE_EUR,
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Canonical save and snapshot schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Playable grid width and depth in tiles (`20 x 20`).
pub const GRID_SIZE: usize = 20;

/// Playable grid side length as `u8`.
pub const GRID_SIZE_U8: u8 = 20;

/// Total number of tiles on the playable grid (`400`).
pub const TILE_COUNT: usize = GRID_SIZE * GRID_SIZE;

/// Edge length of a single grid tile in world meters.
pub const TILE_SIZE_M: f32 = 4.0;

/// Full playable world side length in meters (`80.0 m`).
pub const WORLD_SIZE_M: f32 = 80.0;

/// Nominal ground elevation in meters.
pub const GROUND_Y_M: f32 = 0.0;

/// Raised sidewalk curb elevation in meters.
pub const SIDEWALK_CURB_M: f32 = 0.14;

/// Spree river surface elevation in meters.
pub const WATER_Y_M: f32 = -0.85;

/// Spree riverbed elevation in meters.
pub const RIVERBED_Y_M: f32 = -2.6;

/// Stone embankment coping elevation in meters.
pub const COPING_Y_M: f32 = 0.25;

/// Fixed simulation tick frequency in Hertz.
pub const SIM_HZ: u32 = 60;

/// Fixed simulation timestep in seconds (`1 / 60`).
pub const SIM_DT: f32 = 1.0 / 60.0;

/// Number of fixed ticks per in-game month (`16.0 s` at `1x` speed).
pub const TICKS_PER_MONTH: u32 = 960;

/// Months per fiscal quarter.
pub const MONTHS_PER_QUARTER: u8 = 3;

/// Months per in-game year.
pub const MONTHS_PER_YEAR: u8 = 12;

/// Net worth target in EUR for the financial victory condition.
pub const VICTORY_TARGET_EUR: i64 = 550_000;

/// Minimum average rent (`EUR/m^2`) required alongside [`VICTORY_TARGET_EUR`] for victory.
pub const VICTORY_TARGET_RENT: f32 = 30.0;

/// Cash threshold below which a quarter counts toward bankruptcy.
pub const BANKRUPTCY_THRESHOLD_EUR: i64 = -30_000;

/// Consecutive quarters below [`BANKRUPTCY_THRESHOLD_EUR`] triggering defeat.
pub const BANKRUPTCY_QUARTERS_LIMIT: u8 = 2;

/// Minimum allowed infrastructure maintenance slider percentage.
pub const MIN_MAINTENANCE_PCT: u8 = 40;

/// Maximum allowed infrastructure maintenance slider percentage.
pub const MAX_MAINTENANCE_PCT: u8 = 120;

/// Default infrastructure maintenance slider percentage.
pub const DEFAULT_MAINTENANCE_PCT: u8 = 85;

/// Utility coverage radius of a `Heizwerk` power/heat plant in tiles.
pub const HEIZWERK_RADIUS: u8 = 8;

/// Net worth threshold allowing early unlock of the `Kaltmiete-Spitze` mega-tower.
pub const MEGA_TOWER_NET_WORTH_UNLOCK: i64 = 350_000;

/// Effective rentable square meters per residential unit used for monthly cash flow.
pub const SQM_PER_UNIT: i64 = 12;

/// Default construction duration in ticks for `Luxussanierung` upgrades (`6.0 s` at `1x`).
pub const UPGRADE_DURATION_TICKS: u32 = 360;

/// Canonical starter player `Altbau` anchor column (`(6, 6)` -> world `26.0 m`).
pub const STARTER_TILE_X: u8 = 6;

/// Canonical starter player `Altbau` anchor row (`(6, 6)` -> world `26.0 m`).
pub const STARTER_TILE_Z: u8 = 6;

/// One-time cost to place a birch stool (`Moebliert` loophole) on a building without the decree.
pub const FURNISHED_LOOPHOLE_COST_EUR: i64 = 450;

/// Bridge tile column for the twin-tower hero *Spree-Bruecke*.
pub const HERO_BRIDGE_X: u8 = 5;

/// Bridge tile column for the eastern tram bridge.
pub const TRAM_BRIDGE_X: u8 = 12;

/// Pre-placed `Rotes Rathaus` anchor tile X coordinate (`2x2`).
pub const RATHAUS_ORIGIN_X: u8 = 8;

/// Pre-placed `Rotes Rathaus` anchor tile Z coordinate (`2x2`).
pub const RATHAUS_ORIGIN_Z: u8 = 4;

/// Playable landlord archetype.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Archetype {
    /// `+25%` rent hike yield, `-20%` renovation cost, `+20%` unrest buildup.
    #[default]
    RentShark,
    /// `+40%` Senate subsidy payouts, `-25%` decree/court cost, high starting Senate trust.
    SubsidyBaron,
    /// `+35%` adjacency hype from creative venues, `-40%` repair cost.
    HipsterFlipper,
    /// Satirical hard mode: capped fair rent, `-50%` unrest, heavy upkeep & taxes.
    HonestCoop,
}

impl Archetype {
    /// All four playable archetypes in canonical display order.
    pub const ALL: [Self; 4] = [
        Self::RentShark,
        Self::SubsidyBaron,
        Self::HipsterFlipper,
        Self::HonestCoop,
    ];

    /// Starting cash in EUR for this archetype.
    #[must_use]
    pub const fn starting_cash_eur(self) -> i64 {
        match self {
            Self::RentShark | Self::HipsterFlipper => 48_000,
            Self::SubsidyBaron => 54_000,
            Self::HonestCoop => 40_000,
        }
    }

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RentShark => "rent_shark",
            Self::SubsidyBaron => "subsidy_baron",
            Self::HipsterFlipper => "hipster_flipper",
            Self::HonestCoop => "honest_coop",
        }
    }
}

/// Underlying terrain classification of a grid tile.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum TerrainKind {
    /// Buildable Berlin parcel or street bed.
    #[default]
    Land,
    /// Navigable Spree river channel (`WATER_Y_M`).
    Water,
    /// Brick/stone bridge spanning the Spree (acts as traversable road).
    Bridge,
    /// Linden tree park / civic plaza (boosts nearby hype, non-buildable).
    Park,
    /// Protected civic landmark footprint (`Rotes Rathaus`).
    Landmark,
    /// Protected public landmark reserve (*Tempelhofer Feld*, *Tiergarten*, *Gleisdreieck*) — annexable via Senate rezoning.
    Reserve,
}

/// Placeable or pre-placed building category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingKind {
    /// `1x1` Berlin asphalt street.
    Road,
    /// `1x1` Gruenderzeit tenement block (variants `0..3`).
    Altbau,
    /// `1x1` prefabricated concrete slab block.
    Plattenbau,
    /// `2x1` merged *Luxus-Quartier* super-block.
    #[serde(rename = "superblock_2x1")]
    Superblock2x1,
    /// `2x2` merged grand courtyard *Luxus-Quartier* super-block.
    #[serde(rename = "superblock_2x2")]
    Superblock2x2,
    /// `1x1` corner kiosk boosting hype and calming unrest.
    Spaeti,
    /// `1x1` hipster cafe (unlocks Month 4).
    MatchaBistro,
    /// `1x1` industrial techno club (unlocks Month 7).
    KlangwerkClub,
    /// `1x1` brick power/heat and water utility plant (radius 6).
    Heizwerk,
    /// `1x1` police precinct aiding protest dispersal (unlocks Month 4).
    Polizeiwache,
    /// `2x2` golden *Kaltmiete-Spitze* endgame landmark.
    MegaTower,
    /// `2x2` pre-placed non-demolishable *Rotes Rathaus*.
    Rathaus,
    /// `1x1` pocket *Stadtpark* boosting nearby land value/hype and calming unrest (radius 3).
    CityPark,
    /// `1x1` Berlin *U-Bahn* entrance boosting nearby willingness-to-pay (radius 5, needs road).
    UbahnStation,
    /// `1x1` modern insulated *Neubau* apartment block (§ 556f BGB rent-freeze exempt, Stage 2).
    Neubau,
}

impl BuildingKind {
    /// Canonical list of all building kinds.
    pub const ALL: [Self; 15] = [
        Self::Road,
        Self::Altbau,
        Self::Plattenbau,
        Self::Superblock2x1,
        Self::Superblock2x2,
        Self::Spaeti,
        Self::MatchaBistro,
        Self::KlangwerkClub,
        Self::Heizwerk,
        Self::Polizeiwache,
        Self::MegaTower,
        Self::Rathaus,
        Self::CityPark,
        Self::UbahnStation,
        Self::Neubau,
    ];

    /// Returns static catalog metadata for this building kind.
    #[must_use]
    pub const fn spec(self) -> BuildingSpec {
        building_spec(self)
    }

    /// Returns `true` if this building generates residential rent.
    #[must_use]
    pub const fn is_residential(self) -> bool {
        self.spec().residential
    }

    /// Returns `true` if this building can be absorbed as a `1x1` residential parcel in a merge.
    #[must_use]
    pub const fn is_mergeable_residential(self) -> bool {
        matches!(self, Self::Altbau | Self::Neubau | Self::Plattenbau)
    }

    /// Returns `true` if this is a merged super-block (`2x1` or `2x2`).
    #[must_use]
    pub const fn is_superblock(self) -> bool {
        matches!(self, Self::Superblock2x1 | Self::Superblock2x2)
    }

    /// Returns `true` if this building is a creative-scene venue boosting hype.
    #[must_use]
    pub const fn is_creative_venue(self) -> bool {
        matches!(
            self,
            Self::Spaeti | Self::MatchaBistro | Self::KlangwerkClub
        )
    }
}

/// Static catalog metadata describing a [`BuildingKind`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildingSpec {
    /// Building kind.
    pub kind: BuildingKind,
    /// Base construction or merge cost in EUR.
    pub cost_eur: i64,
    /// Footprint width along `+X` in tiles.
    pub w: u8,
    /// Footprint depth along `+Z` in tiles.
    pub h: u8,
    /// Base residential apartment unit count.
    pub base_units: u32,
    /// Base monthly rent in `EUR/m^2`.
    pub base_rent_eur_sqm: f32,
    /// Base monthly upkeep at `100%` maintenance in EUR.
    pub base_upkeep_eur: i64,
    /// Base hype aura contribution (negative reduces hype).
    pub base_hype: f32,
    /// Aura radius in tiles.
    pub hype_radius: u8,
    /// Utility coverage radius in tiles (`> 0` for `Heizwerk`).
    pub utility_radius: u8,
    /// Earliest elapsed month (`1`-based) when this building unlocks.
    pub unlock_month: u32,
    /// Whether this building houses rent-paying tenants.
    pub residential: bool,
    /// Whether the player may demolish this building.
    pub demolishable: bool,
    /// Short display label.
    pub label: &'static str,
}

/// Rent pricing tier for a residential building.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum RentTier {
    /// `1.0x` base rent, minimal unrest.
    #[default]
    Fair,
    /// `1.65x` base rent, moderate unrest.
    Greedy,
    /// `2.45x` base rent, heavy unrest.
    Shark,
    /// `3.30x` base rent, unlocked while `indexmiete_auto` decree is active.
    Ultra,
}

impl RentTier {
    /// Base rent multiplier for this tier.
    #[must_use]
    pub const fn multiplier(self) -> f32 {
        match self {
            Self::Fair => 1.0,
            Self::Greedy => 1.45,
            Self::Shark => 1.95,
            Self::Ultra => 2.55,
        }
    }

    /// Base local unrest contribution of this rent tier.
    #[must_use]
    pub const fn unrest_base(self) -> f32 {
        match self {
            Self::Fair => 4.0,
            Self::Greedy => 18.0,
            Self::Shark => 36.0,
            Self::Ultra => 52.0,
        }
    }
}

/// Operational condition of a building.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BuildingCondition {
    /// Normal operation.
    #[default]
    Normal,
    /// Undergoing `Luxussanierung` (scaffold + crane).
    Upgrading,
    /// Occupied by squatters (`0 EUR` rent until won in `Amtsgericht`).
    Squatted,
    /// Burst heating/water pipe (reduced rent, steam plume, repairable).
    PipeBurst,
    /// Frozen by an endangered sand-lizard stop-work order (repairable/permit).
    LizardFrozen,
}

/// Active player interaction tool in the bottom dock.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ToolMode {
    /// Select and inspect existing buildings.
    #[default]
    Inspect,
    /// Place a `1x1` road tile.
    BuildRoad,
    /// Legacy variant retained for save/command deserialization (rejected: `Altbau` is buy-only).
    BuildAltbau,
    /// Build a `1x1` modern *Neubau* apartment block (§ 556f BGB rent-cap exempt, unlocks Stage 2).
    BuildNeubau,
    /// Build a `1x1` Plattenbau slab block.
    BuildPlattenbau,
    /// Build a `1x1` corner Spaeti kiosk.
    BuildSpaeti,
    /// Build a `1x1` Matcha-Bistro cafe.
    BuildMatchaBistro,
    /// Build a `1x1` Klangwerk-Club techno venue.
    BuildKlangwerkClub,
    /// Build a `1x1` Heizwerk utility plant.
    BuildHeizwerk,
    /// Build a `1x1` Polizeiwache precinct.
    BuildPolizeiwache,
    /// Build the `2x2` golden Kaltmiete-Spitze mega-tower.
    BuildMegaTower,
    /// Build a `1x1` pocket Stadtpark (unlocks Stage 2).
    BuildCityPark,
    /// Build a `1x1` U-Bahn station entrance (unlocks Stage 4, adjacent to road).
    BuildUbahn,
    /// Merge adjacent `1x1` parcels into a `2x1` or `2x2` super-block.
    MergeBlock,
    /// Demolish a building or road.
    Demolish,
}

impl ToolMode {
    /// Returns the [`BuildingKind`] constructed by this tool, if it is a build tool.
    #[must_use]
    pub const fn building_kind(self) -> Option<BuildingKind> {
        match self {
            Self::BuildRoad => Some(BuildingKind::Road),
            Self::BuildAltbau => Some(BuildingKind::Altbau),
            Self::BuildNeubau => Some(BuildingKind::Neubau),
            Self::BuildPlattenbau => Some(BuildingKind::Plattenbau),
            Self::BuildSpaeti => Some(BuildingKind::Spaeti),
            Self::BuildMatchaBistro => Some(BuildingKind::MatchaBistro),
            Self::BuildKlangwerkClub => Some(BuildingKind::KlangwerkClub),
            Self::BuildHeizwerk => Some(BuildingKind::Heizwerk),
            Self::BuildPolizeiwache => Some(BuildingKind::Polizeiwache),
            Self::BuildMegaTower => Some(BuildingKind::MegaTower),
            Self::BuildCityPark => Some(BuildingKind::CityPark),
            Self::BuildUbahn => Some(BuildingKind::UbahnStation),
            Self::Inspect | Self::MergeBlock | Self::Demolish => None,
        }
    }
}

/// Time-of-day and weather lighting preset.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LightingMood {
    /// Bright sunlit Berlin afternoon.
    #[default]
    Midday,
    /// Warm golden hour.
    Golden,
    /// Dusk/night with glowing amber windows.
    Night,
    /// Moody Berlin rain with wet streets.
    Rain,
}

impl LightingMood {
    /// Parses a `snake_case` slug into a [`LightingMood`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "midday" => Some(Self::Midday),
            "golden" => Some(Self::Golden),
            "night" => Some(Self::Night),
            "rain" => Some(Self::Rain),
            _ => None,
        }
    }

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Midday => "midday",
            Self::Golden => "golden",
            Self::Night => "night",
            Self::Rain => "rain",
        }
    }
}

/// Diorama camera framing preset.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum CameraMode {
    /// Classic 3/4 isometric-diorama view.
    #[default]
    Tactical,
    /// Low tilt-shift street-level closeup.
    StreetDiorama,
    /// High strategic overview of the entire district.
    Strategic,
}

impl CameraMode {
    /// Parses a `snake_case` slug into a [`CameraMode`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "tactical" => Some(Self::Tactical),
            "street_diorama" => Some(Self::StreetDiorama),
            "strategic" => Some(Self::Strategic),
            _ => None,
        }
    }

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tactical => "tactical",
            Self::StreetDiorama => "street_diorama",
            Self::Strategic => "strategic",
        }
    }
}

/// Per-tile tactical overlay heatmap mode.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum HeatmapMode {
    /// No overlay.
    #[default]
    None,
    /// Monthly rent intensity (`EUR/m^2`).
    Rent,
    /// Gentrification hype score.
    Hype,
    /// Local tenant unrest.
    Unrest,
    /// `Heizwerk` power/heat utility coverage.
    Utility,
}

impl HeatmapMode {
    /// Parses a `snake_case` slug into a [`HeatmapMode`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "none" => Some(Self::None),
            "rent" => Some(Self::Rent),
            "hype" => Some(Self::Hype),
            "unrest" => Some(Self::Unrest),
            "utility" => Some(Self::Utility),
            _ => None,
        }
    }

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Rent => "rent",
            Self::Hype => "hype",
            Self::Unrest => "unrest",
            Self::Utility => "utility",
        }
    }
}

/// Berlin political/civic faction identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactionId {
    /// *Mieterverein* tenants association.
    Tenants,
    /// *Berliner Senat* city government.
    Senate,
    /// Real-estate investors & funds.
    Investors,
    /// *Kreativ-Szene* artists, clubbers, and founders.
    Creatives,
}

impl FactionId {
    /// All four factions in canonical order.
    pub const ALL: [Self; 4] = [
        Self::Tenants,
        Self::Senate,
        Self::Investors,
        Self::Creatives,
    ];

    /// Dense array index (`0..4`).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Tenants => 0,
            Self::Senate => 1,
            Self::Investors => 2,
            Self::Creatives => 3,
        }
    }
}

/// High-level game lifecycle state.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum GamePhase {
    /// Animated diorama behind the title screen.
    #[default]
    Title,
    /// Active campaign run.
    Playing,
    /// Victory screen (newspaper front page).
    Victory,
    /// *Goldener Fallschirm in Zuerich* — fled with `>= 250,000 EUR` offshore.
    VictoryOffshore,
    /// *Heiliger der Mieter* — survived 36 months as `HonestCoop` with `>= 85%` tenants & `>= 0 EUR`.
    VictorySaint,
    /// Defeat via `Volksentscheid` reaching `100%`.
    DefeatExpropriated,
    /// Defeat via two consecutive quarters below `-30,000 EUR`.
    DefeatBankrupt,
    /// Post-victory sandbox continuation.
    Endless,
}

impl GamePhase {
    /// Returns `true` for any winning endgame phase eligible to continue in Endless mode.
    #[must_use]
    pub const fn is_victory(self) -> bool {
        matches!(
            self,
            Self::Victory | Self::VictoryOffshore | Self::VictorySaint
        )
    }
}

/// Satirical Berlin disaster or city event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisasterKind {
    /// Transit strike: trams halt, rent `-30%`, upgrades slowed.
    BvxStrike,
    /// Squatters occupy a residential block.
    SquatterWave,
    /// Expropriation march toward the *Rotes Rathaus*.
    ExpropriationRally,
    /// Temporary legal rent freeze (bypassed by `Moebliert` loophole).
    RentFreeze,
    /// Endangered sand-lizard freezes a block.
    SandLizard,
    /// Moody rain bursts pipes on low-maintenance blocks.
    PipeBurstRain,
    /// Chaotic street festival spiking hype and noise.
    StreetFestival,
}

impl DisasterKind {
    /// All seven disaster kinds in canonical order.
    pub const ALL: [Self; 7] = [
        Self::BvxStrike,
        Self::SquatterWave,
        Self::ExpropriationRally,
        Self::RentFreeze,
        Self::SandLizard,
        Self::PipeBurstRain,
        Self::StreetFestival,
    ];
}

/// Canonical audio cue identifiers shared across kernel, audio, app, and web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioCue {
    /// Building placed on land.
    BuildPlace,
    /// Road tile placed.
    RoadPlace,
    /// Super-block merged.
    MergeBlock,
    /// Rent tier raised.
    RentHike,
    /// Rent tier lowered.
    RentLower,
    /// `Luxussanierung` started.
    UpgradeStart,
    /// `Luxussanierung` completed.
    UpgradeDone,
    /// Building demolished.
    Demolish,
    /// Subsidy or monthly coin payout.
    CoinPayout,
    /// Decree stamped or resolved.
    StampDecree,
    /// Courtroom case won.
    GavelWin,
    /// Courtroom case lost.
    GavelLose,
    /// Protest rally started.
    ProtestWhistle,
    /// Police dispatch / dispersal.
    PoliceSiren,
    /// Disaster event alert.
    DisasterAlert,
    /// Pipe burst sound.
    PipeBurst,
    /// Subtle UI click.
    UiClick,
    /// Invalid action buzz.
    UiError,
    /// Victory fanfare.
    VictoryFanfare,
    /// Defeat trombone.
    DefeatTrombone,
    /// Ambient city bed.
    AmbienceCity,
    /// Ambient rain bed.
    AmbienceRain,
    /// Background music loop.
    MusicLoop,
    /// Branching narrative dilemma popup chime.
    DilemmaPop,
    /// Reactive advisor banter strip chime.
    AdvisorChime,
    /// Rival *Graf von Quadratmeter* taunt sting.
    RivalTaunt,
    /// Cash skimmed into Swiss Bank offshore account.
    OffshoreSkim,
    /// *Zweckentfremdung* vacation-rental raid siren.
    RaidSiren,
    /// Single-build undo confirmation pop.
    UndoPop,
    /// Tense `16 s` seamless loop blended in when referendum `>= 62%` or during a crisis.
    MusicTense,
    /// Warm late-night Berlin Späti jazz-lounge `16 s` seamless loop for golden/night moods.
    MusicNight,
}

/// Method for dispersing an active protest rally.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtestMethod {
    /// Hand out oat-milk matcha whitewash flyers.
    PrMatcha,
    /// Bury the rally permit in bureaucratic forms.
    PermitMaze,
    /// Satirical donor-gala police dispatch (boosted by `Polizeiwache`).
    PoliceGala,
}

/// Autonomous diorama agent archetype.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    /// Sidewalk pedestrian commuting along avenues.
    Commuter,
    /// Marching protester carrying a picket sign.
    Protester,
    /// Patrol/dispatch police van.
    PoliceVan,
    /// Yellow Berlin tram gliding across the road/bridge loop.
    Tram,
    /// Cargo barge drifting down the Spree river.
    Barge,
    /// Compact passenger car cruising along Berlin avenues in the right-hand lane.
    TrafficCar,
}

/// Severity tone for ticker toasts.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ToastSeverity {
    /// Neutral informational notice.
    #[default]
    Info,
    /// Positive payout or completion.
    Success,
    /// Caution or escalating unrest.
    Warning,
    /// Urgent crisis or defeat risk.
    Danger,
}

/// Category of a world-space floating alert pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorldPinKind {
    /// Squatted building needing a courtroom eviction case.
    Squatted,
    /// Pipe burst needing repair.
    PipeBurst,
    /// Sand-lizard stop-work freeze needing permit/repair.
    LizardFrozen,
    /// Active `Luxussanierung` upgrade.
    Upgrading,
    /// Active protest rally.
    Protest,
    /// Active disaster epicenter.
    Disaster,
}

/// Discrete integer tile coordinate on the `16x16` grid.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
pub struct TileCoord {
    /// Column index (`0..16`).
    pub x: u8,
    /// Row index (`0..16`).
    pub z: u8,
}

impl TileCoord {
    /// Creates a new [`TileCoord`].
    #[inline]
    #[must_use]
    pub const fn new(x: u8, z: u8) -> Self {
        Self { x, z }
    }

    /// Returns `true` when both coordinates lie strictly inside `0..GRID_SIZE_U8`.
    #[inline]
    #[must_use]
    pub const fn in_bounds(self) -> bool {
        self.x < GRID_SIZE_U8 && self.z < GRID_SIZE_U8
    }

    /// Returns the dense row-major tile index (`0..256`), or `None` if out of bounds.
    #[inline]
    #[must_use]
    pub const fn index(self) -> Option<usize> {
        tile_index(self.x, self.z)
    }
}

/// Named horizontal world-space position in meters (replaces anonymous tuples).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldPos2 {
    /// World `X` in meters.
    pub x: f32,
    /// World `Z` in meters.
    pub z: f32,
}

/// Named rectangular tile footprint dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Footprint {
    /// Width along `+X` in tiles.
    pub w: u8,
    /// Depth along `+Z` in tiles.
    pub h: u8,
}

/// Stable monotonically assigned identifier for a placed building.
#[repr(transparent)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct BuildingId(pub u32);

impl fmt::Display for BuildingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bldg:{}", self.0)
    }
}

/// Converts `(x, z)` into a dense row-major tile index (`0..256`).
#[inline]
#[must_use]
pub const fn tile_index(x: u8, z: u8) -> Option<usize> {
    if x < GRID_SIZE_U8 && z < GRID_SIZE_U8 {
        Some((z as usize) * GRID_SIZE + (x as usize))
    } else {
        None
    }
}

/// Computes the world-space center of a footprint anchored at `(tx, tz)` with size `(w, h)`.
#[inline]
#[must_use]
pub fn tile_center_world(tx: u8, tz: u8, w: u8, h: u8) -> WorldPos2 {
    let wx = f32::from(w).mul_add(0.5, f32::from(tx)) * TILE_SIZE_M;
    let wz = f32::from(h).mul_add(0.5, f32::from(tz)) * TILE_SIZE_M;
    WorldPos2 { x: wx, z: wz }
}

/// Typed error returned by simulation commands, presets, and save-file parsing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SimError {
    /// Tile coordinate lies outside the `16x16` grid.
    #[error("tile coordinate ({x}, {z}) is out of bounds")]
    OutOfBounds {
        /// Column index.
        x: u8,
        /// Row index.
        z: u8,
    },
    /// Player lacks enough cash for the requested action.
    #[error("insufficient funds: need {required_eur} EUR, have {available_eur} EUR")]
    InsufficientFunds {
        /// Required cost in EUR.
        required_eur: i64,
        /// Currently available cash in EUR.
        available_eur: i64,
    },
    /// Target tile is already occupied by another building.
    #[error("tile is already occupied")]
    TileOccupied,
    /// Target terrain cannot host the requested building.
    #[error("invalid terrain for placement")]
    InvalidTerrain,
    /// Referenced building does not exist.
    #[error("building {0} not found")]
    BuildingNotFound(u32),
    /// Building is protected and cannot be demolished.
    #[error("building cannot be demolished")]
    NotDemolishable,
    /// Action applies only to residential buildings.
    #[error("building is not residential")]
    NotResidential,
    /// Building or tool is not yet unlocked.
    #[error("unlocks at month {0}")]
    LockedUntilMonth(u32),
    /// Building is already luxury-renovated or currently upgrading.
    #[error("building is already renovated or upgrading")]
    AlreadyLuxury,
    /// Building condition prevents the requested action.
    #[error("invalid building condition for action")]
    InvalidCondition,
    /// No valid `2x1` or `2x2` merge cluster exists at the target location.
    #[error("no valid merge candidate at target")]
    NoMergeCandidate,
    /// No courtroom case is currently open.
    #[error("no active court case")]
    NoActiveCourt,
    /// No disaster event is currently active.
    #[error("no active disaster")]
    NoActiveDisaster,
    /// No active protest rallies remain to disperse.
    #[error("no active protests")]
    NoActiveProtest,
    /// Resolution choice index is out of range.
    #[error("invalid choice index")]
    InvalidChoice,
    /// Unknown subsidy identifier.
    #[error("unknown subsidy id")]
    UnknownSubsidy,
    /// Subsidy is locked, on cooldown, or Senate approval is too low.
    #[error("subsidy is currently unavailable")]
    SubsidyUnavailable,
    /// Unknown decree identifier.
    #[error("unknown decree id")]
    UnknownDecree,
    /// Decree is not yet unlocked.
    #[error("decree is locked")]
    DecreeLocked,
    /// Command is not allowed in the current game phase.
    #[error("command not permitted in current game phase")]
    InvalidPhase,
    /// Command violates an archetype or gameplay rule.
    #[error("invalid command: {0}")]
    InvalidCommand(&'static str),
    /// Unknown gamestate preset slug.
    #[error("unknown preset slug")]
    UnknownPreset,
    /// Save JSON failed deserialization or validation.
    #[error("invalid save data: {0}")]
    InvalidSave(&'static str),
    /// No active narrative dilemma to resolve.
    #[error("no active dilemma")]
    NoActiveDilemma,
    /// No recent build action available to undo.
    #[error("nothing to undo")]
    NothingToUndo,
    /// Building is not owned by the expected party.
    #[error("invalid building owner for action")]
    InvalidOwner,
}
