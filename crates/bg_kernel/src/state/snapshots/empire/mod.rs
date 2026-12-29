//! Empire, city-planner, auction, and run-statistics snapshot structures.

use serde::{Deserialize, Serialize};

use crate::ids::KiezId;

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
    /// Pending 3-card annual Boardroom Pivot choices.
    #[serde(default)]
    pub pending_pivots: [Option<crate::ids::BoardroomPivotId>; 3],
    /// Run mode (`campaign` or `sandbox`).
    #[serde(default)]
    pub mode: crate::ids::RunMode,
}

/// Cumulative run-scoped statistics surfaced inside [`super::HudSnapshot`].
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
    /// Number of `BuildingKind::CityPark` tiles currently owned by the player.
    pub parks_owned: u32,
    /// Number of `BuildingKind::Neubau` blocks currently owned by the player.
    pub neubau_owned: u32,
    /// Peak district average rent observed during this run (`EUR/m^2`).
    pub max_rent_eur_sqm: f32,
    /// Cumulative gross monthly rent collected during active play in EUR.
    pub total_rent_collected_eur: i64,
}

/// Live *Zwangsversteigerung* auction payload inside [`super::HudSnapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuctionSnapshot {
    /// Target `Altbau` building ID.
    pub building_id: u32,
    /// Display label (e.g. `"Altbau (4, 6)"`).
    pub building_label: String,
    /// Kiez containing the building.
    pub kiez: KiezId,
    /// Anchor column (`0..20`).
    pub x: u8,
    /// Anchor row (`0..20`).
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
    /// Building archetype being auctioned (e.g. `Altbau` / `Plattenbau`).
    #[serde(default = "default_altbau")]
    pub building_kind: crate::ids::BuildingKind,
    /// `true` if the auctioned building is already luxury-renovated.
    #[serde(default)]
    pub luxury: bool,
    /// Residential apartment count inside the auctioned building.
    #[serde(default)]
    pub units: u16,
    /// Normal neutral market buyout price in EUR for comparison against the current bid.
    #[serde(default)]
    pub market_value_eur: i64,
    /// Estimated monthly gross rent at `Greedy` tier if acquired by the player.
    #[serde(default)]
    pub est_monthly_rent_eur: i64,
    /// Live local rent willingness (`EUR/m²`).
    #[serde(default)]
    pub willingness_eur_sqm: f32,
    /// Berlin *Lage* location quality tier.
    #[serde(default)]
    pub lage: crate::ids::LocationTier,
    /// Spatial amenity bitmask (`bit 0=Spree, 1=CityPark, 2=Park, 3=U-Bahn, 4=Smog, 5=Späti, 6=Club`).
    #[serde(default)]
    pub lage_flags: u16,
}

const fn default_altbau() -> crate::ids::BuildingKind {
    crate::ids::BuildingKind::Altbau
}
