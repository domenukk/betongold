//! Wave 11 spatial amenity/smog masks, tenant willingness-to-pay, smooth occupancy &
//! condition stepping, and `Heizwerk` unit-capacity grid accounting (`docs/CONTRACTS_V5.md`).

use super::{EconomyContext, renovate_cost_eur};
use crate::{
    grid::{Building, CityGrid},
    ids::{
        Archetype, BuildingCondition, BuildingKind, BuildingOwner, CourtyardSpec, GRID_SIZE_U8,
        HEIZWERK_CAPACITY_UNITS, MarketPhase, RentTier, TILE_COUNT, TenantGroup, TerrainKind,
        building_spec, tile_center_world, tile_index,
    },
    numeric::{f32_to_i32_round, scale_bps},
};

/// Municipal Berlin starter power/heat grid capacity in residential units.
pub const BASE_CITY_GRID_CAPACITY: u32 = 60;

/// Summary returned by [`step_occupancy_and_condition`] for a single monthly tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OccupancyStepOutcome {
    /// `true` when any building crossed a coarse visual weathering band (`condition_pct / 25`).
    pub visual_changed: bool,
    /// Steepest single-building occupancy drop of `>= 6` percentage points this month, if any:
    /// `(world_x, world_z, drop_pct)`.
    pub worst_vacancy_drop: Option<(f32, f32, u8)>,
}

/// Tile within radius `2` of Spree river water (`+25%` willingness).
pub(super) const FLAG_RIVER: u16 = 1 << 0;
/// Tile within radius `3` of a `CityPark` (`+18%` willingness, `-15%` unrest).
pub(super) const FLAG_CITY_PARK: u16 = 1 << 1;
/// Tile within radius `2` of a natural `TerrainKind::Park` (`+8%` willingness).
pub(super) const FLAG_NAT_PARK: u16 = 1 << 2;
/// Tile within radius `5` of an active `UbahnStation` (`+28%` willingness unless strike).
pub(super) const FLAG_UBAHN: u16 = 1 << 3;
/// Tile within radius `2` of a `Heizwerk` (`-15%` smog willingness penalty).
pub(super) const FLAG_SMOG: u16 = 1 << 4;
/// Tile within radius `3` of a `Spaeti` (boosts `locals`/`creatives`).
pub(super) const FLAG_SPAETI: u16 = 1 << 5;
/// Tile within radius `4` of a `KlangwerkClub` (boosts `creatives`).
pub(super) const FLAG_CLUB: u16 = 1 << 6;
/// Tile adjacent (`dist_sq <= 2`) to a `KlangwerkClub` (`+3` unrest on `expats`/`luxury`).
pub(super) const FLAG_CLUB_ADJ: u16 = 1 << 7;
/// Tile within `HEIZWERK_RADIUS` (`8`) of an active `Heizwerk` (`-20%` building heating upkeep).
pub(super) const FLAG_DISTRICT_HEAT: u16 = 1 << 8;

/// Computes compact per-tile spatial flag masks for Wave 11/21 willingness, unrest, and heating.
#[must_use]
pub(super) fn compute_spatial_masks(grid: &CityGrid) -> [u16; TILE_COUNT] {
    let mut masks = [0_u16; TILE_COUNT];
    for z in 0..GRID_SIZE_U8 {
        for x in 0..GRID_SIZE_U8 {
            let Some(cell) = grid.tile(x, z) else {
                continue;
            };
            match cell.terrain {
                TerrainKind::Water => set_radial_flag(&mut masks, x, z, 2, FLAG_RIVER),
                TerrainKind::Park | TerrainKind::Reserve => {
                    set_radial_flag(&mut masks, x, z, 2, FLAG_NAT_PARK);
                }
                _ => {}
            }
        }
    }
    for bldg in &grid.buildings {
        if bldg.condition == BuildingCondition::LizardFrozen {
            continue;
        }
        match bldg.kind {
            BuildingKind::CityPark => {
                set_radial_flag(&mut masks, bldg.x, bldg.z, 3, FLAG_CITY_PARK);
            }
            BuildingKind::UbahnStation => {
                set_radial_flag(&mut masks, bldg.x, bldg.z, 5, FLAG_UBAHN);
            }
            BuildingKind::Heizwerk => {
                set_radial_flag(&mut masks, bldg.x, bldg.z, 2, FLAG_SMOG);
                set_radial_flag(
                    &mut masks,
                    bldg.x,
                    bldg.z,
                    i32::from(crate::ids::HEIZWERK_RADIUS),
                    FLAG_DISTRICT_HEAT,
                );
            }
            BuildingKind::Spaeti => set_radial_flag(&mut masks, bldg.x, bldg.z, 3, FLAG_SPAETI),
            BuildingKind::KlangwerkClub => {
                set_radial_flag(&mut masks, bldg.x, bldg.z, 4, FLAG_CLUB);
                set_radial_flag_sq(&mut masks, bldg.x, bldg.z, 2, FLAG_CLUB_ADJ);
            }
            _ => {}
        }
    }
    masks
}

/// Returns the bitwise OR of spatial flags covering `bldg`'s footprint.
#[must_use]
pub(crate) fn footprint_mask(masks: &[u16; TILE_COUNT], bldg: &Building) -> u16 {
    let mut acc = 0_u16;
    for dz in 0..bldg.h {
        for dx in 0..bldg.w {
            if let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz)
                && let Some(&flag) = masks.get(idx)
            {
                acc |= flag;
            }
        }
    }
    acc
}

/// Monthly EUR funneled into the Zürich offshore vault per active *Geldwäsche* cash-only shop.
#[must_use]
pub(crate) const fn cash_front_launder_eur(kind: BuildingKind) -> i64 {
    match kind {
        BuildingKind::Spaeti => 550,
        BuildingKind::MatchaBistro => 750,
        BuildingKind::KlangwerkClub => 1_100,
        _ => 0,
    }
}

/// Computes live monthly commercial lease income (*Gewerbemiete*) for player-owned Berlin shops
/// (`Spaeti`, `MatchaBistro`, `KlangwerkClub`), scaling with local hype, transit/park foot traffic,
/// market phase, `spaeti_steuer`, and the Stage 5+ *Nur Barzahlung* (`cash_front`) laundering mode.
#[must_use]
pub(super) fn commercial_venue_income_eur(
    bldg: &Building,
    footprint_hype: f32,
    mask: u16,
    ctx: EconomyContext,
) -> i64 {
    if bldg.owner != BuildingOwner::Player
        || !bldg.kind.is_creative_venue()
        || bldg.condition != BuildingCondition::Normal
    {
        return 0;
    }
    let base: f32 = match bldg.kind {
        BuildingKind::Spaeti => 190.0,
        BuildingKind::MatchaBistro => 360.0,
        BuildingKind::KlangwerkClub => 680.0,
        _ => 0.0,
    };
    let hype_mult = footprint_hype.mul_add(0.006, 0.85).clamp(0.75, 1.55);
    let foot_traffic = if (mask & (FLAG_UBAHN | FLAG_CITY_PARK | FLAG_NAT_PARK)) != 0 {
        1.14
    } else {
        1.0
    };
    let service = match (bldg.powered, bldg.connected) {
        (true, true) => 1.0,
        (true, false) | (false, true) => 0.65,
        (false, false) => 0.35,
    };
    let market_mult = match ctx.market_phase {
        MarketPhase::Recession => 0.80,
        MarketPhase::Bubble => 1.12,
        MarketPhase::Boom | MarketPhase::RateHike => 1.0,
    };
    let cash_front_mult = if bldg.cash_front { 1.75 } else { 1.0 };
    let mut income = crate::numeric::f32_to_i64_round(
        base * hype_mult * foot_traffic * service * market_mult * cash_front_mult,
    );
    if ctx.decrees.spaeti_steuer
        && matches!(bldg.kind, BuildingKind::Spaeti | BuildingKind::MatchaBistro)
    {
        income = income.saturating_add(500);
    }
    income.max(0)
}

/// Computes the live Berlin *Lage* (`LocationTier`) and spatial amenity bitmask for `bldg`.
#[must_use]
pub(crate) fn compute_building_lage(
    grid: &CityGrid,
    bldg: &Building,
) -> (crate::ids::LocationTier, u16) {
    let masks = compute_spatial_masks(grid);
    let flags = footprint_mask(&masks, bldg);
    let tier = crate::ids::LocationTier::classify(bldg.willingness_eur_sqm, flags);
    (tier, flags)
}

fn set_radial_flag(masks: &mut [u16; TILE_COUNT], cx: u8, cz: u8, radius: i32, flag: u16) {
    set_radial_flag_sq(masks, cx, cz, radius * radius, flag);
}

fn set_radial_flag_sq(masks: &mut [u16; TILE_COUNT], cx: u8, cz: u8, max_dist_sq: i32, flag: u16) {
    let r = if max_dist_sq <= 2 {
        1
    } else if max_dist_sq <= 4 {
        2
    } else if max_dist_sq <= 9 {
        3
    } else if max_dist_sq <= 16 {
        4
    } else if max_dist_sq <= 25 {
        5
    } else {
        i32::from(crate::ids::HEIZWERK_RADIUS)
    };
    let ox = i32::from(cx);
    let oz = i32::from(cz);
    for dz in -r..=r {
        for dx in -r..=r {
            if dx * dx + dz * dz > max_dist_sq {
                continue;
            }
            let nx = ox + dx;
            let nz = oz + dz;
            if nx < 0 || nz < 0 || nx >= i32::from(GRID_SIZE_U8) || nz >= i32::from(GRID_SIZE_U8) {
                continue;
            }
            if let (Ok(ux), Ok(uz)) = (u8::try_from(nx), u8::try_from(nz))
                && let Some(idx) = tile_index(ux, uz)
            {
                masks[idx] |= flag;
            }
        }
    }
}

/// Adds a flat hype delta `delta` to all tiles within Euclidean radius `radius` of `(cx, cz)`.
pub(super) fn add_radial_flat(
    buf: &mut [f32; TILE_COUNT],
    cx: u8,
    cz: u8,
    radius: i32,
    delta: f32,
) {
    let ox = i32::from(cx);
    let oz = i32::from(cz);
    let r_sq = radius * radius;
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dz * dz > r_sq {
                continue;
            }
            let nx = ox + dx;
            let nz = oz + dz;
            if nx < 0 || nz < 0 || nx >= i32::from(GRID_SIZE_U8) || nz >= i32::from(GRID_SIZE_U8) {
                continue;
            }
            if let (Ok(ux), Ok(uz)) = (u8::try_from(nx), u8::try_from(nz))
                && let Some(idx) = tile_index(ux, uz)
            {
                buf[idx] += delta;
            }
        }
    }
}

/// Computes per-building tenant willingness-to-pay in `EUR/m^2`.
#[must_use]
pub(super) fn compute_willingness_eur_sqm(
    bldg: &Building,
    footprint_hype: f32,
    mask: u16,
    is_furnished: bool,
    ctx: EconomyContext,
    strike_active: bool,
) -> f32 {
    let phase = ctx.market_phase;
    let hype_slope =
        if bldg.owner == BuildingOwner::Player && ctx.archetype == Archetype::HipsterFlipper {
            0.28
        } else {
            0.22
        };
    let hype_bonus = if footprint_hype >= 20.0 {
        (footprint_hype - 20.0) * hype_slope
    } else {
        (footprint_hype - 20.0) * 0.10
    };
    let base = (11.0 + hype_bonus).max(6.0);

    let river = if (mask & FLAG_RIVER) != 0 { 0.25 } else { 0.0 };
    let park = if (mask & FLAG_CITY_PARK) != 0 {
        0.18
    } else if (mask & FLAG_NAT_PARK) != 0 {
        0.08
    } else {
        0.0
    };
    let ubahn = if !strike_active && (mask & FLAG_UBAHN) != 0 {
        0.28
    } else {
        0.0
    };
    let smog = if (mask & FLAG_SMOG) != 0 { 0.15 } else { 0.0 };
    let loc_mult = (1.0_f32 + river + park + ubahn - smog).max(0.50);

    let has_park = (mask & (FLAG_CITY_PARK | FLAG_NAT_PARK)) != 0;
    let has_spaeti = (mask & FLAG_SPAETI) != 0;
    let has_club = (mask & FLAG_CLUB) != 0;
    let has_ubahn = !strike_active && (mask & FLAG_UBAHN) != 0;

    let group_mult = match bldg.tenant_group {
        TenantGroup::Locals => {
            if has_spaeti || has_park {
                1.10
            } else {
                1.0
            }
        }
        TenantGroup::Creatives => {
            let venue_bonus = if has_spaeti || has_club { 1.10 } else { 1.0 };
            let shark_penalty = if matches!(bldg.rent_tier, RentTier::Shark | RentTier::Ultra) {
                0.85
            } else {
                1.0
            };
            1.15 * venue_bonus * shark_penalty
        }
        TenantGroup::Expats => {
            if footprint_hype >= 42.0
                || bldg.luxury
                || bldg.kind == BuildingKind::Neubau
                || has_ubahn
            {
                1.55
            } else {
                0.65
            }
        }
    };

    let spec_mult = courtyard_spec_willingness_mult(bldg);
    let phase_mult = if bldg.tenant_group == TenantGroup::Locals && phase == MarketPhase::Recession
    {
        0.98
    } else {
        phase.rent_mult()
    };
    let lux_mult = if bldg.luxury { 1.55 } else { 1.0 };
    let furn_mult = if is_furnished { 1.20 } else { 1.0 };
    // Lower heating Nebenkosten on modern district heat leaves more room in tenants' Warmmiete budget.
    let heat_budget_mult = if (mask & FLAG_DISTRICT_HEAT) != 0 {
        1.04
    } else {
        1.0
    };

    (base
        * loc_mult
        * group_mult
        * spec_mult
        * phase_mult
        * lux_mult
        * furn_mult
        * heat_budget_mult)
        .max(5.0)
}

const fn courtyard_spec_willingness_mult(bldg: &Building) -> f32 {
    if !bldg.kind.is_superblock() {
        return 1.0;
    }
    match bldg.courtyard_spec {
        CourtyardSpec::Standard => 1.0,
        CourtyardSpec::Garden => {
            if matches!(
                bldg.tenant_group,
                TenantGroup::Locals | TenantGroup::Creatives
            ) {
                1.10
            } else {
                1.0
            }
        }
        CourtyardSpec::Concierge => {
            if matches!(bldg.tenant_group, TenantGroup::Expats) {
                1.20
            } else {
                1.0
            }
        }
        CourtyardSpec::Microlofts => 0.92,
    }
}

/// Computes `(power_used, power_capacity)` in residential units.
///
/// The municipal Berlin starter grid supplies [`BASE_CITY_GRID_CAPACITY`] (`60`) units before any
/// player `Heizwerk` is built. When `unlock_stage < 4`, the city grid additionally auto-covers all
/// player units so `power_capacity >= max(power_used, BASE_CITY_GRID_CAPACITY)` during onboarding.
#[must_use]
pub fn compute_power_stats(grid: &CityGrid, unlock_stage: u8) -> (u32, u32) {
    let mut used = 0_u32;
    let mut plants = 0_u32;
    for bldg in &grid.buildings {
        if bldg.owner == BuildingOwner::Player && bldg.kind.is_residential() {
            used = used.saturating_add(bldg.effective_units());
        } else if matches!(bldg.owner, BuildingOwner::Player | BuildingOwner::Civic)
            && bldg.kind == BuildingKind::Heizwerk
            && bldg.condition != BuildingCondition::LizardFrozen
        {
            plants = plants.saturating_add(1);
        }
    }
    let raw_cap =
        BASE_CITY_GRID_CAPACITY.saturating_add(plants.saturating_mul(HEIZWERK_CAPACITY_UNITS));
    let cap = if unlock_stage < 4 {
        raw_cap.max(used)
    } else {
        raw_cap
    };
    (used, cap)
}

/// Applies the municipal starter grid and `Heizwerk` unit-capacity limits at Stage 4+.
///
/// Keeps starter player buildings powered whenever `power_used <= power_capacity`; once demand
/// exceeds `power_capacity`, excess newer player residential blocks lose power until a `Heizwerk`
/// is built.
pub fn apply_power_capacity_overload(grid: &mut CityGrid, unlock_stage: u8, power_capacity: u32) {
    if unlock_stage < 4 {
        return;
    }
    let mut total_used = 0_u32;
    for bldg in &grid.buildings {
        if bldg.owner == BuildingOwner::Player && bldg.kind.is_residential() {
            total_used = total_used.saturating_add(bldg.effective_units());
        }
    }
    let within_capacity = total_used <= power_capacity;
    let mut allocated = 0_u32;
    let mut city_used = 0_u32;
    for bldg in &mut grid.buildings {
        if bldg.owner != BuildingOwner::Player {
            continue;
        }
        if !bldg.kind.is_residential() {
            if within_capacity {
                bldg.powered = true;
            }
            continue;
        }
        let need = bldg.effective_units();
        if allocated.saturating_add(need) > power_capacity {
            bldg.powered = false;
            continue;
        }
        if bldg.powered {
            allocated = allocated.saturating_add(need);
        } else if city_used.saturating_add(need) <= BASE_CITY_GRID_CAPACITY {
            bldg.powered = true;
            allocated = allocated.saturating_add(need);
            city_used = city_used.saturating_add(need);
        }
    }
}

/// Updates `occupancy_pct` (`10..=100`) and `condition_pct` (`15..=100`) for all player
/// residential buildings at the end of a month.
///
/// Returns [`OccupancyStepOutcome`] flagging coarse visual weathering transitions and the single
/// largest occupancy drop of `>= 6` percentage points (if any).
pub fn step_occupancy_and_condition(
    grid: &mut CityGrid,
    unlock_stage: u8,
    maintenance_pct: u8,
    strike_active: bool,
) -> OccupancyStepOutcome {
    let masks = compute_spatial_masks(grid);
    let mut visual_changed = false;
    let mut worst_drop: Option<(f32, f32, u8)> = None;
    for bldg in &mut grid.buildings {
        if bldg.owner != BuildingOwner::Player || !bldg.kind.is_residential() {
            bldg.occupancy_pct = 100;
            continue;
        }
        let prev_occ = bldg.occupancy_pct;
        let mask = footprint_mask(&masks, bldg);
        let has_ubahn = !strike_active && (mask & FLAG_UBAHN) != 0;

        let locked_full = bldg.has_oma_erna
            || (unlock_stage == 1 && matches!(bldg.rent_tier, RentTier::Fair | RentTier::Greedy));
        if locked_full {
            bldg.occupancy_pct = 100;
        } else if bldg.vacation_rental && bldg.condition != BuildingCondition::Squatted {
            // Tourist bookings still suffer 1-star reviews when heat is cut or condition decays.
            let mut target_occ: u8 = 100;
            if bldg.heat_throttled {
                target_occ = target_occ.saturating_sub(20);
            }
            if bldg.condition_pct < 60 {
                target_occ = target_occ.saturating_sub(15);
            }
            if bldg.effective_rent_eur_sqm > bldg.willingness_eur_sqm.max(4.0) * 1.45 {
                target_occ = target_occ.saturating_sub(12);
            }
            bldg.occupancy_pct = target_occ.clamp(40, 100);
        } else if bldg.condition != BuildingCondition::Squatted {
            let willingness = bldg.willingness_eur_sqm.max(4.0);
            let ratio = bldg.effective_rent_eur_sqm / willingness;
            let expat_unmet = bldg.tenant_group == TenantGroup::Expats
                && bldg.local_hype < 42.0
                && !bldg.luxury
                && bldg.kind != BuildingKind::Neubau
                && !has_ubahn;
            let delta: i16 = if ratio <= 1.0 && !expat_unmet {
                12
            } else {
                let over = (ratio - 1.0).max(0.0);
                let mut drop = if expat_unmet && ratio <= 1.0 {
                    10
                } else {
                    f32_to_i32_round(over.mul_add(28.0, 6.0)).clamp(6, 18)
                };
                if bldg.tenant_group == TenantGroup::Creatives
                    && matches!(bldg.rent_tier, RentTier::Shark | RentTier::Ultra)
                {
                    drop = (drop + 4).min(18);
                }
                -i16::try_from(drop).unwrap_or(6)
            };
            let next_occ = (i16::from(bldg.occupancy_pct) + delta).clamp(10, 100);
            bldg.occupancy_pct = u8::try_from(next_occ).unwrap_or(100);
        }

        let occ_drop = prev_occ.saturating_sub(bldg.occupancy_pct);
        if occ_drop >= 6 && worst_drop.is_none_or(|prev| occ_drop > prev.2) {
            let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
            worst_drop = Some((pos.x, pos.z, occ_drop));
        }

        let old_band = bldg.condition_pct / 25;
        let mut cond_delta: i16 = 0;
        if maintenance_pct <= 60 {
            cond_delta -= if bldg.luxury { 1 } else { 3 };
        } else if maintenance_pct >= 105 {
            cond_delta += if bldg.luxury { 4 } else { 3 };
        }
        if bldg.heat_throttled {
            cond_delta -= 4;
        }
        if cond_delta != 0 {
            let next_cond = (i16::from(bldg.condition_pct) + cond_delta).clamp(15, 100);
            bldg.condition_pct = u8::try_from(next_cond).unwrap_or(95);
            if bldg.condition_pct / 25 != old_band {
                visual_changed = true;
            }
        }
    }
    OccupancyStepOutcome {
        visual_changed,
        worst_vacancy_drop: worst_drop,
    }
}

const fn base_property_value_eur(kind: BuildingKind) -> i64 {
    match kind {
        BuildingKind::Superblock2x1 => 38_000,
        BuildingKind::Superblock2x2 => 72_000,
        _ => building_spec(kind).cost_eur,
    }
}

/// Computes the purchase price in EUR for a `BuildingOwner::Neutral` building (`~1.15x` base cost,
/// rounded to the nearest `500 EUR`, e.g. `Altbau` `14_000` -> `16_000`).
#[must_use]
pub const fn neutral_buy_price_eur(kind: BuildingKind, luxury: bool) -> i64 {
    let mut base = base_property_value_eur(kind);
    if base <= 0 || matches!(kind, BuildingKind::Road | BuildingKind::Rathaus) {
        return 0;
    }
    if luxury {
        base = scale_bps(base, 15_000);
    }
    let raw = scale_bps(base, 11_500);
    (raw.saturating_add(250) / 500).saturating_mul(500)
}

/// Computes the resale refund in EUR when selling a player-owned residential building (`75%`)
/// or commercial shop (`55%`, staying alive on the street as an independent neutral venue) back
/// to `Neutral`. Civic infrastructure (`CityPark`, `UbahnStation`, `Heizwerk`, `Polizeiwache`)
/// must be demolished rather than sold back as zero-upkeep permanent buffs.
#[must_use]
pub const fn player_sell_refund_eur(bldg: &Building) -> i64 {
    let base = base_property_value_eur(bldg.kind);
    if base <= 0 || matches!(bldg.kind, BuildingKind::MegaTower) {
        return 0;
    }
    if bldg.kind.is_creative_venue() {
        return scale_bps(base, 5_500);
    }
    if !bldg.kind.is_residential() {
        return 0;
    }
    let invested = if bldg.luxury {
        base.saturating_add(renovate_cost_eur(bldg, Archetype::SubsidyBaron))
    } else {
        base
    };
    scale_bps(invested, 7_500)
}
