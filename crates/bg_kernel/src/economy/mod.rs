//! Per-tile gentrification hype, local unrest, monthly rent/upkeep valuation, net worth,
//! and bankruptcy tracking.

mod v5;

use serde::{Deserialize, Serialize};

pub use self::v5::{
    BASE_CITY_GRID_CAPACITY, OccupancyStepOutcome, apply_power_capacity_overload,
    compute_power_stats, step_occupancy_and_condition,
};
use self::v5::{
    FLAG_CITY_PARK, FLAG_CLUB_ADJ, FLAG_DISTRICT_HEAT, add_radial_flat,
    commercial_venue_income_eur, compute_spatial_masks, compute_willingness_eur_sqm,
    footprint_mask,
};
pub(crate) use self::v5::{cash_front_launder_eur, compute_building_lage};
use crate::{
    grid::{Building, CityGrid},
    ids::{
        Archetype, BuildingCondition, BuildingKind, BuildingOwner, CourtyardSpec, DisasterKind,
        GRID_SIZE_U8, MarketPhase, OMA_ERNA_RENT_EUR_SQM, RentTier, SQM_PER_UNIT, TILE_COUNT,
        TenantGroup, TerrainKind, VACANCY_FINE_EUR, VACANCY_THRESHOLD_PCT, building_spec,
        tile_index,
    },
    kiez::{KiezState, identity_modifiers, kiez_for_building, kiez_for_tile},
    numeric::{
        f32_to_i32_round, f32_to_i64_round, f32_to_u8_clamp, scale_bps, u32_to_f32, usize_to_f32,
    },
    politics::DecreeFlags,
};

/// Active economic context passed to [`recompute_economy`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EconomyContext {
    /// Player landlord archetype.
    pub archetype: Archetype,
    /// Effective average infrastructure maintenance slider (`40..=120`).
    pub maintenance_pct: u8,
    /// Separate heating budget slider (`40..=120`).
    pub budget_heating: u8,
    /// Separate transit budget slider (`40..=120`).
    pub budget_transit: u8,
    /// Separate waste/sanitation budget slider (`40..=120`).
    pub budget_waste: u8,
    /// Elapsed months since run start (`0`-indexed).
    pub elapsed_months: u32,
    /// Currently active disaster, if any.
    pub active_disaster: Option<DisasterKind>,
    /// Active satirical Senate decrees.
    pub decrees: DecreeFlags,
    /// Current cash balance in EUR.
    pub cash_eur: i64,
    /// Monthly fixed cost of active decrees in EUR.
    pub decree_monthly_cost_eur: i64,
    /// Current emergent Kiez states driving local modifiers.
    pub kieze: [KiezState; 6],
    /// Transient bonus hype from recent dilemmas/events.
    pub bonus_hype: f32,
    /// Whether *Oma Erna*'s protected 1904 lease is currently standing (`-3` city unrest).
    pub has_oma_erna: bool,
    /// Difficulty upkeep multiplier in basis points (`10_000 = 1.0x`).
    pub difficulty_upkeep_bps: i64,
    /// Difficulty rent multiplier (`1.0` on Standard).
    pub difficulty_rent_mult: f32,
    /// Difficulty unrest multiplier (`1.0` on Standard).
    pub difficulty_unrest_mult: f32,
    /// Active macro market phase (`Boom` in Stages 1..=3).
    pub market_phase: MarketPhase,
    /// Scenario-level base hype offset (`+15` Mitte, `-12` `OstPlatte`).
    pub scenario_hype_offset: f32,
    /// Scenario-level unrest multiplier (`1.25` `OstPlatte`).
    pub scenario_unrest_mult: f32,
    /// Active progression stage (`1..=6`).
    pub unlock_stage: u8,
    /// Whether `kultur_schirm` subsidy protection is active (waives vacancy fines).
    pub kultur_shield_active: bool,
    /// Outstanding bank credit line balance in EUR (subtracted from net worth).
    pub loan_balance_eur: i64,
    /// Monthly bank credit line interest in EUR (included in `monthly_upkeep_eur`).
    pub monthly_interest_eur: i64,
    /// Active replayability run mutator.
    pub mutator: crate::ids::RunMutator,
    /// Conquered Berlin boroughs bitmask (`bit 0=KreuzKiez, 1=MitteSpitze, 2=OstPlatte`).
    pub boroughs_conquered_mask: u8,
    /// Active permanent [`crate::ids::BoardroomPivotId`] bitmask (`0..=63`).
    pub pivots_mask: u8,
}

/// Aggregated district financial and social snapshot computed from the grid.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct EconomySummary {
    /// Gross monthly rent plus commercial decree revenue in EUR.
    pub monthly_income_eur: i64,
    /// Total monthly building upkeep plus active decree costs in EUR.
    pub monthly_upkeep_eur: i64,
    /// Net monthly cash flow (`monthly_income_eur - monthly_upkeep_eur`).
    pub monthly_net_eur: i64,
    /// Unit-weighted average effective rent in `EUR/m^2`.
    pub avg_rent_eur_sqm: f32,
    /// Total residential apartment units across all residential buildings.
    pub total_units: u32,
    /// Mean gentrification hype across residential tiles (or land tiles if none).
    pub avg_hype_pct: f32,
    /// Mean local unrest across residential buildings (`0.0..=100.0`).
    pub avg_unrest_pct: f32,
    /// Estimated total real-estate portfolio valuation in EUR.
    pub asset_value_eur: i64,
    /// Cash plus portfolio asset valuation minus loan balance in EUR.
    pub net_worth_eur: i64,
    /// Mean occupancy percentage across player residential buildings (`10..=100`, `100` if none).
    #[serde(default = "default_avg_occ")]
    pub avg_occupancy_pct: u8,
    /// Total monthly *Leerstand* vacancy fines in EUR (included in `monthly_upkeep_eur`).
    #[serde(default)]
    pub vacancy_fine_eur: i64,
}

const fn default_avg_occ() -> u8 {
    100
}

/// Computes the `Luxussanierung` upgrade cost for `bldg` under `archetype`.
#[must_use]
pub const fn renovate_cost_eur(bldg: &Building, archetype: Archetype) -> i64 {
    let spec = building_spec(bldg.kind);
    let base = match bldg.kind {
        BuildingKind::Altbau | BuildingKind::Neubau => 8_000,
        BuildingKind::Plattenbau => 6_500,
        BuildingKind::Superblock2x1 => 14_000,
        BuildingKind::Superblock2x2 => 26_000,
        _ => scale_bps(spec.cost_eur, 8_000),
    };
    let discounted = match archetype {
        Archetype::RentShark => scale_bps(base, 8_000),
        _ => base,
    };
    if discounted < 2_500 {
        2_500
    } else {
        discounted
    }
}

/// Computes `Luxussanierung` cost including the `denkmalschutz_ex` decree `-30%` discount.
#[must_use]
pub const fn renovate_cost_with_decrees(
    bldg: &Building,
    archetype: Archetype,
    denkmalschutz_ex: bool,
) -> i64 {
    let base = renovate_cost_eur(bldg, archetype);
    if denkmalschutz_ex {
        let reduced = scale_bps(base, 7_000);
        if reduced < 2_000 { 2_000 } else { reduced }
    } else {
        base
    }
}

/// Computes the emergency repair / lizard-permit cost for `bldg`.
#[must_use]
pub const fn repair_cost_eur(bldg: &Building, archetype: Archetype) -> i64 {
    let base = match bldg.condition {
        BuildingCondition::PipeBurst => {
            if bldg.kind.is_superblock() {
                3_200
            } else {
                1_600
            }
        }
        BuildingCondition::LizardFrozen => 2_800,
        _ => 0,
    };
    if base == 0 {
        return 0;
    }
    match archetype {
        Archetype::HipsterFlipper => scale_bps(base, 6_000),
        _ => base,
    }
}

/// Computes the demolish salvage refund in EUR for `kind`.
#[must_use]
pub const fn demolish_refund_eur(kind: BuildingKind) -> i64 {
    scale_bps(building_spec(kind).cost_eur, 2_500)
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

/// Computes the resale refund in EUR when selling a player-owned residential building back to
/// `Neutral` (`75%` of invested property and renovation value; non-residential venues/infra must
/// be demolished rather than sold back as zero-upkeep permanent buffs).
#[must_use]
pub const fn player_sell_refund_eur(bldg: &Building) -> i64 {
    let base = base_property_value_eur(bldg.kind);
    if base <= 0 || !bldg.kind.is_residential() || matches!(bldg.kind, BuildingKind::MegaTower) {
        return 0;
    }
    let invested = if bldg.luxury {
        base.saturating_add(renovate_cost_eur(bldg, Archetype::SubsidyBaron))
    } else {
        base
    };
    scale_bps(invested, 7_500)
}

/// Previews the exact monthly gross rent in EUR that `bldg` would generate at `tier` as a
/// player-owned building under the current [`EconomyContext`].
#[must_use]
pub fn preview_monthly_rent_eur(
    grid: &CityGrid,
    bldg: &Building,
    tier: RentTier,
    ctx: EconomyContext,
) -> i64 {
    let spec = building_spec(bldg.kind);
    if !spec.residential {
        return 0;
    }
    let mut preview = bldg.clone();
    preview.rent_tier = tier;
    if preview.owner == BuildingOwner::Neutral {
        preview.owner = BuildingOwner::Player;
    }
    let is_player = preview.owner == BuildingOwner::Player;
    let is_furnished = preview.furnished || (is_player && ctx.decrees.moeblierungs_trick);
    let footprint_hype = average_tile_hype(&grid.tiles, preview.x, preview.z, preview.w, preview.h);
    let years = ctx.elapsed_months / 12;
    let index_bonus = if ctx.decrees.indexmiete_auto {
        u32_to_f32(years.min(20)).mul_add(0.015, 1.0)
    } else {
        1.0
    };
    let strike_mult = if ctx.active_disaster == Some(DisasterKind::BvxStrike) {
        0.70
    } else {
        1.0
    };
    let transit_mult = if ctx.budget_transit < 65 {
        0.88
    } else if ctx.budget_transit > 100 {
        1.05
    } else {
        1.0
    };
    let service_mult = service_multiplier(preview.powered, preview.connected) * transit_mult;
    let cond_mult = match preview.condition {
        BuildingCondition::Normal => 1.0,
        BuildingCondition::PipeBurst => 0.45,
        BuildingCondition::Upgrading
        | BuildingCondition::Squatted
        | BuildingCondition::LizardFrozen => 0.0,
    };
    let rate_sqm =
        compute_effective_rate_sqm(&preview, footprint_hype, is_furnished, ctx, index_bonus);
    let sqm_unit = u32_to_f32(u32::try_from(SQM_PER_UNIT).unwrap_or(12));
    let sqm_total = u32_to_f32(preview.effective_units()) * sqm_unit;
    let occ_mult = if is_player {
        f32::from(preview.occupancy_pct.clamp(10, 100)) / 100.0
    } else {
        1.0
    };
    f32_to_i64_round(rate_sqm * sqm_total * service_mult * cond_mult * strike_mult * occ_mult)
}

/// Recomputes per-tile hype, per-tile unrest, per-building financials, and the district summary.
pub fn recompute_economy(grid: &mut CityGrid, ctx: EconomyContext) -> EconomySummary {
    let mut hype_buf = [20.0_f32; TILE_COUNT];
    let mut unrest_buf = [0.0_f32; TILE_COUNT];

    apply_terrain_hype(grid, &mut hype_buf);
    apply_building_auras(grid, ctx, &mut hype_buf, &mut unrest_buf);

    if ctx.active_disaster == Some(DisasterKind::StreetFestival) {
        for slot in &mut hype_buf {
            *slot += 14.0;
        }
        for slot in &mut unrest_buf {
            *slot += 5.0;
        }
    }

    let maint_delta = f32::from(ctx.maintenance_pct) - 80.0;
    let heat_delta = f32::from(ctx.budget_heating) - 80.0;
    let waste_delta = f32::from(ctx.budget_waste) - 80.0;
    let maint_unrest = if maint_delta < 0.0 {
        let scale = if ctx.archetype == Archetype::HipsterFlipper {
            0.35
        } else {
            0.48
        };
        (-maint_delta) * scale
    } else {
        -maint_delta * 0.14
    } + if heat_delta < -10.0 {
        (-heat_delta - 10.0) * 0.15
    } else {
        0.0
    };
    let maint_hype = waste_delta.mul_add(0.10, ctx.bonus_hype) + ctx.scenario_hype_offset;

    for z in 0..GRID_SIZE_U8 {
        for x in 0..GRID_SIZE_U8 {
            let Some(idx) = tile_index(x, z) else {
                continue;
            };
            let kiez_penalty = ctx.kieze[kiez_for_tile(x, z).index()].hype_decay_penalty;
            let h = hype_buf.get(idx).copied().unwrap_or(20.0) + maint_hype - kiez_penalty;
            let u = unrest_buf.get(idx).copied().unwrap_or(0.0);
            if let Some(cell) = grid.tiles.get_mut(idx) {
                cell.hype = h.clamp(0.0, 100.0);
                cell.unrest = u.clamp(0.0, 100.0);
            }
        }
    }

    evaluate_buildings(grid, ctx, maint_unrest)
}

fn apply_terrain_hype(grid: &CityGrid, hype_buf: &mut [f32; TILE_COUNT]) {
    let mut water_bonus = [0.0_f32; TILE_COUNT];
    let mut park_bonus = [0.0_f32; TILE_COUNT];
    for z in 0..GRID_SIZE_U8 {
        for x in 0..GRID_SIZE_U8 {
            let Some(cell) = grid.tile(x, z) else {
                continue;
            };
            match cell.terrain {
                TerrainKind::Water => max_radial(&mut water_bonus, x, z, 2, 12.0, 5.0),
                TerrainKind::Park | TerrainKind::Reserve => {
                    max_radial(&mut park_bonus, x, z, 2, 10.0, 4.0);
                }
                _ => {}
            }
        }
    }
    for idx in 0..TILE_COUNT {
        hype_buf[idx] += water_bonus[idx] + park_bonus[idx];
    }
}

fn max_radial(
    buf: &mut [f32; TILE_COUNT],
    cx: u8,
    cz: u8,
    radius: i32,
    near_val: f32,
    far_val: f32,
) {
    let origin_x = i32::from(cx);
    let origin_z = i32::from(cz);
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let nx = origin_x + dx;
            let nz = origin_z + dz;
            if nx < 0 || nz < 0 || nx >= i32::from(GRID_SIZE_U8) || nz >= i32::from(GRID_SIZE_U8) {
                continue;
            }
            let dist_sq = dx * dx + dz * dz;
            if dist_sq > radius * radius {
                continue;
            }
            let val = if dist_sq <= 2 { near_val } else { far_val };
            let Some(ux) = u8::try_from(nx).ok() else {
                continue;
            };
            let Some(uz) = u8::try_from(nz).ok() else {
                continue;
            };
            if let Some(idx) = tile_index(ux, uz) {
                buf[idx] = buf[idx].max(val);
            }
        }
    }
}

fn apply_building_auras(
    grid: &CityGrid,
    ctx: EconomyContext,
    hype_buf: &mut [f32; TILE_COUNT],
    unrest_buf: &mut [f32; TILE_COUNT],
) {
    let creative_mult = if ctx.archetype == Archetype::HipsterFlipper {
        1.35
    } else {
        1.0
    };
    for bldg in &grid.buildings {
        let spec = building_spec(bldg.kind);
        let mut hype_strength = spec.base_hype;
        let mut hype_radius = spec.hype_radius;
        if bldg.kind == BuildingKind::Altbau && bldg.luxury {
            hype_strength = 11.0;
            hype_radius = 2;
        } else if bldg.kind == BuildingKind::Plattenbau && bldg.luxury {
            hype_strength = 4.0;
        }
        if bldg.kind.is_creative_venue() && hype_strength > 0.0 {
            let kiez_mult = ctx.kieze[kiez_for_building(bldg).index()].creative_hype_mult;
            hype_strength *= creative_mult * kiez_mult;
        }
        if hype_radius > 0 && hype_strength.abs() > 0.01 {
            add_radial(hype_buf, bldg.x, bldg.z, hype_radius, hype_strength);
        }

        if bldg.owner == BuildingOwner::Player
            && bldg.kind.is_residential()
            && bldg.tenant_group == TenantGroup::Creatives
            && bldg.condition != BuildingCondition::Squatted
        {
            // Gentrification Paradox: >= 2 nearby Tech blocks price out authentic Creative hype!
            let nearby_tech = grid
                .buildings
                .iter()
                .filter(|other| {
                    other.id != bldg.id
                        && other.owner == BuildingOwner::Player
                        && other.kind.is_residential()
                        && other.tenant_group == TenantGroup::Expats
                        && (i32::from(other.x) - i32::from(bldg.x)).abs() <= 2
                        && (i32::from(other.z) - i32::from(bldg.z)).abs() <= 2
                })
                .count();
            if nearby_tech >= 2 {
                add_radial_flat(unrest_buf, bldg.x, bldg.z, 1, 4.0);
            } else {
                let creative_aura = if (ctx.boroughs_conquered_mask & 1) != 0 {
                    5.0
                } else {
                    3.5
                };
                add_radial_flat(hype_buf, bldg.x, bldg.z, 3, creative_aura);
                if bldg.kind == BuildingKind::Altbau
                    && let Some(idx) = tile_index(bldg.x, bldg.z)
                {
                    // Finite heritage Altbau-Charme bonus hype for Creatives.
                    hype_buf[idx] += 12.0;
                }
            }
        }

        if bldg.kind.is_superblock() && bldg.courtyard_spec == CourtyardSpec::Garden {
            for dz in 0..bldg.h {
                for dx in 0..bldg.w {
                    if let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz) {
                        hype_buf[idx] += 15.0;
                    }
                }
            }
        }

        match bldg.kind {
            BuildingKind::Spaeti => add_radial(unrest_buf, bldg.x, bldg.z, 2, -6.0),
            BuildingKind::KlangwerkClub => add_radial(unrest_buf, bldg.x, bldg.z, 3, 7.0),
            BuildingKind::Polizeiwache => add_radial(unrest_buf, bldg.x, bldg.z, 3, -9.0),
            _ => {}
        }

        match bldg.condition {
            BuildingCondition::PipeBurst => {
                add_radial(hype_buf, bldg.x, bldg.z, 2, -10.0);
                add_radial(unrest_buf, bldg.x, bldg.z, 2, 11.0);
            }
            BuildingCondition::Squatted => {
                add_radial(hype_buf, bldg.x, bldg.z, 2, -12.0);
                add_radial(unrest_buf, bldg.x, bldg.z, 3, 14.0);
            }
            _ => {}
        }
    }
}

fn add_radial(buf: &mut [f32; TILE_COUNT], cx: u8, cz: u8, radius: u8, strength: f32) {
    let r = i32::from(radius);
    let r_f = f32::from(radius);
    let origin_x = i32::from(cx);
    let origin_z = i32::from(cz);
    for dz in -r..=r {
        for dx in -r..=r {
            let nx = origin_x + dx;
            let nz = origin_z + dz;
            if nx < 0 || nz < 0 || nx >= i32::from(GRID_SIZE_U8) || nz >= i32::from(GRID_SIZE_U8) {
                continue;
            }
            let dist_sq = dx * dx + dz * dz;
            if dist_sq > r * r {
                continue;
            }
            let dist = u32_to_f32(u32::try_from(dist_sq).unwrap_or(0)).sqrt();
            let falloff = (1.0 - dist / (r_f + 0.5)).max(0.2);
            let Some(ux) = u8::try_from(nx).ok() else {
                continue;
            };
            let Some(uz) = u8::try_from(nz).ok() else {
                continue;
            };
            if let Some(idx) = tile_index(ux, uz)
                && let Some(slot) = buf.get_mut(idx)
            {
                *slot += strength * falloff;
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct EvalRates {
    index_bonus: f32,
    strike_mult: f32,
    unrest_arch_mult: f32,
    maint_unrest: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct EvalAccum {
    monthly_income: i64,
    monthly_upkeep: i64,
    total_units: u32,
    weighted_rent_sum: f32,
    res_hype_sum: f32,
    res_unrest_sum: f32,
    res_occ_sum: u32,
    res_count: u32,
    asset_value: i64,
    vacancy_fine: i64,
}

fn evaluate_buildings(
    grid: &mut CityGrid,
    ctx: EconomyContext,
    maint_unrest: f32,
) -> EconomySummary {
    let maint_bps = i64::from(ctx.maintenance_pct).saturating_mul(100);
    let years = ctx.elapsed_months / 12;
    let rates = EvalRates {
        index_bonus: if ctx.decrees.indexmiete_auto {
            u32_to_f32(years.min(20)).mul_add(0.015, 1.0)
        } else {
            1.0
        },
        strike_mult: if ctx.active_disaster == Some(DisasterKind::BvxStrike) {
            0.70
        } else {
            1.0
        },
        unrest_arch_mult: match ctx.archetype {
            Archetype::RentShark => 1.20,
            Archetype::HonestCoop => 0.50,
            Archetype::SubsidyBaron | Archetype::HipsterFlipper => 1.0,
        },
        maint_unrest,
    };

    let spatial_masks = compute_spatial_masks(grid);
    let mut acc = EvalAccum {
        monthly_upkeep: ctx
            .decree_monthly_cost_eur
            .saturating_add(ctx.monthly_interest_eur),
        ..EvalAccum::default()
    };

    for bldg in &mut grid.buildings {
        let spec = building_spec(bldg.kind);
        let footprint_hype = average_tile_hype(&grid.tiles, bldg.x, bldg.z, bldg.w, bldg.h);
        let footprint_aura_unrest =
            average_tile_unrest(&grid.tiles, bldg.x, bldg.z, bldg.w, bldg.h);
        bldg.local_hype = footprint_hype;

        let mask = footprint_mask(&spatial_masks, bldg);
        let is_player_owned = bldg.owner == BuildingOwner::Player;
        let upkeep = if matches!(bldg.owner, BuildingOwner::Civic) {
            0
        } else if bldg.kind == BuildingKind::Road {
            scale_bps(
                scale_bps(
                    spec.base_upkeep_eur,
                    i64::from(ctx.budget_transit).saturating_mul(100),
                ),
                if is_player_owned {
                    ctx.difficulty_upkeep_bps
                } else {
                    10_000
                },
            )
        } else {
            compute_building_upkeep(spec.base_upkeep_eur, maint_bps, bldg, mask, ctx)
        };
        bldg.monthly_upkeep_eur = upkeep;
        if is_player_owned {
            acc.monthly_upkeep = acc.monthly_upkeep.saturating_add(upkeep);
            // ESG Greenwashing-Fonds pivot pays +€650/mo per CityPark & Garden courtyard superblock.
            if (ctx.pivots_mask & crate::ids::BoardroomPivotId::EsgGreenwashing.mask_bit()) != 0
                && (bldg.kind == BuildingKind::CityPark
                    || (bldg.kind.is_superblock() && bldg.courtyard_spec == CourtyardSpec::Garden))
            {
                acc.monthly_income = acc.monthly_income.saturating_add(650);
            }
            acc.asset_value = acc
                .asset_value
                .saturating_add(compute_building_asset_value(bldg, footprint_hype));
        }

        if spec.residential && (mask & FLAG_CITY_PARK) != 0 && is_player_owned {
            acc.asset_value = acc.asset_value.saturating_add(scale_bps(
                compute_building_asset_value(bldg, footprint_hype),
                1_800,
            ));
        }

        if !spec.residential {
            let shop_income = commercial_venue_income_eur(bldg, footprint_hype, mask, ctx);
            bldg.monthly_rent_eur = shop_income;
            if is_player_owned && shop_income > 0 {
                acc.monthly_income = acc.monthly_income.saturating_add(shop_income);
            }
            bldg.effective_rent_eur_sqm = 0.0;
            bldg.willingness_eur_sqm = 0.0;
            bldg.local_unrest = footprint_aura_unrest;
            bldg.applicants = 0;
            continue;
        }

        evaluate_residential(
            bldg,
            footprint_hype,
            footprint_aura_unrest,
            mask,
            ctx,
            rates,
            &mut acc,
        );
        write_building_tile_unrest(&mut grid.tiles, bldg);
    }

    finalize_summary(&grid.tiles, ctx.cash_eur, ctx.loan_balance_eur, acc)
}

fn compute_building_upkeep(
    base_upkeep: i64,
    maint_bps: i64,
    bldg: &Building,
    spatial_mask: u16,
    ctx: EconomyContext,
) -> i64 {
    let slider_bps = if matches!(bldg.kind, BuildingKind::Heizwerk) {
        i64::from(ctx.budget_heating).saturating_mul(100)
    } else {
        maint_bps
    };
    let mut upkeep = scale_bps(base_upkeep, slider_bps);
    if matches!(bldg.owner, BuildingOwner::Player) && ctx.unlock_stage >= 5 {
        let stage_bps = if ctx.unlock_stage >= 6 {
            21_200
        } else {
            19_200
        };
        upkeep = scale_bps(upkeep, stage_bps);
    }
    // Modern insulation, glazing & condensing boiler cut operating upkeep by 25%.
    if bldg.luxury {
        upkeep = scale_bps(upkeep, 7_500);
    }
    // Efficient CHP district heat within Heizwerk radius cuts residential heating bills by 20%
    // (starter Stage 1-3 municipal grid already assumes baseline heat; Stage 4+ rewards district heat).
    if bldg.kind.is_residential()
        && ctx.unlock_stage >= 4
        && (spatial_mask & FLAG_DISTRICT_HEAT) != 0
    {
        upkeep = scale_bps(upkeep, 8_000);
    }
    if bldg.kind.is_superblock() && bldg.courtyard_spec == CourtyardSpec::Concierge {
        upkeep = scale_bps(upkeep, 14_000);
    }
    if bldg.heat_throttled {
        upkeep = scale_bps(upkeep, 5_000);
    }
    // German tenancy law (§2 BetrKV): at 100% occupancy tenants cover recoverable Nebenkosten,
    // leaving only the landlord's structural maintenance reserve (§535 BGB). Vacant or squatted
    // units cannot be billed Nebenkosten, so the landlord absorbs up to +80% unrecovered costs!
    if bldg.kind.is_residential()
        && matches!(bldg.owner, BuildingOwner::Player)
        && !matches!(ctx.archetype, Archetype::HonestCoop)
    {
        let vacancy_pct = if bldg.condition == BuildingCondition::Squatted {
            100_i64
        } else {
            100_i64.saturating_sub(i64::from(bldg.occupancy_pct.clamp(10, 100)))
        };
        if vacancy_pct > 0 {
            let unrecovered_bps = 10_000_i64.saturating_add(vacancy_pct.saturating_mul(80));
            upkeep = scale_bps(upkeep, unrecovered_bps);
        }
    }
    if matches!(bldg.owner, BuildingOwner::Player) && matches!(ctx.archetype, Archetype::HonestCoop)
    {
        upkeep = scale_bps(upkeep, 34_000);
    }
    if matches!(bldg.owner, BuildingOwner::Player) && ctx.decrees.offshore_holding {
        upkeep = scale_bps(upkeep, 8_200);
    }
    if matches!(bldg.owner, BuildingOwner::Player) {
        upkeep = scale_bps(upkeep, ctx.difficulty_upkeep_bps);
    }
    upkeep
}

fn compute_effective_rate_sqm(
    bldg: &Building,
    footprint_hype: f32,
    is_furnished: bool,
    ctx: EconomyContext,
    index_bonus: f32,
) -> f32 {
    if bldg.has_oma_erna {
        return OMA_ERNA_RENT_EUR_SQM;
    }
    let spec = building_spec(bldg.kind);
    let is_player = bldg.owner == BuildingOwner::Player;
    let kiez_state = ctx.kieze[kiez_for_building(bldg).index()];
    let kiez_mods = identity_modifiers(kiez_state.identity);
    let rival_mult = if is_player && kiez_state.rival_buildings > kiez_state.player_buildings {
        0.85
    } else {
        1.0
    };
    let bypasses_freeze = is_furnished
        || bldg.kind == BuildingKind::Neubau
        || (bldg.kind.is_superblock() && bldg.courtyard_spec == CourtyardSpec::Microlofts);
    let effective_tier = if (ctx.active_disaster == Some(DisasterKind::RentFreeze)
        || matches!(ctx.mutator, crate::ids::RunMutator::Mietendeckel))
        && !bypasses_freeze
    {
        RentTier::Fair
    } else {
        bldg.rent_tier
    };
    let mut tier_mult = effective_tier.multiplier();
    if is_player && ctx.archetype == Archetype::RentShark && tier_mult > 1.0 {
        tier_mult = (tier_mult - 1.0).mul_add(1.20, 1.0);
    }
    let lux_mult = if bldg.luxury {
        1.55 * kiez_mods.luxury_rent_mult
    } else {
        1.0
    };
    let sb_mult = if bldg.kind.is_superblock() {
        let ost_perk = if is_player && (ctx.boroughs_conquered_mask & 4) != 0 {
            1.15
        } else {
            1.0
        };
        kiez_mods.superblock_rent_mult * bldg.courtyard_spec.rent_mult() * ost_perk
    } else {
        1.0
    };
    let group_mult = if is_player {
        let base_g = bldg.tenant_group.rent_mult();
        if (ctx.pivots_mask & crate::ids::BoardroomPivotId::KiezMaezen.mask_bit()) != 0 {
            match bldg.tenant_group {
                TenantGroup::Locals => base_g * 1.25,
                TenantGroup::Expats => base_g * 0.75,
                TenantGroup::Creatives => base_g,
            }
        } else {
            base_g
        }
    } else {
        1.0
    };
    let furn_mult = if is_furnished { 1.15 } else { 1.0 };
    let vac_mult = if bldg.vacation_rental {
        if is_player
            && (ctx.pivots_mask & crate::ids::BoardroomPivotId::AirbnbSchattenflotte.mask_bit())
                != 0
        {
            1.55 * 1.30
        } else {
            1.55
        }
    } else {
        1.0
    };
    let miet_mult = if is_player && ctx.decrees.mietspiegel_frisieren {
        1.12
    } else {
        1.0
    };
    let hype_mult = footprint_hype.mul_add(0.004, 0.86);
    let coop_tax = if is_player && ctx.archetype == Archetype::HonestCoop {
        0.44
    } else {
        1.0
    };
    let diff_mult = if is_player {
        ctx.difficulty_rent_mult
    } else {
        1.0
    };
    spec.base_rent_eur_sqm
        * tier_mult
        * lux_mult
        * sb_mult
        * group_mult
        * furn_mult
        * vac_mult
        * miet_mult
        * kiez_mods.rent_mult
        * rival_mult
        * diff_mult
        * hype_mult
        * index_bonus
        * coop_tax
}

fn evaluate_residential(
    bldg: &mut Building,
    footprint_hype: f32,
    footprint_aura_unrest: f32,
    mask: u16,
    ctx: EconomyContext,
    rates: EvalRates,
    acc: &mut EvalAccum,
) {
    let is_player = bldg.owner == BuildingOwner::Player;
    let is_furnished = bldg.furnished || (is_player && ctx.decrees.moeblierungs_trick);
    let kiez_mods = identity_modifiers(ctx.kieze[kiez_for_building(bldg).index()].identity);
    let strike_active = ctx.active_disaster == Some(DisasterKind::BvxStrike);
    let transit_mult = if ctx.budget_transit < 65 {
        0.88
    } else if ctx.budget_transit > 100 {
        1.05
    } else {
        1.0
    };
    let service_mult = service_multiplier(bldg.powered, bldg.connected) * transit_mult;
    let cond_mult = match bldg.condition {
        BuildingCondition::Normal => 1.0,
        BuildingCondition::PipeBurst => 0.45,
        BuildingCondition::Upgrading
        | BuildingCondition::Squatted
        | BuildingCondition::LizardFrozen => 0.0,
    };

    let rate_sqm =
        compute_effective_rate_sqm(bldg, footprint_hype, is_furnished, ctx, rates.index_bonus);
    bldg.effective_rent_eur_sqm = rate_sqm;
    bldg.willingness_eur_sqm =
        compute_willingness_eur_sqm(bldg, footprint_hype, mask, is_furnished, ctx, strike_active);

    let units = bldg.effective_units();
    let sqm_unit = u32_to_f32(u32::try_from(SQM_PER_UNIT).unwrap_or(12));
    let sqm_total = u32_to_f32(units) * sqm_unit;
    let occ_mult = if is_player {
        f32::from(bldg.occupancy_pct.clamp(10, 100)) / 100.0
    } else {
        1.0
    };
    let gross_rent = f32_to_i64_round(
        rate_sqm * sqm_total * service_mult * cond_mult * rates.strike_mult * occ_mult,
    );
    bldg.monthly_rent_eur = gross_rent;

    bldg.applicants = compute_applicants(bldg, footprint_hype, kiez_mods.applicant_mult);

    bldg.local_unrest = compute_total_local_unrest(
        bldg,
        footprint_aura_unrest,
        mask,
        is_furnished,
        ctx,
        rates,
        kiez_mods.unrest_mult,
    );

    if is_player {
        acc.monthly_income = acc.monthly_income.saturating_add(gross_rent);
        acc.total_units = acc.total_units.saturating_add(units);
        acc.weighted_rent_sum = rate_sqm.mul_add(u32_to_f32(units), acc.weighted_rent_sum);
        acc.res_hype_sum += footprint_hype;
        acc.res_unrest_sum += bldg.local_unrest;
        acc.res_occ_sum = acc
            .res_occ_sum
            .saturating_add(u32::from(bldg.occupancy_pct.clamp(10, 100)));
        acc.res_count = acc.res_count.saturating_add(1);
        if ctx.unlock_stage >= 5
            && !ctx.kultur_shield_active
            && bldg.occupancy_pct < VACANCY_THRESHOLD_PCT
            && bldg.condition != BuildingCondition::Squatted
        {
            acc.vacancy_fine = acc.vacancy_fine.saturating_add(VACANCY_FINE_EUR);
            acc.monthly_upkeep = acc.monthly_upkeep.saturating_add(VACANCY_FINE_EUR);
        }
    }
}

fn compute_applicants(bldg: &Building, hype: f32, mult: f32) -> u16 {
    let jitter = f32::from(u8::try_from(bldg.listing_seed % 37).unwrap_or(0));
    let raw = (hype.mul_add(2.8, 36.0)
        + if bldg.luxury { 85.0 } else { 0.0 }
        + if bldg.kind.is_superblock() { 60.0 } else { 0.0 }
        + jitter)
        * mult;
    u16::try_from(f32_to_i32_round(raw).clamp(12, 480)).unwrap_or(12)
}

const fn service_multiplier(powered: bool, connected: bool) -> f32 {
    if powered && connected {
        1.0
    } else if powered {
        0.65
    } else if connected {
        0.60
    } else {
        0.40
    }
}

fn compute_total_local_unrest(
    bldg: &Building,
    footprint_aura_unrest: f32,
    mask: u16,
    is_furnished: bool,
    ctx: EconomyContext,
    rates: EvalRates,
    kiez_unrest_mult: f32,
) -> f32 {
    let is_player = bldg.owner == BuildingOwner::Player;
    let noise_penalty = if (mask & FLAG_CLUB_ADJ) != 0
        && (bldg.tenant_group == TenantGroup::Expats || bldg.luxury)
    {
        3.0
    } else {
        0.0
    };
    let esg_unrest = if is_player
        && (ctx.pivots_mask & crate::ids::BoardroomPivotId::EsgGreenwashing.mask_bit()) != 0
        && matches!(bldg.rent_tier, RentTier::Shark | RentTier::Ultra)
    {
        3.0
    } else {
        0.0
    };
    let local_u = if bldg.vacation_rental {
        let tier_backlash = match bldg.rent_tier {
            RentTier::Shark => 10.0,
            RentTier::Ultra => 18.0,
            _ => 0.0,
        };
        let cold_penalty = if bldg.heat_throttled { 14.0 } else { 0.0 };
        (footprint_aura_unrest + 6.0 + tier_backlash + cold_penalty + noise_penalty + esg_unrest)
            .max(0.0)
    } else {
        compute_residential_unrest(
            bldg,
            footprint_aura_unrest,
            rates.maint_unrest,
            is_furnished,
            ctx.decrees,
        ) + noise_penalty
            + esg_unrest
            - if ctx.has_oma_erna { 3.0 } else { 0.0 }
    };
    let prop_mult = if is_player && ctx.decrees.propaganda_litfass {
        0.86
    } else {
        1.0
    };
    let park_calm = if (mask & FLAG_CITY_PARK) != 0 {
        0.85
    } else {
        1.0
    };
    let spec_u = if bldg.kind.is_superblock() {
        bldg.courtyard_spec.unrest_mult()
    } else {
        1.0
    };
    let group_u = if is_player {
        bldg.tenant_group.unrest_mult()
    } else {
        1.0
    };
    let diff_u = if is_player {
        ctx.difficulty_unrest_mult * ctx.scenario_unrest_mult
    } else {
        1.0
    };
    (local_u
        * rates.unrest_arch_mult
        * kiez_unrest_mult
        * prop_mult
        * park_calm
        * spec_u
        * group_u
        * diff_u)
        .clamp(0.0, 100.0)
}

fn compute_residential_unrest(
    bldg: &Building,
    aura_unrest: f32,
    maint_unrest: f32,
    is_furnished: bool,
    decrees: DecreeFlags,
) -> f32 {
    let mut local_u = bldg.rent_tier.unrest_base() + aura_unrest + maint_unrest;
    if bldg.luxury {
        local_u += 6.0;
    }
    if is_furnished {
        local_u += 4.0;
    }
    if bldg.heat_throttled {
        local_u += 16.0;
    }
    if !bldg.powered {
        local_u += 14.0;
    }
    if !bldg.connected {
        local_u += 10.0;
    }
    if bldg.condition == BuildingCondition::Squatted {
        local_u += 22.0;
    } else if bldg.condition == BuildingCondition::PipeBurst {
        local_u += 12.0;
    }
    if decrees.indexmiete_auto {
        local_u += 4.0;
    }
    if decrees.eigenbedarf_express {
        local_u += 5.0;
    }
    if bldg.tenant_group == TenantGroup::Creatives
        && matches!(bldg.rent_tier, RentTier::Shark | RentTier::Ultra)
    {
        local_u += 8.0;
    }
    local_u
}

fn write_building_tile_unrest(tiles: &mut [crate::grid::TileCell], bldg: &Building) {
    for dz in 0..bldg.h {
        for dx in 0..bldg.w {
            if let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz)
                && let Some(cell) = tiles.get_mut(idx)
            {
                cell.unrest = bldg.local_unrest;
            }
        }
    }
}

fn finalize_summary(
    tiles: &[crate::grid::TileCell],
    cash_eur: i64,
    loan_balance_eur: i64,
    acc: EvalAccum,
) -> EconomySummary {
    let avg_rent = if acc.total_units > 0 {
        acc.weighted_rent_sum / u32_to_f32(acc.total_units)
    } else {
        0.0
    };
    let avg_occ = if acc.res_count > 0 {
        f32_to_u8_clamp(
            (u32_to_f32(acc.res_occ_sum) / u32_to_f32(acc.res_count)).clamp(10.0, 100.0),
        )
    } else {
        100
    };
    let mood = compute_mood_averages(tiles, acc);

    EconomySummary {
        monthly_income_eur: acc.monthly_income,
        monthly_upkeep_eur: acc.monthly_upkeep,
        monthly_net_eur: acc.monthly_income.saturating_sub(acc.monthly_upkeep),
        avg_rent_eur_sqm: avg_rent,
        total_units: acc.total_units,
        avg_hype_pct: mood.hype.clamp(0.0, 100.0),
        avg_unrest_pct: mood.unrest.clamp(0.0, 100.0),
        asset_value_eur: acc.asset_value,
        net_worth_eur: cash_eur
            .saturating_add(acc.asset_value)
            .saturating_sub(loan_balance_eur.max(0)),
        avg_occupancy_pct: avg_occ,
        vacancy_fine_eur: acc.vacancy_fine,
    }
}

#[derive(Debug, Clone, Copy)]
struct MoodAverages {
    hype: f32,
    unrest: f32,
}

fn compute_mood_averages(tiles: &[crate::grid::TileCell], acc: EvalAccum) -> MoodAverages {
    if acc.res_count > 0 {
        let rc = u32_to_f32(acc.res_count);
        return MoodAverages {
            hype: acc.res_hype_sum / rc,
            unrest: acc.res_unrest_sum / rc,
        };
    }
    let land_sum: f32 = tiles
        .iter()
        .filter(|c| c.terrain == TerrainKind::Land)
        .map(|c| c.hype)
        .sum();
    let land_cnt = tiles
        .iter()
        .filter(|c| c.terrain == TerrainKind::Land)
        .count()
        .max(1);
    MoodAverages {
        hype: land_sum / usize_to_f32(land_cnt),
        unrest: 0.0,
    }
}

fn compute_building_asset_value(bldg: &Building, hype: f32) -> i64 {
    let spec = building_spec(bldg.kind);
    if spec.cost_eur == 0 || bldg.kind == BuildingKind::Road {
        return 0;
    }
    let mut base = match bldg.kind {
        BuildingKind::Superblock2x1 => 24_000,
        BuildingKind::Superblock2x2 => 54_000,
        _ => scale_bps(spec.cost_eur, 5_000),
    };
    if bldg.luxury {
        base = scale_bps(base, 14_500);
    }
    let hype_bps = 8_500_i64.saturating_add(f32_to_i64_round(hype * 25.0));
    let mut val = scale_bps(base, hype_bps);
    if matches!(
        bldg.condition,
        BuildingCondition::Squatted | BuildingCondition::PipeBurst
    ) {
        val = scale_bps(val, 6_000);
    }
    val
}

fn average_tile_hype(tiles: &[crate::grid::TileCell], x: u8, z: u8, w: u8, h: u8) -> f32 {
    let mut sum = 0.0_f32;
    let mut count = 0_u8;
    for dz in 0..h {
        for dx in 0..w {
            if let Some(idx) = tile_index(x + dx, z + dz)
                && let Some(cell) = tiles.get(idx)
            {
                sum += cell.hype;
                count = count.saturating_add(1);
            }
        }
    }
    sum / f32::from(count.max(1))
}

fn average_tile_unrest(tiles: &[crate::grid::TileCell], x: u8, z: u8, w: u8, h: u8) -> f32 {
    let mut sum = 0.0_f32;
    let mut count = 0_u8;
    for dz in 0..h {
        for dx in 0..w {
            if let Some(idx) = tile_index(x + dx, z + dz)
                && let Some(cell) = tiles.get(idx)
            {
                sum += cell.unrest;
                count = count.saturating_add(1);
            }
        }
    }
    sum / f32::from(count.max(1))
}
