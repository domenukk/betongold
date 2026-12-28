//! Wave 11 (`CONTRACTS_V5.md`) deep strategy, zero-dead-wait start, occupancy, tenant groups,
//! courtyard specs, macro market cycle, bank credit line, scenarios, and referendum countdown tests.

use crate::{
    AUCTION_MIN_INCREMENT_EUR, AgentKind, AgentPool, Archetype, AudioCue, BuildingKind,
    BuildingOwner, COURTYARD_SPEC_SWITCH_COST_EUR, CourtyardSpec, CrowdTarget, DisasterKind,
    FactionId, GamePhase, HEIZWERK_CAPACITY_UNITS, MarketPhase, OFFSHORE_TARGET_EUR,
    REFERENDUM_COOLDOWN_MONTHS, REFERENDUM_COUNTDOWN_MONTHS, REFERENDUM_RALLY_BONUS_EUR, RentTier,
    ScenarioId, SimCommand, SimError, SimState, TILE_SIZE_M, TenantGroup, TerrainKind, TileCoord,
    ToolMode, VACANCY_FINE_EUR, ViewSnapshotMeta, building_spec, compute_synergy_links,
    grid::{CityGrid, spree_north_row},
    neutral_buy_price_eur, renovate_cost_eur, scenario_config, tile_index,
};

#[test]
fn wave11_zero_dead_wait_start_to_first_merge() {
    assert_eq!(Archetype::RentShark.starting_cash_eur(), 48_000);
    assert_eq!(Archetype::HipsterFlipper.starting_cash_eur(), 48_000);
    assert_eq!(Archetype::SubsidyBaron.starting_cash_eur(), 54_000);
    assert_eq!(Archetype::HonestCoop.starting_cash_eur(), 40_000);
    assert_eq!(building_spec(BuildingKind::Altbau).cost_eur, 13_000);
    assert_eq!(neutral_buy_price_eur(BuildingKind::Altbau, false), 15_000);
    assert_eq!(building_spec(BuildingKind::CityPark).cost_eur, 3_000);
    assert_eq!(building_spec(BuildingKind::UbahnStation).cost_eur, 18_000);

    let mut state = SimState::new_game(Archetype::RentShark, 2027);
    let starter = state.grid.building_at(6, 6).unwrap().clone();
    assert_eq!(renovate_cost_eur(&starter, Archetype::SubsidyBaron), 8_000);
    assert!(
        (850..=960).contains(&state.economy.monthly_net_eur),
        "expected starter Fair net ~+900/mo, got {}",
        state.economy.monthly_net_eur
    );
    assert!(state.power_capacity >= state.power_used);

    // Stage 1 -> 2 by raising rent to Greedy (~+1,480/mo net for RentShark).
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.id.0,
            tier: RentTier::Greedy,
        })
        .unwrap();
    assert_eq!(state.unlock_stage, 2);
    assert!(
        (1_400..=1_560).contains(&state.economy.monthly_net_eur),
        "expected starter Greedy net ~+1,480/mo, got {}",
        state.economy.monthly_net_eur
    );

    // Altbau cannot be built (buy-only heritage stock); BuildAltbau is rejected & absent from tools.
    for stage in 1..=6_u8 {
        let tools = crate::unlocked_tools_for_stage(stage);
        assert!(!tools.contains(&ToolMode::BuildAltbau));
        if stage >= 2 {
            assert!(tools.contains(&ToolMode::BuildNeubau));
        }
    }
    assert!(matches!(
        state.apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildAltbau,
        }),
        Err(SimError::InvalidCommand("altbau_cannot_be_built"))
    ));

    // Buy (7, 6) Neutral Altbau for €15,000 + build (6, 5) Neubau for €13,000 -> leaves €20,000!
    let n76 = state.grid.building_at(7, 6).unwrap().id.0;
    state
        .apply_command(SimCommand::BuyNeutral { id: n76 })
        .unwrap();
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 5 })
        .unwrap();
    assert_eq!(state.cash_eur, 20_000);
    assert_eq!(state.unlock_stage, 3);
    assert_eq!(
        state.grid.building_at(6, 5).unwrap().kind,
        BuildingKind::Neubau
    );

    // Immediately merge (6, 6) + (7, 6) for €12,000 with ZERO dead wait, and auto-exit MergeBlock!
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::MergeBlock,
        })
        .unwrap();
    let plan = state
        .grid
        .find_merge_plan(TileCoord::new(6, 6), 2, 1, 0)
        .unwrap();
    assert_eq!(plan.cost_eur, 12_000);
    state
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 6,
            w: 2,
            h: 1,
        })
        .unwrap();
    assert_eq!(state.active_tool, ToolMode::Inspect);
    assert_eq!(state.cash_eur, 16_000);
    assert_eq!(state.unlock_stage, 4);
    assert_eq!(state.grid.count_player_superblocks(), 1);
    assert_eq!(state.elapsed_months, 0);

    // Verify 2x2 merge of 4 Altbauten costs €24,000.
    let mut sb22 = SimState::new_sandbox(Archetype::RentShark, 11);
    for (x, z) in [(3_u8, 4_u8), (4, 4), (3, 5), (4, 5)] {
        if let Some(id) = sb22.grid.building_at(x, z).map(|b| b.id) {
            let _rm = sb22.grid.remove_building(id).unwrap();
        }
        sb22.grid
            .try_place_internal(BuildingKind::Altbau, TileCoord::new(x, z), 0, 0)
            .unwrap();
    }
    let plan22 = sb22
        .grid
        .find_merge_plan(TileCoord::new(3, 4), 2, 2, 0)
        .unwrap();
    assert_eq!(plan22.cost_eur, 24_000);
}

#[test]
fn wave11_occupancy_drops_when_overpriced_without_hype() {
    let mut state = SimState::new_game(Archetype::RentShark, 77);
    state.unlock_stage = 4;
    state.cash_eur = 80_000;
    // Remove neutral Spaeti & suppress hype to make (6, 6) an un-hyped block.
    if let Some(id) = state.grid.building_at(6, 4).map(|b| b.id) {
        let _rm = state.grid.remove_building(id).unwrap();
    }
    // Add a Heizwerk at (1, 9) for power without adding hype.
    state
        .grid
        .try_place_internal(BuildingKind::Heizwerk, TileCoord::new(1, 9), 0, 0)
        .unwrap();
    state.market_phase = MarketPhase::RateHike;
    let id = state.grid.building_at(6, 6).unwrap().id;
    state
        .apply_command(SimCommand::SetRentTier {
            id: id.0,
            tier: RentTier::Shark,
        })
        .unwrap();
    let rent_full = state.grid.building(id).unwrap().monthly_rent_eur;
    assert_eq!(state.grid.building(id).unwrap().occupancy_pct, 100);

    for _ in 0..4 {
        state.step_fast_month();
    }
    let b_after = state.grid.building(id).unwrap();
    assert!(
        b_after.occupancy_pct < 80,
        "expected occupancy to drain when overpriced without hype, got {} (rate={}, will={})",
        b_after.occupancy_pct,
        b_after.effective_rent_eur_sqm,
        b_after.willingness_eur_sqm
    );
    assert!(b_after.monthly_rent_eur < rent_full);

    // Dropping back to Fair refills occupancy smoothly.
    let low_occ = b_after.occupancy_pct;
    state
        .apply_command(SimCommand::SetRentTier {
            id: id.0,
            tier: RentTier::Fair,
        })
        .unwrap();
    state.step_fast_month();
    assert!(state.grid.building(id).unwrap().occupancy_pct > low_occ);

    // Verify vacancy fine at Stage 5+ when occupancy < 35%.
    state.unlock_stage = 5;
    state.grid.building_mut(id).unwrap().occupancy_pct = 25;
    state.recompute_derived();
    assert_eq!(state.economy.vacancy_fine_eur, VACANCY_FINE_EUR);

    // Condition decays under Cheap upkeep (<= 60%) and recovers under Plush (>= 105%).
    state.maintenance_pct = 50;
    let cond_start = state.grid.building(id).unwrap().condition_pct;
    state.step_fast_month();
    assert_eq!(
        state.grid.building(id).unwrap().condition_pct,
        cond_start - 3
    );
    state.maintenance_pct = 115;
    state.step_fast_month();
    assert_eq!(state.grid.building(id).unwrap().condition_pct, cond_start);
}

#[test]
fn wave11_creatives_radiate_hype_and_expats_pay_more() {
    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 99);
    state.cash_eur = 120_000;
    let b66 = state.grid.building_at(6, 6).unwrap().id;
    let b76 = state.grid.building_at(7, 6).unwrap().id;
    let hype_before = state.grid.building(b76).unwrap().local_hype;

    state
        .apply_command(SimCommand::SetTenantGroup {
            id: b66.0,
            group: TenantGroup::Creatives,
        })
        .unwrap();
    let hype_after = state.grid.building(b76).unwrap().local_hype;
    assert!(
        hype_after >= hype_before + 3.0,
        "expected Creatives to radiate +3.5 hype: before={hype_before}, after={hype_after}"
    );

    let rent_locals = state.grid.building(b76).unwrap().monthly_rent_eur;
    state.grid.building_mut(b76).unwrap().luxury = true;
    state.recompute_derived();
    let rent_lux_locals = state.grid.building(b76).unwrap().monthly_rent_eur;
    state
        .apply_command(SimCommand::SetTenantGroup {
            id: b76.0,
            group: TenantGroup::Expats,
        })
        .unwrap();
    let rent_lux_expats = state.grid.building(b76).unwrap().monthly_rent_eur;
    assert!(rent_lux_expats > rent_lux_locals);
    assert!(rent_lux_expats > rent_locals);

    // CityPark & UbahnStation placement, road adjacency, minimap codes, and synergy preview links.
    // (0, 0) has no adjacent road -> Ubahn rejected.
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildUbahn,
        })
        .unwrap();
    assert!(
        state
            .apply_command(SimCommand::TileAction { x: 0, z: 0 })
            .is_err()
    );
    // (6, 8) borders road (5, 8) and (6, 7) -> Ubahn accepted, minimap code 15.
    let links = compute_synergy_links(&state, ToolMode::BuildUbahn, 6, 8);
    assert_ne!(links.len(), 0);
    assert!(links.iter().all(|l| l.delta_pct == 28 && l.kind == "value"));
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 8 })
        .unwrap();
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap.minimap_codes[tile_index(6, 8).unwrap()], 15);

    // BvxStrike suppresses U-Bahn willingness bonus.
    let will_with_ubahn = state.grid.building(b66).unwrap().willingness_eur_sqm;
    state.trigger_disaster(DisasterKind::BvxStrike);
    state.recompute_derived();
    let will_strike = state.grid.building(b66).unwrap().willingness_eur_sqm;
    assert!(will_with_ubahn > will_strike);

    // CityPark at (4, 4) -> minimap code 3.
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildCityPark,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 4, z: 4 })
        .unwrap();
    let snap2 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap2.minimap_codes[tile_index(4, 4).unwrap()], 3);
    assert_eq!(HEIZWERK_CAPACITY_UNITS, 140);
}

#[test]
fn wave11_market_cycle_and_bank_loan_interest() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 404);
    state.unlock_stage = 4;
    state.market_phase = MarketPhase::Boom;
    state.market_months_left = 1;
    state.recompute_derived();
    assert_eq!(state.loan_apr_pct, 5);
    assert!(state.loan_limit_eur >= 10_000);

    let limit = state.loan_limit_eur;
    let cash_before = state.cash_eur;
    let nw_before = state.economy.net_worth_eur;
    state
        .apply_command(SimCommand::TakeLoan { amount_eur: limit })
        .unwrap();
    assert_eq!(state.loan_balance_eur, limit);
    assert_eq!(state.cash_eur, cash_before + limit);
    // Borrowing does not inflate net worth!
    assert_eq!(state.economy.net_worth_eur, nw_before);
    assert_eq!(state.monthly_interest_eur, limit * 5 / 1_200);
    // Exceeding credit limit is rejected.
    assert!(
        state
            .apply_command(SimCommand::TakeLoan { amount_eur: 10_000 })
            .is_err()
    );

    // Advance 1 month -> Boom transitions to Bubble (7% APR, higher resale).
    let refund_boom = state.player_sell_refund(state.grid.building_at(6, 6).unwrap());
    state.step_fast_month();
    assert_eq!(state.market_phase, MarketPhase::Bubble);
    assert!((12..=16).contains(&state.market_months_left));
    assert_eq!(state.loan_apr_pct, 7);
    let refund_bubble = state.player_sell_refund(state.grid.building_at(6, 6).unwrap());
    assert!(refund_bubble > refund_boom);

    // Force RateHike (14% APR), verify buerokratie_turbo caps APR at 7%.
    state.market_phase = MarketPhase::RateHike;
    state.recompute_derived();
    let expected_bal = limit - crate::compute_monthly_amortization_eur(limit);
    assert_eq!(state.loan_balance_eur, expected_bal);
    assert_eq!(state.loan_apr_pct, 14);
    assert_eq!(state.monthly_interest_eur, expected_bal * 14 / 1_200);
    state.elapsed_months = 4;
    state
        .apply_command(SimCommand::ToggleDecree {
            decree_id: String::from("buerokratie_turbo"),
        })
        .unwrap();
    assert_eq!(state.loan_apr_pct, 7);

    // Recession lowers neutral buy price (0.72x).
    state.market_phase = MarketPhase::Recession;
    assert_eq!(state.neutral_buy_price(BuildingKind::Altbau, false), 11_000);

    // Repay loan fully.
    state
        .apply_command(SimCommand::RepayLoan {
            amount_eur: limit + 50_000,
        })
        .unwrap();
    assert_eq!(state.loan_balance_eur, 0);
    assert_eq!(state.monthly_interest_eur, 0);
}

#[test]
fn wave11_courtyard_spec_free_first_pick_then_fee() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 55);
    state.cash_eur = 100_000;
    state
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 5,
            w: 2,
            h: 1,
        })
        .unwrap();
    let sb_id = state.grid.building_at(6, 5).unwrap().id;
    let base_units = state.grid.building(sb_id).unwrap().effective_units();
    let tag_std = state.grid.building(sb_id).unwrap().visual_state_tag();
    let cash_after_merge = state.cash_eur;

    // First pick is FREE!
    state
        .apply_command(SimCommand::SetCourtyardSpec {
            id: sb_id.0,
            spec: CourtyardSpec::Microlofts,
        })
        .unwrap();
    assert_eq!(state.cash_eur, cash_after_merge);
    let b = state.grid.building(sb_id).unwrap();
    assert!(b.spec_chosen);
    assert_eq!(b.courtyard_spec, CourtyardSpec::Microlofts);
    assert_ne!(b.visual_state_tag(), tag_std);
    assert!(b.effective_units() > base_units);

    // Microlofts bypasses RentFreeze.
    state
        .apply_command(SimCommand::SetRentTier {
            id: sb_id.0,
            tier: RentTier::Shark,
        })
        .unwrap();
    let rate_pre_freeze = state.grid.building(sb_id).unwrap().effective_rent_eur_sqm;
    state.trigger_disaster(DisasterKind::RentFreeze);
    state.recompute_derived();
    let rate_during_freeze = state.grid.building(sb_id).unwrap().effective_rent_eur_sqm;
    assert!((rate_pre_freeze - rate_during_freeze).abs() < 0.01);

    // Switching spec later costs €6,000!
    state
        .apply_command(SimCommand::SetCourtyardSpec {
            id: sb_id.0,
            spec: CourtyardSpec::Concierge,
        })
        .unwrap();
    assert_eq!(
        state.cash_eur,
        cash_after_merge - COURTYARD_SPEC_SWITCH_COST_EUR
    );
    assert_eq!(
        state.grid.building(sb_id).unwrap().courtyard_spec,
        CourtyardSpec::Concierge
    );
}

#[test]
fn wave11_all_three_scenarios_boot_and_stay_positive() {
    for scenario in ScenarioId::ALL {
        let mut state = SimState::new_game_with_scenario(Archetype::RentShark, 2027, scenario);
        assert!(state.is_finite_and_valid());
        assert_eq!(state.scenario, scenario);
        assert_eq!(state.unlock_stage, 1);
        assert_eq!(state.grid.count_player_non_road(), 1);
        assert!(state.grid.building_at(6, 5).is_none());
        assert!(
            state.economy.monthly_net_eur >= 800,
            "scenario {scenario:?} starter net too low: {}",
            state.economy.monthly_net_eur
        );
        let cfg = scenario_config(scenario);
        let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
        assert_eq!(snap.victory_target_eur, cfg.victory_target_eur);
        assert!((snap.victory_target_rent - cfg.victory_target_rent).abs() < 1.0e-5);
        assert_eq!(snap.scenario, scenario);

        // Save/load round-trip preserves scenario and checksum.
        let json = state.export_save_json().unwrap();
        let restored = SimState::import_save_json(&json).unwrap();
        assert_eq!(restored.scenario, scenario);
        assert_eq!(restored.checksum_hex(), state.checksum_hex());
    }
    assert_eq!(
        scenario_config(ScenarioId::MitteSpitze).victory_target_eur,
        820_000
    );
    assert_eq!(
        scenario_config(ScenarioId::OstPlatte).victory_target_eur,
        500_000
    );
    let mitte =
        SimState::new_game_with_scenario(Archetype::SubsidyBaron, 1, ScenarioId::MitteSpitze);
    let starter_m = mitte.grid.building_at(6, 6).unwrap();
    assert_eq!(mitte.renovate_cost(starter_m), 10_400);
    let ost = SimState::new_game_with_scenario(Archetype::SubsidyBaron, 1, ScenarioId::OstPlatte);
    assert_eq!(ost.neutral_buy_price(BuildingKind::Altbau, false), 11_500);
}

#[test]
fn wave11_referendum_countdown_victory_and_defeat() {
    // 1. Starts at 12 months at Stage 6 and triggers DefeatExpropriated if >= 50%.
    let mut lose = SimState::new_game(Archetype::RentShark, 1);
    lose.unlock_stage = 6;
    lose.step_fast_month();
    assert_eq!(
        lose.referendum_countdown_months,
        Some(REFERENDUM_COUNTDOWN_MONTHS)
    );
    lose.referendum_countdown_months = Some(1);
    lose.politics.referendum_pct = 58.0;
    lose.step_fast_month();
    assert_eq!(lose.phase, GamePhase::DefeatExpropriated);

    // 2. If >= 50% AND offshore >= €250k -> VictoryOffshore!
    let mut flee = SimState::new_game(Archetype::RentShark, 2);
    flee.unlock_stage = 6;
    flee.referendum_countdown_months = Some(1);
    flee.politics.referendum_pct = 58.0;
    flee.offshore_eur = OFFSHORE_TARGET_EUR;
    flee.step_fast_month();
    assert_eq!(flee.phase, GamePhase::VictoryOffshore);

    // 3. If < 50% -> survived: referendum=20%, +€40k rally, 24-mo cooldown, CoinPayout + banter!
    let mut survive = SimState::new_game(Archetype::RentShark, 3);
    survive.unlock_stage = 6;
    survive.referendum_countdown_months = Some(1);
    survive.politics.referendum_pct = 32.0;
    survive.politics.transient_unrest = 25.0;
    survive.recompute_derived();
    let cash_pre = survive.cash_eur;
    let net_pre = survive.economy.monthly_net_eur;
    let _drained = survive.drain_audio();
    survive.step_fast_month();
    assert_eq!(survive.phase, GamePhase::Playing);
    assert_eq!(survive.referendum_countdown_months, None);
    assert!((survive.politics.referendum_pct - 20.0).abs() < 0.01);
    assert_eq!(
        survive.referendum_cooldown_months,
        REFERENDUM_COOLDOWN_MONTHS
    );
    assert_eq!(
        survive.cash_eur,
        cash_pre + net_pre + REFERENDUM_RALLY_BONUS_EUR
    );
    assert_eq!(
        survive.active_banter.as_ref().map(|b| b.key.as_str()),
        Some("banter_referendum_survived")
    );
    assert!(survive.drain_audio().contains(&AudioCue::CoinPayout));
}

#[test]
fn wave11_barge_obb_never_clips_canal_walls() {
    let grid = CityGrid::new_starter();
    let mut pool = AgentPool::new(2027);
    pool.populate_for_target(
        &grid,
        CrowdTarget {
            commuters: 24,
            protesters: 0,
            police_vans: 1,
            trams: 2,
            barges: 2,
            traffic_cars: 12,
            strike_active: false,
        },
    );

    let half_len = 2.15_f32;
    let half_wid = 0.70_f32;
    let local_pts: [(f32, f32); 8] = [
        (half_len, half_wid),
        (half_len, -half_wid),
        (-half_len, half_wid),
        (-half_len, -half_wid),
        (half_len, 0.0),
        (-half_len, 0.0),
        (0.0, half_wid),
        (0.0, -half_wid),
    ];

    for tick in 0..18_000_u32 {
        pool.step_tick(false);
        for s in pool.samples() {
            match s.kind {
                AgentKind::Barge => {
                    let c_tx = crate::numeric::f32_to_u8_clamp((s.x / TILE_SIZE_M).floor())
                        .min(crate::GRID_SIZE_U8 - 1);
                    let c_north = f32::from(spree_north_row(c_tx)) * TILE_SIZE_M;
                    let c_south = c_north + TILE_SIZE_M * 2.0;
                    assert!(
                        s.z >= c_north + 1.20 && s.z <= c_south - 1.20,
                        "tick {tick}: barge center ({:.2},{:.2}) within 1.20 m of canal [{c_north:.2}, {c_south:.2}]",
                        s.x,
                        s.z
                    );
                    let fx = s.yaw.sin();
                    let fz = s.yaw.cos();
                    let rx = s.yaw.cos();
                    let rz = -s.yaw.sin();
                    for (fl, rw) in local_pts {
                        let px = s.x + fx * fl + rx * rw;
                        let pz = s.z + fz * fl + rz * rw;
                        assert_barge_point_clear(tick, s.x, s.z, s.yaw, px, pz);
                    }
                }
                AgentKind::Commuter | AgentKind::TrafficCar | AgentKind::Tram => {
                    let tx = crate::numeric::f32_to_u8_clamp((s.x / TILE_SIZE_M).floor())
                        .min(crate::GRID_SIZE_U8 - 1);
                    let tz = crate::numeric::f32_to_u8_clamp((s.z / TILE_SIZE_M).floor())
                        .min(crate::GRID_SIZE_U8 - 1);
                    let terrain = grid.tile(tx, tz).unwrap().terrain;
                    assert_ne!(
                        terrain,
                        TerrainKind::Water,
                        "tick {tick}: {:?} at ({:.2},{:.2}) entered Water tile ({tx},{tz})",
                        s.kind,
                        s.x,
                        s.z
                    );
                }
                AgentKind::Protester | AgentKind::PoliceVan => {}
            }
        }
    }
}

fn assert_barge_point_clear(tick: u32, sx: f32, sz: f32, yaw: f32, px: f32, pz: f32) {
    assert!(
        (-140.0..=225.0).contains(&px),
        "tick {tick}: barge pt ({px:.2}, {pz:.2}) out of horizon Spree X corridor"
    );
    let col = (px / TILE_SIZE_M).floor();
    let tx = crate::numeric::f32_to_u8_clamp(col).min(crate::GRID_SIZE_U8 - 1);
    let north_z = f32::from(spree_north_row(tx)) * TILE_SIZE_M;
    let south_z = north_z + TILE_SIZE_M * 2.0;
    assert!(
        pz >= north_z + 0.25 && pz <= south_z - 0.25,
        "tick {tick}: barge ({sx:.2},{sz:.2}) yaw={yaw:.3} pt ({px:.2},{pz:.2}) clipped canal [{north_z:.2}, {south_z:.2}]"
    );
    if !(0.0..=crate::WORLD_SIZE_M).contains(&px) {
        let in_outer_pier = pz <= north_z + 1.15
            || (north_z + 3.35..=north_z + 4.65).contains(&pz)
            || pz >= south_z - 1.15;
        assert!(
            !in_outer_pier,
            "tick {tick}: barge pt ({px:.2},{pz:.2}) clipped outer horizon bridge pier"
        );
    }
    if (20.0..=24.0).contains(&px) {
        let in_hero_pier = pz <= 44.74 || (47.36..=48.64).contains(&pz) || pz >= 51.26;
        assert!(
            !in_hero_pier,
            "tick {tick}: barge pt ({px:.2},{pz:.2}) clipped Hero bridge pier"
        );
    }
    if (48.0..=52.0).contains(&px) {
        let in_tram_pier = pz <= 37.10 || (39.35..=40.65).contains(&pz) || pz >= 42.90;
        assert!(
            !in_tram_pier,
            "tick {tick}: barge pt ({px:.2},{pz:.2}) clipped Tram bridge pier"
        );
    }
    if (12.1..=14.9).contains(&px) {
        assert!(
            pz >= 46.15,
            "tick {tick}: barge pt ({px:.2},{pz:.2}) clipped west QuayPier"
        );
    }
    if (32.6..=35.4).contains(&px) {
        assert!(
            pz >= 42.05,
            "tick {tick}: barge pt ({px:.2},{pz:.2}) clipped east QuayPier"
        );
    }
}

#[test]
fn wave11_addendum_neubau_rent_bump_payday_and_auction() {
    let mut state = SimState::new_game(Archetype::RentShark, 88);
    let starter = state.grid.building_at(6, 6).unwrap().id;
    assert!((state.politics.referendum_pct).abs() < 1.0e-5);

    // Stage 1 rent hike immediately bumps referendum_pct (clamped 0..=25) & emits ANGRY on Shark.
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.0,
            tier: RentTier::Greedy,
        })
        .unwrap();
    assert!((state.politics.referendum_pct - 2.0).abs() < 1.0e-4);
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.0,
            tier: RentTier::Shark,
        })
        .unwrap();
    assert!((state.politics.referendum_pct - 7.0).abs() < 1.0e-4);
    assert!(state.floating_popups.iter().any(|p| p.text == "ANGRY"));
    // Lowering to Fair subtracts 1.5.
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.0,
            tier: RentTier::Fair,
        })
        .unwrap();
    assert!((state.politics.referendum_pct - 5.5).abs() < 1.0e-4);

    // Monthly payday emits a signed popup on the player's building.
    state.floating_popups.clear();
    state.step_fast_month();
    assert!(
        state
            .floating_popups
            .iter()
            .any(|p| p.text.starts_with("+€"))
    );

    // Neubau (§ 556f BGB) is exempt from RentFreeze; Altbau gives +12 charm to Creatives.
    state.unlock_stage = 4;
    state.cash_eur = 120_000;
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 5 })
        .unwrap();
    let nb = state.grid.building_at(6, 5).unwrap().id;
    state
        .apply_command(SimCommand::SetRentTier {
            id: nb.0,
            tier: RentTier::Shark,
        })
        .unwrap();
    let nb_rate_pre = state.grid.building(nb).unwrap().effective_rent_eur_sqm;
    state.trigger_disaster(DisasterKind::RentFreeze);
    state.recompute_derived();
    let nb_rate_post = state.grid.building(nb).unwrap().effective_rent_eur_sqm;
    assert!((nb_rate_pre - nb_rate_post).abs() < 0.01);

    // Altbau gives +12 Altbau-Charme (+3.5 Creatives aura) hype when occupied by Creatives.
    let alt_hype_pre = state.grid.building(starter).unwrap().local_hype;
    state
        .apply_command(SimCommand::SetTenantGroup {
            id: starter.0,
            group: TenantGroup::Creatives,
        })
        .unwrap();
    let alt_hype_post = state.grid.building(starter).unwrap().local_hype;
    assert!(
        alt_hype_post >= alt_hype_pre + 15.0,
        "expected Altbau +12 charm + 3.5 aura: pre={alt_hype_pre}, post={alt_hype_post}"
    );

    // Demolishing an Altbau penalizes Creatives approval by -6%.
    let cr_before = state.politics.approval(FactionId::Creatives);
    state
        .apply_command(SimCommand::DemolishBuilding { id: starter.0 })
        .unwrap();
    assert!((state.politics.approval(FactionId::Creatives) - (cr_before - 6.0)).abs() < 1.0e-4);
}

#[test]
fn wave11_addendum_live_auction_bid_and_pass() {
    let mut state = SimState::new_game(Archetype::RentShark, 88);
    state.unlock_stage = 4;
    state.cash_eur = 120_000;
    // Live Auction (Zwangsversteigerung): bid until won, and test pass -> rival.
    state.auction_cooldown_months = 0;
    state.active_dilemma = None;
    state.active_court = None;
    state.dilemma_cooldown_months = 5;
    state.step_fast_month();
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    let auc = snap.active_auction.expect("expected auction to spawn");
    assert_eq!(auc.min_increment_eur, AUCTION_MIN_INCREMENT_EUR);
    let target_id = auc.building_id;
    for _ in 0..5 {
        if state.active_auction.is_none() {
            break;
        }
        state.apply_command(SimCommand::AuctionBid).unwrap();
    }
    assert!(state.active_auction.is_none());
    assert_eq!(
        state
            .grid
            .building(crate::BuildingId(target_id))
            .unwrap()
            .owner,
        BuildingOwner::Player
    );

    // Pass concedes the next auctioned Altbau to Rival.
    state.auction_cooldown_months = 0;
    state.dilemma_cooldown_months = 5;
    state.step_fast_month();
    let pass_id = state.active_auction.as_ref().unwrap().building_id;
    state.apply_command(SimCommand::AuctionPass).unwrap();
    assert!(state.active_auction.is_none());
    assert_eq!(
        state.grid.building(pass_id).unwrap().owner,
        BuildingOwner::Rival
    );
}
