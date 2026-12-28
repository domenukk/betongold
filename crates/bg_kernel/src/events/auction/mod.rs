//! Compact live *Zwangsversteigerung* (foreclosure auction) event for finite heritage `Altbau`
//! stock against rival *Graf von Quadratmeter* (Stage 4+, every `~14` months).

use crate::core::Xoshiro256PlusPlus;
use serde::{Deserialize, Serialize};

use crate::{
    grid::CityGrid,
    ids::{BuildingId, BuildingKind, BuildingOwner, KiezId, building_spec},
    kiez::kiez_for_building,
    numeric::scale_bps,
};

/// Minimum bid increment in EUR for a live *Zwangsversteigerung* auction.
pub const AUCTION_MIN_INCREMENT_EUR: i64 = 2_000;

/// Active *Zwangsversteigerung* auction state stored inside `SimState`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveAuction {
    /// Target `Neutral` `Altbau` building being auctioned.
    pub building_id: BuildingId,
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
    /// Minimum raise increment in EUR (`2,000`).
    pub min_increment_eur: i64,
    /// Hidden ceiling in EUR that *Graf von Quadratmeter* is willing to pay.
    pub rival_max_bid_eur: i64,
    /// `true` when the player currently holds the high bid.
    pub player_leading: bool,
    /// Remaining bid exchanges before the gavel falls.
    pub rounds_left: u8,
    /// Remaining in-game months before the auction closes automatically.
    pub months_left: u8,
}

impl ActiveAuction {
    /// Next required bid in EUR for the player to take the lead.
    #[inline]
    #[must_use]
    pub const fn next_bid_eur(&self) -> i64 {
        self.current_bid_eur.saturating_add(self.min_increment_eur)
    }
}

/// Rolls the next auction cooldown (`12..=16` months, mean `14`).
#[must_use]
pub fn roll_auction_cooldown(rng: &mut Xoshiro256PlusPlus) -> u8 {
    u8::try_from(rng.range_usize(12, 16)).unwrap_or(14)
}

/// Attempts to start a new *Zwangsversteigerung* on a random `Neutral` `Altbau`.
#[must_use]
pub fn try_spawn_auction(
    grid: &CityGrid,
    rng: &mut Xoshiro256PlusPlus,
    price_fn: impl Fn(BuildingKind, bool) -> i64,
) -> Option<ActiveAuction> {
    let mut candidates = Vec::new();
    for bldg in &grid.buildings {
        if bldg.owner == BuildingOwner::Neutral
            && bldg.kind == BuildingKind::Altbau
            && !bldg.has_oma_erna
        {
            candidates.push(bldg.id);
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let idx = rng.range_usize(0, candidates.len() - 1);
    let id = *candidates.get(idx)?;
    let bldg = grid.building(id)?;
    let market_price = price_fn(bldg.kind, bldg.luxury).max(10_000);
    let start_raw = scale_bps(market_price, 7_000);
    let start_bid = ((start_raw.saturating_add(500)) / 1_000)
        .saturating_mul(1_000)
        .max(8_000);
    let max_bps = i64::try_from(rng.range_usize(9_500, 13_500)).unwrap_or(11_500);
    let rival_max = ((scale_bps(market_price, max_bps).saturating_add(500)) / 1_000)
        .saturating_mul(1_000)
        .max(start_bid);
    Some(ActiveAuction {
        building_id: id,
        building_label: format!(
            "{} ({}, {})",
            building_spec(bldg.kind).label,
            bldg.x,
            bldg.z
        ),
        kiez: kiez_for_building(bldg),
        x: bldg.x,
        z: bldg.z,
        current_bid_eur: start_bid,
        min_increment_eur: AUCTION_MIN_INCREMENT_EUR,
        rival_max_bid_eur: rival_max,
        player_leading: false,
        rounds_left: 4,
        months_left: 2,
    })
}
