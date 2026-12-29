//! Fast headless deterministic balance-bot tournament runner.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    ids::{
        Archetype, BuildingCondition, BuildingKind, BuildingOwner, CourtAppealAction,
        CourtyardSpec, FactionId, GamePhase, MarketPhase, ProtestMethod, RentTier, TenantGroup,
        TileCoord,
    },
    numeric::{i64_to_f32_sat, u32_to_f32, usize_to_f32, usize_to_i64_sat},
    politics::{SUBSIDIES, is_building_unlocked_for_stage},
    state::{SimCommand, SimState},
};

/// Maximum simulated months per tournament game (8 years).
pub const TOURNAMENT_MAX_MONTHS: u32 = 96;

/// Archetype strategy bot evaluated by [`run_balance_tournament`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BotKind {
    /// Aggressive `RentShark` maximizing rent tiers, merges, and luxury upgrades.
    AggressiveShark,
    /// `SubsidyBaron` riding Senate subsidies, decrees, and high Senate trust.
    SubsidyPlayer,
    /// `HipsterFlipper` stacking creative venues, hype, and `Luxussanierung`.
    Gentrifier,
    /// Conservative `RentShark` newcomer playing cautiously on `Fair`/`Greedy` rents.
    CautiousNewcomer,
    /// Satirical hard-mode `HonestCoop` player capped at `Fair` rents.
    HonestCoopBot,
}

impl BotKind {
    /// The 4 primary archetype tournament bots.
    pub const PRIMARY: [Self; 4] = [
        Self::AggressiveShark,
        Self::SubsidyPlayer,
        Self::Gentrifier,
        Self::CautiousNewcomer,
    ];

    /// Landlord archetype paired with this bot.
    #[must_use]
    pub const fn archetype(self) -> Archetype {
        match self {
            Self::AggressiveShark | Self::CautiousNewcomer => Archetype::RentShark,
            Self::SubsidyPlayer => Archetype::SubsidyBaron,
            Self::Gentrifier => Archetype::HipsterFlipper,
            Self::HonestCoopBot => Archetype::HonestCoop,
        }
    }

    /// Display name for reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::AggressiveShark => "AggressiveShark",
            Self::SubsidyPlayer => "SubsidyPlayer",
            Self::Gentrifier => "Gentrifier",
            Self::CautiousNewcomer => "CautiousNewcomer",
            Self::HonestCoopBot => "HonestCoop",
        }
    }
}

/// Aggregated statistics for a single bot across `games` deterministic runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotStats {
    /// Bot strategy name.
    pub bot: String,
    /// Total games executed.
    pub games: usize,
    /// Victories achieved.
    pub wins: usize,
    /// Defeats by bankruptcy.
    pub bankruptcies: usize,
    /// Defeats by `Volksentscheid` expropriation.
    pub expropriations: usize,
    /// Games still running at [`TOURNAMENT_MAX_MONTHS`].
    pub timeouts: usize,
    /// Win percentage (`0.0..=100.0`).
    pub win_rate_pct: f32,
    /// Bankruptcy percentage (`0.0..=100.0`).
    pub bankruptcy_rate_pct: f32,
    /// Expropriation percentage (`0.0..=100.0`).
    pub expropriation_rate_pct: f32,
    /// Mean months elapsed at termination.
    pub avg_months: f32,
    /// Mean final average rent (`EUR/m^2`).
    pub avg_final_rent: f32,
    /// Mean final net worth in EUR.
    pub avg_final_net_worth: i64,
}

/// Complete report returned by [`run_balance_tournament`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TournamentReport {
    /// Games executed per bot.
    pub games_per_bot: usize,
    /// Month horizon cap.
    pub max_months: u32,
    /// Results for the 4 primary bots.
    pub bots: Vec<BotStats>,
    /// Separate satirical hard-mode `HonestCoop` benchmark.
    pub honest_coop: BotStats,
}

impl TournamentReport {
    /// Formats a human-readable multi-line table summary (no stdout dependency).
    #[must_use]
    pub fn format_summary(&self) -> String {
        use core::fmt::Write;
        let mut out = String::new();
        let header = writeln!(
            out,
            "BETONGOLD Balance Tournament ({} games/bot, max {} mo)",
            self.games_per_bot, self.max_months
        );
        if header.is_err() {
            return out;
        }
        for stats in self.bots.iter().chain(core::iter::once(&self.honest_coop)) {
            let line = writeln!(
                out,
                "  {:<18} win={:5.1}% bankr={:5.1}% exprop={:5.1}% avg_mo={:4.1} avg_rent={:4.1} nw={}",
                stats.bot,
                stats.win_rate_pct,
                stats.bankruptcy_rate_pct,
                stats.expropriation_rate_pct,
                stats.avg_months,
                stats.avg_final_rent,
                stats.avg_final_net_worth
            );
            if line.is_err() {
                break;
            }
        }
        out
    }
}

impl fmt::Display for TournamentReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_summary())
    }
}

/// Runs `games_per_bot` deterministic headless matches for each of the 4 primary bots plus `HonestCoop`.
#[must_use]
pub fn run_balance_tournament(games_per_bot: usize) -> TournamentReport {
    let count = games_per_bot.max(1);
    let mut bots = Vec::with_capacity(BotKind::PRIMARY.len());
    for (idx, &bot) in BotKind::PRIMARY.iter().enumerate() {
        let seed_base = u64::try_from(idx + 1).unwrap_or(1) * 100_000;
        bots.push(evaluate_bot(bot, count, seed_base));
    }
    let honest_coop = evaluate_bot(BotKind::HonestCoopBot, count, 900_000);
    TournamentReport {
        games_per_bot: count,
        max_months: TOURNAMENT_MAX_MONTHS,
        bots,
        honest_coop,
    }
}

fn evaluate_bot(bot: BotKind, games: usize, seed_base: u64) -> BotStats {
    let mut wins = 0_usize;
    let mut bankruptcies = 0_usize;
    let mut expropriations = 0_usize;
    let mut timeouts = 0_usize;
    let mut total_months = 0_u32;
    let mut total_rent = 0.0_f32;
    let mut total_nw = 0_i64;

    for i in 0..games {
        let seed = seed_base.wrapping_add(u64::try_from(i).unwrap_or(0));
        let mut state = SimState::new_game(bot.archetype(), seed);
        for _ in 0..TOURNAMENT_MAX_MONTHS {
            if state.phase != GamePhase::Playing {
                break;
            }
            bot_take_monthly_actions(bot, &mut state);
            state.step_fast_month();
        }
        match state.phase {
            GamePhase::Victory
            | GamePhase::VictoryOffshore
            | GamePhase::VictorySaint
            | GamePhase::Endless => wins = wins.saturating_add(1),
            GamePhase::DefeatBankrupt => bankruptcies = bankruptcies.saturating_add(1),
            GamePhase::DefeatExpropriated => expropriations = expropriations.saturating_add(1),
            GamePhase::Playing | GamePhase::Title => timeouts = timeouts.saturating_add(1),
        }
        total_months = total_months.saturating_add(state.elapsed_months);
        total_rent += state.economy.avg_rent_eur_sqm;
        total_nw = total_nw.saturating_add(state.economy.net_worth_eur);
    }

    let g_f = usize_to_f32(games);
    let g_i = usize_to_i64_sat(games).max(1);
    BotStats {
        bot: String::from(bot.name()),
        games,
        wins,
        bankruptcies,
        expropriations,
        timeouts,
        win_rate_pct: (usize_to_f32(wins) / g_f) * 100.0,
        bankruptcy_rate_pct: (usize_to_f32(bankruptcies) / g_f) * 100.0,
        expropriation_rate_pct: (usize_to_f32(expropriations) / g_f) * 100.0,
        avg_months: u32_to_f32(total_months) / g_f,
        avg_final_rent: total_rent / g_f,
        avg_final_net_worth: total_nw / g_i,
    }
}

fn bot_take_monthly_actions(bot: BotKind, state: &mut SimState) {
    resolve_dilemma_and_court(bot, state);
    handle_crises(bot, state);
    manage_bank_credit(bot, state);
    tune_maintenance_and_rents(bot, state);
    manage_tenants_and_specs(bot, state);
    ensure_power_if_needed(state);
    if state.unlock_stage >= 4 {
        claim_best_subsidy(bot, state);
        enact_preferred_decrees(bot, state);
        lobby_factions(bot, state);
    }
    expand_and_upgrade(bot, state);
}

fn manage_bank_credit(bot: BotKind, state: &mut SimState) {
    if state.unlock_stage < 4 || bot == BotKind::HonestCoopBot {
        return;
    }
    let available = state
        .loan_limit_eur
        .saturating_sub(state.loan_balance_eur)
        .max(0);
    // AggressiveShark leverages aggressively in Boom/Bubble when expanding (until Stage 6 cushion).
    let borrow_ok = match bot {
        BotKind::AggressiveShark => {
            matches!(state.market_phase, MarketPhase::Boom | MarketPhase::Bubble)
                && state.cash_eur < 120_000
                && available >= 10_000
        }
        BotKind::SubsidyPlayer | BotKind::Gentrifier => {
            state.market_phase == MarketPhase::Recession
                && state.cash_eur < 30_000
                && state.loan_balance_eur < 20_000
                && available >= 10_000
        }
        BotKind::CautiousNewcomer | BotKind::HonestCoopBot => false,
    };
    if borrow_ok {
        let chunk = if bot == BotKind::AggressiveShark {
            available
        } else {
            10_000
        };
        if state
            .apply_command(SimCommand::TakeLoan { amount_eur: chunk })
            .is_ok()
        {
            return;
        }
    }
    // Repay debt during RateHike, margin call, or once cash cushion is strong.
    if state.loan_balance_eur > 0 {
        let reserve = if bot == BotKind::AggressiveShark {
            if state.margin_call_active || state.market_phase == MarketPhase::RateHike {
                35_000
            } else {
                300_000
            }
        } else if state.market_phase == MarketPhase::RateHike {
            8_000
        } else {
            40_000
        };
        let excess = state.cash_eur.saturating_sub(reserve);
        if excess >= 10_000 {
            let repay = excess.min(state.loan_balance_eur);
            let _ok = state.apply_command(SimCommand::RepayLoan { amount_eur: repay });
        }
    }
}

fn manage_tenants_and_specs(bot: BotKind, state: &mut SimState) {
    if state.unlock_stage < 2 || bot == BotKind::HonestCoopBot {
        return;
    }
    // Assign free first courtyard spec on newly merged super-blocks (newcomers leave Standard).
    if state.unlock_stage >= 3 && bot != BotKind::CautiousNewcomer {
        let spec_choice = match bot {
            BotKind::AggressiveShark => CourtyardSpec::Concierge,
            BotKind::SubsidyPlayer => CourtyardSpec::Microlofts,
            BotKind::Gentrifier | BotKind::CautiousNewcomer | BotKind::HonestCoopBot => {
                CourtyardSpec::Garden
            }
        };
        let unpicked: Vec<u32> = state
            .grid
            .buildings
            .iter()
            .filter(|b| {
                b.owner == BuildingOwner::Player && b.kind.is_superblock() && !b.spec_chosen
            })
            .map(|b| b.id.0)
            .collect();
        for id in unpicked {
            if state
                .apply_command(SimCommand::SetCourtyardSpec {
                    id,
                    spec: spec_choice,
                })
                .is_err()
            {
                break;
            }
        }
    }
    // Match tenant group to hype/luxury so bots balance Creatives hype-seeding vs Expats yield.
    let changes: Vec<(u32, TenantGroup)> = state
        .grid
        .buildings
        .iter()
        .filter(|b| b.owner == BuildingOwner::Player && b.kind.is_residential() && !b.has_oma_erna)
        .filter_map(|b| {
            let ready_for_expats = b.local_hype >= 44.0 || b.luxury;
            let desired = match bot {
                BotKind::AggressiveShark => {
                    if ready_for_expats && state.market_phase != MarketPhase::Recession {
                        TenantGroup::Expats
                    } else if b.local_hype < 36.0 {
                        TenantGroup::Creatives
                    } else {
                        TenantGroup::Locals
                    }
                }
                BotKind::Gentrifier => {
                    if b.id.0 % 3 == 0 {
                        TenantGroup::Creatives
                    } else if ready_for_expats {
                        TenantGroup::Expats
                    } else {
                        TenantGroup::Creatives
                    }
                }
                BotKind::SubsidyPlayer => {
                    if ready_for_expats && (b.kind.is_superblock() || b.luxury) {
                        TenantGroup::Expats
                    } else {
                        TenantGroup::Locals
                    }
                }
                BotKind::CautiousNewcomer | BotKind::HonestCoopBot => TenantGroup::Locals,
            };
            (b.tenant_group != desired).then_some((b.id.0, desired))
        })
        .collect();
    for (id, group) in changes {
        if state
            .apply_command(SimCommand::SetTenantGroup { id, group })
            .is_err()
        {
            break;
        }
    }
}

fn ensure_power_if_needed(state: &mut SimState) {
    if state.unlock_stage < 4 || state.cash_eur < 11_000 {
        return;
    }
    let needs_power = state.power_used > state.power_capacity
        || state
            .grid
            .buildings
            .iter()
            .any(|b| b.owner == BuildingOwner::Player && b.kind.is_residential() && !b.powered);
    if !needs_power {
        return;
    }
    let spots = [
        TileCoord::new(1, 9),
        TileCoord::new(15, 6),
        TileCoord::new(8, 14),
        TileCoord::new(1, 4),
        TileCoord::new(15, 11),
        TileCoord::new(0, 8),
    ];
    let _built = try_tool_at(state, crate::ids::ToolMode::BuildHeizwerk, &spots);
}

fn resolve_dilemma_and_court(bot: BotKind, state: &mut SimState) {
    if let Some(auc) = state.active_auction.clone() {
        let wants = !matches!(bot, BotKind::HonestCoopBot)
            && state.cash_eur >= auc.next_bid_eur() + 12_000
            && auc.next_bid_eur() <= 18_000;
        let cmd = if wants {
            SimCommand::AuctionBid
        } else {
            SimCommand::AuctionPass
        };
        let _res = state.apply_command(cmd);
    }
    if state.active_dilemma.is_some() {
        let calm_thresh = match bot {
            BotKind::AggressiveShark => 36.0,
            BotKind::SubsidyPlayer => 46.0,
            _ => 54.0,
        };
        let preferred = if matches!(bot, BotKind::CautiousNewcomer | BotKind::HonestCoopBot)
            || state.politics.referendum_pct > calm_thresh
        {
            [2_u8, 1, 0]
        } else {
            [0_u8, 2, 1]
        };
        for idx in preferred {
            if state
                .apply_command(SimCommand::ResolveDilemma { choice_index: idx })
                .is_ok()
            {
                break;
            }
        }
    }
    if state.active_court.as_ref().is_some_and(|c| c.round == 2) {
        let action = if state.cash_eur >= 9_000 {
            CourtAppealAction::Settle
        } else if state.cash_eur >= 5_500 {
            CourtAppealAction::AppealBribe
        } else {
            CourtAppealAction::AppealLoophole
        };
        if state
            .apply_command(SimCommand::CourtAppealOrSettle { action })
            .is_err()
        {
            // Ignore when unaffordable.
        }
    }
}

fn handle_crises(bot: BotKind, state: &mut SimState) {
    if let Some(disaster) = state.active_disaster.clone() {
        let fast_cost = disaster.choice_costs.first().copied().unwrap_or(0);
        let choice = u8::from(state.cash_eur < fast_cost + 2_000);
        if state
            .apply_command(SimCommand::ResolveDisaster {
                choice_index: choice,
            })
            .is_err()
        {
            // Keep running if broke.
        }
    }

    if state.active_protest_count > 0 && state.cash_eur >= 2_500 {
        let method = if bot == BotKind::AggressiveShark && state.politics.referendum_pct > 50.0 {
            ProtestMethod::PoliceGala
        } else {
            ProtestMethod::PrMatcha
        };
        if state
            .apply_command(SimCommand::ResolveProtest { method })
            .is_err()
        {
            // Ignore when unaffordable.
        }
    }

    let repair_ids: Vec<u32> = state
        .grid
        .buildings
        .iter()
        .filter(|b| {
            b.owner == BuildingOwner::Player
                && matches!(
                    b.condition,
                    BuildingCondition::PipeBurst | BuildingCondition::LizardFrozen
                )
        })
        .map(|b| b.id.0)
        .collect();
    for id in repair_ids {
        if state.cash_eur >= 3_500
            && state
                .apply_command(SimCommand::RepairBuilding { id })
                .is_ok()
        {
            // Repaired.
        }
    }

    let squatted_id = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == BuildingOwner::Player && b.condition == BuildingCondition::Squatted)
        .map(|b| b.id.0);
    if let Some(building_id) = squatted_id
        && state.cash_eur >= 4_500
        && state
            .apply_command(SimCommand::OpenCourtCase { building_id })
            .is_ok()
    {
        let choice = if state.cash_eur >= 8_000 && bot == BotKind::AggressiveShark {
            2
        } else {
            u8::from(state.cash_eur >= 5_500)
        };
        if state
            .apply_command(SimCommand::ResolveCourtChoice {
                choice_index: choice,
            })
            .is_err()
        {
            // Ignore if cash dipped.
        }
    }
}

fn claim_best_subsidy(bot: BotKind, state: &mut SimState) {
    if state.unlock_stage < 4 {
        return;
    }
    let month_num = state.month_number();
    let creative = state.grid.count_player_creative_venues();
    let max_scandal = match bot {
        BotKind::AggressiveShark => 48.0,
        BotKind::SubsidyPlayer => 56.0,
        BotKind::CautiousNewcomer => 34.0,
        BotKind::Gentrifier | BotKind::HonestCoopBot => 42.0,
    };
    if state.politics.scandal_pct > max_scandal {
        return;
    }
    for idx in (0..SUBSIDIES.len()).rev() {
        if state
            .politics
            .is_subsidy_available(idx, month_num, creative)
        {
            let id = String::from(SUBSIDIES[idx].id);
            if state
                .apply_command(SimCommand::ClaimSubsidy { subsidy_id: id })
                .is_ok()
            {
                return;
            }
        }
    }
}

fn lobby_factions(bot: BotKind, state: &mut SimState) {
    if state.unlock_stage < 4 || matches!(bot, BotKind::CautiousNewcomer | BotKind::HonestCoopBot) {
        return;
    }
    let vote_soon = state.referendum_countdown_months.is_some();
    match bot {
        BotKind::Gentrifier => {
            let tenant_thresh = if vote_soon { 36.0 } else { 42.0 };
            if state.politics.referendum_pct >= tenant_thresh
                && state.cash_eur >= 9_000
                && state.politics.lobby_cooldown(FactionId::Tenants) == 0
                && state
                    .apply_command(SimCommand::LobbyFaction {
                        faction: FactionId::Tenants,
                    })
                    .is_ok()
            {
                return;
            }
            if !vote_soon
                && state.economy.avg_hype_pct < 54.0
                && state.politics.referendum_pct < 32.0
                && state.cash_eur >= 15_000
                && state.politics.lobby_cooldown(FactionId::Creatives) == 0
            {
                let _ok = state.apply_command(SimCommand::LobbyFaction {
                    faction: FactionId::Creatives,
                });
            }
        }
        BotKind::SubsidyPlayer => {
            let tenant_thresh = if vote_soon { 38.0 } else { 45.0 };
            if state.politics.referendum_pct >= tenant_thresh
                && state.cash_eur >= 9_000
                && state.politics.lobby_cooldown(FactionId::Tenants) == 0
                && state
                    .apply_command(SimCommand::LobbyFaction {
                        faction: FactionId::Tenants,
                    })
                    .is_ok()
            {
                return;
            }
            if state.politics.approval(FactionId::Senate) < 58.0
                && state.politics.scandal_pct < 48.0
                && state.cash_eur >= 8_000
                && state.politics.lobby_cooldown(FactionId::Senate) == 0
            {
                let _ok = state.apply_command(SimCommand::LobbyFaction {
                    faction: FactionId::Senate,
                });
            }
        }
        BotKind::AggressiveShark => {
            let tenant_thresh = if vote_soon { 36.0 } else { 43.0 };
            if state.politics.referendum_pct >= tenant_thresh
                && state.cash_eur >= 9_000
                && state.politics.lobby_cooldown(FactionId::Tenants) == 0
            {
                let _ok = state.apply_command(SimCommand::LobbyFaction {
                    faction: FactionId::Tenants,
                });
            }
        }
        BotKind::CautiousNewcomer | BotKind::HonestCoopBot => {}
    }
}

fn enact_preferred_decrees(bot: BotKind, state: &mut SimState) {
    if state.rival_buildings >= 11
        && state.cash_eur >= 25_000
        && let Some(rid) = state
            .grid
            .buildings
            .iter()
            .find(|b| b.owner == BuildingOwner::Rival && b.condition == BuildingCondition::Normal)
            .map(|b| b.id.0)
        && state
            .apply_command(SimCommand::SabotageRival { id: rid })
            .is_ok()
    {
        // Slowed rival expansion.
    }
    let vote_soon = state.referendum_countdown_months.is_some();
    let skim_thresh = match bot {
        BotKind::SubsidyPlayer => 58.0,
        BotKind::AggressiveShark => 66.0,
        BotKind::Gentrifier => 68.0,
        BotKind::CautiousNewcomer | BotKind::HonestCoopBot => 101.0,
    };
    if state.unlock_stage >= 6
        && state.offshore_cooldown_months == 0
        && state.cash_eur >= 65_000
        && (state.politics.referendum_pct >= skim_thresh
            || (vote_soon
                && state.politics.referendum_pct >= 54.0
                && state.offshore_eur >= 150_000))
        && state
            .apply_command(SimCommand::SkimToOffshore {
                amount_eur: if bot == BotKind::AggressiveShark {
                    state.cash_eur.saturating_sub(35_000).min(45_000)
                } else {
                    25_000
                },
            })
            .is_ok()
    {
        // Emergency Swiss Bank wire attempted under severe expropriation pressure.
    }
    let preferred: &[&str] = match bot {
        BotKind::AggressiveShark => &[
            "propaganda_litfass",
            "moeblierungs_trick",
            "indexmiete_auto",
        ],
        BotKind::SubsidyPlayer => &[
            "propaganda_litfass",
            "moeblierungs_trick",
            "buerokratie_turbo",
            "offshore_holding",
        ],
        BotKind::Gentrifier => &[
            "propaganda_litfass",
            "moeblierungs_trick",
            "spaeti_steuer",
            "indexmiete_auto",
        ],
        BotKind::CautiousNewcomer => &["moeblierungs_trick"],
        BotKind::HonestCoopBot => &[],
    };
    for &slug in preferred {
        if state.cash_eur < 16_000 || state.politics.scandal_pct > 55.0 {
            break;
        }
        let already = crate::politics::DECREES
            .iter()
            .position(|d| d.id == slug)
            .is_some_and(|i| state.politics.decree_active[i]);
        if !already
            && state
                .apply_command(SimCommand::ToggleDecree {
                    decree_id: String::from(slug),
                })
                .is_ok()
        {
            return;
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ResRentEntry {
    id: u32,
    cur_tier: RentTier,
    group: TenantGroup,
}

fn bot_target_rent_tier(bot: BotKind, state: &SimState, ref_panic: f32) -> RentTier {
    let vote_danger = match bot {
        BotKind::AggressiveShark => {
            state.referendum_countdown_months.is_some_and(|m| m <= 7)
                && state.politics.referendum_pct >= 38.0
        }
        BotKind::SubsidyPlayer | BotKind::Gentrifier => {
            state.referendum_countdown_months.is_some_and(|m| m <= 4)
                && state.politics.referendum_pct >= 44.0
        }
        BotKind::CautiousNewcomer | BotKind::HonestCoopBot => false,
    };
    if bot == BotKind::HonestCoopBot
        || vote_danger
        || state.politics.referendum_pct > ref_panic
        || (bot != BotKind::AggressiveShark
            && bot != BotKind::CautiousNewcomer
            && state.market_phase == MarketPhase::Recession)
    {
        return RentTier::Fair;
    }
    match bot {
        BotKind::AggressiveShark => {
            if state.politics.referendum_pct > 42.0 {
                RentTier::Greedy
            } else {
                RentTier::Shark
            }
        }
        BotKind::CautiousNewcomer => RentTier::Greedy,
        BotKind::SubsidyPlayer => {
            if state.elapsed_months >= 4 && state.politics.referendum_pct < 44.0 {
                RentTier::Shark
            } else {
                RentTier::Greedy
            }
        }
        BotKind::Gentrifier => {
            if state.elapsed_months >= 6 && state.politics.referendum_pct < 46.0 {
                RentTier::Shark
            } else {
                RentTier::Greedy
            }
        }
        BotKind::HonestCoopBot => RentTier::Fair,
    }
}

fn tune_maintenance_and_rents(bot: BotKind, state: &mut SimState) {
    let target_maint = match bot {
        BotKind::AggressiveShark => {
            if state.politics.referendum_pct > 44.0 {
                95
            } else {
                82
            }
        }
        BotKind::CautiousNewcomer => 80,
        BotKind::HonestCoopBot => 95,
        BotKind::SubsidyPlayer | BotKind::Gentrifier => {
            if state.politics.referendum_pct > 58.0 {
                95
            } else {
                82
            }
        }
    };
    if state.maintenance_pct != target_maint
        && state
            .apply_command(SimCommand::SetMaintenance {
                percent: target_maint,
            })
            .is_ok()
    {
        // Updated maintenance.
    }

    let ref_panic = match bot {
        BotKind::CautiousNewcomer => 62.0,
        BotKind::AggressiveShark => 48.0,
        BotKind::SubsidyPlayer | BotKind::Gentrifier | BotKind::HonestCoopBot => 44.0,
    };
    let target_tier = bot_target_rent_tier(bot, state, ref_panic);

    let res_ids: Vec<ResRentEntry> = state
        .grid
        .buildings
        .iter()
        .filter(|b| b.owner == BuildingOwner::Player && b.kind.is_residential() && !b.has_oma_erna)
        .map(|b| ResRentEntry {
            id: b.id.0,
            cur_tier: b.rent_tier,
            group: b.tenant_group,
        })
        .collect();
    for entry in res_ids {
        let desired_tier = if bot == BotKind::Gentrifier
            && entry.group == TenantGroup::Creatives
            && target_tier == RentTier::Shark
        {
            RentTier::Greedy
        } else {
            target_tier
        };
        if desired_tier == entry.cur_tier {
            continue;
        }
        // Hysteresis prevents oscillating Fair <-> Shark against the instant rent-hike bump.
        if desired_tier > entry.cur_tier
            && state.politics.referendum_pct > (ref_panic - 14.0).max(0.0)
        {
            continue;
        }
        if state
            .apply_command(SimCommand::SetRentTier {
                id: entry.id,
                tier: desired_tier,
            })
            .is_err()
        {
            break;
        }
    }
}

fn expand_and_upgrade(bot: BotKind, state: &mut SimState) {
    if state.unlock_stage < 2 {
        return;
    }
    if try_build_mega_tower(bot, state)
        || try_buyout_rival_if_needed(bot, state)
        || try_merge_cluster(bot, state)
    {
        return;
    }
    // In Stage 2 prioritize reaching 3 houses quickly (buy neutral or build Altbau).
    if state.unlock_stage == 2 {
        if try_buy_neutral(bot, state) {
            return;
        }
        try_build_altbau(bot, state);
        return;
    }
    if try_build_ubahn(bot, state)
        || try_build_city_park(bot, state)
        || try_renovate_one(bot, state)
        || try_build_venue(bot, state)
        || try_buy_neutral(bot, state)
    {
        return;
    }
    try_build_altbau(bot, state);
}

fn try_build_city_park(bot: BotKind, state: &mut SimState) -> bool {
    let min_cash = if bot == BotKind::Gentrifier {
        6_000
    } else {
        8_000
    };
    if state.unlock_stage < 3
        || matches!(bot, BotKind::HonestCoopBot | BotKind::CautiousNewcomer)
        || state.grid.count_player_kind(BuildingKind::CityPark) >= 2
        || state.cash_eur < min_cash
    {
        return false;
    }
    let spots = [
        TileCoord::new(6, 8),
        TileCoord::new(4, 4),
        TileCoord::new(10, 8),
    ];
    try_tool_at(state, crate::ids::ToolMode::BuildCityPark, &spots)
}

fn try_build_ubahn(bot: BotKind, state: &mut SimState) -> bool {
    if state.unlock_stage < 4
        || matches!(bot, BotKind::HonestCoopBot | BotKind::CautiousNewcomer)
        || state.grid.count_player_kind(BuildingKind::UbahnStation) >= 1
        || state.cash_eur < 26_000
    {
        return false;
    }
    let spots = [
        TileCoord::new(6, 8),
        TileCoord::new(4, 8),
        TileCoord::new(10, 8),
        TileCoord::new(8, 8),
    ];
    try_tool_at(state, crate::ids::ToolMode::BuildUbahn, &spots)
}

fn try_buy_neutral(bot: BotKind, state: &mut SimState) -> bool {
    if state.unlock_stage < 2 {
        return false;
    }
    let reserve = if bot == BotKind::CautiousNewcomer {
        2_000
    } else {
        500
    };
    let preferred = [
        TileCoord::new(7, 6),
        TileCoord::new(7, 5),
        TileCoord::new(7, 4),
        TileCoord::new(4, 6),
        TileCoord::new(3, 6),
        TileCoord::new(10, 6),
        TileCoord::new(10, 5),
        TileCoord::new(11, 6),
    ];
    for coord in preferred {
        if let Some(bldg) = state.grid.building_at(coord.x, coord.z)
            && bldg.owner == BuildingOwner::Neutral
            && bldg.kind.is_residential()
        {
            let price = state.neutral_buy_price(bldg.kind, bldg.luxury);
            if price > 0
                && state.cash_eur >= price + reserve
                && state
                    .apply_command(SimCommand::BuyNeutral { id: bldg.id.0 })
                    .is_ok()
            {
                return true;
            }
        }
    }
    false
}

fn try_buyout_rival_if_needed(bot: BotKind, state: &mut SimState) -> bool {
    let threshold = match bot {
        BotKind::CautiousNewcomer | BotKind::HonestCoopBot => 99,
        _ => 9,
    };
    let min_cash = if bot == BotKind::CautiousNewcomer {
        48_000
    } else {
        28_000
    };
    if state.rival_buildings < threshold || state.cash_eur < min_cash {
        return false;
    }
    let target = state
        .grid
        .buildings
        .iter()
        .find(|b| b.owner == BuildingOwner::Rival)
        .map(|b| b.id.0);
    target.is_some_and(|id| state.apply_command(SimCommand::BuyoutRival { id }).is_ok())
}

fn try_tool_at(state: &mut SimState, tool: crate::ids::ToolMode, slots: &[TileCoord]) -> bool {
    if state.apply_command(SimCommand::SetTool { tool }).is_err() {
        return false;
    }
    for &slot in slots {
        if state
            .apply_command(SimCommand::TileAction {
                x: slot.x,
                z: slot.z,
            })
            .is_ok()
        {
            return true;
        }
    }
    false
}

fn try_build_mega_tower(bot: BotKind, state: &mut SimState) -> bool {
    let min_cash = if bot == BotKind::CautiousNewcomer {
        340_000
    } else {
        280_000
    };
    let equity_ok = bot != BotKind::AggressiveShark
        || (!state.margin_call_active
            && state.cash_eur.saturating_sub(state.loan_balance_eur) >= 180_000);
    if bot == BotKind::HonestCoopBot
        || state.cash_eur < min_cash
        || !equity_ok
        || !is_building_unlocked_for_stage(BuildingKind::MegaTower, state.unlock_stage)
    {
        return false;
    }
    let slots = [
        TileCoord::new(0, 4),
        TileCoord::new(0, 8),
        TileCoord::new(3, 8),
        TileCoord::new(10, 11),
        TileCoord::new(8, 14),
        TileCoord::new(10, 14),
    ];
    try_tool_at(state, crate::ids::ToolMode::BuildMegaTower, &slots)
}

fn try_merge_cluster(bot: BotKind, state: &mut SimState) -> bool {
    if state.unlock_stage < 3 || state.politics.referendum_pct >= 60.0 || state.cash_eur < 12_000 {
        return false;
    }
    if bot == BotKind::CautiousNewcomer && state.grid.count_player_superblocks() >= 1 {
        return false;
    }
    let spots = [
        TileCoord::new(6, 6),
        TileCoord::new(6, 5),
        TileCoord::new(10, 5),
        TileCoord::new(10, 6),
        TileCoord::new(3, 6),
        TileCoord::new(6, 8),
        TileCoord::new(3, 5),
    ];
    try_tool_at(state, crate::ids::ToolMode::MergeBlock, &spots)
}

fn try_renovate_one(bot: BotKind, state: &mut SimState) -> bool {
    let reserve = if bot == BotKind::CautiousNewcomer {
        2_000
    } else {
        1_000
    };
    if state.cash_eur <= reserve + 8_000 {
        return false;
    }
    let upgrade_id = state
        .grid
        .buildings
        .iter()
        .find(|b| {
            b.owner == BuildingOwner::Player
                && b.kind.is_residential()
                && b.kind != BuildingKind::MegaTower
                && !b.luxury
                && !b.has_oma_erna
                && b.condition == BuildingCondition::Normal
        })
        .map(|b| b.id.0);
    upgrade_id.is_some_and(|id| {
        state
            .apply_command(SimCommand::LuxuryRenovate { id })
            .is_ok()
    })
}

fn try_build_venue(bot: BotKind, state: &mut SimState) -> bool {
    let min_cash = if bot == BotKind::Gentrifier {
        10_000
    } else {
        15_000
    };
    if !matches!(bot, BotKind::Gentrifier | BotKind::CautiousNewcomer)
        || state.unlock_stage < 3
        || state.grid.count_player_creative_venues() >= 3
        || state.cash_eur < min_cash
    {
        return false;
    }
    let tool = if bot == BotKind::Gentrifier {
        if state.grid.count_player_kind(BuildingKind::Spaeti) < 2 {
            crate::ids::ToolMode::BuildSpaeti
        } else if is_building_unlocked_for_stage(BuildingKind::MatchaBistro, state.unlock_stage) {
            crate::ids::ToolMode::BuildMatchaBistro
        } else {
            crate::ids::ToolMode::BuildSpaeti
        }
    } else if is_building_unlocked_for_stage(BuildingKind::KlangwerkClub, state.unlock_stage)
        && state.grid.count_player_kind(BuildingKind::KlangwerkClub) == 0
    {
        crate::ids::ToolMode::BuildKlangwerkClub
    } else if is_building_unlocked_for_stage(BuildingKind::MatchaBistro, state.unlock_stage) {
        crate::ids::ToolMode::BuildMatchaBistro
    } else {
        crate::ids::ToolMode::BuildSpaeti
    };
    let spots = [
        TileCoord::new(8, 8),
        TileCoord::new(10, 8),
        TileCoord::new(4, 8),
    ];
    try_tool_at(state, tool, &spots)
}

fn try_build_altbau(bot: BotKind, state: &mut SimState) {
    let reserve = if bot == BotKind::CautiousNewcomer {
        2_000
    } else {
        1_000
    };
    if state.cash_eur < reserve + 13_000 || i64_to_f32_sat(state.economy.net_worth_eur) >= 500_000.0
    {
        return;
    }
    let spots = [
        TileCoord::new(6, 5),
        TileCoord::new(10, 4),
        TileCoord::new(11, 4),
        TileCoord::new(4, 4),
        TileCoord::new(3, 5),
        TileCoord::new(8, 2),
        TileCoord::new(9, 2),
        TileCoord::new(10, 2),
        TileCoord::new(11, 2),
        TileCoord::new(13, 5),
        TileCoord::new(8, 8),
        TileCoord::new(10, 8),
    ];
    if try_tool_at(state, crate::ids::ToolMode::BuildNeubau, &spots) {
        // Built.
    }
}
