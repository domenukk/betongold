//! Wave 8 onboarding, ownership, upkeep bugfix, and six-stage progression tests.

use crate::{
    ALL_PRESET_SLUGS, Archetype, AudioCue, BuildingKind, BuildingOwner, GamePhase, RentTier,
    SimCommand, SimState, TICKS_PER_MONTH, ToolMode, UPGRADE_DURATION_TICKS, VICTORY_TARGET_EUR,
    VICTORY_TARGET_RENT, ViewSnapshotMeta, building_spec, load_preset, neutral_buy_price_eur,
    player_sell_refund_eur, tile_index,
};

#[test]
fn wave8_idle_new_player_cannot_lose_in_first_12_months() {
    assert_eq!(TICKS_PER_MONTH, 960);
    assert_eq!(UPGRADE_DURATION_TICKS, 360);
    assert_eq!(VICTORY_TARGET_EUR, 550_000);
    assert!((VICTORY_TARGET_RENT - 30.0).abs() < 1.0e-5);
    assert_eq!(building_spec(BuildingKind::MegaTower).cost_eur, 280_000);

    let mut state = SimState::new_game(Archetype::RentShark, 2027);
    assert_eq!(state.cash_eur, 48_000);
    assert_eq!(state.unlock_stage, 1);
    assert_eq!(state.grid.count_player_non_road(), 1);
    assert_eq!(state.rival_buildings, 0);
    assert!(
        state.economy.monthly_net_eur >= 650 && state.economy.monthly_net_eur <= 1_100,
        "expected cozy starter net ~+800/mo, got {}",
        state.economy.monthly_net_eur
    );
    assert!(state.grid.building_at(6, 5).is_none());
    assert!(!state.has_oma_erna());

    for _ in 0..(12 * TICKS_PER_MONTH) {
        state.step_tick();
    }

    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(state.phase, GamePhase::Playing);
    assert!(
        state.cash_eur >= 54_000,
        "expected cash >= 54_000 after 12 idle months, got {}",
        state.cash_eur
    );
    assert!(state.active_dilemma.is_none());
    assert!(state.active_disaster.is_none());
    assert!(
        state.politics.referendum_pct <= 1.0,
        "referendum drifted to {}",
        state.politics.referendum_pct
    );
    assert_eq!(state.rival_buildings, 0);
    assert_eq!(snap.player_building_count, 1);
    assert_eq!(snap.building_count, 1);
}

#[test]
fn wave8_civic_neutral_upkeep_and_buy_sell() {
    let mut state = SimState::new_game(Archetype::RentShark, 42);
    // Starter civic roads & Rathaus + ~19 neutral neighbors must charge 0 upkeep to the player!
    let starter = state.grid.building_at(6, 6).unwrap().clone();
    assert_eq!(starter.owner, BuildingOwner::Player);
    assert_eq!(state.economy.monthly_upkeep_eur, starter.monthly_upkeep_eur);
    assert_eq!(state.economy.monthly_income_eur, starter.monthly_rent_eur);

    // Distinct visual_state_tag across all 4 BuildingOwner variants.
    let mut probe = starter.clone();
    let mut tags = Vec::new();
    for owner in [
        BuildingOwner::Player,
        BuildingOwner::Neutral,
        BuildingOwner::Rival,
        BuildingOwner::Civic,
    ] {
        probe.owner = owner;
        tags.push(probe.visual_state_tag());
    }
    tags.sort_unstable();
    tags.dedup();
    assert_eq!(tags.len(), 4);

    // Minimap encodes Neutral as 14.
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    let n_idx = tile_index(7, 6).unwrap();
    assert_eq!(snap.minimap_codes[n_idx], 14);

    // Neutral buy price & sell refund.
    assert_eq!(neutral_buy_price_eur(BuildingKind::Altbau, false), 15_000);
    let expected_refund = player_sell_refund_eur(&starter);
    assert_eq!(expected_refund, 9_750);

    // Inspecting a neutral building works in Stage 1, and rent previews match active rent.
    let neutral_id = state.grid.building_at(7, 6).unwrap().id.0;
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 6 })
        .unwrap();
    let sel_snap = state
        .build_hud_snapshot(ViewSnapshotMeta::default())
        .selected
        .unwrap();
    assert_eq!(sel_snap.rent_preview_fair, starter.monthly_rent_eur);
    assert!(sel_snap.rent_preview_greedy > sel_snap.rent_preview_fair);
    assert!(sel_snap.rent_preview_shark > sel_snap.rent_preview_greedy);
    assert!(sel_snap.rent_preview_ultra > sel_snap.rent_preview_shark);
    assert_eq!(sel_snap.sell_refund_eur, 9_750);

    state
        .apply_command(SimCommand::TileAction { x: 7, z: 6 })
        .unwrap();
    let n_snap = state
        .build_hud_snapshot(ViewSnapshotMeta::default())
        .selected
        .unwrap();
    assert_eq!(n_snap.owner, BuildingOwner::Neutral);
    assert_eq!(n_snap.buy_price_eur, 15_000);

    // Buying neutral is blocked at Stage 1.
    assert!(
        state
            .apply_command(SimCommand::BuyNeutral { id: neutral_id })
            .is_err()
    );

    // Advance to Stage 2 by raising rent on starter house.
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.id.0,
            tier: RentTier::Greedy,
        })
        .unwrap();
    assert_eq!(state.unlock_stage, 2);

    // Selling and road-laying are blocked at Stage 2, unlocked at Stage 3.
    assert!(
        state
            .apply_command(SimCommand::SetTool {
                tool: ToolMode::BuildRoad,
            })
            .is_err()
    );
    assert!(
        state
            .apply_command(SimCommand::SellBuilding { id: starter.id.0 })
            .is_err()
    );
    state.unlock_stage = 3;
    assert_stage3_road_and_sell(&mut state, neutral_id);
}

fn assert_stage3_road_and_sell(state: &mut SimState, neutral_id: u32) {
    // Build a player road and verify it increases player upkeep (unlike civic roads).
    let upkeep_before_road = state.economy.monthly_upkeep_eur;
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildRoad,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 0, z: 0 })
        .unwrap();
    let built_road = state.grid.building_at(0, 0).unwrap();
    assert_eq!(built_road.owner, BuildingOwner::Player);
    assert!(state.economy.monthly_upkeep_eur > upkeep_before_road);
    assert_eq!(state.grid.building_at(0, 3).unwrap().monthly_upkeep_eur, 0);
    let cash_pre_sell = state.cash_eur;
    state
        .apply_command(SimCommand::BuyNeutral { id: neutral_id })
        .unwrap();
    assert_eq!(state.cash_eur, cash_pre_sell - 15_000);
    state
        .apply_command(SimCommand::SellBuilding { id: neutral_id })
        .unwrap();
    assert_eq!(state.cash_eur, cash_pre_sell - 15_000 + 9_750);
    assert_eq!(
        state.grid.building_at(7, 6).unwrap().owner,
        BuildingOwner::Neutral
    );

    // SetAllInfraStance updates all 3 budgets cleanly.
    state
        .apply_command(SimCommand::SetAllInfraStance { percent: 115 })
        .unwrap();
    assert_eq!(state.budget_heating, 115);
    assert_eq!(state.budget_transit, 115);
    assert_eq!(state.budget_waste, 115);
    assert_eq!(state.maintenance_pct, 115);
}

#[test]
fn wave8_stage_progression_1_to_6() {
    let mut state = SimState::new_game(Archetype::RentShark, 1337);
    let starter_id = state.grid.building_at(6, 6).unwrap().id.0;

    // Stage 1
    let s1 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(s1.unlock_stage, 1);
    assert_eq!(s1.goal_key, "goal_raise_rent");
    assert_eq!(s1.goal_current, 0);
    assert_eq!(s1.goal_target, 1);
    assert_eq!(s1.unlocked_tools, vec![ToolMode::Inspect]);
    assert_eq!(s1.beacon_building_id, Some(starter_id));
    assert!((s1.starter_focus_x - 26.0).abs() < 1.0e-4);
    assert!((s1.starter_focus_z - 26.0).abs() < 1.0e-4);

    // 1 -> 2: Raise rent on starter house.
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter_id,
            tier: RentTier::Greedy,
        })
        .unwrap();
    let s2 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    let n76_id = state.grid.building_at(7, 6).unwrap().id.0;
    assert_eq!(s2.unlock_stage, 2);
    assert_eq!(s2.goal_key, "goal_own_three");
    assert_eq!(s2.goal_current, 1);
    assert_eq!(s2.goal_target, 3);
    assert_eq!(
        s2.unlocked_tools,
        vec![
            ToolMode::Inspect,
            ToolMode::BuildNeubau,
            ToolMode::BuildCityPark,
        ]
    );
    assert_eq!(s2.beacon_building_id, Some(n76_id));

    // 2 -> 3: Buy (7, 6) Altbau and build Neubau at (6, 5) to own 3 houses.
    state
        .apply_command(SimCommand::BuyNeutral { id: n76_id })
        .unwrap();
    assert_eq!(state.unlock_stage, 2);
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 5 })
        .unwrap();
    let s3 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(s3.unlock_stage, 3);
    assert_eq!(s3.goal_key, "goal_merge_block");
    assert_eq!(s3.beacon_building_id, None);
    assert_eq!(
        s3.unlocked_tools,
        vec![
            ToolMode::Inspect,
            ToolMode::BuildNeubau,
            ToolMode::BuildCityPark,
            ToolMode::BuildRoad,
            ToolMode::MergeBlock,
            ToolMode::BuildSpaeti,
            ToolMode::Demolish,
        ]
    );

    assert_stages_4_to_6(&mut state);
}

fn assert_stages_4_to_6(state: &mut SimState) {
    // 3 -> 4: Merge (6, 6) + (7, 6) into a 2x1 superblock.
    state.cash_eur = 40_000;
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::MergeBlock,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 6 })
        .unwrap();
    let s4 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(s4.unlock_stage, 4);
    assert_eq!(s4.goal_key, "goal_claim_grant");
    assert!((state.politics.referendum_pct - 10.0).abs() < 1.0e-4);
    assert_eq!(state.rival_buildings, 0);
    assert!(s4.unlocked_tools.contains(&ToolMode::BuildHeizwerk));
    assert!(s4.unlocked_tools.contains(&ToolMode::BuildPlattenbau));
    assert!(s4.unlocked_tools.contains(&ToolMode::BuildMatchaBistro));
    assert!(!s4.unlocked_tools.contains(&ToolMode::BuildPolizeiwache));

    // Verify quarterly Grundsteuer is ~2.5% in Stage 4 (not 18.8%).
    state.elapsed_months = 2;
    let cash_before_qtr = state.cash_eur;
    let net = state.economy.monthly_net_eur;
    let assets = state.economy.asset_value_eur;
    state.step_fast_month();
    let expected_tax = (assets * 250 + 5_000) / 10_000;
    let actual_tax = (cash_before_qtr + net) - state.cash_eur;
    assert!(
        (actual_tax - expected_tax).abs() <= 5,
        "expected ~2.5% Grundsteuer ({expected_tax}), got {actual_tax} (assets={assets})"
    );
    assert_eq!(state.rival_buildings, 0);
    assert!(state.active_disaster.is_none());

    // 4 -> 5: Claim a Senate grant -> spawns 2 ImmoRex AG rival blocks + RivalTaunt cue.
    let _drained = state.drain_audio();
    state
        .apply_command(SimCommand::ClaimSubsidy {
            subsidy_id: String::from("klima_fassade"),
        })
        .unwrap();
    let s5 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(s5.unlock_stage, 5);
    assert_eq!(s5.goal_key, "goal_reach_300k");
    assert_eq!(s5.goal_target, 300_000);
    assert_eq!(s5.rival_buildings, 2);
    assert_eq!(
        state.grid.building_at(10, 14).map(|b| b.owner),
        Some(BuildingOwner::Rival)
    );
    assert_eq!(
        state.grid.building_at(11, 14).map(|b| b.owner),
        Some(BuildingOwner::Rival)
    );
    assert!(s5.pending_audio.contains(&AudioCue::RivalTaunt));
    assert!(s5.unlocked_tools.contains(&ToolMode::BuildPolizeiwache));
    assert!(s5.unlocked_tools.contains(&ToolMode::BuildKlangwerkClub));
    assert!(!s5.unlocked_tools.contains(&ToolMode::BuildMegaTower));

    // 5 -> 6: Reach €300k net worth.
    state.cash_eur = 310_000;
    state.step_fast_month();
    let s6 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(s6.unlock_stage, 6);
    assert_eq!(s6.goal_key, "goal_win_berlin");
    assert_eq!(s6.goal_target, VICTORY_TARGET_EUR);
    assert!(s6.unlocked_tools.contains(&ToolMode::BuildMegaTower));
}

#[test]
fn wave8_sandbox_and_presets_stage_6() {
    let mut state = SimState::new_title(9);
    state
        .apply_command(SimCommand::StartGame {
            archetype: Archetype::RentShark,
            seed: 42,
            sandbox: true,
            scenario: crate::ScenarioId::KreuzKiez,
            mutator: crate::RunMutator::None,
        })
        .unwrap();
    assert_eq!(state.unlock_stage, 6);
    assert!(state.sandbox);
    assert_eq!(state.cash_eur, 95_000);
    assert_eq!(state.grid.count_player_non_road(), 6);
    assert_eq!(state.rival_buildings, 2);
    assert_eq!(state.beacon_building_id, None);
    for bldg in &state.grid.buildings {
        if bldg.owner == BuildingOwner::Player {
            assert!(
                bldg.powered,
                "sandbox house ({},{}) unpowered",
                bldg.x, bldg.z
            );
        }
    }

    for slug in ALL_PRESET_SLUGS {
        let preset = load_preset(slug).unwrap();
        assert_eq!(preset.unlock_stage, 6, "preset {slug} must stay at stage 6");
    }
}
