//! Additive v2 canonical enums and constants (`docs/CONTRACTS_V2.md`).

use serde::{Deserialize, Serialize};

/// Target offshore Swiss Bank balance in EUR for the `victory_offshore` ending.
pub const OFFSHORE_TARGET_EUR: i64 = 250_000;

/// Maximum age in fixed ticks (`3.0 s` at `60 Hz`) for `undo_last_build`.
pub const UNDO_WINDOW_TICKS: u64 = 180;

/// Protected 1904 lease rent rate (`EUR/m^2`) for *Oma Erna*'s iconic apartment block.
pub const OMA_ERNA_RENT_EUR_SQM: f32 = 2.10;

/// Upfront cost to sabotage a rival *`ImmoRex` AG* building.
pub const SABOTAGE_RIVAL_COST_EUR: i64 = 4_500;

/// Monthly *Zweckentfremdung* raid fine on flagged vacation rentals when unprotected.
pub const VACATION_RAID_FINE_EUR: i64 = 12_000;

/// Months survived as `HonestCoop` for the `victory_saint` ending.
pub const SAINT_VICTORY_MONTHS: u32 = 36;

/// Illustrated satirical advisor identifier (`web/art/portrait_<id>.webp`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AdvisorId {
    /// Dr. von Hebel — ruthless corporate strategist.
    #[default]
    Hebel,
    /// Baerbel Klinke — fiery *Mieterverein* tenants' union leader.
    Baerbel,
    /// Senatsrat Faxmann — bureaucratic Berlin Senate liaison.
    Faxmann,
    /// Matti — techno DJ, Späti philosopher, and *Kreativ-Szene* voice.
    Matti,
    /// Richterin Dr. Streng — razor-tongued *Amtsgericht* judge.
    Streng,
    /// Graf von Quadratmeter — rival landlord CEO of *`ImmoRex` AG*.
    Quadratmeter,
}

impl AdvisorId {
    /// Canonical list of all 6 advisors.
    pub const ALL: [Self; 6] = [
        Self::Hebel,
        Self::Baerbel,
        Self::Faxmann,
        Self::Matti,
        Self::Streng,
        Self::Quadratmeter,
    ];
}

/// Six named Berlin micro-districts covering the `16x16` grid.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum KiezId {
    /// North-west bank (`x 0..5, z 0..10`).
    UferWest,
    /// Central civic & historic core containing *Rotes Rathaus* (`x 5..10, z 0..10`).
    #[default]
    KreuzKern,
    /// North-east district (`x 10..16, z 0..9`).
    OstPlatte,
    /// South-west industrial/waterfront tip (`x 0..5, z 11..16`).
    IndustrieSpitze,
    /// South-central riverfront (`x 5..11, z 11..16`).
    SpreeSued,
    /// South-east residential & rival stronghold (`x 11..16, z 9..16`).
    SuedKiez,
}

impl KiezId {
    /// All six Kieze in canonical dense order.
    pub const ALL: [Self; 6] = [
        Self::UferWest,
        Self::KreuzKern,
        Self::OstPlatte,
        Self::IndustrieSpitze,
        Self::SpreeSued,
        Self::SuedKiez,
    ];

    /// Dense array index (`0..6`).
    #[inline]
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::UferWest => 0,
            Self::KreuzKern => 1,
            Self::OstPlatte => 2,
            Self::IndustrieSpitze => 3,
            Self::SpreeSued => 4,
            Self::SuedKiez => 5,
        }
    }

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UferWest => "ufer_west",
            Self::KreuzKern => "kreuz_kern",
            Self::OstPlatte => "ost_platte",
            Self::IndustrieSpitze => "industrie_spitze",
            Self::SpreeSued => "spree_sued",
            Self::SuedKiez => "sued_kiez",
        }
    }
}

/// Emergent dynamic identity of a Berlin Kiez.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum KiezIdentity {
    /// Affordable baseline neighborhood.
    #[default]
    WorkingClass,
    /// Creative-scene stronghold (`+25%` club/Spaeti hype).
    Bohemian,
    /// Rising hype and rent (`+20%` applicant queue, `+12%` rent).
    Gentrifying,
    /// Affluent renovated enclave (`+30%` luxury rent, `-20%` club hype).
    YuppieFortress,
    /// High-unrest activist stronghold (`+40%` unrest/squatter risk, `-15%` rent collection).
    RebelZone,
    /// Super-block glass showcase (`+35%` superblock rent, high investor approval).
    LuxuryEnclave,
}

/// Ownership classification of a placed building.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BuildingOwner {
    /// Owned by the player's holding company.
    #[default]
    Player,
    /// Neighbor-owned building available to buy for the player's portfolio.
    Neutral,
    /// Owned by rival *`ImmoRex` AG* (*Graf von Quadratmeter*).
    Rival,
    /// Public civic asset (*Rotes Rathaus* and starter roads).
    Civic,
}

/// Campaign difficulty preset.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    /// Forgiving pacing (`0.72x` referendum buildup, `0.75x` rival speed, `1.15x` subsidies).
    Relaxed,
    /// Canonical balanced Berlin challenge (`1.0x`).
    #[default]
    Standard,
    /// Brutal satirical gauntlet (`1.30x` referendum buildup, `1.25x` rival speed, `0.85x` subsidies).
    BerlinHell,
}

impl Difficulty {
    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Relaxed => "relaxed",
            Self::Standard => "standard",
            Self::BerlinHell => "berlin_hell",
        }
    }

    /// Parses a `snake_case` slug.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "relaxed" => Some(Self::Relaxed),
            "standard" => Some(Self::Standard),
            "berlin_hell" => Some(Self::BerlinHell),
            _ => None,
        }
    }

    /// Upkeep multiplier in basis points (`10_000 = 1.0x`) for this difficulty.
    #[must_use]
    pub const fn upkeep_bps(self) -> i64 {
        match self {
            Self::Relaxed => 7_200,
            Self::Standard => 10_000,
            Self::BerlinHell => 13_000,
        }
    }

    /// Rent revenue multiplier for this difficulty.
    #[must_use]
    pub const fn rent_mult(self) -> f32 {
        match self {
            Self::Relaxed => 1.25,
            Self::Standard => 1.0,
            Self::BerlinHell => 0.95,
        }
    }

    /// Unrest buildup multiplier for this difficulty.
    #[must_use]
    pub const fn unrest_mult(self) -> f32 {
        match self {
            Self::Relaxed => 0.72,
            Self::Standard => 1.0,
            Self::BerlinHell => 1.30,
        }
    }

    /// Referendum positive buildup multiplier.
    #[must_use]
    pub const fn referendum_mult(self) -> f32 {
        match self {
            Self::Relaxed => 0.72,
            Self::Standard => 1.0,
            Self::BerlinHell => 1.30,
        }
    }

    /// Rival AI income/expansion speed multiplier in basis points.
    #[must_use]
    pub const fn rival_speed_bps(self) -> i64 {
        match self {
            Self::Relaxed => 7_500,
            Self::Standard => 10_000,
            Self::BerlinHell => 12_500,
        }
    }

    /// Subsidy payout multiplier in basis points.
    #[must_use]
    pub const fn subsidy_bps(self) -> i64 {
        match self {
            Self::Relaxed => 11_500,
            Self::Standard => 10_000,
            Self::BerlinHell => 8_500,
        }
    }
}

/// Round-2 *Amtsgericht* courtroom appeal or settlement action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CourtAppealAction {
    /// Slip a deluxe "symposium honorarium" for the highest appeal win chance (`+scandal`).
    AppealBribe,
    /// Cite an obscure 1924 Prussian attic-beam loophole (moderate cost & odds, low scandal).
    AppealLoophole,
    /// Pay relocation cash directly to end the squat immediately (`100%` guaranteed).
    Settle,
}

/// Residential unit capacity supplied by a single `Heizwerk` utility plant.
pub const HEIZWERK_CAPACITY_UNITS: u32 = 140;

/// One-time EUR fee to switch a merged super-block's courtyard spec after the first free pick.
pub const COURTYARD_SPEC_SWITCH_COST_EUR: i64 = 6_000;

/// Monthly *Leerstand* vacancy fine per player residential block below [`VACANCY_THRESHOLD_PCT`] at Stage 5+.
pub const VACANCY_FINE_EUR: i64 = 250;

/// Occupancy percentage below which a residential building incurs [`VACANCY_FINE_EUR`] at Stage 5+.
pub const VACANCY_THRESHOLD_PCT: u8 = 35;

/// Countdown length in months for the binding Act III *Volksentscheid* referendum vote.
pub const REFERENDUM_COUNTDOWN_MONTHS: u8 = 12;

/// Cooldown length in months after surviving a *Volksentscheid* referendum vote.
pub const REFERENDUM_COOLDOWN_MONTHS: u8 = 24;

/// Investor rally cash bonus awarded when surviving a *Volksentscheid* referendum vote.
pub const REFERENDUM_RALLY_BONUS_EUR: i64 = 40_000;

/// Target tenant demographic assigned to a player residential building (`docs/CONTRACTS_V5.md`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum TenantGroup {
    /// Calm, loyal residents (`1.0x` rent, `-20%` unrest, steady in recession, `+10%` near Spaeti/Park).
    #[default]
    Locals,
    /// Artists & founders (`1.15x` rent, radiates `+3.5` hype in radius `3`, loves Spaeti/Club).
    Creatives,
    /// Affluent newcomers (`1.65x` rent, needs `hype >= 42` or `luxury` or `Ubahn` to stay full).
    Expats,
}

impl TenantGroup {
    /// Canonical list of all three tenant demographics.
    pub const ALL: [Self; 3] = [Self::Locals, Self::Creatives, Self::Expats];

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Locals => "locals",
            Self::Creatives => "creatives",
            Self::Expats => "expats",
        }
    }

    /// Base rent multiplier for this tenant group.
    #[must_use]
    pub const fn rent_mult(self) -> f32 {
        match self {
            Self::Locals => 1.0,
            Self::Creatives => 1.15,
            Self::Expats => 1.65,
        }
    }

    /// Local unrest multiplier for this tenant group.
    #[must_use]
    pub const fn unrest_mult(self) -> f32 {
        match self {
            Self::Locals => 0.80,
            Self::Creatives => 0.90,
            Self::Expats => 1.0,
        }
    }

    /// Compact 2-bit visual tag index (`0..=2`).
    #[must_use]
    pub const fn tag_bits(self) -> u32 {
        match self {
            Self::Locals => 0,
            Self::Creatives => 1,
            Self::Expats => 2,
        }
    }
}

/// Courtyard specialization applied to a merged `2x1` or `2x2` super-block (`docs/CONTRACTS_V5.md`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum CourtyardSpec {
    /// Default unspecialized merged super-block.
    #[default]
    Standard,
    /// *Gruener Hof*: `-30%` unrest, `+15` local hype, `+10%` locals/creatives willingness.
    Garden,
    /// *Tiefgarage & Concierge*: `+45%` rent, `+20%` expats willingness, `+20%` unrest.
    Concierge,
    /// *Co-Living Mikrolofts*: `+55%` units, bypasses `Mietendeckel`, `+2` scandal/mo, `+25%` unrest.
    Microlofts,
}

impl CourtyardSpec {
    /// Canonical list of all four courtyard specializations.
    pub const ALL: [Self; 4] = [
        Self::Standard,
        Self::Garden,
        Self::Concierge,
        Self::Microlofts,
    ];

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Garden => "garden",
            Self::Concierge => "concierge",
            Self::Microlofts => "microlofts",
        }
    }

    /// Effective rent multiplier on the super-block.
    #[must_use]
    pub const fn rent_mult(self) -> f32 {
        match self {
            Self::Concierge => 1.45,
            Self::Standard | Self::Garden | Self::Microlofts => 1.0,
        }
    }

    /// Unit-capacity multiplier in basis points (`10_000 = 1.0x`).
    #[must_use]
    pub const fn unit_bps(self) -> i64 {
        match self {
            Self::Microlofts => 15_500,
            Self::Standard | Self::Garden | Self::Concierge => 10_000,
        }
    }

    /// Local unrest multiplier on the super-block.
    #[must_use]
    pub const fn unrest_mult(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::Garden => 0.70,
            Self::Concierge => 1.20,
            Self::Microlofts => 1.25,
        }
    }

    /// Compact 2-bit visual tag index (`0..=3`).
    #[must_use]
    pub const fn tag_bits(self) -> u32 {
        match self {
            Self::Standard => 0,
            Self::Garden => 1,
            Self::Concierge => 2,
            Self::Microlofts => 3,
        }
    }
}

/// Four-phase macro Berlin real-estate market cycle (`docs/CONTRACTS_V5.md`, active Stage 4+).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum MarketPhase {
    /// Steady expansion (`5%` APR, `1.15x` rent willingness, `1.00x` buy, `1.05x` resale).
    #[default]
    Boom,
    /// Overheated boom (`7%` APR, `1.32x` rent willingness, `1.28x` buy, `1.35x` resale).
    Bubble,
    /// Tight monetary squeeze (`14%` APR, `1.05x` rent willingness, `0.95x` buy, `0.95x` resale).
    RateHike,
    /// Downturn fire-sale (`6%` APR, `0.85x` rent willingness, `0.72x` buy, `0.80x` resale).
    Recession,
}

impl MarketPhase {
    /// Canonical ordered cycle of all four phases.
    pub const ALL: [Self; 4] = [Self::Boom, Self::Bubble, Self::RateHike, Self::Recession];

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boom => "boom",
            Self::Bubble => "bubble",
            Self::RateHike => "rate_hike",
            Self::Recession => "recession",
        }
    }

    /// Advances to the next phase in the 4-phase macro cycle.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Boom => Self::Bubble,
            Self::Bubble => Self::RateHike,
            Self::RateHike => Self::Recession,
            Self::Recession => Self::Boom,
        }
    }

    /// Base annual loan interest rate percentage (`5..=14`).
    #[must_use]
    pub const fn apr_pct(self) -> u8 {
        match self {
            Self::Boom => 5,
            Self::Bubble => 7,
            Self::RateHike => 14,
            Self::Recession => 6,
        }
    }

    /// Tenant rent willingness-to-pay multiplier.
    #[must_use]
    pub const fn rent_mult(self) -> f32 {
        match self {
            Self::Boom => 1.15,
            Self::Bubble => 1.32,
            Self::RateHike => 1.05,
            Self::Recession => 0.85,
        }
    }

    /// Neutral property purchase price multiplier in basis points (`10_000 = 1.0x`).
    #[must_use]
    pub const fn buy_bps(self) -> i64 {
        match self {
            Self::Boom => 10_000,
            Self::Bubble => 12_800,
            Self::RateHike => 9_500,
            Self::Recession => 7_200,
        }
    }

    /// Player property resale refund multiplier in basis points (`10_000 = 1.0x`).
    #[must_use]
    pub const fn resale_bps(self) -> i64 {
        match self {
            Self::Boom => 10_500,
            Self::Bubble => 13_500,
            Self::RateHike => 9_500,
            Self::Recession => 8_000,
        }
    }
}

/// Replayable Berlin district scenario preset (`docs/CONTRACTS_V5.md`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioId {
    /// Classic Spree bend, balanced (`€550k / €30/m²`).
    #[default]
    KreuzKiez,
    /// Affluent north-bank, strict Denkmalschutz (`+30%` renovate, `+15` hype, `€820k / €38/m²`).
    MitteSpitze,
    /// Dense cheap *Plattenbau* blocks (`-12` hype, `0.75x` buyouts, `+25%` unrest, `€500k / €26/m²`).
    OstPlatte,
}

impl ScenarioId {
    /// Canonical list of all three playable scenarios.
    pub const ALL: [Self; 3] = [Self::KreuzKiez, Self::MitteSpitze, Self::OstPlatte];

    /// Canonical `snake_case` slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KreuzKiez => "kreuz_kiez",
            Self::MitteSpitze => "mitte_spitze",
            Self::OstPlatte => "ost_platte",
        }
    }

    /// Parses a `snake_case` slug into a [`ScenarioId`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "kreuz_kiez" => Some(Self::KreuzKiez),
            "mitte_spitze" => Some(Self::MitteSpitze),
            "ost_platte" => Some(Self::OstPlatte),
            _ => None,
        }
    }

    /// Bitmask bit (`1 << idx`) used to track conquered Berlin boroughs across multi-district runs.
    #[must_use]
    pub const fn mask_bit(self) -> u8 {
        match self {
            Self::KreuzKiez => 1 << 0,
            Self::MitteSpitze => 1 << 1,
            Self::OstPlatte => 1 << 2,
        }
    }
}

/// Optional replayability run challenge mutator selected on new-game start.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum RunMutator {
    /// Classic Berlin landlord balance.
    #[default]
    None,
    /// Permanent citywide rent cap on non-furnished, non-Neubau, non-Micro-Loft housing.
    Mietendeckel,
    /// Starts immediately in a 14% Rate Hike crunch with +35% quarterly property tax.
    Zinsschock,
    /// *`ImmoRex` AG* deploys early on the south bank, expands 30% faster, and runs tighter auctions.
    RivalBlitz,
}

impl RunMutator {
    /// Canonical ordered list of all run mutators.
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::Mietendeckel,
        Self::Zinsschock,
        Self::RivalBlitz,
    ];
}

/// Permanent annual roguelite *Geschäftsmodell* (Boardroom Pivot) drafted at Year 1/2/3 end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardroomPivotId {
    /// `-50%` bank interest & `+€40k` credit cap, but `+50%` Scandal from Senate grants.
    JerseyBriefkasten,
    /// Parks & Garden courtyards pay `+€650/mo` green subsidy, but `Shark`/`Ultra` adds `+3` unrest.
    EsgGreenwashing,
    /// Eviction Court `+15%` win odds & `-40%` cost, but Tenants' Union capped at `50%`.
    EigenbedarfKanzlei,
    /// Vacation rentals earn `+30%` more rent, but add `+2%` extra Scandal/mo each.
    AirbnbSchattenflotte,
    /// `Locals` pay `+25%` rent and never squat, but `Tech` tenants pay `-25%`.
    KiezMaezen,
    /// Merges & `Luxussanierung` cost `-30%`, but quarterly *Grundsteuer* rises `+20%`.
    BetonSyndikat,
}

impl BoardroomPivotId {
    /// Canonical list of all 6 Boardroom Pivots.
    pub const ALL: [Self; 6] = [
        Self::JerseyBriefkasten,
        Self::EsgGreenwashing,
        Self::EigenbedarfKanzlei,
        Self::AirbnbSchattenflotte,
        Self::KiezMaezen,
        Self::BetonSyndikat,
    ];

    /// Bitmask bit (`1 << idx`) stored in `CityPlannerState::pivots_mask`.
    #[must_use]
    pub const fn mask_bit(self) -> u8 {
        match self {
            Self::JerseyBriefkasten => 1 << 0,
            Self::EsgGreenwashing => 1 << 1,
            Self::EigenbedarfKanzlei => 1 << 2,
            Self::AirbnbSchattenflotte => 1 << 3,
            Self::KiezMaezen => 1 << 4,
            Self::BetonSyndikat => 1 << 5,
        }
    }
}

/// Creative playground action available strictly when `SimState::sandbox == true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxActionKind {
    /// Injects `+€100,000` into the sandbox treasury.
    AddCash,
    /// Resets referendum, scandal, transient unrest, and active protests to calm levels.
    CalmCity,
    /// Advances immediately to the next Berlin market cycle phase (`Boom -> Bubble -> Rates -> Sale`).
    CycleMarket,
    /// Unlocks Tempelhofer Feld / landmark reserve, Spree-Brücke Ost, and City Charter at once.
    UnlockMasterplan,
    /// Triggers a random Berlin satirical dilemma (or disaster if a dilemma is already open).
    TriggerChaos,
}

/// High-level run mode surfaced in HUD snapshots.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    /// Standard or challenge campaign run.
    #[default]
    Campaign,
    /// Stage-6 creative sandbox playground.
    Sandbox,
}

/// Berlin *Mietspiegel*-inspired location quality tier (*Lage*) derived from willingness-to-pay
/// and nearby spatial amenities (Spree waterfront, parks, U-Bahn, Späti, smog).
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LocationTier {
    /// *Einfache Lage* — industrial smog or low-demand outskirts.
    Simple,
    /// *Mittlere Lage* — everyday Berlin residential neighborhood.
    #[default]
    Medium,
    /// *Gute Lage* — desirable park, Späti, or transit-linked block.
    Good,
    /// *Top-Lage* — elite Spree waterfront, park, U-Bahn, or high-hype hotspot.
    Prime,
}

impl LocationTier {
    /// Classifies a parcel's live Berlin *Lage* from its rent willingness (`EUR/m²`) and spatial
    /// amenity bitmask (`FLAG_RIVER`, `FLAG_NAT_PARK`, `FLAG_CITY_PARK`, `FLAG_UBAHN`, `FLAG_SMOG`).
    #[must_use]
    pub fn classify(willingness_eur_sqm: f32, lage_flags: u16) -> Self {
        let has_river = (lage_flags & (1 << 0)) != 0;
        let has_park = (lage_flags & ((1 << 1) | (1 << 2))) != 0;
        let has_ubahn = (lage_flags & (1 << 3)) != 0;
        let has_smog = (lage_flags & (1 << 4)) != 0;
        let has_spaeti = (lage_flags & (1 << 5)) != 0;
        let perk_count = u8::from(has_river) + u8::from(has_park) + u8::from(has_ubahn);

        if !has_smog
            && (willingness_eur_sqm >= 27.5 || (willingness_eur_sqm >= 22.0 && perk_count >= 2))
        {
            Self::Prime
        } else if !has_smog
            && (willingness_eur_sqm >= 19.0
                || (willingness_eur_sqm >= 16.0 && (perk_count >= 1 || has_spaeti)))
        {
            Self::Good
        } else if willingness_eur_sqm < 13.5 || (has_smog && willingness_eur_sqm < 17.5) {
            Self::Simple
        } else {
            Self::Medium
        }
    }
}
