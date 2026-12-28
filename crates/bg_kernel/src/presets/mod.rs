//! Deterministic photogenic `--gamestate` presets matching `views.json` and QA hooks.
//!
//! All presets compose dense, continuous Berlin `Blockrandbebauung` perimeter-block rows along
//! the edge-to-edge avenues (`z = 3, 7, 13`, `x = 2, 5, 12, 14`), leaving the Spree bridge
//! flanks `(4, 10)`, `(6, 10)`, `(4, 13)`, `(6, 13)`, `(11, 8)`, `(13, 8)`, `(11, 11)`, `(13, 11)`
//! and the riverside promenade `(7, 8..=9)` unobstructed for `street_closeup_diorama`.

use crate::{
    agents::CrowdTarget,
    grid::CityGrid,
    ids::{
        Archetype, BuildingCondition, BuildingKind, BuildingOwner, DisasterKind, FactionId,
        GamePhase, RentTier, SimError, TileCoord, UPGRADE_DURATION_TICKS,
    },
    state::SimState,
};

/// All supported `--gamestate` preset slugs.
pub const ALL_PRESET_SLUGS: [&str; 7] = [
    "hero_kreuzkiez",
    "superblock_luxury",
    "crisis_protest",
    "endgame_empire",
    "title_diorama",
    "near_victory",
    "near_defeat",
];

/// Compact placement specification used by preset builders.
#[derive(Debug, Clone, Copy)]
struct PropSpec {
    kind: BuildingKind,
    x: u8,
    z: u8,
    variant: u8,
    tier: RentTier,
    luxury: bool,
    condition: BuildingCondition,
}

impl PropSpec {
    const fn plain(kind: BuildingKind, x: u8, z: u8, variant: u8) -> Self {
        Self {
            kind,
            x,
            z,
            variant,
            tier: RentTier::Fair,
            luxury: false,
            condition: BuildingCondition::Normal,
        }
    }

    const fn styled(
        kind: BuildingKind,
        x: u8,
        z: u8,
        variant: u8,
        tier: RentTier,
        luxury: bool,
    ) -> Self {
        Self {
            kind,
            x,
            z,
            variant,
            tier,
            luxury,
            condition: BuildingCondition::Normal,
        }
    }
}

/// Loads a deterministic [`SimState`] by its canonical `--gamestate` slug.
///
/// # Errors
/// Returns [`SimError::UnknownPreset`] if `slug` is not in [`ALL_PRESET_SLUGS`].
pub fn load_preset(slug: &str) -> Result<SimState, SimError> {
    match slug {
        "hero_kreuzkiez" => Ok(build_hero_kreuzkiez(GamePhase::Playing)),
        "title_diorama" => Ok(build_hero_kreuzkiez(GamePhase::Title)),
        "superblock_luxury" => Ok(build_superblock_luxury()),
        "crisis_protest" => Ok(build_crisis_protest()),
        "endgame_empire" => Ok(build_endgame_empire()),
        "near_victory" => Ok(build_near_victory()),
        "near_defeat" => Ok(build_near_defeat()),
        _ => Err(SimError::UnknownPreset),
    }
}

fn apply_props(grid: &mut CityGrid, props: &[PropSpec], built_month: u32) {
    for prop in props {
        if let Ok(id) = grid.try_place_internal(
            prop.kind,
            TileCoord::new(prop.x, prop.z),
            prop.variant,
            built_month,
        ) && let Some(bldg) = grid.building_mut(id)
        {
            bldg.rent_tier = prop.tier;
            bldg.luxury = prop.luxury;
            bldg.condition = prop.condition;
            if prop.condition == BuildingCondition::Upgrading {
                bldg.upgrade_ticks_left = UPGRADE_DURATION_TICKS / 2;
            }
        }
    }
}

/// Fills remaining street-frontage `Land` tiles in `Blockrandbebauung` rows with varied `Altbau`
/// and occasional `Plattenbau` so no district reads as sparse floating stamps.
fn fill_blockrand_rows(grid: &mut CityGrid, built_month: u32, skip: &[TileCoord], luxury_mod: u8) {
    let rows: [u8; 8] = [0, 2, 4, 5, 6, 8, 14, 15];
    for z in rows {
        for x in 0..16_u8 {
            let coord = TileCoord::new(x, z);
            if skip.contains(&coord) {
                continue;
            }
            // Keep interior courtyard pockets on the far northern block (`z = 1`) open & airy.
            if !grid.check_placement(BuildingKind::Altbau, coord).valid {
                continue;
            }
            let hash = x.wrapping_mul(7).wrapping_add(z.wrapping_mul(13));
            let kind = if (x == 0 || x == 1 || x == 15) && hash.is_multiple_of(3) {
                BuildingKind::Plattenbau
            } else {
                BuildingKind::Altbau
            };
            let variant = hash % 3;
            if let Ok(id) = grid.try_place_internal(kind, coord, variant, built_month)
                && let Some(bldg) = grid.building_mut(id)
                && luxury_mod > 0
                && hash.is_multiple_of(luxury_mod)
            {
                bldg.luxury = true;
                bldg.rent_tier = RentTier::Greedy;
            }
        }
    }
    // Add north-south perimeter returns along z = 1 bordering the avenues (`x = 1, 3, 4, 6, 11, 13, 15`).
    for x in [1_u8, 3, 4, 6, 11, 13, 15] {
        let coord = TileCoord::new(x, 1);
        if skip.contains(&coord) || !grid.check_placement(BuildingKind::Altbau, coord).valid {
            continue;
        }
        let variant = x.wrapping_mul(5) % 3;
        if let Ok(_id) = grid.try_place_internal(BuildingKind::Altbau, coord, variant, built_month)
        {
            // Placed.
        }
    }
    // Also add south-west `z = 9` row west of `x = 5` & south-east `z = 12` row east of `x = 9`.
    for coord in [
        TileCoord::new(0, 9),
        TileCoord::new(1, 9),
        TileCoord::new(3, 9),
        TileCoord::new(4, 9),
        TileCoord::new(10, 11),
        TileCoord::new(10, 12),
        TileCoord::new(11, 12),
        TileCoord::new(13, 12),
        TileCoord::new(15, 11),
        TileCoord::new(15, 12),
    ] {
        if skip.contains(&coord) || !grid.check_placement(BuildingKind::Altbau, coord).valid {
            continue;
        }
        let variant = (coord.x.wrapping_add(coord.z.wrapping_mul(3))) % 3;
        if let Ok(_id) = grid.try_place_internal(BuildingKind::Altbau, coord, variant, built_month)
        {
            // Placed.
        }
    }
}

fn tag_preset_v2_flavor(grid: &mut CityGrid) {
    // Tag Oma Erna at (7, 6) when it's a normal Altbau.
    if let Some(id) = grid.building_at(7, 6).map(|b| b.id)
        && let Some(bldg) = grid.building_mut(id)
        && bldg.kind == BuildingKind::Altbau
        && bldg.condition == BuildingCondition::Normal
    {
        bldg.has_oma_erna = true;
    }
    // Tag 3 south-bank blocks as rival ImmoRex AG holdings when they are Altbau/Plattenbau.
    for coord in [
        TileCoord::new(11, 14),
        TileCoord::new(13, 15),
        TileCoord::new(15, 14),
    ] {
        if let Some(id) = grid.building_at(coord.x, coord.z).map(|b| b.id)
            && let Some(bldg) = grid.building_mut(id)
            && bldg.kind.is_mergeable_residential()
        {
            bldg.owner = BuildingOwner::Rival;
            bldg.rent_tier = RentTier::Greedy;
        }
    }
}

fn base_backbone_grid() -> CityGrid {
    let mut grid = CityGrid::new_empty();
    grid.lay_backbone_roads();
    grid
}

fn build_hero_kreuzkiez(phase: GamePhase) -> SimState {
    let mut grid = base_backbone_grid();
    let hero_props = [
        // Focal corner framing street_closeup_diorama around (6, 7)
        PropSpec::plain(BuildingKind::Spaeti, 6, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 6, 5, 0),
        PropSpec::plain(BuildingKind::Altbau, 6, 4, 1),
        PropSpec::plain(BuildingKind::Altbau, 7, 5, 2),
        PropSpec::styled(BuildingKind::Altbau, 7, 6, 0, RentTier::Greedy, false),
        PropSpec::plain(BuildingKind::Altbau, 7, 4, 1),
        PropSpec::plain(BuildingKind::Altbau, 4, 6, 2),
        PropSpec::plain(BuildingKind::Altbau, 4, 5, 0),
        PropSpec::plain(BuildingKind::Altbau, 3, 6, 1),
        // East of Rathaus plaza
        PropSpec::plain(BuildingKind::MatchaBistro, 10, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 10, 5, 2),
        PropSpec::plain(BuildingKind::Plattenbau, 11, 5, 0),
        PropSpec::plain(BuildingKind::Altbau, 11, 6, 1),
        PropSpec::plain(BuildingKind::Spaeti, 13, 6, 0),
        // Waterfront north promenade (keep (6, 8), (6, 9) & (7, 8..=9) open for close-up lens!)
        PropSpec::plain(BuildingKind::Altbau, 8, 8, 1),
        PropSpec::plain(BuildingKind::MatchaBistro, 9, 8, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 1, 9, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 15, 6, 0),
        PropSpec::styled(BuildingKind::Altbau, 10, 8, 0, RentTier::Greedy, true),
        PropSpec::plain(BuildingKind::Altbau, 3, 8, 2),
        PropSpec::plain(BuildingKind::Altbau, 4, 8, 1),
        // South Ufer-Viertel lively neighborhood
        PropSpec::plain(BuildingKind::Spaeti, 7, 14, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 10, 14, 0),
        PropSpec::plain(BuildingKind::Plattenbau, 13, 14, 0),
        PropSpec::plain(BuildingKind::Altbau, 6, 14, 1),
    ];
    apply_props(&mut grid, &hero_props, 3);

    // Keep immediate close-up sightline tiles & a few calm green courtyard pockets open.
    let skip = [
        TileCoord::new(6, 8),
        TileCoord::new(6, 9),
        TileCoord::new(4, 10),
        TileCoord::new(6, 10),
        TileCoord::new(7, 12),
        TileCoord::new(8, 15),
        TileCoord::new(9, 15),
        TileCoord::new(4, 1),
        TileCoord::new(15, 0),
        TileCoord::new(0, 15),
    ];
    fill_blockrand_rows(&mut grid, 3, &skip, 9);
    tag_preset_v2_flavor(&mut grid);

    let mut state = SimState::from_custom_grid(grid, Archetype::RentShark, 2027, phase, 4, 62_500);
    state.politics.referendum_pct = 24.0;
    state.politics.scandal_pct = 14.0;
    state.recompute_derived();
    state.agents.populate_for_target(
        &state.grid,
        CrowdTarget {
            commuters: 30,
            protesters: 0,
            police_vans: 0,
            trams: 2,
            barges: 1,
            traffic_cars: 12,
            strike_active: false,
        },
    );
    // Highlight bright yellow trams on the hero bridge (z ~ 46 m) and central z=7 boulevard.
    state.agents.set_tram_progress(0, 0.83);
    state.agents.set_tram_progress(1, 0.11);
    state
}

fn build_superblock_luxury() -> SimState {
    let mut grid = base_backbone_grid();
    let props = [
        // Gleaming 2x2 super-block framed right in superblock_merge_golden target (26, 6, 26)
        PropSpec::styled(BuildingKind::Superblock2x2, 6, 5, 0, RentTier::Shark, true),
        // Adjacent 2x1 super-block west of x=5 avenue
        PropSpec::styled(BuildingKind::Superblock2x1, 3, 5, 0, RentTier::Greedy, true),
        // Second 2x1 super-block east of Rathaus
        PropSpec::styled(
            BuildingKind::Superblock2x1,
            10,
            4,
            0,
            RentTier::Greedy,
            true,
        ),
        // Upgrading Altbau with tower crane & scaffold
        PropSpec {
            kind: BuildingKind::Altbau,
            x: 4,
            z: 8,
            variant: 1,
            tier: RentTier::Greedy,
            luxury: false,
            condition: BuildingCondition::Upgrading,
        },
        // Corner Spaeti & Matcha-Bistro
        PropSpec::plain(BuildingKind::Spaeti, 4, 6, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 10, 6, 0),
        PropSpec::plain(BuildingKind::Spaeti, 13, 6, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 9, 8, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 1, 9, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 15, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 3, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 6, 4, 2),
        PropSpec::plain(BuildingKind::Altbau, 7, 4, 0),
        PropSpec::plain(BuildingKind::Altbau, 8, 8, 1),
        PropSpec::plain(BuildingKind::Altbau, 10, 8, 2),
        PropSpec::plain(BuildingKind::Altbau, 11, 6, 2),
    ];
    apply_props(&mut grid, &props, 8);

    let skip = [
        TileCoord::new(6, 8),
        TileCoord::new(6, 9),
        TileCoord::new(7, 12),
        TileCoord::new(4, 10),
        TileCoord::new(6, 10),
    ];
    fill_blockrand_rows(&mut grid, 8, &skip, 5);
    tag_preset_v2_flavor(&mut grid);

    let mut state = SimState::from_custom_grid(
        grid,
        Archetype::HipsterFlipper,
        3030,
        GamePhase::Playing,
        11,
        148_000,
    );
    state.politics.referendum_pct = 41.0;
    state.politics.scandal_pct = 26.0;
    state.recompute_derived();
    state.agents.populate_for_target(
        &state.grid,
        CrowdTarget {
            commuters: 28,
            protesters: 0,
            police_vans: 0,
            trams: 2,
            barges: 1,
            traffic_cars: 12,
            strike_active: false,
        },
    );
    state.agents.set_tram_progress(0, 0.83);
    state.agents.set_tram_progress(1, 0.08);
    state
}

fn build_crisis_protest() -> SimState {
    let mut grid = base_backbone_grid();
    let props = [
        // Squatted Altbau right beside Rathaus plaza
        PropSpec {
            kind: BuildingKind::Altbau,
            x: 7,
            z: 6,
            variant: 0,
            tier: RentTier::Shark,
            luxury: false,
            condition: BuildingCondition::Squatted,
        },
        // Pipe-burst Altbau with steam plume on south side of boulevard
        PropSpec {
            kind: BuildingKind::Altbau,
            x: 6,
            z: 8,
            variant: 2,
            tier: RentTier::Greedy,
            luxury: false,
            condition: BuildingCondition::PipeBurst,
        },
        PropSpec::plain(BuildingKind::Spaeti, 6, 6, 0),
        PropSpec::styled(BuildingKind::Altbau, 6, 5, 1, RentTier::Shark, false),
        PropSpec::styled(BuildingKind::Altbau, 7, 5, 2, RentTier::Greedy, false),
        PropSpec::styled(BuildingKind::Altbau, 4, 6, 0, RentTier::Shark, false),
        PropSpec::plain(BuildingKind::Altbau, 4, 5, 1),
        PropSpec::plain(BuildingKind::Altbau, 10, 6, 2),
        PropSpec::plain(BuildingKind::Polizeiwache, 11, 6, 0),
        PropSpec::plain(BuildingKind::Plattenbau, 10, 5, 0),
        PropSpec::plain(BuildingKind::Altbau, 8, 8, 0),
        PropSpec::plain(BuildingKind::Spaeti, 9, 8, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 1, 9, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 15, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 10, 8, 1),
        PropSpec::plain(BuildingKind::Spaeti, 13, 6, 0),
    ];
    apply_props(&mut grid, &props, 6);

    let skip = [
        TileCoord::new(6, 9),
        TileCoord::new(7, 12),
        TileCoord::new(4, 10),
        TileCoord::new(6, 10),
    ];
    fill_blockrand_rows(&mut grid, 6, &skip, 0);
    tag_preset_v2_flavor(&mut grid);

    let mut state = SimState::from_custom_grid(
        grid,
        Archetype::RentShark,
        4040,
        GamePhase::Playing,
        9,
        28_400,
    );
    state.maintenance_pct = 55;
    state.politics.referendum_pct = 68.0;
    state.politics.scandal_pct = 52.0;
    state.politics.adjust_approval(FactionId::Tenants, -28.0);
    state.active_protest_count = 1;
    state.trigger_disaster(DisasterKind::ExpropriationRally);
    state.active_protest_count = 1;
    state.recompute_derived();
    state.agents.populate_for_target(
        &state.grid,
        CrowdTarget {
            commuters: 16,
            protesters: 16,
            police_vans: 1,
            trams: 2,
            barges: 1,
            traffic_cars: 12,
            strike_active: false,
        },
    );
    state.agents.set_tram_progress(0, 0.84);
    state.agents.set_tram_progress(1, 0.09);
    // Park police van prominently on z=7 boulevard facing the Rathaus protest plaza.
    state
        .agents
        .set_police_van_pose(0, 28.5, 30.2, core::f32::consts::FRAC_PI_2);
    state
}

fn build_endgame_empire() -> SimState {
    let mut grid = base_backbone_grid();
    let props = [
        // Golden Kaltmiete-Spitze mega-tower in central skyline
        PropSpec::styled(BuildingKind::MegaTower, 6, 4, 0, RentTier::Shark, true),
        // Two 2x2 super-blocks flanking east & west
        PropSpec::styled(BuildingKind::Superblock2x2, 3, 5, 0, RentTier::Shark, true),
        PropSpec::styled(BuildingKind::Superblock2x2, 10, 4, 0, RentTier::Shark, true),
        // Super-blocks in south Ufer-Viertel and north boulevard (clear of Spree water!)
        PropSpec::styled(
            BuildingKind::Superblock2x1,
            6,
            14,
            0,
            RentTier::Greedy,
            true,
        ),
        PropSpec::styled(
            BuildingKind::Superblock2x1,
            10,
            14,
            0,
            RentTier::Shark,
            true,
        ),
        PropSpec::styled(
            BuildingKind::Superblock2x1,
            3,
            14,
            0,
            RentTier::Greedy,
            true,
        ),
        PropSpec::styled(BuildingKind::Superblock2x1, 8, 2, 0, RentTier::Shark, true),
        // Cultural & service anchors
        PropSpec::plain(BuildingKind::KlangwerkClub, 10, 8, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 6, 6, 0),
        PropSpec::plain(BuildingKind::Spaeti, 7, 6, 0),
        PropSpec::plain(BuildingKind::Polizeiwache, 11, 6, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 9, 8, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 1, 9, 0),
        PropSpec::plain(BuildingKind::Heizwerk, 15, 6, 0),
        PropSpec::plain(BuildingKind::Altbau, 8, 8, 2),
        PropSpec::styled(BuildingKind::Altbau, 10, 6, 1, RentTier::Shark, true),
        PropSpec::plain(BuildingKind::Spaeti, 13, 6, 0),
        PropSpec::plain(BuildingKind::MatchaBistro, 13, 14, 0),
    ];
    apply_props(&mut grid, &props, 18);

    let skip = [
        TileCoord::new(6, 9),
        TileCoord::new(7, 12),
        TileCoord::new(4, 10),
        TileCoord::new(6, 10),
    ];
    fill_blockrand_rows(&mut grid, 18, &skip, 3);
    tag_preset_v2_flavor(&mut grid);

    let mut state = SimState::from_custom_grid(
        grid,
        Archetype::SubsidyBaron,
        5050,
        GamePhase::Endless,
        28,
        640_000,
    );
    state.politics.referendum_pct = 54.0;
    state.politics.scandal_pct = 48.0;
    state.subsidies_claimed_total = 11;
    state.recompute_derived();
    state.agents.populate_for_target(
        &state.grid,
        CrowdTarget {
            commuters: 36,
            protesters: 0,
            police_vans: 1,
            trams: 2,
            barges: 2,
            traffic_cars: 14,
            strike_active: false,
        },
    );
    state.agents.set_tram_progress(0, 0.83);
    state.agents.set_tram_progress(1, 0.14);
    state
}

fn build_near_victory() -> SimState {
    let mut state = build_superblock_luxury();
    state.phase = GamePhase::Playing;
    state.elapsed_months = 22;
    state.recompute_derived();
    let needed_cash = 640_000_i64
        .saturating_sub(state.economy.asset_value_eur)
        .max(250_000);
    state.cash_eur = needed_cash;
    for bldg in &mut state.grid.buildings {
        if bldg.kind.is_residential() {
            bldg.rent_tier = RentTier::Shark;
            bldg.luxury = true;
            bldg.condition = BuildingCondition::Normal;
        }
    }
    state.politics.referendum_pct = 38.0;
    state.recompute_derived();
    state
}

fn build_near_defeat() -> SimState {
    let mut state = build_crisis_protest();
    state.phase = GamePhase::Playing;
    state.cash_eur = -34_000;
    state.bankrupt_quarters = 1;
    state.politics.referendum_pct = 93.0;
    state.maintenance_pct = 45;
    state.recompute_derived();
    state
}
