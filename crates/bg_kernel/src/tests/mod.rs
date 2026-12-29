//! Comprehensive deterministic unit and balance tests for `bg_kernel`.

mod wave11;
mod wave12;
mod wave13;
mod wave15;
mod wave8;

use core::f32::consts::{FRAC_PI_2, PI};
use std::time::Instant;

use crate::{
    ALL_PRESET_SLUGS, AgentKind, Archetype, AudioCue, BuildingCondition, BuildingId, BuildingKind,
    BuildingOwner, CameraMode, CourtAppealAction, DECREE_COUNT, DILEMMA_COUNT, DILEMMAS,
    Difficulty, DisasterKind, FactionId, GRID_SIZE_U8, GamePhase, HERO_BRIDGE_X, HeatmapMode,
    KiezId, LightingMood, OFFSHORE_TARGET_EUR, OMA_ERNA_RENT_EUR_SQM, ProtestMethod, RentTier,
    SAINT_VICTORY_MONTHS, SUBSIDY_COUNT, SimCommand, SimError, SimState, TICKS_PER_MONTH,
    TRAM_BRIDGE_X, TerrainKind, TileCoord, ToolMode, ViewSnapshotMeta, building_facing_yaw,
    grid::{is_bridge_tile, spree_north_row},
    kiez_for_tile, load_preset, run_balance_tournament,
};

#[test]
fn enum_serde_matches_contract_snake_case() {
    assert_eq!(
        serde_json::to_string(&BuildingKind::Superblock2x1).unwrap(),
        "\"superblock_2x1\""
    );
    assert_eq!(
        serde_json::to_string(&BuildingKind::Superblock2x2).unwrap(),
        "\"superblock_2x2\""
    );
    assert_eq!(
        serde_json::to_string(&BuildingKind::KlangwerkClub).unwrap(),
        "\"klangwerk_club\""
    );
    assert_eq!(
        serde_json::to_string(&DisasterKind::BvxStrike).unwrap(),
        "\"bvx_strike\""
    );
    assert_eq!(
        serde_json::to_string(&CameraMode::StreetDiorama).unwrap(),
        "\"street_diorama\""
    );
    assert_eq!(
        serde_json::to_string(&AudioCue::UiClick).unwrap(),
        "\"ui_click\""
    );
    assert_eq!(
        serde_json::to_string(&ProtestMethod::PoliceGala).unwrap(),
        "\"police_gala\""
    );
    assert_eq!(
        serde_json::to_string(&GamePhase::DefeatExpropriated).unwrap(),
        "\"defeat_expropriated\""
    );
    assert_eq!(
        LightingMood::from_slug("golden"),
        Some(LightingMood::Golden)
    );
    assert_eq!(
        HeatmapMode::from_slug("utility"),
        Some(HeatmapMode::Utility)
    );
}

#[test]
fn command_serde_round_trip() {
    let raw = r#"{"cmd":"start_game","archetype":"rent_shark","seed":2027}"#;
    let parsed: SimCommand = serde_json::from_str(raw).unwrap();
    assert_eq!(
        parsed,
        SimCommand::StartGame {
            archetype: Archetype::RentShark,
            seed: 2027,
            sandbox: false,
            scenario: crate::ScenarioId::KreuzKiez,
            mutator: crate::RunMutator::None,
        }
    );
    let raw_merge = r#"{"cmd":"merge_preview_or_exec","x":6,"z":5,"w":2,"h":2}"#;
    let parsed_merge: SimCommand = serde_json::from_str(raw_merge).unwrap();
    assert_eq!(
        parsed_merge,
        SimCommand::MergePreviewOrExec {
            x: 6,
            z: 5,
            w: 2,
            h: 2
        }
    );
}

#[test]
fn deterministic_simulation_and_save_round_trip() {
    let mut a = SimState::new_game(Archetype::RentShark, 42_424);
    let mut b = SimState::new_game(Archetype::RentShark, 42_424);

    for _ in 0..(TICKS_PER_MONTH * 6) {
        a.step_tick();
        b.step_tick();
    }
    assert_eq!(a.checksum_hex(), b.checksum_hex());
    assert_eq!(a.cash_eur, b.cash_eur);
    assert_eq!(a.elapsed_months, 6);

    // Save/load round-trip preserves checksum and future trajectory.
    let json = a.export_save_json().unwrap();
    let mut restored = SimState::import_save_json(&json).unwrap();
    assert_eq!(a.checksum_hex(), restored.checksum_hex());

    for _ in 0..(TICKS_PER_MONTH * 2) {
        a.step_tick();
        restored.step_tick();
    }
    assert_eq!(a.checksum_hex(), restored.checksum_hex());
}

#[test]
fn save_validation_rejects_bad_schema_and_guards_death_loop() {
    assert!(matches!(
        SimState::import_save_json("not json"),
        Err(SimError::InvalidSave(_))
    ));
    let mut state = SimState::new_game(Archetype::RentShark, 7);
    state.politics.referendum_pct = 99.8;
    state.bankrupt_quarters = 2;
    state.cash_eur = -40_000;
    let json = state.export_save_json().unwrap();
    let bad_schema = json.replacen("\"schema_version\":1", "\"schema_version\":99", 1);
    assert!(matches!(
        SimState::import_save_json(&bad_schema),
        Err(SimError::InvalidSave("unsupported_schema_version"))
    ));

    let restored = SimState::import_save_json(&json).unwrap();
    assert!(restored.politics.referendum_pct < 95.0);
    assert_eq!(restored.bankrupt_quarters, 1);
    assert!(restored.cash_eur > -30_000);
}

#[test]
fn spree_river_and_connectivity_and_utility() {
    let state = SimState::new_game(Archetype::RentShark, 1);
    assert_eq!(spree_north_row(0), 11);
    assert_eq!(spree_north_row(15), 9);
    assert_eq!(state.grid.tile(5, 11).unwrap().terrain, TerrainKind::Bridge);
    assert_eq!(state.grid.tile(12, 9).unwrap().terrain, TerrainKind::Bridge);
    assert_eq!(state.grid.tile(2, 11).unwrap().terrain, TerrainKind::Water);
    assert_eq!(
        state.grid.tile(8, 4).unwrap().terrain,
        TerrainKind::Landmark
    );
    // Starter Altbau at (6, 6) touches road (5, 6) and (6, 7), powered by Stage 1..=3 city grid.
    let mut state = state;
    let altbau = state.grid.building_at(6, 6).unwrap();
    assert!(altbau.connected);
    assert!(altbau.powered);
    // At Stage 4+, the city grid steps back: without a Heizwerk, (0, 0) is unpowered & unconnected.
    state.unlock_stage = 4;
    state.recompute_derived();
    assert!(!state.grid.tile(0, 0).unwrap().powered);
    assert!(!state.grid.tile(0, 0).unwrap().connected);
}

#[test]
fn merge_2x1_and_2x2_absorbing_inner_road() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 99);
    state.cash_eur = 100_000;

    // 2x1 merge at (6, 5) + (7, 5) (both sandbox player Altbauten).
    let plan_2x1 = state
        .grid
        .find_merge_plan(TileCoord::new(6, 5), 2, 1, 0)
        .unwrap();
    assert_eq!(plan_2x1.target_kind, BuildingKind::Superblock2x1);
    assert_eq!(plan_2x1.absorbed_ids.len(), 2);
    state
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 5,
            w: 2,
            h: 1,
        })
        .unwrap();
    assert_eq!(
        state.grid.building_at(6, 5).unwrap().kind,
        BuildingKind::Superblock2x1
    );
    assert_eq!(
        state.grid.building_at(7, 5).unwrap().kind,
        BuildingKind::Superblock2x1
    );

    // Clear neutral neighbor at (4, 5) so we can build 3 Neubauten + 1 inner Road at (3, 4..=5).
    if let Some(id) = state.grid.building_at(4, 5).map(|b| b.id) {
        let _removed = state.grid.remove_building(id).unwrap();
    }
    for (x, z) in [(3, 4), (4, 4), (3, 5)] {
        state
            .apply_command(SimCommand::SetTool {
                tool: ToolMode::BuildNeubau,
            })
            .unwrap();
        state
            .apply_command(SimCommand::TileAction { x, z })
            .unwrap();
        assert_eq!(
            state.active_tool,
            ToolMode::Inspect,
            "building placement must immediately return cursor to Inspect"
        );
    }
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildRoad,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 4, z: 5 })
        .unwrap();
    assert_eq!(
        state.active_tool,
        ToolMode::BuildRoad,
        "BuildRoad stays active for street drag-painting"
    );

    let plan_2x2 = state
        .grid
        .find_merge_plan(TileCoord::new(3, 4), 2, 2, 0)
        .unwrap();
    assert_eq!(plan_2x2.target_kind, BuildingKind::Superblock2x2);
    assert_eq!(plan_2x2.absorbed_ids.len(), 4);

    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::MergeBlock,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 3, z: 4 })
        .unwrap();
    assert_eq!(
        state.grid.building_at(3, 4).unwrap().kind,
        BuildingKind::Superblock2x2
    );
    assert_eq!(
        state.grid.building_at(4, 5).unwrap().kind,
        BuildingKind::Superblock2x2
    );
    assert!(state.grid.is_consistent());
}

#[test]
fn courtroom_resolution_works_deterministically() {
    let mut state = SimState::new_sandbox(Archetype::SubsidyBaron, 123);
    state.cash_eur = 80_000;
    let id = state.grid.building_at(6, 5).unwrap().id;
    state.grid.building_mut(id).unwrap().condition = BuildingCondition::Squatted;
    state.recompute_derived();
    assert_eq!(state.grid.building(id).unwrap().monthly_rent_eur, 0);

    state
        .apply_command(SimCommand::OpenCourtCase { building_id: id.0 })
        .unwrap();
    assert_eq!(state.active_court.as_ref().unwrap().claims.len(), 3);

    // Retry with strongest claim across deterministic steps until cleared (or 1st try high win%).
    state
        .apply_command(SimCommand::ResolveCourtChoice { choice_index: 2 })
        .unwrap();
    if state.active_court.as_ref().is_some_and(|c| c.round == 2) {
        state
            .apply_command(SimCommand::CourtAppealOrSettle {
                action: CourtAppealAction::Settle,
            })
            .unwrap();
    }
    assert!(state.active_court.is_none());
    let mut cleared = state.grid.building(id).unwrap().condition == BuildingCondition::Normal;
    for _ in 0..5 {
        if cleared {
            break;
        }
        state
            .apply_command(SimCommand::OpenCourtCase { building_id: id.0 })
            .unwrap();
        state
            .apply_command(SimCommand::ResolveCourtChoice { choice_index: 2 })
            .unwrap();
        if state.active_court.as_ref().is_some_and(|c| c.round == 2) {
            state
                .apply_command(SimCommand::CourtAppealOrSettle {
                    action: CourtAppealAction::Settle,
                })
                .unwrap();
        }
        cleared = state.grid.building(id).unwrap().condition == BuildingCondition::Normal;
    }
    assert!(cleared);
    assert!(state.grid.building(id).unwrap().monthly_rent_eur > 0);
}

#[test]
fn all_seven_disasters_trigger_and_resolve() {
    for kind in DisasterKind::ALL {
        let mut state = SimState::new_sandbox(Archetype::RentShark, 555);
        state.cash_eur = 100_000;
        state.trigger_disaster(kind);
        assert_eq!(state.active_disaster.as_ref().unwrap().kind, kind);

        if kind == DisasterKind::BvxStrike {
            state.recompute_derived();
            let strike_income = state.economy.monthly_income_eur;
            // Verify tram halts during strike.
            state.step_tick();
            let tram_before = state
                .agent_samples()
                .iter()
                .find(|s| s.kind == AgentKind::Tram)
                .copied()
                .unwrap();
            for _ in 0..30 {
                state.step_tick();
            }
            let tram_after = state
                .agent_samples()
                .iter()
                .find(|s| s.id == tram_before.id)
                .copied()
                .unwrap();
            assert!((tram_before.x - tram_after.x).abs() < 1.0e-4);
            assert!((tram_before.z - tram_after.z).abs() < 1.0e-4);
            assert!(strike_income > 0);
        }

        if kind == DisasterKind::RentFreeze {
            let id = state.grid.building_at(6, 5).unwrap().id;
            state
                .apply_command(SimCommand::SetRentTier {
                    id: id.0,
                    tier: RentTier::Shark,
                })
                .unwrap();
            let frozen_rate = state.grid.building(id).unwrap().effective_rent_eur_sqm;
            state
                .apply_command(SimCommand::ToggleFurnishedLoophole { id: id.0 })
                .unwrap();
            let bypassed_rate = state.grid.building(id).unwrap().effective_rent_eur_sqm;
            assert!(bypassed_rate > frozen_rate * 2.0);
        }

        let choice = u8::from(kind == DisasterKind::StreetFestival);
        state
            .apply_command(SimCommand::ResolveDisaster {
                choice_index: choice,
            })
            .unwrap();
        assert!(state.active_disaster.is_none());
    }
}

#[test]
fn victory_bankruptcy_and_expropriation_end_states() {
    // 1. Victory via net worth + rent threshold.
    let mut win_state = load_preset("near_victory").unwrap();
    win_state.cash_eur = 900_000;
    win_state.step_fast_month();
    assert_eq!(win_state.phase, GamePhase::Victory);
    assert!(win_state.newspaper.is_some());
    win_state
        .apply_command(SimCommand::ContinueEndless)
        .unwrap();
    assert_eq!(win_state.phase, GamePhase::Endless);

    // 2. Defeat via expropriation (referendum hits 100%).
    let mut exprop = SimState::new_game(Archetype::RentShark, 11);
    exprop.unlock_stage = 6;
    exprop.politics.referendum_pct = 99.5;
    exprop.active_protest_count = 3;
    exprop.politics.adjust_approval(FactionId::Tenants, -40.0);
    exprop.elapsed_months = 5;
    exprop.step_fast_month();
    assert_eq!(exprop.phase, GamePhase::DefeatExpropriated);

    // 3. Defeat via bankruptcy (2 consecutive quarters < -30k).
    let mut bank = SimState::new_game(Archetype::HonestCoop, 22);
    bank.cash_eur = -150_000;
    for _ in 0..6 {
        if bank.phase != GamePhase::Playing {
            break;
        }
        bank.step_fast_month();
    }
    assert_eq!(bank.phase, GamePhase::DefeatBankrupt);
}

#[test]
fn all_seven_presets_load_step_and_round_trip() {
    for slug in ALL_PRESET_SLUGS {
        let mut state = load_preset(slug).unwrap();
        assert!(state.is_finite_and_valid(), "preset {slug} invalid");
        assert!(
            !state.agent_samples().is_empty(),
            "preset {slug} has no agents"
        );

        let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
        let snap_json = serde_json::to_string(&snap).unwrap();
        assert_ne!(snap_json, "");

        for _ in 0..60 {
            state.step_tick();
        }
        assert!(
            state.is_finite_and_valid(),
            "preset {slug} invalid after step"
        );

        let save = state.export_save_json().unwrap();
        let restored = SimState::import_save_json(&save).unwrap();
        assert_eq!(
            state.checksum_hex(),
            restored.checksum_hex(),
            "preset {slug} checksum mismatch after save/load"
        );
    }

    let crisis = load_preset("crisis_protest").unwrap();
    assert!(crisis.grid.count_condition(BuildingCondition::Squatted) >= 1);
    assert!(crisis.grid.count_condition(BuildingCondition::PipeBurst) >= 1);
    let protester_count = crisis
        .agent_samples()
        .iter()
        .filter(|s| s.kind == AgentKind::Protester)
        .count();
    assert!(protester_count >= 12);

    let endgame = load_preset("endgame_empire").unwrap();
    assert_eq!(endgame.grid.count_kind(BuildingKind::MegaTower), 1);
    assert!(endgame.grid.count_superblocks() >= 2);
}

#[test]
fn no_punitive_disaster_in_first_two_months_and_honest_coop_cap() {
    for seed in 0..25_u64 {
        let mut s = SimState::new_game(Archetype::RentShark, seed);
        s.maintenance_pct = 40;
        s.step_fast_month(); // ends month 1 -> month_number becomes 2
        assert!(s.active_disaster.is_none());
    }

    let mut coop = SimState::new_game(Archetype::HonestCoop, 77);
    let id = coop.grid.building_at(6, 6).unwrap().id;
    let err = coop.apply_command(SimCommand::SetRentTier {
        id: id.0,
        tier: RentTier::Greedy,
    });
    assert!(matches!(
        err,
        Err(SimError::InvalidCommand("coop_rent_cap"))
    ));
    assert!(
        coop.apply_command(SimCommand::SelectBuilding {
            id: BuildingId(9999).0
        })
        .is_err()
    );
}

#[test]
fn wave2_bridge_flanks_clear_and_no_sideways_bridge_touch() {
    assert_eq!(spree_north_row(4), 11);
    assert_eq!(spree_north_row(5), 11);
    assert_eq!(spree_north_row(6), 11);
    assert_eq!(spree_north_row(7), 10);
    assert_eq!(spree_north_row(9), 10);
    assert_eq!(spree_north_row(10), 9);

    for slug in ALL_PRESET_SLUGS {
        let state = load_preset(slug).unwrap();
        // Open water on both flanks of HERO_BRIDGE_X and TRAM_BRIDGE_X.
        for z in [11_u8, 12_u8] {
            assert_eq!(
                state.grid.tile(4, z).unwrap().terrain,
                TerrainKind::Water,
                "{slug}"
            );
            assert_eq!(
                state.grid.tile(HERO_BRIDGE_X, z).unwrap().terrain,
                TerrainKind::Bridge,
                "{slug}"
            );
            assert_eq!(
                state.grid.tile(6, z).unwrap().terrain,
                TerrainKind::Water,
                "{slug}"
            );
        }
        // Bridgehead promenade flanks hold zero non-road buildings.
        for coord in [
            TileCoord::new(4, 10),
            TileCoord::new(6, 10),
            TileCoord::new(4, 13),
            TileCoord::new(6, 13),
            TileCoord::new(11, 8),
            TileCoord::new(13, 8),
            TileCoord::new(11, 11),
            TileCoord::new(13, 11),
        ] {
            if let Some(bldg) = state.grid.building_at(coord.x, coord.z) {
                assert_eq!(
                    bldg.kind,
                    BuildingKind::Road,
                    "preset {slug} placed {:?} on bridgehead flank ({}, {})",
                    bldg.kind,
                    coord.x,
                    coord.z
                );
            }
        }
        // Zero buildings overlap or touch HERO_BRIDGE_X / TRAM_BRIDGE_X bridge tiles sideways.
        for bldg in &state.grid.buildings {
            if bldg.kind == BuildingKind::Road {
                continue;
            }
            for dz in 0..bldg.h {
                for dx in 0..bldg.w {
                    let tx = bldg.x + dx;
                    let tz = bldg.z + dz;
                    assert!(!is_bridge_tile(tx, tz), "{slug} overlaps bridge");
                    if tx > 0 {
                        assert!(
                            !is_bridge_tile(tx - 1, tz),
                            "{slug} {:?} at ({tx},{tz}) touches bridge east side",
                            bldg.kind
                        );
                    }
                    if tx + 1 < GRID_SIZE_U8 {
                        assert!(
                            !is_bridge_tile(tx + 1, tz),
                            "{slug} {:?} at ({tx},{tz}) touches bridge west side",
                            bldg.kind
                        );
                    }
                }
            }
        }
        // Heizwerk relocated off the Rathaus civic plaza (9, 8) onto connected industrial edges.
        assert_ne!(
            state.grid.building_at(9, 8).map(|b| b.kind),
            Some(BuildingKind::Heizwerk),
            "{slug} still has Heizwerk on (9, 8) beside Rathaus fountain"
        );
        for bldg in &state.grid.buildings {
            if bldg.kind == BuildingKind::Heizwerk {
                assert!(
                    bldg.connected,
                    "{slug} Heizwerk at ({},{}) not road-connected",
                    bldg.x, bldg.z
                );
                assert!(
                    bldg.x <= 3 || bldg.x >= 13 || bldg.z >= 14,
                    "{slug} Heizwerk at ({},{}) too close to central civic plaza",
                    bldg.x,
                    bldg.z
                );
            }
        }
        // Riverside promenade tiles (7, 8) and (7, 9) are Park with no buildings.
        assert_eq!(state.grid.tile(7, 8).unwrap().terrain, TerrainKind::Park);
        assert_eq!(state.grid.tile(7, 9).unwrap().terrain, TerrainKind::Park);
        assert!(state.grid.building_at(7, 8).is_none());
        assert!(state.grid.building_at(7, 9).is_none());
    }
}

#[test]
fn wave2_roads_edge_to_edge_facing_yaw_and_visible_trams() {
    let starter = SimState::new_game(Archetype::RentShark, 42);
    let non_road = starter
        .grid
        .buildings
        .iter()
        .filter(|b| b.kind != BuildingKind::Road)
        .count();
    assert!(
        (20..=34).contains(&non_road),
        "unexpected starter count: {non_road}"
    );
    let mut starter_snap_state = starter.clone();
    let starter_snap = starter_snap_state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(starter_snap.player_building_count, 1);
    assert_eq!(
        starter_snap.building_count, 1,
        "building_count must track strictly non-road player buildings"
    );
    let traffic_count = starter
        .agent_samples()
        .iter()
        .filter(|s| s.kind == AgentKind::TrafficCar)
        .count();
    assert!(
        (10..=14).contains(&traffic_count),
        "expected 10..=14 moving traffic cars, got {traffic_count}"
    );

    // Edge-to-edge horizontal avenues z = 3, 7, 13.
    for z in [3_u8, 7_u8, 13_u8] {
        for x in 0..GRID_SIZE_U8 {
            assert_eq!(
                starter.grid.building_at(x, z).map(|b| b.kind),
                Some(BuildingKind::Road),
                "missing road at ({x}, {z})"
            );
        }
    }
    // Edge-to-edge bridge avenues x = 5, 12 across the core 16-row district (south rows 16..19 are Tempelhofer Feld reserve).
    for x in [HERO_BRIDGE_X, TRAM_BRIDGE_X] {
        for z in 0..16_u8 {
            let is_br = starter.grid.tile(x, z).unwrap().terrain == TerrainKind::Bridge;
            let is_rd = starter.grid.building_at(x, z).map(|b| b.kind) == Some(BuildingKind::Road);
            assert!(is_br || is_rd, "gap on bridge avenue at ({x}, {z})");
        }
    }

    // building_facing_yaw checks (all in {0, PI/2, PI, 3*PI/2}).
    // (6, 6) borders z=7 south road -> faces south (PI).
    assert!((building_facing_yaw(&starter.grid, 6, 6, 1, 1) - PI).abs() < 1.0e-5);
    // (6, 5) borders x=5 west road -> faces west (FRAC_PI_2).
    assert!((building_facing_yaw(&starter.grid, 6, 5, 1, 1) - FRAC_PI_2).abs() < 1.0e-5);
    // (4, 5) borders x=5 east road -> faces east (3*FRAC_PI_2).
    assert!((building_facing_yaw(&starter.grid, 4, 5, 1, 1) - 3.0 * FRAC_PI_2).abs() < 1.0e-5);
    // (7, 4) borders z=3 north road -> faces north (0.0).
    assert!(building_facing_yaw(&starter.grid, 7, 4, 1, 1).abs() < 1.0e-5);
    // Rathaus (8, 4, 2, 2) always faces south plaza (PI).
    assert!((building_facing_yaw(&starter.grid, 8, 4, 2, 2) - PI).abs() < 1.0e-5);

    // Visible tram near hero bridge (x ~ 22, z in 44..50) in hero_kreuzkiez and crisis_protest.
    for slug in ["hero_kreuzkiez", "crisis_protest"] {
        let state = load_preset(slug).unwrap();
        let bridge_tram = state.agent_samples().iter().any(|s| {
            s.kind == AgentKind::Tram && (s.x - 22.0).abs() < 1.5 && (43.0..=51.0).contains(&s.z)
        });
        assert!(
            bridge_tram,
            "{slug} missing prominent tram near HERO_BRIDGE_X"
        );
        let dense_non_road = state
            .grid
            .buildings
            .iter()
            .filter(|b| b.kind != BuildingKind::Road)
            .count();
        assert!(
            dense_non_road >= 55,
            "{slug} not dense enough: {dense_non_road}"
        );
    }

    // Starter map relies on city grid power for Stage 1..=3 (0 starter Heizwerks);
    // presets keep their connected industrial-edge Heizwerks.
    assert_ne!(
        starter.grid.building_at(9, 8).map(|b| b.kind),
        Some(BuildingKind::Heizwerk)
    );
    let hero = load_preset("hero_kreuzkiez").unwrap();
    let hero_hw: Vec<_> = hero
        .grid
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Heizwerk)
        .collect();
    assert_eq!(hero_hw.len(), 2);
    for hw in hero_hw {
        assert!(hw.connected);
    }

    // Crisis protest police van parked visibly on z=7 boulevard facing the Rathaus plaza.
    let crisis = load_preset("crisis_protest").unwrap();
    let van_visible = crisis.agent_samples().iter().any(|s| {
        s.kind == AgentKind::PoliceVan
            && (26.0..=34.0).contains(&s.x)
            && (29.0..=31.0).contains(&s.z)
    });
    assert!(
        van_visible,
        "crisis_protest missing prominent police_van on z=7 boulevard"
    );
}

#[test]
fn wave5_v2_dilemmas_and_kieze() {
    assert_eq!(SUBSIDY_COUNT, 8);
    assert_eq!(DECREE_COUNT, 10);
    assert_eq!(DILEMMA_COUNT, 30);
    let expected = [
        "roof_rave",
        "tech_unicorn",
        "mold_docu",
        "oma_erna_lease",
        "offshore_audit",
        "attic_bats",
        "fax_toner",
        "podcast_villain",
        "spaeti_sunday",
        "euro_cup_airbnb",
        "sovereign_fund",
        "influencer_noise",
        "elevator_trap",
        "broken_boiler",
        "art_squat_grant",
        "bike_lane_war",
        "club_heritage",
        "senate_gala",
        "berlin_marathon",
        "ghost_tenant",
        "balcony_collapse",
        "rival_merger",
        "startup_cowork",
        "referendum_tv_debate",
    ];
    for slug in expected {
        assert!(DILEMMAS.iter().any(|d| d.id == slug), "missing {slug}");
    }
    assert_eq!(kiez_for_tile(8, 4), KiezId::KreuzKern);
    assert_eq!(kiez_for_tile(1, 2), KiezId::UferWest);
    assert_eq!(kiez_for_tile(12, 2), KiezId::OstPlatte);
    assert_eq!(kiez_for_tile(1, 14), KiezId::IndustrieSpitze);
    assert_eq!(kiez_for_tile(7, 14), KiezId::SpreeSued);
    assert_eq!(kiez_for_tile(13, 14), KiezId::SuedKiez);

    let mut dsim = SimState::new_game(Archetype::SubsidyBaron, 314);
    dsim.unlock_stage = 4;
    dsim.cash_eur = 120_000;
    let mut saw_dilemma = false;
    for _ in 0..10 {
        dsim.step_fast_month();
        if dsim.active_dilemma.is_some() {
            saw_dilemma = true;
            dsim.apply_command(SimCommand::ResolveDilemma { choice_index: 0 })
                .unwrap();
            assert_eq!(dsim.dilemmas_resolved, 1);
            break;
        }
    }
    assert!(saw_dilemma, "expected dilemma within first 8 months");
    assert_ne!(dsim.history.len(), 0);
}

#[test]
fn wave5_v2_rival_shenanigans_undo_and_endings() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.cash_eur = 400_000;
    state.elapsed_months = 12;
    state.tutorial_step = 0;
    assert_eq!(state.rival_buildings, 2);
    assert_eq!(state.act(), 2);

    let hero = load_preset("hero_kreuzkiez").unwrap();
    assert!(hero.has_oma_erna());
    let erna = hero.grid.buildings.iter().find(|b| b.has_oma_erna).unwrap();
    assert!((erna.effective_rent_eur_sqm - OMA_ERNA_RENT_EUR_SQM).abs() < 1.0e-3);

    let bid = state.grid.building_at(6, 5).unwrap().id.0;
    assert!(
        state
            .apply_command(SimCommand::SetRentTier {
                id: bid,
                tier: RentTier::Ultra,
            })
            .is_err()
    );
    state
        .apply_command(SimCommand::ToggleDecree {
            decree_id: String::from("indexmiete_auto"),
        })
        .unwrap();
    state
        .apply_command(SimCommand::SetRentTier {
            id: bid,
            tier: RentTier::Ultra,
        })
        .unwrap();
    assert_eq!(state.tutorial_step, 1);

    let rent_before = state
        .grid
        .building(BuildingId(bid))
        .unwrap()
        .monthly_rent_eur;
    let upkeep_before = state
        .grid
        .building(BuildingId(bid))
        .unwrap()
        .monthly_upkeep_eur;
    state
        .apply_command(SimCommand::ToggleVacationRental { id: bid })
        .unwrap();
    state
        .apply_command(SimCommand::ToggleThrottleHeat { id: bid })
        .unwrap();
    let b_after = state.grid.building(BuildingId(bid)).unwrap();
    assert!(b_after.monthly_rent_eur > rent_before);
    assert!(b_after.monthly_upkeep_eur < upkeep_before);
    assert!((12..=480).contains(&b_after.applicants));

    let rival_id = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == BuildingOwner::Rival)
        .unwrap()
        .id
        .0;
    state
        .apply_command(SimCommand::SabotageRival { id: rival_id })
        .unwrap();
    assert_eq!(
        state.grid.building(BuildingId(rival_id)).unwrap().condition,
        BuildingCondition::LizardFrozen
    );
    state
        .apply_command(SimCommand::BuyoutRival { id: rival_id })
        .unwrap();
    assert_eq!(
        state.grid.building(BuildingId(rival_id)).unwrap().owner,
        BuildingOwner::Player
    );
    assert_eq!(state.rivals_bought, 1);
}

#[test]
fn wave5_v2_paint_undo_snapshot_and_new_endings() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.cash_eur = 400_000;
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    let cash_pre = state.cash_eur;
    state
        .apply_command(SimCommand::PaintTile { x: 3, z: 4 })
        .unwrap();
    let cash_post = state.cash_eur;
    assert!(cash_post < cash_pre);
    state
        .apply_command(SimCommand::PaintTile { x: 3, z: 4 })
        .unwrap();
    assert_eq!(state.cash_eur, cash_post);
    assert!(state.can_undo());
    state.apply_command(SimCommand::UndoLastBuild).unwrap();
    assert_eq!(state.cash_eur, cash_pre);
    assert!(state.grid.building_at(3, 4).is_none());

    state
        .apply_command(SimCommand::SetInfraBudgets {
            heating: 100,
            transit: 70,
            waste: 70,
        })
        .unwrap();
    assert_eq!(state.maintenance_pct, 80);
    state
        .apply_command(SimCommand::SetDifficulty {
            difficulty: Difficulty::BerlinHell,
        })
        .unwrap();
    state.apply_command(SimCommand::DismissTutorial).unwrap();
    assert_eq!(state.tutorial_step, 3);

    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap.minimap_codes.len(), crate::TILE_COUNT);
    assert_eq!(snap.minimap_heat.len(), crate::TILE_COUNT);
    assert_eq!(snap.kieze.len(), 6);
    assert_eq!(snap.subsidies.len(), 8);
    assert_eq!(snap.decrees.len(), 10);
    assert_eq!(snap.difficulty, "berlin_hell");
    assert_eq!(
        serde_json::to_string(&AudioCue::MusicTense).unwrap(),
        "\"music_tense\""
    );
    assert!(snap.score_points > 0);
    assert!(["S", "A", "B", "C", "D"].contains(&snap.grade.as_str()));

    state
        .apply_command(SimCommand::SkimToOffshore { amount_eur: 25_000 })
        .unwrap();
    assert_eq!(state.offshore_cooldown_months, 4);
    assert!(
        state
            .apply_command(SimCommand::SkimToOffshore { amount_eur: 25_000 })
            .is_err()
    );
    state.offshore_eur = OFFSHORE_TARGET_EUR;
    state.apply_command(SimCommand::FleeToOffshore).unwrap();
    assert_eq!(state.phase, GamePhase::VictoryOffshore);

    let mut auto = SimState::new_game(Archetype::RentShark, 88);
    auto.unlock_stage = 6;
    auto.offshore_eur = OFFSHORE_TARGET_EUR;
    auto.politics.referendum_pct = 99.5;
    auto.active_protest_count = 3;
    auto.elapsed_months = 5;
    auto.step_fast_month();
    assert_eq!(auto.phase, GamePhase::VictoryOffshore);

    let mut saint = SimState::new_game(Archetype::HonestCoop, 99);
    saint.unlock_stage = 5;
    saint.elapsed_months = SAINT_VICTORY_MONTHS;
    saint.cash_eur = 15_000;
    saint.politics.adjust_approval(FactionId::Tenants, 50.0);
    saint.step_fast_month();
    assert_eq!(saint.phase, GamePhase::VictorySaint);
}

#[test]
fn balance_tournament_200_games_and_cpu_timing() {
    // 60 games * 5 bots = 300 total games.
    let report = run_balance_tournament(60);
    println!("{}", report.format_summary());

    let shark = report
        .bots
        .iter()
        .find(|b| b.bot == "AggressiveShark")
        .unwrap();
    let subsidy = report
        .bots
        .iter()
        .find(|b| b.bot == "SubsidyPlayer")
        .unwrap();
    let gentrifier = report.bots.iter().find(|b| b.bot == "Gentrifier").unwrap();
    let cautious = report
        .bots
        .iter()
        .find(|b| b.bot == "CautiousNewcomer")
        .unwrap();

    assert!(
        (55.0..=88.0).contains(&shark.win_rate_pct),
        "shark out of 55..=88% band: {}",
        shark.win_rate_pct
    );
    assert!(
        (55.0..=88.0).contains(&subsidy.win_rate_pct),
        "subsidy out of 55..=88% band: {}",
        subsidy.win_rate_pct
    );
    assert!(
        (55.0..=88.0).contains(&gentrifier.win_rate_pct),
        "gentrifier out of 55..=88% band: {}",
        gentrifier.win_rate_pct
    );
    assert!(
        (55.0..=85.0).contains(&cautious.win_rate_pct),
        "cautious newcomer out of 55..=85% band: {}",
        cautious.win_rate_pct
    );
    assert!(
        report.honest_coop.win_rate_pct <= 10.0,
        "honest coop should stay 0..=10% hard mode, got {}",
        report.honest_coop.win_rate_pct
    );

    // 1000-tick CPU timing check on endgame_empire.
    let mut endgame = load_preset("endgame_empire").unwrap();
    let start = Instant::now();
    for _ in 0..1_000 {
        endgame.step_tick();
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
    println!(
        "1000 ticks on endgame_empire: {elapsed_ms:.2} ms (checksum={})",
        endgame.checksum_hex()
    );
    assert!(
        elapsed_ms < 2_000.0,
        "1000 ticks unexpectedly slow: {elapsed_ms:.2} ms"
    );
}
