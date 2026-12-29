//! Wave 15 Tropico faction lobbying, *Amtsgericht* judge quirks, achievement pacing,
//! bespoke `HonestCoop` bankruptcy headline, and subsidy audit teeth tests.

use crate::{
    AchievementId, AdvisorId, Archetype, AudioCue, BuildingCondition, CourtCaseInput,
    FACTION_LOBBY_COOLDOWN_MONTHS, FactionId, GamePhase, JudgeQuirk, SimCommand, SimError,
    SimState, ToastSeverity, ToolMode, ViewSnapshotMeta,
    events::build_court_case,
    faction_lobby_cost_eur,
    ids::BuildingId,
    judge_quirk_for_case,
    politics::{PoliticsMonthInput, PoliticsState},
};

fn has_bit(mask: u32, id: AchievementId) -> bool {
    (mask & id.bit()) != 0
}

fn assert_all_four_lobby_effects(state: &mut SimState) {
    // 1. Tenants: +12 Tenants, -3 Investors, -5 Referendum, +2 Scandal, +4% weakest occupancy.
    let t0 = state.politics.approval(FactionId::Tenants);
    let inv0 = state.politics.approval(FactionId::Investors);
    if let Some(bldg) = state
        .grid
        .buildings
        .iter_mut()
        .find(|b| b.owner == crate::BuildingOwner::Player && b.kind.is_residential())
    {
        bldg.occupancy_pct = 70;
    }
    let _drained = state.drain_audio();
    state.floating_popups.clear();
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Tenants,
        })
        .unwrap();
    assert_eq!(state.cash_eur, 45_500);
    assert!((state.politics.approval(FactionId::Tenants) - (t0 + 12.0)).abs() < 1.0e-4);
    assert!((state.politics.approval(FactionId::Investors) - (inv0 - 3.0)).abs() < 1.0e-4);
    assert!((state.politics.referendum_pct - 25.0).abs() < 1.0e-4);
    assert!((state.politics.scandal_pct - 12.0).abs() < 1.0e-4);
    assert!(
        state
            .grid
            .buildings
            .iter()
            .any(|b| b.owner == crate::BuildingOwner::Player && b.occupancy_pct >= 74)
    );
    assert_eq!(state.politics.lobby_cooldown(FactionId::Tenants), 3);
    assert_eq!(
        state
            .active_banter
            .as_ref()
            .map(|b| (b.advisor, b.key.as_str())),
        Some((AdvisorId::Baerbel, "banter_lobby_tenants"))
    );
    assert!(state.floating_popups.iter().any(|p| p.text == "-€4500"));
    assert!(state.drain_audio().contains(&AudioCue::StampDecree));
    assert!(matches!(
        state.apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Tenants
        }),
        Err(SimError::InvalidCommand("lobby_cooldown"))
    ));

    // 2. Senate: +14 Senate, -2 Creatives, +6 Scandal, trims 2 mo off longest grant cooldown.
    state.politics.subsidy_cooldowns[0] = 6;
    let s0 = state.politics.approval(FactionId::Senate);
    let cr0 = state.politics.approval(FactionId::Creatives);
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Senate,
        })
        .unwrap();
    assert!((state.politics.approval(FactionId::Senate) - (s0 + 14.0)).abs() < 1.0e-4);
    assert!((state.politics.approval(FactionId::Creatives) - (cr0 - 2.0)).abs() < 1.0e-4);
    assert_eq!(state.politics.subsidy_cooldowns[0], 4);
    assert!((state.politics.scandal_pct - 18.0).abs() < 1.0e-4);
    assert_eq!(
        state
            .active_banter
            .as_ref()
            .map(|b| (b.advisor, b.key.as_str())),
        Some((AdvisorId::Faxmann, "banter_lobby_senate"))
    );
    assert!(state.drain_audio().contains(&AudioCue::StampDecree));
    assert_investors_and_creatives_lobby(state);
}

fn assert_investors_and_creatives_lobby(state: &mut SimState) {
    // 3. Investors: +12 Investors, +4 bonus_hype (<=25), -5 Tenants, +1,500 EUR debt-free rebate.
    let i0 = state.politics.approval(FactionId::Investors);
    let t1 = state.politics.approval(FactionId::Tenants);
    let cash_before_inv = state.cash_eur;
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Investors,
        })
        .unwrap();
    assert!((state.politics.approval(FactionId::Investors) - (i0 + 12.0)).abs() < 1.0e-4);
    assert!((state.politics.approval(FactionId::Tenants) - (t1 - 5.0)).abs() < 1.0e-4);
    assert_eq!(state.cash_eur, cash_before_inv - 4_500 + 1_500);
    assert!((state.bonus_hype - 4.0).abs() < 1.0e-4);
    assert_eq!(
        state
            .active_banter
            .as_ref()
            .map(|b| (b.advisor, b.key.as_str())),
        Some((AdvisorId::Hebel, "banter_lobby_investors"))
    );
    assert!(state.drain_audio().contains(&AudioCue::CoinPayout));

    // 4. Creatives: +14 Creatives, -2 Senate, +6 bonus_hype (<=25), +3 Referendum, +5% condition.
    state.bonus_hype = 22.0;
    let c0 = state.politics.approval(FactionId::Creatives);
    let s1 = state.politics.approval(FactionId::Senate);
    let r0 = state.politics.referendum_pct;
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Creatives,
        })
        .unwrap();
    assert!((state.politics.approval(FactionId::Creatives) - (c0 + 14.0)).abs() < 1.0e-4);
    assert!((state.politics.approval(FactionId::Senate) - (s1 - 2.0)).abs() < 1.0e-4);
    assert!((state.bonus_hype - 25.0).abs() < 1.0e-4);
    assert!((state.politics.referendum_pct - (r0 + 3.0)).abs() < 1.0e-4);
    assert_eq!(
        state
            .active_banter
            .as_ref()
            .map(|b| (b.advisor, b.key.as_str())),
        Some((AdvisorId::Matti, "banter_lobby_creatives"))
    );
    assert!(state.drain_audio().contains(&AudioCue::BuildPlace));
}

#[test]
fn wave15_faction_lobby_effects_and_cooldown() {
    assert_eq!(FACTION_LOBBY_COOLDOWN_MONTHS, 3);
    assert_eq!(faction_lobby_cost_eur(Archetype::SubsidyBaron), 3_500);
    assert_eq!(faction_lobby_cost_eur(Archetype::RentShark), 4_500);
    assert_eq!(faction_lobby_cost_eur(Archetype::HipsterFlipper), 4_500);
    assert_eq!(faction_lobby_cost_eur(Archetype::HonestCoop), 4_500);

    let raw = r#"{"cmd":"lobby_faction","faction":"tenants"}"#;
    let parsed: SimCommand = serde_json::from_str(raw).unwrap();
    assert_eq!(
        parsed,
        SimCommand::LobbyFaction {
            faction: FactionId::Tenants
        }
    );

    let mut locked = SimState::new_game(Archetype::RentShark, 1501);
    assert!(
        locked
            .apply_command(SimCommand::LobbyFaction {
                faction: FactionId::Tenants
            })
            .is_err()
    );

    let mut state = SimState::new_game(Archetype::RentShark, 1502);
    state.unlock_stage = 4;
    state.cash_eur = 2_000;
    assert!(matches!(
        state.apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Tenants
        }),
        Err(SimError::InsufficientFunds {
            required_eur: 4_500,
            available_eur: 2_000
        })
    ));

    state.cash_eur = 50_000;
    state.politics.referendum_pct = 30.0;
    state.politics.scandal_pct = 10.0;
    state.bonus_hype = 0.0;
    assert_all_four_lobby_effects(&mut state);

    let snap = state.build_hud_snapshot(ViewSnapshotMeta::default());
    for f in &snap.factions {
        assert_eq!(f.lobby_cooldown_months, 3);
        assert_eq!(f.lobby_cost_eur, 4_500);
    }

    state.step_fast_month();
    assert_eq!(state.politics.lobby_cooldown(FactionId::Tenants), 2);
    state.step_fast_month();
    assert_eq!(state.politics.lobby_cooldown(FactionId::Tenants), 1);
    state.step_fast_month();
    assert_eq!(state.politics.lobby_cooldown(FactionId::Tenants), 0);
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Tenants,
        })
        .unwrap();
    assert_eq!(state.politics.lobby_cooldown(FactionId::Tenants), 3);
}

fn assert_court_end_to_end() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 1515);
    state.cash_eur = 80_000;
    let bid = state.grid.building_at(6, 5).unwrap().id;
    let bldg = state.grid.building_mut(bid).unwrap();
    bldg.condition = BuildingCondition::Squatted;
    bldg.condition_pct = 55;
    state.recompute_derived();

    state
        .apply_command(SimCommand::OpenCourtCase { building_id: bid.0 })
        .unwrap();
    let snap1 = state
        .build_hud_snapshot(ViewSnapshotMeta::default())
        .active_court
        .unwrap();
    assert_eq!(
        snap1.judge_quirk,
        judge_quirk_for_case(state.seed, bid, state.elapsed_months)
    );
    assert_eq!(snap1.cousin_claims_used, 0);
    assert!(snap1.hazard_bonus_active);
    let first_win = snap1.claims[0].win_pct;

    state
        .apply_command(SimCommand::ResolveCourtChoice { choice_index: 0 })
        .unwrap();
    assert_eq!(state.cousin_claims_used, 1);

    state.active_court = None;
    state.grid.building_mut(bid).unwrap().condition = BuildingCondition::Squatted;
    state
        .apply_command(SimCommand::OpenCourtCase { building_id: bid.0 })
        .unwrap();
    let snap2 = state
        .build_hud_snapshot(ViewSnapshotMeta::default())
        .active_court
        .unwrap();
    assert_eq!(snap2.cousin_claims_used, 1);
    assert_eq!(
        snap2.claims[0].win_pct,
        first_win.saturating_sub(12).max(15)
    );
}

#[test]
fn wave15_court_judge_quirk_repeat_cousin_and_hazard_bonus() {
    assert_eq!(
        serde_json::to_string(&JudgeQuirk::CharlottenburgLandlord).unwrap(),
        "\"charlottenburg_landlord\""
    );
    assert_eq!(
        serde_json::to_string(&JudgeQuirk::FireCodeStickler).unwrap(),
        "\"fire_code_stickler\""
    );
    assert_eq!(
        serde_json::to_string(&JudgeQuirk::SymposiumFan).unwrap(),
        "\"symposium_fan\""
    );
    assert_eq!(
        serde_json::to_string(&JudgeQuirk::CargoBikeActivist).unwrap(),
        "\"cargo_bike_activist\""
    );

    // Determinism and full coverage of all 4 quirks.
    let q1 = judge_quirk_for_case(2027, BuildingId(7), 12);
    let q2 = judge_quirk_for_case(2027, BuildingId(7), 12);
    assert_eq!(q1, q2);
    let mut seen = [false; 4];
    for m in 0..40_u32 {
        let idx = match judge_quirk_for_case(42, BuildingId(3), m) {
            JudgeQuirk::CharlottenburgLandlord => 0,
            JudgeQuirk::FireCodeStickler => 1,
            JudgeQuirk::SymposiumFan => 2,
            JudgeQuirk::CargoBikeActivist => 3,
        };
        seen[idx] = true;
    }
    assert!(seen.iter().all(|&ok| ok));

    // Quirk odds & scandal modifiers + base Round-1 scandal order 2.0 < 4.0 < 11.0.
    let mk = |quirk: JudgeQuirk, used: u8, cond: u8| {
        build_court_case(
            "Altbau (6, 6)",
            CourtCaseInput {
                building_id: BuildingId(1),
                senate_approval: 50.0,
                eigenbedarf_express: false,
                archetype: Archetype::RentShark,
                judge_quirk: quirk,
                cousin_claims_used: used,
                building_condition_pct: cond,
            },
        )
    };
    let landlord = mk(JudgeQuirk::CharlottenburgLandlord, 0, 90);
    assert_eq!(landlord.claims[0].win_pct, 68);
    assert_eq!(landlord.claims[1].win_pct, 76);
    assert_eq!(landlord.claims[2].win_pct, 96);
    assert!((landlord.claims[0].scandal_delta - 2.0).abs() < f32::EPSILON);
    assert!((landlord.claims[1].scandal_delta - 4.0).abs() < f32::EPSILON);
    assert!((landlord.claims[2].scandal_delta - 11.0).abs() < f32::EPSILON);
    assert!(!landlord.hazard_bonus_active);

    let fire = mk(JudgeQuirk::FireCodeStickler, 0, 90);
    assert_eq!(fire.claims[1].win_pct, 86);
    assert!((fire.claims[1].scandal_delta - 3.0).abs() < f32::EPSILON);

    let symp = mk(JudgeQuirk::SymposiumFan, 0, 90);
    assert_eq!(symp.claims[2].win_pct, 99);
    assert!((symp.claims[2].scandal_delta - 7.0).abs() < f32::EPSILON);

    let bike = mk(JudgeQuirk::CargoBikeActivist, 0, 90);
    assert_eq!(bike.claims[0].win_pct, 50);
    assert_eq!(bike.claims[1].win_pct, 71);
    assert_eq!(bike.claims[2].win_pct, 94);

    // Repeat-lie skepticism: -12% per prior cousin claim, clamped >= 15%.
    let used1 = mk(JudgeQuirk::CharlottenburgLandlord, 1, 90);
    assert_eq!(used1.claims[0].win_pct, 56);
    let used2 = mk(JudgeQuirk::CharlottenburgLandlord, 2, 90);
    assert_eq!(used2.claims[0].win_pct, 44);
    let used_many = mk(JudgeQuirk::CargoBikeActivist, 10, 90);
    assert_eq!(used_many.claims[0].win_pct, 15);

    // Neglect irony: condition < 70 grants +10% to brandschutz_gutachten & flags hazard_bonus_active.
    let neglected = mk(JudgeQuirk::CargoBikeActivist, 0, 69);
    assert!(neglected.hazard_bonus_active);
    assert_eq!(neglected.claims[1].win_pct, 81);
    let borderline = mk(JudgeQuirk::CargoBikeActivist, 0, 70);
    assert!(!borderline.hazard_bonus_active);
    assert_eq!(borderline.claims[1].win_pct, 71);

    assert_court_end_to_end();
}

#[test]
fn wave15_debt_free_requires_month_held_and_coop_bankrupt_headline() {
    let mut state = SimState::new_game(Archetype::RentShark, 1520);
    state.unlock_stage = 4;
    state.cash_eur = 100_000;
    let n76 = state.grid.building_at(7, 6).unwrap().id.0;
    state
        .apply_command(SimCommand::BuyNeutral { id: n76 })
        .unwrap();
    let n46 = state.grid.building_at(4, 6).unwrap().id.0;
    state
        .apply_command(SimCommand::BuyNeutral { id: n46 })
        .unwrap();
    state.recompute_derived();
    assert!(state.loan_limit_eur >= 10_000);

    // Same-tick borrow + repay MUST NOT unlock DebtFree.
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
    state
        .apply_command(SimCommand::RepayLoan { amount_eur: 10_000 })
        .unwrap();
    assert_eq!(state.loan_balance_eur, 0);
    assert_eq!(state.achievements.loan_months_held, 0);
    assert!(!has_bit(
        state.achievements.unlocked_mask,
        AchievementId::DebtFree
    ));

    // Holding a loan across one completed month then repaying unlocks DebtFree.
    state
        .apply_command(SimCommand::TakeLoan { amount_eur: 10_000 })
        .unwrap();
    state.step_fast_month();
    assert_eq!(state.achievements.loan_months_held, 1);
    state
        .apply_command(SimCommand::RepayLoan { amount_eur: 10_000 })
        .unwrap();
    assert_eq!(state.loan_balance_eur, 0);
    assert!(has_bit(
        state.achievements.unlocked_mask,
        AchievementId::DebtFree
    ));

    // KiezCollector requires 5 non-road player buildings (not 3 or 4).
    let mut kc = SimState::new_game(Archetype::RentShark, 1521);
    kc.unlock_stage = 3;
    kc.cash_eur = 200_000;
    for (x, z) in [(6_u8, 5_u8), (4, 4), (3, 5)] {
        kc.apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
        kc.apply_command(SimCommand::TileAction { x, z }).unwrap();
    }
    assert_eq!(kc.grid.count_player_non_road(), 4);
    assert!(!has_bit(
        kc.achievements.unlocked_mask,
        AchievementId::KiezCollector
    ));
    kc.apply_command(SimCommand::SetTool {
        tool: ToolMode::BuildNeubau,
    })
    .unwrap();
    kc.apply_command(SimCommand::TileAction { x: 8, z: 2 })
        .unwrap();
    assert_eq!(kc.grid.count_player_non_road(), 5);
    assert!(has_bit(
        kc.achievements.unlocked_mask,
        AchievementId::KiezCollector
    ));

    // HonestCoop bankruptcy emits bespoke defeat_bankrupt_coop headline; other archetypes keep defeat_bankrupt.
    let mut coop = SimState::new_game(Archetype::HonestCoop, 1522);
    coop.cash_eur = -150_000;
    for _ in 0..6 {
        if coop.phase != GamePhase::Playing {
            break;
        }
        coop.step_fast_month();
    }
    assert_eq!(coop.phase, GamePhase::DefeatBankrupt);
    let coop_news = coop.newspaper.as_ref().unwrap();
    assert_eq!(coop_news.headline_key, "defeat_bankrupt_coop");
    assert_eq!(coop_news.sub_key, "defeat_bankrupt_coop");
    assert!(has_bit(
        coop.achievements.unlocked_mask,
        AchievementId::BankruptSaint
    ));

    let mut shark = SimState::new_game(Archetype::RentShark, 1522);
    shark.cash_eur = -150_000;
    for _ in 0..6 {
        if shark.phase != GamePhase::Playing {
            break;
        }
        shark.step_fast_month();
    }
    assert_eq!(shark.phase, GamePhase::DefeatBankrupt);
    let shark_news = shark.newspaper.as_ref().unwrap();
    assert_eq!(shark_news.headline_key, "defeat_bankrupt");
    assert_eq!(shark_news.sub_key, "defeat_bankrupt");
}

#[test]
fn wave15_subsidy_audit_teeth_and_high_scandal_drift() {
    // Low scandal (< 52) never triggers audit clawback.
    for seed in 0..30_u64 {
        let mut s = SimState::new_game(Archetype::SubsidyBaron, seed);
        s.unlock_stage = 4;
        s.politics.scandal_pct = 51.0;
        let cash_pre = s.cash_eur;
        s.apply_command(SimCommand::ClaimSubsidy {
            subsidy_id: String::from("klima_fassade"),
        })
        .unwrap();
        assert_eq!(s.cash_eur, cash_pre + 5_460);
        assert!(!s.toasts.iter().any(|t| t.key == "subsidy_audit_hit"));
    }

    // High scandal (>= 52) triggers Rechnungshof-Pruefung 45% clawback on ~35% of seeds.
    let mut saw_audit = false;
    for seed in 0..40_u64 {
        let mut s = SimState::new_game(Archetype::SubsidyBaron, seed);
        s.unlock_stage = 5;
        s.politics.scandal_pct = 55.0;
        s.politics.referendum_pct = 20.0;
        let cash_pre = s.cash_eur;
        let _drained = s.drain_audio();
        s.apply_command(SimCommand::ClaimSubsidy {
            subsidy_id: String::from("klima_fassade"),
        })
        .unwrap();
        if let Some(toast) = s.toasts.iter().find(|t| t.key == "subsidy_audit_hit") {
            saw_audit = true;
            let expected_clawback = (5_460 * 4_500 + 5_000) / 10_000;
            assert_eq!(toast.severity, ToastSeverity::Warning);
            assert_eq!(toast.param_i64, -expected_clawback);
            assert_eq!(s.cash_eur, cash_pre + (5_460 - expected_clawback));
            assert!((s.politics.referendum_pct - 25.0).abs() < 1.0e-4);
            assert_eq!(
                s.active_banter
                    .as_ref()
                    .map(|b| (b.advisor, b.key.as_str())),
                Some((AdvisorId::Faxmann, "banter_subsidy_audit"))
            );
            assert!(s.drain_audio().contains(&AudioCue::DisasterAlert));
            break;
        }
    }
    assert!(
        saw_audit,
        "expected at least one subsidy audit across 40 seeds"
    );

    // Politics monthly step adds extra +0.8 referendum drift and -1.2 Senate approval when scandal >= 65.
    let input = PoliticsMonthInput {
        archetype: Archetype::RentShark,
        month_number: 6,
        avg_unrest_pct: 40.0,
        avg_hype_pct: 40.0,
        avg_rent_eur_sqm: 18.0,
        squatted_count: 0,
        active_protest_count: 0,
        creative_venue_count: 0,
        vacation_scandal_delta: 0.0,
        referendum_mult: 1.0,
        kiez_creatives_drain: 0.0,
        kiez_investors_delta: 0.0,
        has_oma_erna: false,
    };
    let mut below = PoliticsState::new_for_archetype(Archetype::RentShark);
    below.scandal_pct = 64.9;
    below.referendum_pct = 20.0;
    below.step_month(input);

    let mut above = PoliticsState::new_for_archetype(Archetype::RentShark);
    above.scandal_pct = 65.0;
    above.referendum_pct = 20.0;
    above.step_month(input);

    assert!(above.referendum_pct - below.referendum_pct >= 0.79);
    assert!(below.approval(FactionId::Senate) - above.approval(FactionId::Senate) >= 1.19);
}

#[test]
fn continue_endless_works_for_all_three_victory_endings() {
    for victory_phase in [
        GamePhase::Victory,
        GamePhase::VictoryOffshore,
        GamePhase::VictorySaint,
    ] {
        let mut state = SimState::new_game(Archetype::RentShark, 2027);
        state.phase = victory_phase;
        state.newspaper = Some(crate::NewspaperSnapshot {
            headline_key: "victory_headline".to_owned(),
            sub_key: "victory_subhead".to_owned(),
            final_net_worth: 500_000,
            final_rent: 24.0,
            months_survived: 36,
            superblocks: 2,
            subsidies_claimed: 1,
        });
        let _drained = state.drain_audio();
        state
            .apply_command(SimCommand::ContinueEndless)
            .expect("ContinueEndless must succeed for every victory phase");
        assert_eq!(state.phase, GamePhase::Endless);
        assert!(state.newspaper.is_none());
        assert!(state.drain_audio().contains(&AudioCue::UiClick));
    }

    for invalid_phase in [
        GamePhase::Title,
        GamePhase::Playing,
        GamePhase::Endless,
        GamePhase::DefeatExpropriated,
        GamePhase::DefeatBankrupt,
    ] {
        let mut state = SimState::new_game(Archetype::RentShark, 2027);
        state.phase = invalid_phase;
        assert!(matches!(
            state.apply_command(SimCommand::ContinueEndless),
            Err(SimError::InvalidPhase)
        ));
    }
}

#[test]
fn wave19_street_gentrification_flip_converts_spaeti_to_matcha() {
    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 2027);
    let initial_spaetis = state
        .grid
        .buildings
        .iter()
        .filter(|b| {
            b.owner == crate::BuildingOwner::Neutral && b.kind == crate::BuildingKind::Spaeti
        })
        .count();
    assert!(initial_spaetis > 0, "sandbox must contain a neutral Spaeti");
    let initial_matchas = state.grid.count_kind(crate::BuildingKind::MatchaBistro);
    let cr0 = state.politics.approval(FactionId::Creatives);
    let inv0 = state.politics.approval(FactionId::Investors);
    let ref0 = state.politics.referendum_pct;

    assert!(state.try_flip_neutral_spaeti_to_matcha(None));
    let after_spaetis = state
        .grid
        .buildings
        .iter()
        .filter(|b| {
            b.owner == crate::BuildingOwner::Neutral && b.kind == crate::BuildingKind::Spaeti
        })
        .count();
    assert_eq!(after_spaetis, initial_spaetis - 1);
    assert_eq!(
        state.grid.count_kind(crate::BuildingKind::MatchaBistro),
        initial_matchas + 1
    );
    assert!((state.politics.approval(FactionId::Creatives) - (cr0 - 3.0)).abs() < 1.0e-4);
    assert!((state.politics.approval(FactionId::Investors) - (inv0 + 2.0)).abs() < 1.0e-4);
    assert!((state.politics.referendum_pct - (ref0 + 1.5)).abs() < 1.0e-4);
    assert!(
        state
            .floating_popups
            .iter()
            .any(|p| p.text == "OAT-MILK FLIP!")
    );
}

#[test]
fn wave20_tempelhof_reserve_blocks_build_until_senate_rezoning_then_allows_roads() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    assert_eq!(state.grid.tiles.len(), crate::TILE_COUNT);
    assert_eq!(
        state.grid.tile(8, 17).unwrap().terrain,
        crate::TerrainKind::Reserve
    );
    // Building directly on Tempelhofer Feld before Senate rezoning fails.
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    assert!(
        state
            .apply_command(SimCommand::TileAction { x: 8, z: 17 })
            .is_err()
    );

    // Below 70% Senate approval, AnnexReserve is rejected.
    state.politics.factions[FactionId::Senate.index()].approval_pct = 62.0;
    assert!(matches!(
        state.apply_command(SimCommand::AnnexReserve),
        Err(SimError::InvalidCommand("reserve_requires_senate_70"))
    ));

    // Lobby Senate past 70% -> AnnexReserve unlocks all 56 tiles for road + building expansion!
    state
        .apply_command(SimCommand::LobbyFaction {
            faction: FactionId::Senate,
        })
        .unwrap();
    assert!(state.politics.approval(FactionId::Senate) >= 70.0);
    state.apply_command(SimCommand::AnnexReserve).unwrap();
    assert!(state.reserve_annexed);
    assert_eq!(
        state.grid.tile(8, 17).unwrap().terrain,
        crate::TerrainKind::Land
    );
    // Now we can lay a new street and build a Neubau right on the former airfield!
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildRoad,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 5, z: 16 })
        .unwrap();
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction { x: 6, z: 16 })
        .unwrap();
    let placed = state.grid.building_at(6, 16).unwrap();
    assert_eq!(placed.kind, crate::BuildingKind::Neubau);
    assert!(
        placed.connected,
        "new road must connect annexed Tempelhof lot"
    );
}

#[test]
fn wave21_economy_heating_modernization_and_nebenkosten_passthrough() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    let starter = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == crate::BuildingOwner::Player && b.kind == crate::BuildingKind::Altbau)
        .unwrap()
        .id;

    // 1. Plattenbau delivers higher density (14 > 12) and lower base upkeep (165 < 175 < 220).
    let platte = crate::building_spec(crate::BuildingKind::Plattenbau);
    let neubau = crate::building_spec(crate::BuildingKind::Neubau);
    let altbau = crate::building_spec(crate::BuildingKind::Altbau);
    assert!(platte.base_units > neubau.base_units);
    assert!(platte.base_upkeep_eur < neubau.base_upkeep_eur);
    assert!(neubau.base_upkeep_eur < altbau.base_upkeep_eur);

    // 2. Modernizing a building (luxury) REDUCES its monthly upkeep (-25%) while raising rent (+55%).
    let upkeep_before = state.grid.building(starter).unwrap().monthly_upkeep_eur;
    let rent_before = state.grid.building(starter).unwrap().monthly_rent_eur;
    state.grid.building_mut(starter).unwrap().luxury = true;
    state.recompute_derived();
    let upkeep_after_lux = state.grid.building(starter).unwrap().monthly_upkeep_eur;
    let rent_after_lux = state.grid.building(starter).unwrap().monthly_rent_eur;
    assert!(
        upkeep_after_lux < upkeep_before,
        "modernizing heating/insulation must lower upkeep: before={upkeep_before} after={upkeep_after_lux}"
    );
    assert!(rent_after_lux > rent_before);

    // 3. §2 BetrKV Nebenkosten pass-through: vacant flats cost the landlord MORE net upkeep than occupied flats.
    state.grid.building_mut(starter).unwrap().occupancy_pct = 20;
    state.recompute_derived();
    let upkeep_vacant = state.grid.building(starter).unwrap().monthly_upkeep_eur;
    assert!(
        upkeep_vacant > upkeep_after_lux,
        "vacant units cannot forward Nebenkosten: occupied={upkeep_after_lux} vacant={upkeep_vacant}"
    );
}

#[test]
fn wave21_heizwerk_district_heat_and_fax_hub_senate_boost() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    // 1. Adding a Heizwerk reduces nearby residential heating upkeep by 20% (strictly beyond existing plants).
    let existing_plants: Vec<(i32, i32)> = state
        .grid
        .buildings
        .iter()
        .filter(|b| b.kind == crate::BuildingKind::Heizwerk)
        .map(|b| (i32::from(b.x), i32::from(b.z)))
        .collect();
    let outer_spot = (0..crate::GRID_SIZE_U8)
        .flat_map(|x| (0..16_u8).map(move |z| crate::TileCoord::new(x, z)))
        .find(|c| {
            existing_plants.iter().all(|&(px, pz)| {
                let dx = i32::from(c.x) - px;
                let dz = i32::from(c.z) - pz;
                dx * dx + dz * dz > i32::from(crate::HEIZWERK_RADIUS).pow(2)
            }) && state
                .grid
                .check_placement(crate::BuildingKind::Neubau, *c)
                .valid
        })
        .expect("free Neubau tile beyond existing Heizwerk radius");
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildNeubau,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction {
            x: outer_spot.x,
            z: outer_spot.z,
        })
        .unwrap();
    let outer_id = state
        .grid
        .building_at(outer_spot.x, outer_spot.z)
        .unwrap()
        .id;
    let upkeep_no_plant = state.grid.building(outer_id).unwrap().monthly_upkeep_eur;
    let hz_spot = (0..crate::GRID_SIZE_U8)
        .flat_map(|x| (0..16_u8).map(move |z| crate::TileCoord::new(x, z)))
        .find(|c| {
            let dx = i32::from(c.x) - i32::from(outer_spot.x);
            let dz = i32::from(c.z) - i32::from(outer_spot.z);
            dx * dx + dz * dz <= 25
                && state
                    .grid
                    .check_placement(crate::BuildingKind::Heizwerk, *c)
                    .valid
        })
        .expect("free Heizwerk tile near outer east expansion lot");
    state
        .apply_command(SimCommand::SetTool {
            tool: ToolMode::BuildHeizwerk,
        })
        .unwrap();
    state
        .apply_command(SimCommand::TileAction {
            x: hz_spot.x,
            z: hz_spot.z,
        })
        .unwrap();
    let upkeep_with_plant = state.grid.building(outer_id).unwrap().monthly_upkeep_eur;
    assert!(
        upkeep_with_plant < upkeep_no_plant,
        "district Heizwerk must reduce residential heating upkeep: before={upkeep_no_plant} after={upkeep_with_plant}"
    );

    // 5. digital_fax_hub genuinely raises Senate approval (matching its +Senate copy).
    state.elapsed_months = 5;
    state.politics.factions[FactionId::Senate.index()].approval_pct = 55.0;
    state
        .apply_command(SimCommand::ClaimSubsidy {
            subsidy_id: String::from("digital_fax_hub"),
        })
        .unwrap();
    assert!(
        state.politics.approval(FactionId::Senate) > 55.0,
        "digital_fax_hub must increase Senate approval"
    );
}

#[test]
fn wave22_city_planner_east_bridge_and_charter() {
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    state.cash_eur = 150_000;
    state.politics.factions[FactionId::Senate.index()].approval_pct = 60.0;

    // 1. East Spree Bridge requires Senate >= 65%
    assert!(matches!(
        state.apply_command(SimCommand::BuildEastBridge),
        Err(SimError::InvalidCommand("east_bridge_requires_senate_65"))
    ));
    state.politics.factions[FactionId::Senate.index()].approval_pct = 68.0;
    state.apply_command(SimCommand::BuildEastBridge).unwrap();
    assert!(state.planner.east_bridge_built);
    assert_eq!(
        state.grid.tile(17, 9).unwrap().terrain,
        crate::TerrainKind::Bridge
    );
    assert_eq!(
        state.grid.tile(17, 10).unwrap().terrain,
        crate::TerrainKind::Bridge
    );

    // 2. City Planner Charter requires Senate >= 75%, unlocks municipal park building & -35% Road/U-Bahn cost
    state.politics.factions[FactionId::Senate.index()].approval_pct = 70.0;
    assert!(matches!(
        state.apply_command(SimCommand::ClaimCityCharter),
        Err(SimError::InvalidCommand("charter_requires_senate_75"))
    ));
    state.politics.factions[FactionId::Senate.index()].approval_pct = 78.0;
    let road_cost_before = state.effective_build_cost_eur(crate::BuildingKind::Road);
    state.apply_command(SimCommand::ClaimCityCharter).unwrap();
    assert!(state.planner.city_charter_active);
    assert!(state.effective_build_cost_eur(crate::BuildingKind::Road) < road_cost_before);
    // South Spree park (8, 12) is now rezoned to buildable Land while Rathaus forecourt (8, 6) stays Park!
    assert_eq!(
        state.grid.tile(8, 12).unwrap().terrain,
        crate::TerrainKind::Land
    );
    assert_eq!(
        state.grid.tile(8, 6).unwrap().terrain,
        crate::TerrainKind::Park
    );
}

#[test]
fn wave23_mutators_bankruptcy_teeth_and_borough_expansion() {
    // 1. Mietendeckel caps unfurnished Altbau rent to Fair until Birch Stool is enabled.
    let mut state = SimState::new_title(2027);
    state
        .apply_command(SimCommand::StartGame {
            archetype: Archetype::RentShark,
            seed: 2027,
            sandbox: false,
            scenario: crate::ScenarioId::KreuzKiez,
            mutator: crate::RunMutator::Mietendeckel,
        })
        .unwrap();
    let starter = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == crate::BuildingOwner::Player && b.kind == crate::BuildingKind::Altbau)
        .unwrap()
        .id;
    let fair_rent = state.grid.building(starter).unwrap().monthly_rent_eur;
    state
        .apply_command(SimCommand::SetRentTier {
            id: starter.0,
            tier: crate::RentTier::Greedy,
        })
        .unwrap();
    assert_eq!(
        state.grid.building(starter).unwrap().monthly_rent_eur,
        fair_rent,
        "Mietendeckel mutator must cap unfurnished Altbau to Fair rent"
    );
    state.grid.building_mut(starter).unwrap().furnished = true;
    state.recompute_derived();
    assert!(
        state.grid.building(starter).unwrap().monthly_rent_eur > fair_rent,
        "Birch Stool loophole must bypass Mietendeckel cap"
    );

    // 2. Zinsschock starts in RateHike (14% APR) and RivalBlitz spawns ImmoRex AG on Month 1.
    let mut zins = SimState::new_title(2027);
    zins.apply_command(SimCommand::StartGame {
        archetype: Archetype::RentShark,
        seed: 2027,
        sandbox: false,
        scenario: crate::ScenarioId::KreuzKiez,
        mutator: crate::RunMutator::Zinsschock,
    })
    .unwrap();
    assert_eq!(zins.market_phase, crate::MarketPhase::RateHike);

    let mut blitz = SimState::new_title(2027);
    blitz
        .apply_command(SimCommand::StartGame {
            archetype: Archetype::RentShark,
            seed: 2027,
            sandbox: false,
            scenario: crate::ScenarioId::KreuzKiez,
            mutator: crate::RunMutator::RivalBlitz,
        })
        .unwrap();
    assert!(blitz.rival_buildings >= 2);

    // 3. Severe Stage 4+ insolvency cliff (cash < -20k at quarter end) triggers bankruptcy immediately.
    let mut debt = SimState::new_sandbox(Archetype::RentShark, 2027);
    debt.cash_eur = -28_000;
    debt.elapsed_months = 2;
    debt.step_fast_month();
    assert_eq!(debt.phase, GamePhase::DefeatBankrupt);

    // 4. Multi-district Berlin Empire expansion carries war chest, conquered mask & escalates tier.
    let mut emp = SimState::new_sandbox(Archetype::RentShark, 2027);
    emp.phase = GamePhase::Victory;
    emp.cash_eur = 400_000;
    emp.recompute_derived();
    let old_target = emp.victory_targets().0;
    emp.apply_command(SimCommand::ExpandToBorough {
        scenario: crate::ScenarioId::MitteSpitze,
    })
    .unwrap();
    assert_eq!(emp.scenario, crate::ScenarioId::MitteSpitze);
    assert_eq!(emp.phase, GamePhase::Playing);
    assert_eq!(emp.planner.empire_tier, 1);
    assert_ne!(
        emp.planner.boroughs_conquered_mask & crate::ScenarioId::KreuzKiez.mask_bit(),
        0
    );
    assert!(emp.cash_eur >= 28_000);
    assert!(emp.victory_targets().0 > old_target);
}

#[test]
fn wave24_gentrification_paradox_holding_dividends_and_court_bribe() {
    // 1. Gentrification Paradox: >= 2 nearby Tech blocks collapse a Creatives block's hype aura.
    let mut state = SimState::new_sandbox(Archetype::RentShark, 2027);
    let ids: Vec<BuildingId> = state
        .grid
        .buildings
        .iter()
        .filter(|b| b.owner == crate::BuildingOwner::Player && b.kind.is_residential())
        .map(|b| b.id)
        .collect();
    if let Some(&cid) = ids.first() {
        let cb = state.grid.building(cid).unwrap().clone();
        state.grid.building_mut(cid).unwrap().tenant_group = crate::TenantGroup::Creatives;
        state.recompute_derived();
        let hype_authentic = state.grid.tile(cb.x, cb.z).unwrap().hype;

        // Convert two nearby residential blocks within 2 tiles to Tech (Expats).
        let mut converted = 0_u8;
        for b in &mut state.grid.buildings {
            if b.id != cid
                && b.kind.is_residential()
                && (i32::from(b.x) - i32::from(cb.x)).abs() <= 2
                && (i32::from(b.z) - i32::from(cb.z)).abs() <= 2
            {
                b.owner = crate::BuildingOwner::Player;
                b.tenant_group = crate::TenantGroup::Expats;
                converted += 1;
                if converted >= 2 {
                    break;
                }
            }
        }
        assert!(converted >= 2);
        state.recompute_derived();
        let hype_sellout = state.grid.tile(cb.x, cb.z).unwrap().hype;
        assert!(
            hype_sellout < hype_authentic,
            "Creatives surrounded by >=2 Tech blocks must lose hype aura: before={hype_authentic} after={hype_sellout}"
        );
    }

    // 2. Multi-borough Holding Dividends (+€4k in Boom) flip to Capital Call (-€3k in RateHike).
    let mut hold = SimState::new_sandbox(Archetype::RentShark, 2027);
    hold.planner.boroughs_conquered_mask = 1; // 1 conquered borough
    hold.market_phase = crate::MarketPhase::Boom;
    hold.elapsed_months = 2;
    let net_boom = hold.economy.monthly_net_eur;
    let tax_boom = hold.compute_quarterly_grundsteuer();
    let cash_before = hold.cash_eur;
    hold.step_fast_month();
    let expected_boom = cash_before + net_boom - tax_boom + 4_000;
    assert!(
        (hold.cash_eur - expected_boom).abs() <= 20,
        "expected +4k holding dividend in Boom: got={} expected={expected_boom}",
        hold.cash_eur
    );

    // 3. Courtroom Bribe (Option 3) strictly beats Fire-Code Inspect even under FireCodeStickler.
    let case = build_court_case(
        "Altbau (6, 6)",
        CourtCaseInput {
            building_id: BuildingId(1),
            senate_approval: 65.0,
            eigenbedarf_express: false,
            archetype: Archetype::RentShark,
            judge_quirk: JudgeQuirk::FireCodeStickler,
            cousin_claims_used: 0,
            building_condition_pct: 60,
        },
    );
    assert!(
        case.claims[2].win_pct > case.claims[1].win_pct,
        "bribe ({}) must strictly beat fire-code inspect ({}) to avoid dominated choice",
        case.claims[2].win_pct,
        case.claims[1].win_pct
    );
}

#[test]
fn wave25_annual_boardroom_pivot_draft_and_build_effects() {
    let mut state = SimState::new_game(Archetype::RentShark, 2027);
    state.unlock_stage = 4;
    state.elapsed_months = 11;
    state.step_fast_month(); // crosses Month 12 -> drafts 3 distinct pivots!
    let offered: Vec<crate::BoardroomPivotId> = state
        .planner
        .pending_pivots
        .iter()
        .copied()
        .flatten()
        .collect();
    assert_eq!(offered.len(), 3, "Year 1 must offer 3 Boardroom Pivots");
    assert_ne!(offered[0], offered[1]);
    assert_ne!(offered[1], offered[2]);

    // Selecting one offered pivot locks it in and clears the pending draft.
    state
        .apply_command(SimCommand::SelectBoardroomPivot { pivot: offered[0] })
        .unwrap();
    assert!(state.has_pivot(offered[0]));
    assert!(state.planner.pending_pivots.iter().all(Option::is_none));

    // Verify JerseyBriefkasten boosts loan limit +€40k & halves monthly interest.
    let mut j = SimState::new_sandbox(Archetype::RentShark, 2027);
    j.loan_balance_eur = 20_000;
    j.recompute_derived();
    let lim_before = j.loan_limit_eur;
    let int_before = j.monthly_interest_eur;
    j.planner.pivots_mask |= crate::BoardroomPivotId::JerseyBriefkasten.mask_bit();
    j.recompute_derived();
    assert_eq!(j.loan_limit_eur, lim_before + 40_000);
    assert!(j.monthly_interest_eur < int_before);

    // Verify BetonSyndikat cuts renovate cost by 30% & raises Grundsteuer by 20%.
    let mut b = SimState::new_sandbox(Archetype::RentShark, 2027);
    let starter = b
        .grid
        .buildings
        .iter()
        .find(|x| x.owner == crate::BuildingOwner::Player && x.kind.is_residential())
        .unwrap()
        .clone();
    let reno_before = b.renovate_cost(&starter);
    let tax_before = b.compute_quarterly_grundsteuer();
    b.planner.pivots_mask |= crate::BoardroomPivotId::BetonSyndikat.mask_bit();
    assert!(b.renovate_cost(&starter) < reno_before);
    assert!(b.compute_quarterly_grundsteuer() > tax_before);
}

#[test]
fn wave26_tenant_switch_turnover_and_distinct_district_layouts() {
    // 1. Switching tenant group incurs realistic -15% occupancy turnover + unrest bump.
    let mut state = SimState::new_sandbox(Archetype::HipsterFlipper, 2027);
    let b66 = state.grid.building_at(6, 6).unwrap().id;
    let occ_before = state.grid.building(b66).unwrap().occupancy_pct;
    let unrest_before = state.politics.transient_unrest;
    state
        .apply_command(SimCommand::SetTenantGroup {
            id: b66.0,
            group: crate::TenantGroup::Expats,
        })
        .unwrap();
    let occ_after = state.grid.building(b66).unwrap().occupancy_pct;
    assert!(
        occ_after <= occ_before.saturating_sub(15),
        "tenant switch must drop occupancy by ~15 pts: before={occ_before}, after={occ_after}"
    );
    assert!(state.politics.transient_unrest > unrest_before);

    // 2. Each of the 3 Berlin districts has a distinct road/park/landmark layout.
    let kreuz =
        SimState::new_game_with_scenario(Archetype::RentShark, 2027, crate::ScenarioId::KreuzKiez);
    let mitte = SimState::new_game_with_scenario(
        Archetype::RentShark,
        2027,
        crate::ScenarioId::MitteSpitze,
    );
    let ost =
        SimState::new_game_with_scenario(Archetype::RentShark, 2027, crate::ScenarioId::OstPlatte);
    let kreuz_roads = kreuz.grid.count_kind(crate::BuildingKind::Road);
    let mitte_roads = mitte.grid.count_kind(crate::BuildingKind::Road);
    let ost_roads = ost.grid.count_kind(crate::BuildingKind::Road);
    assert_ne!(
        kreuz_roads, mitte_roads,
        "MitteSpitze must have distinct boulevard layout"
    );
    assert_ne!(
        kreuz_roads, ost_roads,
        "OstPlatte must have distinct supergrid layout"
    );
    assert!(mitte.grid.count_kind(crate::BuildingKind::CityPark) >= 4);
    assert!(ost.grid.count_kind(crate::BuildingKind::KlangwerkClub) >= 1);
}

#[test]
fn wave27_rival_ai_merges_snipes_and_lobbies_senate() {
    use crate::core::Xoshiro256PlusPlus;
    use crate::rival::{seed_starter_rival, step_rival_month_with_cap};

    let mut merged_seen = false;
    let mut sniped_seen = false;
    let mut lobbied_seen = false;

    for seed in 1_u64..=80 {
        let mut state = SimState::new_sandbox(Archetype::RentShark, seed);
        // Player expands onto (3, 5) so adjacent open lots like (3, 4) exist to be sniped.
        let pid = state
            .grid
            .try_place_internal(
                crate::BuildingKind::Altbau,
                crate::TileCoord::new(3, 5),
                0,
                0,
            )
            .unwrap();
        state.grid.building_mut(pid).unwrap().owner = crate::BuildingOwner::Player;
        seed_starter_rival(&mut state.grid);
        let mut rng =
            Xoshiro256PlusPlus::from_seed(crate::core::derive_sub_seed(seed, "bg_rival_test", 17));
        let mut cash = 45_000_i64;
        for m in 1_u32..=18 {
            let out =
                step_rival_month_with_cap(&mut state.grid, &mut rng, m, m, &mut cash, 12_000, None);
            if out.merged_id.is_some() {
                merged_seen = true;
            }
            if out.sniped_lot {
                sniped_seen = true;
            }
            if out.lobbied_senate {
                lobbied_seen = true;
            }
            if merged_seen && sniped_seen && lobbied_seen {
                break;
            }
        }
        if merged_seen && sniped_seen && lobbied_seen {
            break;
        }
    }
    assert!(
        merged_seen,
        "ImmoRex AG should merge adjacent houses into Superblock2x1"
    );
    assert!(
        sniped_seen,
        "ImmoRex AG should tactically snipe player-adjacent lots"
    );
    assert!(
        lobbied_seen,
        "ImmoRex AG should run Rathaus Senate counter-lobbying"
    );
}
