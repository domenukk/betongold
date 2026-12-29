//! Wave 12 gameplay & balance tests: Stage-4 municipal starter grid + Kiez-Bonus,
//! loan amortization & margin-call penalty APR, vacancy-drop popup capping, and park crowds.

use crate::{
    Archetype, AudioCue, BASE_CITY_GRID_CAPACITY, BuildingKind, BuildingOwner, MAX_AGENTS,
    MarketPhase, RentTier, SimCommand, SimState, TileCoord, ToolMode, ViewSnapshotMeta,
    apply_margin_call_apr, compute_monthly_amortization_eur, compute_monthly_interest_eur,
    is_margin_call_active,
};

#[test]
fn wave12_stage4_has_base_city_grid_no_instant_blackout() {
    assert_eq!(BASE_CITY_GRID_CAPACITY, 60);
    let mut state = SimState::new_game(Archetype::RentShark, 2027);
    let starter_id = state.grid.building_at(6, 6).unwrap().id.0;

    // Stage 1 -> 2 -> 3 -> 4 via starter merge (0 Heizwerks on the map).
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter_id,
            tier: RentTier::Greedy,
        })
        .unwrap();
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
    assert!(state.power_capacity >= BASE_CITY_GRID_CAPACITY);
    assert_eq!(state.grid.count_kind(BuildingKind::Heizwerk), 0);

    let _drained = state.drain_audio();
    state.floating_popups.clear();
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::MergeBlock,
        })
        .unwrap();
    state
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 6,
            w: 2,
            h: 1,
        })
        .unwrap();

    assert_eq!(state.unlock_stage, 4);
    assert_eq!(state.active_tool, ToolMode::Inspect);
    assert_eq!(state.grid.count_kind(BuildingKind::Heizwerk), 0);
    assert!(
        state.power_capacity >= BASE_CITY_GRID_CAPACITY,
        "expected Stage-4 base grid >= 60, got {}",
        state.power_capacity
    );
    assert!(
        state.power_used < state.power_capacity,
        "expected no instant blackout on Stage-4 entry: {}/{}",
        state.power_used,
        state.power_capacity
    );
    for bldg in &state.grid.buildings {
        if bldg.owner == BuildingOwner::Player && bldg.kind.is_residential() {
            assert!(
                bldg.powered,
                "starter player building ({},{}) unpowered despite {}/{}",
                bldg.x, bldg.z, state.power_used, state.power_capacity
            );
        }
    }
    // Newly merged superblock is auto-selected so the courtyard picker opens immediately.
    let sb_id = state.grid.building_at(6, 6).unwrap().id;
    assert_eq!(state.selected_building, Some(sb_id));

    // €20,000 - €12,000 merge + €8,000 Kiez-Bonus = €16,000!
    assert_eq!(state.cash_eur, 16_000);
    assert!(state.floating_popups.iter().any(|p| p.text == "+€8,000"));
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert!(snap.pending_audio.contains(&AudioCue::CoinPayout));
    assert_eq!(snap.selected.as_ref().map(|b| b.id), Some(sb_id.0));
    assert_eq!(snap.power_capacity, BASE_CITY_GRID_CAPACITY);

    // Expanding past 60 units at Stage 4+ without a Heizwerk leaves excess newer blocks unpowered.
    state.cash_eur = 100_000;
    for (x, z) in [(4, 4), (3, 5), (6, 8)] {
        state
            .apply_command(SimCommand::SetTool {
                tool: ToolMode::BuildNeubau,
            })
            .unwrap();
        state
            .apply_command(SimCommand::TileAction { x, z })
            .unwrap();
    }
    assert!(state.power_used > state.power_capacity);
    assert!(
        state
            .grid
            .buildings
            .iter()
            .any(|b| b.owner == BuildingOwner::Player && b.kind.is_residential() && !b.powered)
    );
}

#[test]
fn wave12_loan_amortization_and_margin_call() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 707);
    state.unlock_stage = 4;
    state.market_phase = MarketPhase::Bubble;
    state.market_months_left = 10;
    state.recompute_derived();

    let limit = state.loan_limit_eur;
    assert!(limit >= 20_000);
    state
        .apply_command(SimCommand::TakeLoan { amount_eur: limit })
        .unwrap();
    let expected_interest = compute_monthly_interest_eur(limit, state.loan_apr_pct);
    let expected_amort = compute_monthly_amortization_eur(limit);
    assert_eq!(expected_amort, (limit * 300 + 5_000) / 10_000);
    assert_eq!(state.monthly_interest_eur, expected_interest);
    assert_eq!(
        state.monthly_debt_service_eur,
        expected_interest + expected_amort
    );
    assert!(!state.margin_call_active);

    // Step 1 month -> loan balance amortized down cleanly by 3%.
    state.step_fast_month();
    assert_eq!(state.loan_balance_eur, limit - expected_amort);
    assert_eq!(
        state.monthly_debt_service_eur,
        state.monthly_interest_eur + compute_monthly_amortization_eur(state.loan_balance_eur)
    );

    // Dropping loan_limit_eur directly below balance / 1.15 flips snapshot margin_call_active.
    let bal = state.loan_balance_eur;
    state.loan_limit_eur = (bal * 100 / 115) - 1;
    assert!(is_margin_call_active(bal, state.loan_limit_eur));
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert!(snap.margin_call_active);

    // Real market-cycle downturn (Bubble -> Recession) shrinks collateral & triggers 1.8x APR + banter.
    state.market_phase = MarketPhase::Recession;
    state.active_banter = None;
    state.toasts.clear();
    state.recompute_derived();
    assert!(state.margin_call_active);
    assert_eq!(
        state.loan_apr_pct,
        apply_margin_call_apr(MarketPhase::Recession.apr_pct())
    );
    assert_eq!(
        state.active_banter.as_ref().map(|b| b.key.as_str()),
        Some("banter_margin_call")
    );
    assert!(state.toasts.iter().any(|t| t.key == "margin_call"));
    assert_eq!(
        state.monthly_interest_eur,
        compute_monthly_interest_eur(state.loan_balance_eur, state.loan_apr_pct)
    );
}

#[test]
fn wave12_vacancy_drop_popup_capped_and_park_crowds() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 909);
    state.unlock_stage = 4;
    state.market_phase = MarketPhase::Recession;
    state.cash_eur = 150_000;
    // Remove neutral Spaeti & set multiple blocks to Shark so occupancy drops >= 6% across several.
    if let Some(id) = state.grid.building_at(6, 4).map(|b| b.id) {
        let _rm = state.grid.remove_building(id).unwrap();
    }
    let res_ids: Vec<u32> = state
        .grid
        .buildings
        .iter()
        .filter(|b| b.owner == BuildingOwner::Player && b.kind.is_residential() && !b.has_oma_erna)
        .map(|b| b.id.0)
        .collect();
    assert!(res_ids.len() >= 2);
    for id in res_ids {
        state
            .apply_command(SimCommand::SetRentTier {
                id,
                tier: RentTier::Shark,
            })
            .unwrap();
    }
    state.floating_popups.clear();
    state.step_fast_month();
    let vacancy_popups: Vec<&str> = state
        .floating_popups
        .iter()
        .filter(|p| p.text.starts_with("VACANCY −"))
        .map(|p| p.text.as_str())
        .collect();
    assert_eq!(
        vacancy_popups.len(),
        1,
        "expected exactly 1 VACANCY popup per month, got {vacancy_popups:?}"
    );
    assert!(vacancy_popups[0].ends_with('%'));

    // Park & U-Bahn add +2 commuters each, capped strictly at MAX_AGENTS (120).
    let base_commuters = state.desired_crowd_target().commuters;
    state
        .grid
        .try_place_internal(BuildingKind::CityPark, TileCoord::new(4, 4), 0, 0)
        .unwrap();
    let after_park = state.desired_crowd_target().commuters;
    assert_eq!(after_park, base_commuters + 2);
    state
        .grid
        .try_place_internal(BuildingKind::UbahnStation, TileCoord::new(6, 8), 0, 0)
        .unwrap();
    let after_ubahn = state.desired_crowd_target().commuters;
    assert_eq!(after_ubahn, after_park + 2);

    // Total target agents never exceeds MAX_AGENTS even under heavy protest/park load.
    state.active_protest_count = 4;
    let t = state.desired_crowd_target();
    assert!(
        t.commuters + t.protesters + t.police_vans + t.trams + t.barges + t.traffic_cars
            <= MAX_AGENTS
    );
}
