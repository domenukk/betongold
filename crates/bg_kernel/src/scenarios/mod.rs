//! Three replayable Berlin district scenarios (`docs/CONTRACTS_V5.md`).

use crate::{
    grid::CityGrid,
    ids::{
        BuildingKind, BuildingOwner, RentTier, STARTER_TILE_X, STARTER_TILE_Z, ScenarioId,
        TileCoord, VICTORY_TARGET_EUR, VICTORY_TARGET_RENT,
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
    match scenario {
        ScenarioId::KreuzKiez => ScenarioConfig {
            id: ScenarioId::KreuzKiez,
            victory_target_eur: VICTORY_TARGET_EUR,
            victory_target_rent: VICTORY_TARGET_RENT,
            base_hype_offset: 0.0,
            renovate_cost_bps: 10_000,
            neutral_buy_bps: 10_000,
            unrest_mult: 1.0,
            rival_max_override: None,
        },
        ScenarioId::MitteSpitze => ScenarioConfig {
            id: ScenarioId::MitteSpitze,
            victory_target_eur: 820_000,
            victory_target_rent: 38.0,
            base_hype_offset: 15.0,
            renovate_cost_bps: 13_000,
            neutral_buy_bps: 10_000,
            unrest_mult: 1.0,
            rival_max_override: Some(16),
        },
        ScenarioId::OstPlatte => ScenarioConfig {
            id: ScenarioId::OstPlatte,
            victory_target_eur: 500_000,
            victory_target_rent: 26.0,
            base_hype_offset: -12.0,
            renovate_cost_bps: 10_000,
            neutral_buy_bps: 7_500,
            unrest_mult: 1.25,
            rival_max_override: None,
        },
    }
}

/// Builds the deterministic starter [`CityGrid`] for `scenario`.
#[must_use]
pub fn build_scenario_grid(scenario: ScenarioId) -> CityGrid {
    match scenario {
        ScenarioId::KreuzKiez => CityGrid::new_starter(),
        ScenarioId::MitteSpitze => build_mitte_spitze(),
        ScenarioId::OstPlatte => build_ost_platte(),
    }
}

fn place_player_starter(grid: &mut CityGrid) {
    if let Ok(id) = grid.try_place_internal(
        BuildingKind::Altbau,
        TileCoord::new(STARTER_TILE_X, STARTER_TILE_Z),
        0,
        0,
    ) && let Some(bldg) = grid.building_mut(id)
    {
        bldg.owner = BuildingOwner::Player;
        bldg.rent_tier = RentTier::Fair;
    }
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

fn build_mitte_spitze() -> CityGrid {
    let mut grid = CityGrid::new_empty();
    grid.lay_backbone_roads();
    place_player_starter(&mut grid);

    // Tile (6, 5) stays open buildable Land for immediate Stage-2 expansion.
    let neutrals = [
        (BuildingKind::Altbau, 7_u8, 6_u8, 1_u8, false),
        (BuildingKind::Altbau, 7, 5, 2, true),
        (BuildingKind::MatchaBistro, 6, 4, 0, false),
        (BuildingKind::Altbau, 7, 4, 0, true),
        (BuildingKind::Altbau, 4, 6, 1, true),
        (BuildingKind::Altbau, 3, 6, 2, false),
        (BuildingKind::MatchaBistro, 4, 5, 0, false),
        (BuildingKind::MatchaBistro, 10, 6, 0, false),
        (BuildingKind::Altbau, 10, 5, 2, true),
        (BuildingKind::Altbau, 11, 6, 1, true),
        (BuildingKind::Altbau, 11, 5, 0, false),
        (BuildingKind::Altbau, 6, 2, 2, true),
        (BuildingKind::Altbau, 7, 2, 1, false),
        (BuildingKind::Altbau, 13, 6, 0, true),
        (BuildingKind::MatchaBistro, 9, 8, 0, false),
        (BuildingKind::Altbau, 8, 8, 1, false),
        (BuildingKind::Altbau, 6, 14, 1, false),
        (BuildingKind::Altbau, 7, 14, 2, true),
        (BuildingKind::Altbau, 13, 14, 0, false),
        (BuildingKind::Altbau, 16, 6, 1, true),
        (BuildingKind::Altbau, 18, 6, 2, true),
        (BuildingKind::MatchaBistro, 16, 5, 0, false),
        (BuildingKind::Altbau, 18, 12, 0, true),
        (BuildingKind::Altbau, 16, 14, 1, false),
        (BuildingKind::Altbau, 18, 17, 2, true),
    ];
    for (kind, x, z, variant, luxury) in neutrals {
        place_neutral(&mut grid, kind, x, z, variant, luxury);
    }
    grid.recompute_networks();
    grid
}

fn build_ost_platte() -> CityGrid {
    let mut grid = CityGrid::new_empty();
    grid.lay_backbone_roads();
    // Starter Altbau at (6, 6) stays cleanly positive (~+€850/mo) even with -12 base hype.
    place_player_starter(&mut grid);

    // Tile (6, 5) stays open buildable Land for immediate Stage-2 expansion.
    let neutrals = [
        (BuildingKind::Plattenbau, 7_u8, 6_u8, 0_u8),
        (BuildingKind::Altbau, 7, 5, 1),
        (BuildingKind::Spaeti, 6, 4, 0),
        (BuildingKind::Plattenbau, 7, 4, 2),
        (BuildingKind::Plattenbau, 4, 6, 0),
        (BuildingKind::Plattenbau, 3, 6, 1),
        (BuildingKind::Plattenbau, 4, 5, 2),
        (BuildingKind::Plattenbau, 10, 6, 0),
        (BuildingKind::Plattenbau, 10, 5, 1),
        (BuildingKind::Plattenbau, 11, 6, 2),
        (BuildingKind::Plattenbau, 11, 5, 0),
        (BuildingKind::Plattenbau, 13, 6, 1),
        (BuildingKind::Plattenbau, 13, 5, 2),
        (BuildingKind::Plattenbau, 15, 6, 0),
        (BuildingKind::Plattenbau, 15, 5, 1),
        (BuildingKind::Plattenbau, 10, 2, 0),
        (BuildingKind::Plattenbau, 11, 2, 1),
        (BuildingKind::Plattenbau, 13, 2, 2),
        (BuildingKind::Spaeti, 9, 8, 0),
        (BuildingKind::Plattenbau, 3, 14, 0),
        (BuildingKind::Plattenbau, 4, 14, 1),
        (BuildingKind::Plattenbau, 6, 14, 2),
        (BuildingKind::Plattenbau, 7, 14, 0),
        (BuildingKind::Plattenbau, 13, 14, 1),
        (BuildingKind::Plattenbau, 16, 6, 2),
        (BuildingKind::Plattenbau, 18, 6, 0),
        (BuildingKind::Plattenbau, 18, 5, 1),
        (BuildingKind::Plattenbau, 16, 12, 0),
        (BuildingKind::Plattenbau, 18, 14, 2),
        (BuildingKind::Plattenbau, 1, 17, 1),
        (BuildingKind::Plattenbau, 18, 17, 0),
    ];
    for (kind, x, z, variant) in neutrals {
        place_neutral(&mut grid, kind, x, z, variant, false);
    }
    grid.recompute_networks();
    grid
}
