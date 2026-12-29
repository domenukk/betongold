//! Wave 13 achievements, run statistics, courtroom scandal ordering, and loan net-flow tests.

use std::collections::HashSet;

use crate::{
    AchievementId, Archetype, AudioCue, BuildingKind, BuildingOwner, CourtCaseInput, CourtyardSpec,
    GamePhase, JudgeQuirk, MarketPhase, RentTier, SimCommand, SimState, TenantGroup, TileCoord,
    ToolMode, ViewSnapshotMeta, events::build_court_case, ids::BuildingId, load_preset,
};

fn has_bit(mask: u32, id: AchievementId) -> bool {
    (mask & id.bit()) != 0
}

fn step_until_not_playing(state: &mut SimState, max_months: usize) {
    for _ in 0..max_months {
        if state.phase != GamePhase::Playing {
            break;
        }
        state.step_fast_month();
    }
}

fn assert_core_progression_achievements(state: &mut SimState) {
    let starter_id = state.grid.building_at(6, 6).unwrap().id.0;
    let cash_before_hike = state.cash_eur;
    let _drained = state.drain_audio();
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter_id,
            tier: RentTier::Greedy,
        })
        .unwrap();
    assert_eq!(state.cash_eur, cash_before_hike);
    // Stage 1 -> 2 banter emits AdvisorChime; unlocking the achievement emits no extra cue.
    assert_eq!(
        state.drain_audio(),
        vec![AudioCue::RentHike, AudioCue::AdvisorChime]
    );
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::FirstRentHike
    ));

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
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::LoopholeBuilder
    ));
    assert!(!has_bit(
        state.achievements.unlocked_mask,
        AchievementId::KiezCollector
    ));

    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildCityPark,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 4, z: 4 })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::Greenwashing
    ));

    // Buy a 5th non-road building so KiezCollector unlocks at 5+.
    let n46 = state.grid.building_at(4, 6).unwrap().id.0;
    state.cash_eur = 40_000;
    state
        .apply_command(SimCommand::BuyNeutral { id: n46 })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::KiezCollector
    ));

    state
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 6,
            w: 2,
            h: 1,
        })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::FirstMerge
    ));
    assert_eq!(state.achievements.merges_completed, 1);

    let sb_id = state.grid.building_at(6, 6).unwrap().id.0;
    state
        .apply_command(SimCommand::SetCourtyardSpec {
            id: sb_id,
            spec: CourtyardSpec::Garden,
        })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::OatMilkWave
    ));
}

fn assert_finance_and_persistence(state: &mut SimState) -> SimState {
    state.cash_eur = 150_000;
    state.elapsed_months = 4;
    state
        .apply_command(SimCommand::ToggleDecree {
            decree_id: String::from("moeblierungs_trick"),
        })
        .unwrap();
    state
        .apply_command(SimCommand::ToggleDecree {
            decree_id: String::from("moeblierungs_trick"),
        })
        .unwrap();
    assert_eq!(state.achievements.decrees_enacted, 1);
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::Lawmaker
    ));

    assert!(state.loan_limit_eur >= 10_000);
    state
        .apply_command(SimCommand::TakeLoan { amount_eur: 10_000 })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::Leveraged
    ));
    assert!(!has_bit(
        state.achievements.unlocked_mask,
        AchievementId::DebtFree
    ));
    // Holding the loan across one completed month allows DebtFree upon repayment.
    let expected_income = state.economy.monthly_income_eur.max(0);
    state.step_fast_month();
    assert_eq!(state.achievements.loan_months_held, 1);
    assert_eq!(state.achievements.total_rent_collected_eur, expected_income);
    assert!(state.achievements.max_rent_cents > 0);

    state
        .apply_command(SimCommand::RepayLoan { amount_eur: 10_000 })
        .unwrap();
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::DebtFree
    ));

    let snap_before = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap_before.run_stats.parks_owned, 1);
    assert_eq!(snap_before.run_stats.neubau_owned, 1);
    assert_eq!(snap_before.run_stats.merges_completed, 1);
    assert_eq!(snap_before.run_stats.decrees_enacted, 1);
    assert_eq!(snap_before.run_stats.loans_taken, 1);
    assert_eq!(
        snap_before.run_stats.total_rent_collected_eur,
        expected_income
    );
    assert!(snap_before.run_stats.max_rent_eur_sqm > 0.0);

    let save = state.export_save_json().unwrap();
    let mut restored = SimState::import_save_json(&save).unwrap();
    let snap_after = restored.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap_after.achievements_mask, snap_before.achievements_mask);
    assert_eq!(snap_after.run_stats, snap_before.run_stats);
    restored
}

fn assert_remaining_and_end_state_achievements(restored: &mut SimState) {
    restored.subsidies_claimed_total = 1;
    restored.courts_won = 1;
    restored.offshore_eur = 100_000;
    restored.achievements.max_rent_cents = 2_500;
    let sb_id = restored
        .grid
        .try_place_internal(BuildingKind::Superblock2x2, TileCoord::new(0, 0), 0, 0)
        .unwrap();
    restored.grid.building_mut(sb_id).unwrap().owner = BuildingOwner::Player;
    restored
        .apply_command(SimCommand::SetSpeed { speed: 1 })
        .unwrap();
    for id in [
        AchievementId::GrantHunter,
        AchievementId::CourtroomStar,
        AchievementId::SwissBunker,
        AchievementId::RentShark25,
        AchievementId::MegaBlock,
    ] {
        assert!(has_bit(restored.achievements.unlocked_mask, id), "{id:?}");
    }

    let mut win_state = load_preset("near_victory").unwrap();
    win_state.cash_eur = 900_000;
    win_state.step_fast_month();
    assert_eq!(win_state.phase, GamePhase::Victory);
    assert!(has_bit(
        win_state.achievements.unlocked_mask,
        AchievementId::BerlinMogul
    ));

    let mut bank_coop = SimState::new_game(Archetype::HonestCoop, 22);
    bank_coop.cash_eur = -150_000;
    step_until_not_playing(&mut bank_coop, 6);
    assert_eq!(bank_coop.phase, GamePhase::DefeatBankrupt);
    assert!(has_bit(
        bank_coop.achievements.unlocked_mask,
        AchievementId::BankruptSaint
    ));

    let mut bank_shark = SimState::new_game(Archetype::RentShark, 22);
    bank_shark.cash_eur = -150_000;
    step_until_not_playing(&mut bank_shark, 6);
    assert_eq!(bank_shark.phase, GamePhase::DefeatBankrupt);
    assert!(!has_bit(
        bank_shark.achievements.unlocked_mask,
        AchievementId::BankruptSaint
    ));
}

#[test]
fn wave13_all_16_slugs_unique_and_match_serde() {
    assert_eq!(AchievementId::ALL.len(), 16);
    let mut seen_slugs = HashSet::new();
    let mut seen_bits = 0_u32;
    for (idx, id) in AchievementId::ALL.into_iter().enumerate() {
        let expected_bit = 1_u32 << idx;
        assert_eq!(id.bit(), expected_bit, "wrong bit for {id:?}");
        assert_eq!(seen_bits & expected_bit, 0, "duplicate bit for {id:?}");
        seen_bits |= expected_bit;

        let slug = id.slug();
        assert!(seen_slugs.insert(slug), "duplicate slug {slug}");
        let serialized = serde_json::to_string(&id).unwrap();
        assert_eq!(serialized, format!("\"{slug}\""));
        let round_trip: AchievementId = serde_json::from_str(&serialized).unwrap();
        assert_eq!(round_trip, id);
    }
    assert_eq!(seen_bits, (1_u32 << 16) - 1);
    assert_eq!(AchievementId::RentShark25.slug(), "rent_shark_25");
}

#[test]
fn wave13_achievements_unlock_and_persist_without_sandbox_leak() {
    let mut state = SimState::new_game(Archetype::RentShark, 2027);
    assert_eq!(state.achievements.unlocked_mask, 0);
    assert_core_progression_achievements(&mut state);
    let mut restored = assert_finance_and_persistence(&mut state);
    assert_remaining_and_end_state_achievements(&mut restored);

    let mut tenant_state = SimState::new_game(Archetype::RentShark, 2028);
    let ts_id = tenant_state.grid.building_at(6, 6).unwrap().id.0;
    tenant_state.unlock_stage = 2;
    tenant_state
        .apply_command(SimCommand::SetTenantGroup {
            id: ts_id,
            group: TenantGroup::Creatives,
        })
        .unwrap();
    assert!(has_bit(
        tenant_state.achievements.unlocked_mask,
        AchievementId::OatMilkWave
    ));

    let mut sandbox = SimState::new_sandbox(Archetype::RentShark, 99);
    let sb_house = sandbox.grid.building_at(6, 6).unwrap().id.0;
    sandbox
        .apply_command(SimCommand::SetRentTier {
            id: sb_house,
            tier: RentTier::Shark,
        })
        .unwrap();
    sandbox
        .apply_command(SimCommand::MergePreviewOrExec {
            x: 6,
            z: 5,
            w: 2,
            h: 1,
        })
        .unwrap();
    sandbox.step_fast_month();
    assert_eq!(sandbox.achievements.unlocked_mask, 0);

    let mut title = SimState::new_title(7);
    title.offshore_eur = 200_000;
    title
        .apply_command(SimCommand::SetSpeed { speed: 1 })
        .unwrap();
    assert_eq!(title.achievements.unlocked_mask, 0);

    restored.apply_command(SimCommand::Restart).unwrap();
    assert_eq!(restored.achievements.unlocked_mask, 0);
    assert_eq!(restored.achievements.loans_taken, 0);
    assert_eq!(restored.achievements.merges_completed, 0);
}

#[test]
fn wave13_court_legal_scandal_below_inspect_and_loan_updates_net() {
    let case = build_court_case(
        "Altbau (6, 6)",
        CourtCaseInput {
            building_id: BuildingId(1),
            senate_approval: 50.0,
            eigenbedarf_express: false,
            archetype: Archetype::RentShark,
            judge_quirk: JudgeQuirk::CharlottenburgLandlord,
            cousin_claims_used: 0,
            building_condition_pct: 95,
        },
    );
    let legal = case
        .claims
        .iter()
        .find(|c| c.id == "eigenbedarf_cousin")
        .unwrap();
    let inspect = case
        .claims
        .iter()
        .find(|c| c.id == "brandschutz_gutachten")
        .unwrap();
    assert!((legal.scandal_delta - 2.0).abs() < f32::EPSILON);
    assert!((inspect.scandal_delta - 4.0).abs() < f32::EPSILON);
    assert!(legal.scandal_delta < inspect.scandal_delta);

    let mut state = SimState::new_sandbox(Archetype::RentShark, 404);
    state.unlock_stage = 4;
    state.market_phase = MarketPhase::Boom;
    state.recompute_derived();
    let before = state.build_hud_snapshot(ViewSnapshotMeta::default());
    let amount = state.loan_limit_eur.min(20_000);
    assert!(amount > 0);
    state
        .apply_command(SimCommand::TakeLoan { amount_eur: amount })
        .unwrap();
    let after_take = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert!(after_take.monthly_debt_service_eur > 0);
    assert_eq!(
        after_take.monthly_net_eur,
        before.monthly_net_eur - after_take.monthly_debt_service_eur
    );

    state
        .apply_command(SimCommand::RepayLoan { amount_eur: amount })
        .unwrap();
    let after_repay = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(after_repay.monthly_debt_service_eur, 0);
    assert_eq!(after_repay.monthly_net_eur, before.monthly_net_eur);
}

#[test]
fn wave28_mutators_zinsschock_and_rival_blitz() {
    use crate::{RunMutator, ScenarioId};

    // 1. Zinsschock stays locked in RateHike even during Stage 1 months.
    let mut z = SimState::new_title(2027);
    z.apply_command(SimCommand::StartGame {
        archetype: Archetype::RentShark,
        seed: 2027,
        sandbox: false,
        scenario: ScenarioId::KreuzKiez,
        mutator: RunMutator::Zinsschock,
    })
    .unwrap();
    z.step_fast_month();
    z.step_fast_month();
    assert_eq!(
        z.market_phase,
        MarketPhase::RateHike,
        "Zinsschock must not reset to Boom during Stages 1-3"
    );

    // 2. RivalBlitz runs ImmoRex AG AI from Month 1 even at Stage 1.
    let mut rb = SimState::new_title(7);
    rb.apply_command(SimCommand::StartGame {
        archetype: Archetype::RentShark,
        seed: 7,
        sandbox: false,
        scenario: ScenarioId::KreuzKiez,
        mutator: RunMutator::RivalBlitz,
    })
    .unwrap();
    rb.rival_cash_eur = 80_000;
    for _ in 0..8 {
        rb.step_fast_month();
    }
    assert!(
        rb.rival_buildings > 2,
        "RivalBlitz must expand ImmoRex AG during early stages (got {})",
        rb.rival_buildings
    );
}

#[test]
fn wave28_sell_exploit_kiez_maezen_and_investor_rebate_cap() {
    use crate::{
        BoardroomPivotId, BuildingCondition, BuildingKind, BuildingOwner, DisasterKind, FactionId,
        TenantGroup, TileCoord,
    };

    // 3. Selling non-residential venues/infra back to Neutral is blocked, and Bubble resale never
    //    exceeds 90% of effective discounted build+renovate cost.
    let mut s = SimState::new_sandbox(Archetype::RentShark, 2027);
    s.market_phase = MarketPhase::Bubble;
    s.planner.city_charter_active = true;
    let park_coord = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| s.grid.check_placement(BuildingKind::CityPark, c).valid)
        .unwrap();
    let park_id = s
        .grid
        .try_place_internal(BuildingKind::CityPark, park_coord, 0, 0)
        .unwrap();
    s.grid.building_mut(park_id).unwrap().owner = BuildingOwner::Player;
    assert!(
        s.apply_command(SimCommand::SellBuilding { id: park_id.0 })
            .is_err(),
        "non-residential amenities must not be sellable back to Neutral"
    );
    let neubau_coord = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| s.grid.check_placement(BuildingKind::Neubau, c).valid)
        .unwrap();
    let neubau_id = s
        .grid
        .try_place_internal(BuildingKind::Neubau, neubau_coord, 0, 0)
        .unwrap();
    s.grid.building_mut(neubau_id).unwrap().owner = BuildingOwner::Player;
    let build_cost = s.effective_build_cost_eur(BuildingKind::Neubau);
    let refund = s.player_sell_refund(s.grid.building(neubau_id).unwrap());
    assert!(
        refund < build_cost,
        "Bubble resale refund ({refund}) must stay strictly below build cost ({build_cost})"
    );

    // 4. KiezMaezen protects Locals from SquatterWave while still allowing PipeBurstRain.
    let mut km = SimState::new_sandbox(Archetype::RentShark, 99);
    km.planner.pivots_mask |= BoardroomPivotId::KiezMaezen.mask_bit();
    for b in &mut km.grid.buildings {
        if b.owner == BuildingOwner::Player && b.kind.is_residential() {
            b.tenant_group = TenantGroup::Locals;
            b.condition = BuildingCondition::Normal;
        }
    }
    km.trigger_disaster(DisasterKind::SquatterWave);
    assert!(
        km.grid
            .buildings
            .iter()
            .all(|b| b.condition != BuildingCondition::Squatted),
        "KiezMaezen must shield Locals from SquatterWave"
    );
    km.trigger_disaster(DisasterKind::PipeBurstRain);
    assert!(
        km.grid
            .buildings
            .iter()
            .any(|b| b.condition == BuildingCondition::PipeBurst),
        "KiezMaezen must not shield Locals from PipeBurstRain"
    );

    // 5. Investor Pitch rebate is capped strictly below lobby cost (no infinite-money printer).
    let mut inv = SimState::new_sandbox(Archetype::SubsidyBaron, 123);
    inv.cash_eur = 20_000;
    inv.loan_balance_eur = 400_000;
    inv.monthly_interest_eur = 9_000;
    let cash_before = inv.cash_eur;
    inv.apply_command(SimCommand::LobbyFaction {
        faction: FactionId::Investors,
    })
    .unwrap();
    assert!(
        inv.cash_eur < cash_before,
        "Investor lobbying must have a real net cash outlay even with huge interest"
    );
}

#[test]
fn wave30_new_dilemmas_and_sandbox_playground_tools() {
    use crate::{DILEMMA_COUNT, DILEMMAS, SandboxActionKind};

    // 1. All 30 Berlin dilemmas exist with unique IDs.
    assert_eq!(DILEMMA_COUNT, 30);
    let mut ids: Vec<&str> = DILEMMAS.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 30, "all 30 dilemma IDs must be unique");
    assert!(ids.contains(&"ber_luggage_vault"));
    assert!(ids.contains(&"balcony_vs_bass"));
    assert!(ids.contains(&"ubahn_tunnel_crack"));

    // 2. SandboxAction is strictly rejected in standard gameplay.
    let mut std_run = SimState::new_game(Archetype::RentShark, 2027);
    assert!(
        std_run
            .apply_command(SimCommand::SandboxAction {
                action: SandboxActionKind::AddCash,
            })
            .is_err(),
        "SandboxAction must be rejected outside sandbox mode"
    );

    // 3. SandboxAction works cleanly in sandbox mode (cash, calm, market cycle, masterplan, chaos).
    let mut sb = SimState::new_sandbox(Archetype::RentShark, 2027);
    let cash0 = sb.cash_eur;
    sb.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::AddCash,
    })
    .unwrap();
    assert_eq!(sb.cash_eur, cash0 + 100_000);

    sb.politics.referendum_pct = 78.0;
    sb.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::CalmCity,
    })
    .unwrap();
    assert!(sb.politics.referendum_pct < 0.01);

    let phase0 = sb.market_phase;
    sb.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::CycleMarket,
    })
    .unwrap();
    assert_ne!(sb.market_phase, phase0);

    sb.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::UnlockMasterplan,
    })
    .unwrap();
    assert!(sb.reserve_annexed);
    assert!(sb.planner.east_bridge_built);
    assert!(sb.planner.city_charter_active);

    sb.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::TriggerChaos,
    })
    .unwrap();
    assert!(sb.active_dilemma.is_some() || sb.active_disaster.is_some());
}

#[test]
fn wave31_superblock_resale_airbnb_penalties_and_sandbox_plaza() {
    use crate::{BuildingKind, BuildingOwner, RentTier, SandboxActionKind, TerrainKind};

    // 1. Merged 2x1 superblock resale refund is based on full 38k value (~28.5k), not 19.8k clamp.
    let mut s = SimState::new_sandbox(Archetype::RentShark, 2027);
    s.market_phase = MarketPhase::Boom;
    let mut b = s
        .grid
        .buildings
        .iter()
        .find(|x| x.owner == BuildingOwner::Player && x.kind.is_residential())
        .unwrap()
        .clone();
    b.kind = BuildingKind::Superblock2x1;
    b.w = 2;
    b.h = 1;
    b.luxury = false;
    let refund = s.player_sell_refund(&b);
    assert_eq!(
        refund, 29_925,
        "2x1 superblock Boom resale (75% of 38k * 105% Boom) must be 29,925 EUR"
    );

    // 2. Airbnb with Shark + Cut Heat incurs real unrest and occupancy penalties.
    let pid = s
        .grid
        .buildings
        .iter()
        .find(|x| x.owner == BuildingOwner::Player && x.kind.is_residential() && !x.has_oma_erna)
        .unwrap()
        .id;
    {
        let bldg = s.grid.building_mut(pid).unwrap();
        bldg.vacation_rental = true;
        bldg.rent_tier = RentTier::Fair;
        bldg.heat_throttled = false;
    }
    s.recompute_derived();
    let u_fair = s.grid.building(pid).unwrap().local_unrest;
    {
        let bldg = s.grid.building_mut(pid).unwrap();
        bldg.rent_tier = RentTier::Shark;
        bldg.heat_throttled = true;
    }
    s.recompute_derived();
    let u_harsh = s.grid.building(pid).unwrap().local_unrest;
    assert!(
        u_harsh > u_fair + 10.0,
        "Airbnb Shark + Cut Heat must add real unrest: fair={u_fair}, harsh={u_harsh}"
    );
    s.step_fast_month();
    assert!(
        s.grid.building(pid).unwrap().occupancy_pct <= 80,
        "Airbnb with Cut Heat must suffer tourist occupancy drop"
    );

    // 3. Sandbox UnlockMasterplan preserves the Rathaus forecourt plaza at (8, 6) & (9, 6).
    s.apply_command(SimCommand::SandboxAction {
        action: SandboxActionKind::UnlockMasterplan,
    })
    .unwrap();
    assert_eq!(s.grid.tile(8, 6).unwrap().terrain, TerrainKind::Park);
    assert_eq!(s.grid.tile(9, 6).unwrap().terrain, TerrainKind::Park);
}

#[test]
fn wave34_auction_dossier_and_lage_location_tiers() {
    use crate::{BuildingKind, LocationTier};

    // 1. LocationTier classifies Spree/Park/U-Bahn prime spots above smoggy/low-willingness lots.
    assert_eq!(LocationTier::classify(29.0, 1 << 0), LocationTier::Prime);
    assert_eq!(
        LocationTier::classify(23.0, (1 << 0) | (1 << 1)),
        LocationTier::Prime
    );
    assert_eq!(LocationTier::classify(17.5, 1 << 3), LocationTier::Good);
    assert_eq!(LocationTier::classify(15.0, 1 << 4), LocationTier::Simple);
    assert_eq!(LocationTier::classify(12.0, 0), LocationTier::Simple);

    // 2. Active Zwangsversteigerung snapshot exposes building kind, units, market value, est rent & Lage.
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.auction_cooldown_months = 0;
    state.active_dilemma = None;
    state.active_court = None;
    for _ in 0..8 {
        if state.active_auction.is_some() {
            break;
        }
        state.step_fast_month();
    }
    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    let auc = snap
        .active_auction
        .expect("sandbox should spawn a Zwangsversteigerung auction");
    assert!(matches!(
        auc.building_kind,
        BuildingKind::Altbau | BuildingKind::Plattenbau
    ));
    assert!(auc.units >= 6, "auctioned housing must report unit count");
    assert!(
        auc.market_value_eur > 0,
        "auctioned housing must expose market value"
    );
    assert!(
        auc.est_monthly_rent_eur > 0,
        "auctioned housing must expose estimated monthly rent"
    );
    assert!(auc.willingness_eur_sqm > 0.0);
}

#[test]
fn wave35_commercial_shop_income_and_cash_front_laundering() {
    use crate::{BuildingKind, BuildingOwner, TileCoord};

    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 2027);
    let lot = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| state.grid.check_placement(BuildingKind::Spaeti, c).valid)
        .unwrap();
    let spaeti_id = state
        .grid
        .try_place_internal(BuildingKind::Spaeti, lot, 0, 0)
        .unwrap();
    state.grid.building_mut(spaeti_id).unwrap().owner = BuildingOwner::Player;
    state.recompute_derived();

    let base_income = state.grid.building(spaeti_id).unwrap().monthly_rent_eur;
    assert!(
        base_income > 0,
        "player Spaeti must earn commercial lease income (got {base_income})"
    );

    // Toggle Nur Barzahlung (Geldwaesche) on the Spaeti -> +75% income & monthly offshore laundering.
    state
        .apply_command(SimCommand::ToggleCashFront { id: spaeti_id.0 })
        .unwrap();
    let front_income = state.grid.building(spaeti_id).unwrap().monthly_rent_eur;
    assert!(
        front_income > base_income + 100,
        "cash_front must significantly boost shop income: base={base_income}, front={front_income}"
    );
    let offshore_before = state.offshore_eur;
    let scandal_before = state.politics.scandal_pct;
    state.step_fast_month();
    assert!(
        state.offshore_eur >= offshore_before + 550,
        "cash_front Spaeti must launder +550 EUR/mo into Zurich vault"
    );
    assert!(state.politics.scandal_pct > scandal_before);

    // Residential buildings must reject ToggleCashFront.
    let res_id = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == BuildingOwner::Player && b.kind.is_residential())
        .unwrap()
        .id;
    assert!(
        state
            .apply_command(SimCommand::ToggleCashFront { id: res_id.0 })
            .is_err()
    );
}

#[test]
fn wave37_sell_commercial_shop_returns_to_neutral() {
    use crate::{BuildingKind, BuildingOwner, TileCoord};

    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 2027);
    state.market_phase = MarketPhase::Bubble;
    let m_lot = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| {
            state
                .grid
                .check_placement(BuildingKind::MatchaBistro, c)
                .valid
        })
        .unwrap();
    let matcha_id = state
        .grid
        .try_place_internal(BuildingKind::MatchaBistro, m_lot, 0, 0)
        .unwrap();
    {
        let m = state.grid.building_mut(matcha_id).unwrap();
        m.owner = BuildingOwner::Player;
        m.cash_front = true;
    }
    state.recompute_derived();
    let hype_before = state.grid.tile(m_lot.x, m_lot.z).unwrap().hype;
    let income_before = state.economy.monthly_income_eur;
    let upkeep_before = state.economy.monthly_upkeep_eur;

    let build_cost = state.effective_build_cost_eur(BuildingKind::MatchaBistro);
    let refund = state.player_sell_refund(state.grid.building(matcha_id).unwrap());
    assert!(refund > 0 && refund < build_cost);

    let cash_pre = state.cash_eur;
    state
        .apply_command(SimCommand::SellBuilding { id: matcha_id.0 })
        .unwrap();
    assert_eq!(state.cash_eur, cash_pre + refund);

    let sold = state
        .grid
        .building(matcha_id)
        .expect("sold MatchaBistro must remain standing on the street");
    assert_eq!(sold.owner, BuildingOwner::Neutral);
    assert!(!sold.cash_front);
    assert_eq!(sold.monthly_rent_eur, 0);
    assert!(
        state.economy.monthly_income_eur < income_before,
        "selling MatchaBistro must remove its revenue from player monthly income"
    );
    assert!(
        state.economy.monthly_upkeep_eur < upkeep_before,
        "selling MatchaBistro must remove its upkeep from player monthly expenses"
    );
    let hype_after = state.grid.tile(m_lot.x, m_lot.z).unwrap().hype;
    assert!(
        (hype_after - hype_before).abs() < 0.01,
        "sold MatchaBistro must keep its neighborhood hype aura (before={hype_before}, after={hype_after})"
    );

    // Can also be bought back cleanly as a Neutral venue, strictly above resale refund.
    let buyback = state.neutral_buy_price(BuildingKind::MatchaBistro, false);
    assert!(buyback > refund);
    state
        .apply_command(SimCommand::BuyNeutral { id: matcha_id.0 })
        .unwrap();
    assert_eq!(
        state.grid.building(matcha_id).unwrap().owner,
        BuildingOwner::Player
    );
}

#[test]
fn wave38_polizeiwache_snapshot_and_discounted_police_gala() {
    use crate::{BuildingKind, BuildingOwner, ProtestMethod, TileCoord};

    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.active_protest_count = 3;
    state.cash_eur = 2_200;

    // Without a Polizeiwache, PoliceGala costs 3,200 EUR -> rejected at 2,200 EUR.
    let snap0 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap0.polizeiwache_count, 0);
    assert!(
        state
            .apply_command(SimCommand::ResolveProtest {
                method: ProtestMethod::PoliceGala,
            })
            .is_err()
    );

    // Building a player Polizeiwache drops PoliceGala to 2,000 EUR and clears all 3 protests.
    let lot = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| {
            state
                .grid
                .check_placement(BuildingKind::Polizeiwache, c)
                .valid
        })
        .unwrap();
    let pid = state
        .grid
        .try_place_internal(BuildingKind::Polizeiwache, lot, 0, 0)
        .unwrap();
    state.grid.building_mut(pid).unwrap().owner = BuildingOwner::Player;
    state.recompute_derived();

    let snap1 = state.build_hud_snapshot(ViewSnapshotMeta::default());
    assert_eq!(snap1.polizeiwache_count, 1);
    state
        .apply_command(SimCommand::ResolveProtest {
            method: ProtestMethod::PoliceGala,
        })
        .unwrap();
    assert_eq!(state.cash_eur, 200);
    assert_eq!(state.active_protest_count, 0);
}

#[test]
fn wave39_cash_front_endless_cap_and_before_vote_day() {
    use crate::{BuildingKind, BuildingOwner, GamePhase, TileCoord};

    // 1. Endless vault > 500k EUR is NEVER truncated back to 500k by cash-front laundering.
    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 2027);
    state.phase = GamePhase::Endless;
    state.offshore_eur = 620_000;
    let lot = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| state.grid.check_placement(BuildingKind::Spaeti, c).valid)
        .unwrap();
    let sid = state
        .grid
        .try_place_internal(BuildingKind::Spaeti, lot, 0, 0)
        .unwrap();
    {
        let b = state.grid.building_mut(sid).unwrap();
        b.owner = BuildingOwner::Player;
        b.cash_front = true;
    }
    state.step_fast_month();
    assert!(
        state.offshore_eur >= 620_000,
        "Endless offshore vault ({}) must never be truncated below 620,000 EUR",
        state.offshore_eur
    );

    // 2. Laundering runs before Vote Day resolves inside step_v5_month.
    let mut v = SimState::new_sandbox(Archetype::RentShark, 2027);
    let vlot = (0..20_u8)
        .flat_map(|z| (0..20_u8).map(move |x| TileCoord::new(x, z)))
        .find(|&c| v.grid.check_placement(BuildingKind::Spaeti, c).valid)
        .unwrap();
    let vsid = v
        .grid
        .try_place_internal(BuildingKind::Spaeti, vlot, 0, 0)
        .unwrap();
    {
        let b = v.grid.building_mut(vsid).unwrap();
        b.owner = BuildingOwner::Player;
        b.cash_front = true;
    }
    v.offshore_eur = 10_000;
    v.politics.referendum_pct = 85.0;
    v.referendum_countdown_months = Some(1);
    v.step_fast_month();
    assert!(
        v.offshore_eur >= 10_550,
        "cash-front laundering must credit offshore_eur before Vote Day ends the run (got {})",
        v.offshore_eur
    );
}

#[test]
fn wave39_auction_blocks_direct_buy_neutral_and_honest_coop_fair_preview() {
    use crate::SimError;

    // 1. Direct BuyNeutral on an actively auctioned house is rejected.
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.cash_eur = 200_000;
    state.auction_cooldown_months = 0;
    state.active_dilemma = None;
    state.active_court = None;
    for _ in 0..8 {
        if state.active_auction.is_some() {
            break;
        }
        state.step_fast_month();
    }
    let auc_id = state
        .active_auction
        .as_ref()
        .expect("active auction expected")
        .building_id
        .0;
    let err = state
        .apply_command(SimCommand::BuyNeutral { id: auc_id })
        .expect_err("BuyNeutral must be rejected while building is in active auction");
    assert_eq!(err, SimError::InvalidCommand("building_in_active_auction"));

    // 2. HonestCoop auction dossier previews Fair rent (matching its RentTier::Fair cap).
    let mut coop = SimState::new_sandbox(Archetype::HonestCoop, 2027);
    coop.auction_cooldown_months = 0;
    coop.active_dilemma = None;
    coop.active_court = None;
    for _ in 0..8 {
        if coop.active_auction.is_some() {
            break;
        }
        coop.step_fast_month();
    }
    let auc_bldg_id = coop.active_auction.as_ref().unwrap().building_id;
    coop.selected_building = Some(auc_bldg_id);
    let snap = coop.build_hud_snapshot(ViewSnapshotMeta::default());
    let auc_snap = snap.active_auction.expect("coop auction snapshot");
    let sel_snap = snap.selected.expect("selected auctioned house");
    assert_eq!(
        auc_snap.est_monthly_rent_eur, sel_snap.rent_preview_fair,
        "HonestCoop auction preview must use Fair rent, not Greedy"
    );
}
