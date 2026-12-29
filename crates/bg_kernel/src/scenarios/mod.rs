//! Unified Berlin map configuration and deterministic seed variation (`docs/CONTRACTS_V5.md`).

use crate::{
    grid::CityGrid,
    ids::{
        BuildingKind, BuildingOwner, RentTier, ScenarioId, TileCoord, VICTORY_TARGET_EUR,
        VICTORY_TARGET_RENT,
    },
};

/// Static balance and victory modifiers for a [`ScenarioId`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenarioConfig {
    /// Scenario identifier.
    pub id: ScenarioId,
    /// Net worth victory threshold in EUR.
    pub victory_target_eur: i64,
    /// Average rent victory threshold in `EUR/m^2`.
    pub victory_target_rent: f32,
    /// Flat base hype offset applied across the map.
    pub base_hype_offset: f32,
    /// Renovation cost multiplier in basis points (`10_000 = 1.0x`).
    pub renovate_cost_bps: i64,
    /// Neutral buyout price multiplier in basis points (`10_000 = 1.0x`).
    pub neutral_buy_bps: i64,
    /// Local unrest multiplier applied to player residential buildings.
    pub unrest_mult: f32,
    /// Optional override for the rival *`ImmoRex` AG* maximum building cap.
    pub rival_max_override: Option<u32>,
}

/// Returns the canonical [`ScenarioConfig`] for `scenario`.
#[must_use]
pub const fn scenario_config(scenario: ScenarioId) -> ScenarioConfig {
    let ScenarioId::KreuzKiez = scenario;
    ScenarioConfig {
        id: ScenarioId::KreuzKiez,
        victory_target_eur: VICTORY_TARGET_EUR,
        victory_target_rent: VICTORY_TARGET_RENT,
        base_hype_offset: 0.0,
        renovate_cost_bps: 10_000,
        neutral_buy_bps: 10_000,
        unrest_mult: 1.0,
        rival_max_override: None,
    }
}

/// Builds the deterministic starter [`CityGrid`] for Berlin.
#[must_use]
pub fn build_scenario_grid(scenario: ScenarioId) -> CityGrid {
    let ScenarioId::KreuzKiez = scenario;
    CityGrid::new_starter()
}

fn place_neutral(grid: &mut CityGrid, kind: BuildingKind, x: u8, z: u8, variant: u8, luxury: bool) {
    if let Ok(id) = grid.try_place_internal(kind, TileCoord::new(x, z), variant, 0)
        && let Some(bldg) = grid.building_mut(id)
    {
        bldg.owner = BuildingOwner::Neutral;
        bldg.rent_tier = RentTier::Fair;
        bldg.luxury = luxury;
    }
}

/// Applies deterministic seed-driven neighborhood variation (for `seed != 2027`) so every
/// fresh run shuffles outer neutral housing mix, facade variants, and bonus lots while
/// keeping starter `(6, 6)`, immediate neighbors `(7, 6)/(7, 5)`, and civic roads fixed.
pub fn apply_seed_variation(grid: &mut CityGrid, seed: u64) {
    if seed == 2027 {
        return;
    }
    let mut rng = crate::core::Xoshiro256PlusPlus::from_seed(crate::core::derive_sub_seed(
        seed,
        "bg_grid_var",
        0,
    ));
    for bldg in &mut grid.buildings {
        let protected = bldg.owner != BuildingOwner::Neutral
            || (bldg.x == 7 && (bldg.z == 5 || bldg.z == 6))
            || (bldg.x == 6 && bldg.z == 4);
        if protected {
            continue;
        }
        bldg.variant = u8::try_from(rng.next_u32() % 3).unwrap_or(0);
        if matches!(bldg.kind, BuildingKind::Altbau | BuildingKind::Plattenbau) {
            let roll = rng.next_u32() % 100;
            if roll < 22 {
                bldg.kind = BuildingKind::Plattenbau;
            } else if roll < 44 {
                bldg.kind = BuildingKind::Altbau;
            }
        }
    }
    for coord in [
        TileCoord::new(1, 5),
        TileCoord::new(13, 4),
        TileCoord::new(16, 5),
        TileCoord::new(18, 13),
        TileCoord::new(4, 14),
        TileCoord::new(14, 15),
    ] {
        if rng.chance(0.45) && grid.check_placement(BuildingKind::Altbau, coord).valid {
            let kind = match rng.next_u32() % 5 {
                0 => BuildingKind::Spaeti,
                1 | 2 => BuildingKind::Plattenbau,
                _ => BuildingKind::Altbau,
            };
            place_neutral(
                grid,
                kind,
                coord.x,
                coord.z,
                u8::try_from(rng.next_u32() % 3).unwrap_or(0),
                false,
            );
        }
    }
    grid.recompute_networks();
}
