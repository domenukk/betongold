//! Rival landlord AI — *Graf von Quadratmeter* (`ImmoRex AG`).

use crate::core::Xoshiro256PlusPlus;

use crate::{
    economy::renovate_cost_eur,
    grid::{Building, CityGrid},
    ids::{
        Archetype, BuildingCondition, BuildingId, BuildingKind, BuildingOwner, RentTier, TileCoord,
        building_spec,
    },
    numeric::scale_bps,
};

/// Result of a monthly autonomous rival landlord turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RivalTurnOutcome {
    /// Building built by the rival this month, if any.
    pub built_id: Option<BuildingId>,
    /// `true` when `built_id` sniped a prime lot directly adjacent to a player residence.
    pub sniped_lot: bool,
    /// `2x1` super-block forged by merging two adjacent rival houses this month, if any.
    pub merged_id: Option<BuildingId>,
    /// Building upgraded by the rival this month, if any.
    pub upgraded_id: Option<BuildingId>,
    /// Building whose rent tier the rival hiked this month, if any.
    pub hiked_id: Option<BuildingId>,
    /// `true` when the rival launched a hype-poaching taunt this month.
    pub poached_hype: bool,
    /// `true` when the rival hosted a Rathaus gala to erode player Senate & Investor approval.
    pub lobbied_senate: bool,
    /// Estimated total rival portfolio net worth after the turn.
    pub rival_net_worth_eur: i64,
    /// Number of rival-owned building slots after the turn (superblocks count as 2).
    pub rival_buildings: u32,
}

/// Computes the hostile takeover buyout cost for a rival-owned building.
///
/// Base multiplier is `1.8x` asset valuation (`1.45x` while `buerokratie_turbo` is active),
/// reduced by `30%` when the building has been sabotaged (`LizardFrozen` or `PipeBurst`).
#[must_use]
pub const fn rival_buyout_cost_eur(bldg: &Building, buerokratie_turbo: bool) -> i64 {
    if !matches!(bldg.owner, BuildingOwner::Rival) {
        return 0;
    }
    let spec = building_spec(bldg.kind);
    let mut base = spec.cost_eur;
    if bldg.luxury {
        base = base.saturating_add(renovate_cost_eur(bldg, Archetype::RentShark));
    }
    let mult_bps = if buerokratie_turbo { 14_500 } else { 18_000 };
    let mut cost = scale_bps(base, mult_bps);
    if matches!(
        bldg.condition,
        BuildingCondition::LizardFrozen | BuildingCondition::PipeBurst
    ) {
        cost = scale_bps(cost, 7_000);
    }
    if cost < 6_000 { 6_000 } else { cost }
}

/// Computes total rival building count and estimated portfolio net worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RivalSummary {
    /// Total rival-owned buildings.
    pub count: u32,
    /// Estimated rival portfolio valuation in EUR.
    pub net_worth_eur: i64,
}

/// Summarizes rival-owned assets currently on `grid` (merged superblocks count as 2 slots).
#[must_use]
pub fn summarize_rival(grid: &CityGrid, rival_cash_eur: i64) -> RivalSummary {
    let mut count = 0_u32;
    let mut assets = 0_i64;
    for bldg in &grid.buildings {
        if bldg.owner != BuildingOwner::Rival {
            continue;
        }
        let weight = if bldg.kind.is_superblock() { 2 } else { 1 };
        count = count.saturating_add(weight);
        let spec = building_spec(bldg.kind);
        let mut val = spec.cost_eur;
        if bldg.luxury {
            val = scale_bps(val, 15_500);
        }
        assets = assets.saturating_add(val);
    }
    RivalSummary {
        count,
        net_worth_eur: rival_cash_eur.saturating_add(assets),
    }
}

/// Attempts to merge two horizontally adjacent rival `1x1` houses into a rival `Superblock2x1`.
fn try_rival_merge_2x1(grid: &mut CityGrid, elapsed_months: u32) -> Option<BuildingId> {
    let pair = grid.buildings.iter().find_map(|left| {
        if left.owner != BuildingOwner::Rival
            || !matches!(left.kind, BuildingKind::Altbau | BuildingKind::Plattenbau)
            || left.condition != BuildingCondition::Normal
        {
            return None;
        }
        let rx = left.x.checked_add(1)?;
        let right = grid.building_at(rx, left.z)?;
        if right.owner == BuildingOwner::Rival
            && matches!(right.kind, BuildingKind::Altbau | BuildingKind::Plattenbau)
            && right.condition == BuildingCondition::Normal
            && right.id != left.id
        {
            Some((
                left.id,
                right.id,
                TileCoord::new(left.x, left.z),
                left.luxury || right.luxury,
            ))
        } else {
            None
        }
    });
    let (left_id, right_id, origin, any_luxury) = pair?;
    if grid.remove_building(left_id).is_err() || grid.remove_building(right_id).is_err() {
        return None;
    }
    let new_id =
        grid.insert_building_unchecked(BuildingKind::Superblock2x1, origin, 0, elapsed_months);
    if let Some(bldg) = grid.building_mut(new_id) {
        bldg.owner = BuildingOwner::Rival;
        bldg.rent_tier = RentTier::Shark;
        bldg.luxury = any_luxury;
    }
    grid.recompute_networks();
    Some(new_id)
}

/// Finds the highest-hype buildable empty lot adjacent (orthogonal preferred, then diagonal
/// corner) to a player residence so *`ImmoRex` AG* can tactically snipe player `2x2` merges.
fn find_adjacent_snipe_lot(grid: &CityGrid) -> Option<TileCoord> {
    let mut best: Option<(TileCoord, i32)> = None;
    for bldg in &grid.buildings {
        if bldg.owner != BuildingOwner::Player || !bldg.kind.is_residential() {
            continue;
        }
        for dx in -1_i16..=i16::from(bldg.w) {
            for dz in -1_i16..=i16::from(bldg.h) {
                let on_x = dx == -1 || dx == i16::from(bldg.w);
                let on_z = dz == -1 || dz == i16::from(bldg.h);
                if !on_x && !on_z {
                    continue;
                }
                let nx = i16::from(bldg.x) + dx;
                let nz = i16::from(bldg.z) + dz;
                let (Ok(ux), Ok(uz)) = (u8::try_from(nx), u8::try_from(nz)) else {
                    continue;
                };
                if ux == 6 && uz == 5 {
                    continue;
                }
                let coord = TileCoord::new(ux, uz);
                if !grid.check_placement(BuildingKind::Altbau, coord).valid {
                    continue;
                }
                let ortho_bonus = if on_x ^ on_z { 200 } else { 0 };
                let hype_score = ortho_bonus
                    + grid
                        .tile(ux, uz)
                        .map_or(0, |t| crate::numeric::f32_to_i32_round(t.hype * 10.0));
                if best.is_none_or(|(_, prev)| hype_score > prev) {
                    best = Some((coord, hype_score));
                }
            }
        }
    }
    best.map(|(c, _)| c)
}

/// Candidate south-bank, east-expansion, unclaimed north-bank, and rezoned reserve lots
/// preferred by *`ImmoRex` AG*.
const RIVAL_LOTS: [TileCoord; 36] = [
    TileCoord::new(10, 14),
    TileCoord::new(11, 14),
    TileCoord::new(13, 14),
    TileCoord::new(10, 15),
    TileCoord::new(11, 15),
    TileCoord::new(13, 15),
    TileCoord::new(15, 14),
    TileCoord::new(15, 12),
    TileCoord::new(10, 12),
    TileCoord::new(11, 12),
    TileCoord::new(3, 14),
    TileCoord::new(4, 14),
    TileCoord::new(7, 14),
    TileCoord::new(8, 14),
    TileCoord::new(9, 14),
    TileCoord::new(15, 15),
    TileCoord::new(1, 14),
    TileCoord::new(0, 14),
    // East 20x20 expansion lots & rezoned southern landmark reserve rush (only valid once rezoned!)
    TileCoord::new(16, 12),
    TileCoord::new(18, 12),
    TileCoord::new(16, 4),
    TileCoord::new(18, 4),
    TileCoord::new(6, 17),
    TileCoord::new(10, 17),
    TileCoord::new(14, 17),
    TileCoord::new(8, 18),
    // Unclaimed north-bank lots when the player is slow to expand
    TileCoord::new(15, 4),
    TileCoord::new(13, 4),
    TileCoord::new(13, 5),
    TileCoord::new(15, 5),
    TileCoord::new(1, 4),
    TileCoord::new(1, 5),
    TileCoord::new(1, 6),
    TileCoord::new(0, 6),
    TileCoord::new(11, 4),
    TileCoord::new(10, 4),
];

/// Spawns 2 *`ImmoRex` AG* `Altbau` buildings across the Spree when entering Stage 5.
///
/// Prefers `(10, 14)` and `(11, 14)`, falling back to the first free slots in `RIVAL_LOTS`.
pub fn spawn_stage5_rival(grid: &mut CityGrid, elapsed_months: u32) -> u32 {
    let preferred = [TileCoord::new(10, 14), TileCoord::new(11, 14)];
    let mut spawned = 0_u32;
    for coord in preferred.iter().chain(RIVAL_LOTS.iter()) {
        if spawned >= 2 {
            break;
        }
        if !grid.check_placement(BuildingKind::Altbau, *coord).valid {
            continue;
        }
        let variant = u8::try_from((spawned + 1) % 3).unwrap_or(0);
        if let Ok(id) =
            grid.try_place_internal(BuildingKind::Altbau, *coord, variant, elapsed_months)
            && let Some(bldg) = grid.building_mut(id)
        {
            bldg.owner = BuildingOwner::Rival;
            bldg.rent_tier = RentTier::Greedy;
            spawned = spawned.saturating_add(1);
        }
    }
    spawned
}

/// Seeds 3 iconic *`ImmoRex` AG* `Altbau` buildings across the Spree in a fresh starter map.
pub fn seed_starter_rival(grid: &mut CityGrid) {
    let spots = [
        TileCoord::new(10, 14),
        TileCoord::new(11, 14),
        TileCoord::new(13, 14),
    ];
    for (idx, coord) in spots.iter().enumerate() {
        let variant = u8::try_from((idx + 1) % 3).unwrap_or(0);
        if let Ok(id) = grid.try_place_internal(BuildingKind::Altbau, *coord, variant, 0)
            && let Some(bldg) = grid.building_mut(id)
        {
            bldg.owner = BuildingOwner::Rival;
            bldg.rent_tier = RentTier::Greedy;
        }
    }
}

/// Executes one monthly autonomous AI turn for *Graf von Quadratmeter* (starts Month 4).
pub fn step_rival_month(
    grid: &mut CityGrid,
    rng: &mut Xoshiro256PlusPlus,
    month_number: u32,
    elapsed_months: u32,
    rival_cash_eur: &mut i64,
    difficulty_speed_bps: i64,
) -> RivalTurnOutcome {
    step_rival_month_with_cap(
        grid,
        rng,
        month_number,
        elapsed_months,
        rival_cash_eur,
        difficulty_speed_bps,
        None,
    )
}

/// Places a new rival `Altbau` by either tactically sniping a player-adjacent lot (45%) or
/// claiming the next open slot in `RIVAL_LOTS`.
fn try_rival_expand(
    grid: &mut CityGrid,
    rng: &mut Xoshiro256PlusPlus,
    elapsed_months: u32,
    rival_count: u32,
    rival_cash_eur: &mut i64,
    outcome: &mut RivalTurnOutcome,
) {
    if rival_count >= 2
        && rng.chance(0.45)
        && let Some(coord) = find_adjacent_snipe_lot(grid)
    {
        let variant = u8::try_from(rng.range_usize(0, 2)).unwrap_or(0);
        if let Ok(id) =
            grid.try_place_internal(BuildingKind::Altbau, coord, variant, elapsed_months)
        {
            if let Some(bldg) = grid.building_mut(id) {
                bldg.owner = BuildingOwner::Rival;
                bldg.rent_tier = RentTier::Greedy;
            }
            *rival_cash_eur = rival_cash_eur.saturating_sub(13_500);
            outcome.built_id = Some(id);
            outcome.sniped_lot = true;
            return;
        }
    }
    let start = rng.range_usize(0, RIVAL_LOTS.len() - 1);
    for off in 0..RIVAL_LOTS.len() {
        let coord = RIVAL_LOTS[(start + off) % RIVAL_LOTS.len()];
        if grid.check_placement(BuildingKind::Altbau, coord).valid {
            let variant = u8::try_from(rng.range_usize(0, 2)).unwrap_or(0);
            if let Ok(id) =
                grid.try_place_internal(BuildingKind::Altbau, coord, variant, elapsed_months)
            {
                if let Some(bldg) = grid.building_mut(id) {
                    bldg.owner = BuildingOwner::Rival;
                    bldg.rent_tier = RentTier::Greedy;
                }
                *rival_cash_eur = rival_cash_eur.saturating_sub(13_500);
                outcome.built_id = Some(id);
            }
            break;
        }
    }
}

/// Executes one monthly autonomous AI turn for *Graf von Quadratmeter* with an optional
/// scenario-specific maximum building cap (e.g. `16` on `mitte_spitze`).
pub fn step_rival_month_with_cap(
    grid: &mut CityGrid,
    rng: &mut Xoshiro256PlusPlus,
    _month_number: u32,
    elapsed_months: u32,
    rival_cash_eur: &mut i64,
    difficulty_speed_bps: i64,
    max_rival_override: Option<u32>,
) -> RivalTurnOutcome {
    let mut outcome = RivalTurnOutcome::default();
    let mut income = 0_i64;
    for bldg in &mut grid.buildings {
        if bldg.owner != BuildingOwner::Rival {
            continue;
        }
        income = income.saturating_add(
            bldg.monthly_rent_eur
                .saturating_sub(bldg.monthly_upkeep_eur),
        );
        if bldg.condition == BuildingCondition::LizardFrozen && bldg.condition_age_months >= 3 {
            bldg.condition = BuildingCondition::Normal;
            bldg.condition_age_months = 0;
        }
    }
    let scaled_income = scale_bps(income.max(2_600), difficulty_speed_bps);
    *rival_cash_eur = rival_cash_eur.saturating_add(scaled_income);

    let summary_before = summarize_rival(grid, *rival_cash_eur);
    if summary_before.count == 0 {
        outcome.rival_buildings = summary_before.count;
        outcome.rival_net_worth_eur = summary_before.net_worth_eur;
        return outcome;
    }

    // 1. Expand aggressively (sniping player-adjacent lots or claiming RIVAL_LOTS).
    let base_max = if difficulty_speed_bps >= 12_000 {
        16
    } else if difficulty_speed_bps <= 8_000 {
        10
    } else {
        14
    };
    let max_rival = max_rival_override.map_or(base_max, |cap| cap.max(base_max));
    if summary_before.count < max_rival && *rival_cash_eur >= 13_500 && rng.chance(0.40) {
        try_rival_expand(
            grid,
            rng,
            elapsed_months,
            summary_before.count,
            rival_cash_eur,
            &mut outcome,
        );
    } else if summary_before.count >= 3
        && *rival_cash_eur >= 16_000
        && rng.chance(0.35)
        && let Some(merged_id) = try_rival_merge_2x1(grid, elapsed_months)
    {
        // 2. Fuse two adjacent rival houses into a 2x1 luxury super-block.
        *rival_cash_eur = rival_cash_eur.saturating_sub(12_000);
        outcome.merged_id = Some(merged_id);
    } else if *rival_cash_eur >= 10_000 && rng.chance(0.35) {
        // 3. Upgrade an unrenovated rival block.
        let target = grid
            .buildings
            .iter()
            .find(|b| {
                b.owner == BuildingOwner::Rival
                    && !b.luxury
                    && b.condition == BuildingCondition::Normal
            })
            .map(|b| b.id);
        if let Some(id) = target {
            if let Some(bldg) = grid.building_mut(id) {
                bldg.luxury = true;
            }
            *rival_cash_eur = rival_cash_eur.saturating_sub(9_500);
            outcome.upgraded_id = Some(id);
        }
    } else if summary_before.count >= 4 && *rival_cash_eur >= 8_000 && rng.chance(0.22) {
        // 4. Host a Rathaus counter-lobbying gala & press smear against the player.
        *rival_cash_eur = rival_cash_eur.saturating_sub(6_000);
        outcome.lobbied_senate = true;
    } else if rng.chance(0.28) {
        // 5. Hike rent tier on one rival block.
        let target = grid
            .buildings
            .iter()
            .find(|b| b.owner == BuildingOwner::Rival && b.rent_tier == RentTier::Greedy)
            .map(|b| b.id);
        if let Some(id) = target {
            if let Some(bldg) = grid.building_mut(id) {
                bldg.rent_tier = RentTier::Shark;
            }
            outcome.hiked_id = Some(id);
        }
    }

    if outcome.built_id.is_none() && summary_before.count >= 5 && rng.chance(0.22) {
        outcome.poached_hype = true;
    }

    let summary_after = summarize_rival(grid, *rival_cash_eur);
    outcome.rival_buildings = summary_after.count;
    outcome.rival_net_worth_eur = summary_after.net_worth_eur;
    outcome
}
