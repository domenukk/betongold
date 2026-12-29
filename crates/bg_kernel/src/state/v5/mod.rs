//! Wave 11 state extensions: tenant groups, courtyard specializations, bank credit line,
//! macro market cycle stepping, low-condition hazard checks, and the binding Act III
//! *Volksentscheid* referendum election countdown (`docs/CONTRACTS_V5.md`).

use crate::{
    economy::{
        neutral_buy_price_eur, player_sell_refund_eur, renovate_cost_with_decrees,
        step_occupancy_and_condition,
    },
    events::{roll_auction_cooldown, try_spawn_auction},
    grid::Building,
    ids::{
        AdvisorId, AudioCue, BuildingCondition, BuildingId, BuildingKind, BuildingOwner,
        COURTYARD_SPEC_SWITCH_COST_EUR, CourtyardSpec, FactionId, GamePhase, KiezId, MarketPhase,
        OFFSHORE_TARGET_EUR, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, REFERENDUM_COOLDOWN_MONTHS,
        REFERENDUM_COUNTDOWN_MONTHS, REFERENDUM_RALLY_BONUS_EUR, RentTier, SimError, TenantGroup,
        TerrainKind, ToastSeverity, tile_center_world,
    },
    kiez::{kiez_for_building, step_kiez_authenticity},
    market::{
        apply_margin_call_apr, compute_loan_limit_for_phase, compute_monthly_amortization_eur,
        compute_monthly_interest_eur, effective_loan_apr_pct, is_margin_call_active,
        scale_neutral_buy_price, scale_player_sell_refund, step_market_month,
    },
    numeric::scale_bps,
    politics::{FACTION_LOBBY_COOLDOWN_MONTHS, faction_lobby_cost_eur},
    scenarios::scenario_config,
};

use super::{SimState, SimVfxEvent};

/// Low-condition threshold below which `pipe_burst` / `squatted` risk rises at Stage 5+.
const LOW_CONDITION_RISK_THRESHOLD: u8 = 45;

impl SimState {
    /// Returns the active `(victory_target_eur, victory_target_rent)` for the current scenario
    /// and multi-district `empire_tier` (`+12%` net-worth target per conquered borough).
    #[inline]
    #[must_use]
    pub const fn victory_targets(&self) -> (i64, f32) {
        let cfg = scenario_config(self.scenario);
        let tier_bps = 10_000_i64 + (self.planner.empire_tier as i64) * 1_200;
        let target_eur = scale_bps(cfg.victory_target_eur, tier_bps);
        (target_eur, cfg.victory_target_rent)
    }

    /// Computes the live purchase price for a `Neutral` building, applying the scenario buyout
    /// multiplier and (at Stage 4+) the active [`crate::ids::MarketPhase`] buy multiplier.
    #[must_use]
    pub const fn neutral_buy_price(&self, kind: BuildingKind, luxury: bool) -> i64 {
        let base = neutral_buy_price_eur(kind, luxury);
        let cfg = scenario_config(self.scenario);
        scale_neutral_buy_price(
            base,
            self.market_phase,
            cfg.neutral_buy_bps,
            self.unlock_stage,
        )
    }

    /// Computes the live resale refund for a `Player` residential building, applying (at Stage 4+)
    /// the active [`crate::ids::MarketPhase`] resale multiplier while capping below `90%` of the
    /// player's effective build + renovate cost so Bubble/discount loops cannot print infinite cash.
    #[must_use]
    pub const fn player_sell_refund(&self, bldg: &Building) -> i64 {
        let base = player_sell_refund_eur(bldg);
        if base <= 0 {
            return 0;
        }
        let market_scaled = scale_player_sell_refund(base, self.market_phase, self.unlock_stage);
        let base_invested = match bldg.kind {
            BuildingKind::Superblock2x1 => 38_000,
            BuildingKind::Superblock2x2 => 72_000,
            _ => {
                let build_cost = self.effective_build_cost_eur(bldg.kind);
                if build_cost > 0 { build_cost } else { base }
            }
        };
        let effective_invested = if bldg.luxury {
            base_invested.saturating_add(self.renovate_cost(bldg))
        } else {
            base_invested
        };
        let cap_bps = if bldg.kind.is_creative_venue() {
            7_000
        } else {
            9_000
        };
        let max_refund = scale_bps(effective_invested, cap_bps);
        if market_scaled > max_refund {
            max_refund
        } else {
            market_scaled
        }
    }

    /// Computes the live `Luxussanierung` cost including archetype, decrees, and scenario rules.
    #[must_use]
    pub const fn renovate_cost(&self, bldg: &Building) -> i64 {
        let base = renovate_cost_with_decrees(
            bldg,
            self.archetype,
            self.politics.decree_flags().denkmalschutz_ex,
        );
        let cfg = scenario_config(self.scenario);
        let scaled = scale_bps(base, cfg.renovate_cost_bps);
        let after_pivot = if self.has_pivot(crate::ids::BoardroomPivotId::BetonSyndikat) {
            scale_bps(scaled, 7_000)
        } else {
            scaled
        };
        if after_pivot < 2_000 {
            2_000
        } else {
            after_pivot
        }
    }

    /// Counts player-owned super-blocks using the `Microlofts` courtyard spec (`+2` scandal/mo each).
    #[must_use]
    pub(super) fn count_player_microlofts(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.grid.buildings {
            if bldg.owner == BuildingOwner::Player
                && bldg.kind.is_superblock()
                && bldg.courtyard_spec == CourtyardSpec::Microlofts
            {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Recomputes loan limit, margin-call penalty APR (`1.8x` when balance `> 115%` of limit),
    /// exact monthly interest, and monthly debt service (interest + `3%` principal amortization),
    /// adding debt service into `self.economy.monthly_upkeep_eur` / `monthly_net_eur`.
    ///
    /// Emits `margin_call` toast + `banter_margin_call` quip when entering a margin call during play.
    pub(super) fn refresh_loan_metrics(&mut self) {
        let was_margin_call = self.margin_call_active;
        let base_limit = compute_loan_limit_for_phase(
            self.economy.asset_value_eur,
            self.unlock_stage,
            self.market_phase,
        );
        let jersey = self.has_pivot(crate::ids::BoardroomPivotId::JerseyBriefkasten);
        self.loan_limit_eur = if jersey && self.unlock_stage >= 4 {
            base_limit.saturating_add(40_000)
        } else {
            base_limit
        };
        let margin_call = is_margin_call_active(self.loan_balance_eur, self.loan_limit_eur);
        let base_apr = effective_loan_apr_pct(
            self.market_phase,
            self.politics.decree_flags().buerokratie_turbo,
        );
        self.loan_apr_pct = if margin_call {
            apply_margin_call_apr(base_apr)
        } else {
            base_apr
        };
        let raw_interest = compute_monthly_interest_eur(self.loan_balance_eur, self.loan_apr_pct);
        self.monthly_interest_eur = if jersey {
            scale_bps(raw_interest, 5_000)
        } else {
            raw_interest
        };
        let amort = compute_monthly_amortization_eur(self.loan_balance_eur);
        let debt_service = self.monthly_interest_eur.saturating_add(amort);
        self.monthly_debt_service_eur = debt_service;
        self.economy.monthly_upkeep_eur =
            self.economy.monthly_upkeep_eur.saturating_add(debt_service);
        self.economy.monthly_net_eur = self
            .economy
            .monthly_income_eur
            .saturating_sub(self.economy.monthly_upkeep_eur);
        self.margin_call_active = margin_call;

        if margin_call
            && !was_margin_call
            && matches!(self.phase, GamePhase::Playing | GamePhase::Endless)
        {
            self.push_toast(
                "margin_call",
                i64::from(self.loan_apr_pct),
                ToastSeverity::Danger,
            );
            self.emit_banter(
                AdvisorId::Hebel,
                "banter_margin_call",
                i64::from(self.loan_apr_pct),
                "",
            );
            self.push_audio(AudioCue::DisasterAlert);
        }
    }

    /// Advances all Wave 11 monthly systems (occupancy/condition, authenticity wave, macro market
    /// cycle, low-condition hazards, and binding referendum election countdown).
    pub(super) fn step_v5_month(&mut self, month_num: u32) {
        let strike = self.is_strike_active();
        let occ = step_occupancy_and_condition(
            &mut self.grid,
            self.unlock_stage,
            self.maintenance_pct,
            strike,
        );
        if occ.visual_changed {
            self.bump_building_revision();
        }
        if let Some((wx, wz, drop)) = occ.worst_vacancy_drop {
            self.emit_popup(wx, 6.0, wz, &format!("VACANCY −{drop}%"), "unrest");
        }
        if self.unlock_stage >= 3 {
            step_kiez_authenticity(&mut self.kieze, &self.grid);
        }
        if let Some(mut new_phase) = step_market_month(
            &mut self.market_phase,
            &mut self.market_months_left,
            self.unlock_stage,
            &mut self.rng,
        ) {
            // Zinsschock mutator keeps the economy locked in RateHike/Recession crunch all run.
            if matches!(self.planner.mutator, crate::ids::RunMutator::Zinsschock)
                && matches!(new_phase, MarketPhase::Boom | MarketPhase::Bubble)
            {
                new_phase = MarketPhase::RateHike;
                self.market_phase = new_phase;
            }
            let slug = new_phase.as_str();
            self.push_toast(
                "market_phase_changed",
                i64::from(new_phase.apr_pct()),
                ToastSeverity::Info,
            );
            self.emit_ticker("ticker_market_phase", i64::from(new_phase.apr_pct()), slug);
            self.emit_banter(
                AdvisorId::Hebel,
                "banter_market_phase",
                i64::from(new_phase.apr_pct()),
                slug,
            );
        }
        // Keep Zinsschock locked in RateHike even during Stages 1-3 (step_market_month resets Boom).
        if matches!(self.planner.mutator, crate::ids::RunMutator::Zinsschock)
            && matches!(self.market_phase, MarketPhase::Boom | MarketPhase::Bubble)
        {
            self.market_phase = MarketPhase::RateHike;
        }
        if self.unlock_stage >= 5 {
            self.check_low_condition_hazards(month_num);
            if month_num.is_multiple_of(4) {
                self.step_street_gentrification_flips();
            }
        }
        if self.unlock_stage >= 4 {
            self.step_auction_month();
        }
        self.step_referendum_countdown(month_num);
    }

    /// Starts the 12-month Act III *Volksentscheid* countdown immediately if eligible.
    pub(super) fn maybe_start_referendum_countdown(&mut self, month_num: u32) {
        if self.phase != GamePhase::Playing
            || self.referendum_countdown_months.is_some()
            || self.referendum_cooldown_months > 0
        {
            return;
        }
        let eligible = self.unlock_stage == 6 || (month_num >= 48 && self.unlock_stage >= 5);
        if eligible {
            self.referendum_countdown_months = Some(REFERENDUM_COUNTDOWN_MONTHS);
            self.push_toast(
                "referendum_countdown_started",
                i64::from(REFERENDUM_COUNTDOWN_MONTHS),
                ToastSeverity::Warning,
            );
            self.emit_ticker(
                "ticker_referendum_called",
                i64::from(REFERENDUM_COUNTDOWN_MONTHS),
                "",
            );
            self.emit_banter(
                AdvisorId::Baerbel,
                "banter_referendum_called",
                i64::from(REFERENDUM_COUNTDOWN_MONTHS),
                "",
            );
        }
    }

    fn step_referendum_countdown(&mut self, month_num: u32) {
        if self.referendum_cooldown_months > 0 {
            self.referendum_cooldown_months = self.referendum_cooldown_months.saturating_sub(1);
        }
        let Some(left) = self.referendum_countdown_months else {
            self.maybe_start_referendum_countdown(month_num);
            return;
        };
        if self.phase != GamePhase::Playing {
            return;
        }
        if left > 1 {
            if month_num >= 27 && !self.sandbox {
                // Prolonged Act III ballot canvassing past Month 27 builds expropriation momentum.
                self.politics.referendum_pct = (self.politics.referendum_pct + 5.2).min(100.0);
            }
            self.referendum_countdown_months = Some(left - 1);
            return;
        }
        // Vote Day!
        self.referendum_countdown_months = None;
        if self.politics.referendum_pct >= 50.0 {
            if self.offshore_eur >= OFFSHORE_TARGET_EUR {
                self.trigger_offshore_victory();
            } else {
                self.phase = GamePhase::DefeatExpropriated;
                self.newspaper =
                    Some(self.build_newspaper("defeat_expropriated", "defeat_expropriated"));
                self.push_audio(AudioCue::DefeatTrombone);
                self.bump_revision();
            }
        } else {
            self.politics.referendum_pct = 20.0;
            self.politics.transient_unrest = (self.politics.transient_unrest - 20.0).max(0.0);
            self.cash_eur = self.cash_eur.saturating_add(REFERENDUM_RALLY_BONUS_EUR);
            self.referendum_cooldown_months = REFERENDUM_COOLDOWN_MONTHS;
            self.push_audio(AudioCue::CoinPayout);
            self.emit_banter(
                AdvisorId::Hebel,
                "banter_referendum_survived",
                REFERENDUM_RALLY_BONUS_EUR,
                "",
            );
            self.emit_ticker("ticker_referendum_survived", REFERENDUM_RALLY_BONUS_EUR, "");
            self.push_toast(
                "referendum_survived",
                REFERENDUM_RALLY_BONUS_EUR,
                ToastSeverity::Success,
            );
            let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
            self.emit_popup(r.x, 7.6, r.z, "RALLY +€40k", "income");
            self.bump_revision();
        }
    }

    fn check_low_condition_hazards(&mut self, month_num: u32) {
        if month_num <= 2 {
            return;
        }
        let kiez_maezen = self.has_pivot(crate::ids::BoardroomPivotId::KiezMaezen);
        let candidates: Vec<(BuildingId, f32, bool)> = self
            .grid
            .buildings
            .iter()
            .filter(|b| {
                b.owner == BuildingOwner::Player
                    && b.kind.is_residential()
                    && b.kind != BuildingKind::MegaTower
                    && !b.has_oma_erna
                    && b.condition == BuildingCondition::Normal
                    && b.condition_pct < LOW_CONDITION_RISK_THRESHOLD
            })
            .map(|b| {
                (
                    b.id,
                    b.local_unrest,
                    kiez_maezen && b.tenant_group == TenantGroup::Locals,
                )
            })
            .collect();
        for (id, unrest, squat_immune) in candidates {
            if self.rng.chance(0.06) {
                if let Some(bldg) = self.grid.building_mut(id) {
                    bldg.condition = BuildingCondition::PipeBurst;
                    bldg.condition_age_months = 0;
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.emit_popup(pos.x, 5.5, pos.z, "ROHRBRUCH!", "alert");
                }
                self.push_audio(AudioCue::PipeBurst);
                self.bump_building_revision();
                break;
            }
            if !squat_immune && unrest >= 30.0 && self.rng.chance(0.03) {
                if let Some(bldg) = self.grid.building_mut(id) {
                    bldg.condition = BuildingCondition::Squatted;
                    bldg.condition_age_months = 0;
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.emit_popup(pos.x, 5.5, pos.z, "BESETZT!", "alert");
                }
                self.push_audio(AudioCue::DisasterAlert);
                self.bump_building_revision();
                break;
            }
        }
    }

    /// Assigns a new [`TenantGroup`] to a player-owned residential building (Stage 2+).
    pub(super) fn cmd_set_tenant_group(
        &mut self,
        id: BuildingId,
        group: TenantGroup,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 2 {
            return Err(SimError::InvalidCommand("tenant_group_requires_stage_2"));
        }
        let bldg = self
            .grid
            .building_mut(id)
            .ok_or(SimError::BuildingNotFound(id.0))?;
        if bldg.owner != BuildingOwner::Player {
            return Err(SimError::InvalidOwner);
        }
        if !bldg.kind.is_residential() || bldg.has_oma_erna {
            return Err(SimError::NotResidential);
        }
        if bldg.tenant_group == group {
            return Ok(());
        }
        bldg.tenant_group = group;
        // Realistic lease turnover: re-targeting a building drops occupancy by 15 pts
        // (floored at 25%) and adds a modest displacement bump when leaving Locals.
        bldg.occupancy_pct = bldg.occupancy_pct.saturating_sub(15).max(25);
        if group != TenantGroup::Locals {
            self.politics.transient_unrest = (self.politics.transient_unrest + 1.5).min(30.0);
        }
        self.push_audio(AudioCue::UiClick);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    /// Selects or switches the [`CourtyardSpec`] of a player-owned merged super-block (Stage 3+).
    ///
    /// The first pick (`!spec_chosen`) is free; subsequent changes cost `€6,000`.
    pub(super) fn cmd_set_courtyard_spec(
        &mut self,
        id: BuildingId,
        spec: CourtyardSpec,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 3 {
            return Err(SimError::InvalidCommand("courtyard_spec_requires_stage_3"));
        }
        let (cost, pos, already) = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !bldg.kind.is_superblock() {
                return Err(SimError::InvalidCommand("requires_superblock"));
            }
            let cost = if bldg.spec_chosen {
                COURTYARD_SPEC_SWITCH_COST_EUR
            } else {
                0
            };
            (
                cost,
                tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h),
                bldg.courtyard_spec == spec,
            )
        };
        if already {
            return Ok(());
        }
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.courtyard_spec = spec;
            bldg.spec_chosen = true;
        }
        if cost > 0 {
            self.emit_popup(pos.x, 5.8, pos.z, &format!("-€{cost}"), "expense");
        }
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: pos.x,
            y: 4.5,
            z: pos.z,
            scale: 1.0,
        });
        self.push_audio(AudioCue::StampDecree);
        self.push_toast("courtyard_spec_set", -cost, ToastSeverity::Success);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    /// Draws `amount_eur` from the bank credit line (Stage 4+).
    pub(super) fn cmd_take_loan(&mut self, amount_eur: i64) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 4 {
            return Err(SimError::InvalidCommand("loan_requires_stage_4"));
        }
        if amount_eur <= 0 {
            return Err(SimError::InvalidChoice);
        }
        let available = self
            .loan_limit_eur
            .saturating_sub(self.loan_balance_eur)
            .max(0);
        if amount_eur > available {
            return Err(SimError::InvalidCommand("loan_limit_exceeded"));
        }
        self.loan_balance_eur = self.loan_balance_eur.saturating_add(amount_eur);
        self.cash_eur = self.cash_eur.saturating_add(amount_eur);
        self.achievements.loans_taken = self.achievements.loans_taken.saturating_add(1);
        let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.emit_popup(r.x, 7.2, r.z, &format!("+€{amount_eur}"), "income");
        self.push_audio(AudioCue::CoinPayout);
        self.push_toast("loan_taken", amount_eur, ToastSeverity::Info);
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    /// Repays up to `amount_eur` of the outstanding bank credit line.
    pub(super) fn cmd_repay_loan(&mut self, amount_eur: i64) -> Result<(), SimError> {
        self.require_playable()?;
        if amount_eur <= 0 {
            return Err(SimError::InvalidChoice);
        }
        let pay = amount_eur.min(self.loan_balance_eur);
        if pay <= 0 {
            return Err(SimError::InvalidCommand("no_active_loan"));
        }
        if self.cash_eur < pay {
            return Err(SimError::InsufficientFunds {
                required_eur: pay,
                available_eur: self.cash_eur,
            });
        }
        self.loan_balance_eur = self.loan_balance_eur.saturating_sub(pay);
        self.cash_eur = self.cash_eur.saturating_sub(pay);
        let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.emit_popup(r.x, 7.2, r.z, &format!("-€{pay}"), "expense");
        self.push_audio(AudioCue::CoinPayout);
        self.push_toast("loan_repaid", -pay, ToastSeverity::Success);
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    /// Emits a tactile monthly payday popup on the player's highest-earning building and queues
    /// `AudioCue::CoinPayout` when `net > 0` and no louder cue fired during the month transition.
    pub(super) fn emit_monthly_payday_feedback(&mut self, net: i64, audio_start: usize) {
        if net == 0 {
            return;
        }
        let target_pos = self
            .grid
            .buildings
            .iter()
            .filter(|b| b.owner == BuildingOwner::Player && b.kind != BuildingKind::Road)
            .max_by_key(|b| (b.monthly_rent_eur, u32::MAX.saturating_sub(b.id.0)))
            .map(|b| tile_center_world(b.x, b.z, b.w, b.h));
        if let Some(pos) = target_pos {
            let label = format_eur_signed(net);
            let kind = if net > 0 { "income" } else { "expense" };
            self.emit_popup(pos.x, 5.6, pos.z, &label, kind);
        }
        if net > 0 {
            let loud = self
                .pending_audio
                .get(audio_start..)
                .unwrap_or(&[])
                .iter()
                .any(|c| {
                    matches!(
                        c,
                        AudioCue::DisasterAlert
                            | AudioCue::PipeBurst
                            | AudioCue::ProtestWhistle
                            | AudioCue::RaidSiren
                            | AudioCue::RivalTaunt
                            | AudioCue::DilemmaPop
                            | AudioCue::VictoryFanfare
                            | AudioCue::DefeatTrombone
                            | AudioCue::GavelWin
                            | AudioCue::GavelLose
                            | AudioCue::CoinPayout
                    )
                });
            if !loud {
                self.push_audio(AudioCue::CoinPayout);
            }
        }
    }

    fn step_auction_month(&mut self) {
        if let Some(auction) = self.active_auction.clone() {
            let still_neutral = self
                .grid
                .building(auction.building_id)
                .is_some_and(|b| b.owner == BuildingOwner::Neutral);
            if !still_neutral {
                self.active_auction = None;
                self.auction_cooldown_months = roll_auction_cooldown(&mut self.rng);
                return;
            }
            if auction.months_left <= 1 {
                self.close_auction_to_rival(auction.building_id);
            } else if let Some(slot) = &mut self.active_auction {
                slot.months_left = slot.months_left.saturating_sub(1);
            }
            return;
        }
        if self.phase != GamePhase::Playing
            || self.active_dilemma.is_some()
            || self.active_court.is_some()
        {
            return;
        }
        if self.auction_cooldown_months > 0 {
            self.auction_cooldown_months = self.auction_cooldown_months.saturating_sub(1);
            return;
        }
        let scenario = self.scenario;
        let phase = self.market_phase;
        let stage = self.unlock_stage;
        let cfg = scenario_config(scenario);
        let spawned = try_spawn_auction(&self.grid, &mut self.rng, |kind, lux| {
            let base = neutral_buy_price_eur(kind, lux);
            scale_neutral_buy_price(base, phase, cfg.neutral_buy_bps, stage)
        });
        if let Some(auction) = spawned {
            let bid = auction.current_bid_eur;
            self.active_auction = Some(auction);
            self.push_audio(AudioCue::DilemmaPop);
            self.push_toast("auction_started", bid, ToastSeverity::Info);
            self.emit_ticker("ticker_auction_started", bid, "");
            self.emit_banter(AdvisorId::Quadratmeter, "banter_auction_started", bid, "");
            self.bump_revision();
        }
    }

    /// Raises the bid by `+min_increment_eur` in the active *Zwangsversteigerung*.
    pub(super) fn cmd_auction_bid(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        let mut auction = self
            .active_auction
            .clone()
            .ok_or(SimError::InvalidCommand("no_active_auction"))?;
        let still_neutral = self
            .grid
            .building(auction.building_id)
            .is_some_and(|b| b.owner == BuildingOwner::Neutral);
        if !still_neutral {
            self.active_auction = None;
            return Err(SimError::InvalidOwner);
        }
        let next_bid = if auction.player_leading {
            auction.current_bid_eur
        } else {
            auction.next_bid_eur()
        };
        if self.cash_eur < next_bid {
            return Err(SimError::InsufficientFunds {
                required_eur: next_bid,
                available_eur: self.cash_eur,
            });
        }
        auction.current_bid_eur = next_bid;
        auction.player_leading = true;
        auction.rounds_left = auction.rounds_left.saturating_sub(1);

        let rival_counter = auction.next_bid_eur();
        if auction.rounds_left > 0 && rival_counter <= auction.rival_max_bid_eur {
            auction.current_bid_eur = rival_counter;
            auction.player_leading = false;
            auction.rounds_left = auction.rounds_left.saturating_sub(1);
            self.active_auction = Some(auction);
            self.push_audio(AudioCue::RivalTaunt);
            self.bump_revision();
            return Ok(());
        }

        // Player wins the gavel!
        let pos = self.grid.building(auction.building_id).map_or_else(
            || tile_center_world(8, 8, 1, 1),
            |b| tile_center_world(b.x, b.z, b.w, b.h),
        );
        self.cash_eur = self.cash_eur.saturating_sub(next_bid);
        if let Some(bldg) = self.grid.building_mut(auction.building_id) {
            bldg.owner = BuildingOwner::Player;
            bldg.built_month = self.elapsed_months;
        }
        self.active_auction = None;
        self.auction_cooldown_months = roll_auction_cooldown(&mut self.rng);
        self.selected_building = Some(auction.building_id);
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: pos.x,
            y: 4.5,
            z: pos.z,
            scale: 1.25,
        });
        self.emit_popup(pos.x, 5.8, pos.z, &format_eur_signed(-next_bid), "expense");
        self.push_audio(AudioCue::GavelWin);
        self.push_toast("auction_won", -next_bid, ToastSeverity::Success);
        self.recompute_derived();
        self.advance_progression();
        self.bump_building_revision();
        Ok(())
    }

    /// Computes quarterly *Grundsteuer* property tax in EUR (2.5% Stage 4, 3.5% Stage 5+,
    /// `+0.8%` progressive step at `>= 5` player buildings when not offshore; halved offshore).
    #[must_use]
    /// Computes quarterly *Grundsteuer* property tax (Stage 4+ at 2.5%, steeper Stage 5/6 & rate-hike teeth).
    pub(crate) fn compute_quarterly_grundsteuer(&self) -> i64 {
        let offshore = self.politics.decree_flags().offshore_holding;
        let mut tax_bps = if self.unlock_stage >= 5 {
            if offshore { 180_i64 } else { 365_i64 }
        } else if offshore {
            120_i64
        } else {
            250_i64
        };
        if self.unlock_stage >= 6 && !offshore {
            tax_bps = tax_bps.saturating_add(30);
        }
        if !offshore && self.grid.count_player_non_road() >= 5 {
            tax_bps = tax_bps.saturating_add(90);
        }
        if self.unlock_stage >= 5 && matches!(self.market_phase, MarketPhase::RateHike) {
            tax_bps = tax_bps.saturating_add(60);
        }
        if matches!(self.planner.mutator, crate::ids::RunMutator::Zinsschock) {
            tax_bps = scale_bps(tax_bps, 13_500);
        }
        if self.has_pivot(crate::ids::BoardroomPivotId::BetonSyndikat) {
            tax_bps = scale_bps(tax_bps, 12_000);
        }
        let raw_tax = scale_bps(self.economy.asset_value_eur, tax_bps);
        scale_bps(raw_tax, self.difficulty.upkeep_bps())
    }

    fn step_street_gentrification_flips(&mut self) {
        let hot_kiez = self
            .kieze
            .iter()
            .find(|k| k.avg_hype >= 68.0 && k.avg_rent >= 22.0)
            .map(|k| k.id);
        if let Some(kid) = hot_kiez {
            let flipped = self.try_flip_neutral_spaeti_to_matcha(Some(kid));
            if flipped {
                self.recompute_derived();
            }
        }
    }

    /// Visibly flips one neutral `Spaeti` into a `MatchaBistro` on the 3D street when gentrification peaks.
    pub(crate) fn try_flip_neutral_spaeti_to_matcha(
        &mut self,
        kiez_filter: Option<KiezId>,
    ) -> bool {
        let target_id = self
            .grid
            .buildings
            .iter()
            .find(|b| {
                b.owner == BuildingOwner::Neutral
                    && b.kind == BuildingKind::Spaeti
                    && kiez_filter.is_none_or(|kid| kiez_for_building(b) == kid)
            })
            .map(|b| b.id);
        let Some(bid) = target_id else {
            return false;
        };
        let pos = if let Some(bldg) = self.grid.building_mut(bid) {
            bldg.kind = BuildingKind::MatchaBistro;
            tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h)
        } else {
            tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 1, 1)
        };
        self.politics.adjust_approval(FactionId::Creatives, -3.0);
        self.politics.adjust_approval(FactionId::Investors, 2.0);
        self.politics.referendum_pct = (self.politics.referendum_pct + 1.5).clamp(0.0, 100.0);
        self.pending_vfx.push(SimVfxEvent::DustBurst {
            x: pos.x,
            y: 0.4,
            z: pos.z,
            scale: 1.4,
        });
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: pos.x,
            y: 2.2,
            z: pos.z,
            scale: 1.2,
        });
        self.emit_popup(pos.x, 5.2, pos.z, "OAT-MILK FLIP!", "hype");
        self.push_audio(AudioCue::UpgradeDone);
        self.emit_banter(AdvisorId::Matti, "banter_gentrify_flip", 0, "");
        self.emit_ticker("ticker_gentrify_flip", 0, "");
        self.bump_building_revision();
        true
    }

    const fn effective_lobby_cost_eur(&self) -> i64 {
        let raw = faction_lobby_cost_eur(self.archetype);
        if (self.planner.boroughs_conquered_mask & 2) != 0 {
            scale_bps(raw, 8_000)
        } else {
            raw
        }
    }

    /// Executes a 1-click Tropico-style Berlin faction lobby action (Stage 4+, 3-month cooldown).
    pub(super) fn cmd_lobby_faction(&mut self, faction: FactionId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 4 {
            return Err(SimError::InvalidCommand("senate_requires_stage_4"));
        }
        if self.politics.lobby_cooldown(faction) > 0 {
            return Err(SimError::InvalidCommand("lobby_cooldown"));
        }
        let cost = self.effective_lobby_cost_eur();
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        self.politics.faction_lobby_cooldowns[faction.index()] = FACTION_LOBBY_COOLDOWN_MONTHS;

        match faction {
            FactionId::Tenants => {
                self.politics.adjust_approval(FactionId::Tenants, 12.0);
                self.politics.adjust_approval(FactionId::Investors, -3.0);
                self.politics.referendum_pct =
                    (self.politics.referendum_pct - 5.0).clamp(0.0, 100.0);
                self.politics.scandal_pct = (self.politics.scandal_pct + 2.0).clamp(0.0, 100.0);
                if let Some(bldg) = self
                    .grid
                    .buildings
                    .iter_mut()
                    .filter(|b| b.owner == BuildingOwner::Player && b.kind.is_residential())
                    .min_by_key(|b| (b.occupancy_pct, b.id.0))
                {
                    bldg.occupancy_pct = bldg.occupancy_pct.saturating_add(4).min(100);
                }
                self.push_audio(AudioCue::StampDecree);
                self.emit_banter(AdvisorId::Baerbel, "banter_lobby_tenants", -cost, "");
            }
            FactionId::Senate => {
                self.politics.adjust_approval(FactionId::Senate, 14.0);
                self.politics.adjust_approval(FactionId::Creatives, -2.0);
                self.politics.scandal_pct = (self.politics.scandal_pct + 6.0).clamp(0.0, 100.0);
                if let Some(max_cd) = self
                    .politics
                    .subsidy_cooldowns
                    .iter_mut()
                    .filter(|cd| **cd > 0)
                    .max()
                {
                    *max_cd = max_cd.saturating_sub(2);
                }
                self.push_audio(AudioCue::StampDecree);
                self.emit_banter(AdvisorId::Faxmann, "banter_lobby_senate", -cost, "");
            }
            FactionId::Investors => {
                self.politics.adjust_approval(FactionId::Investors, 12.0);
                self.politics.adjust_approval(FactionId::Tenants, -5.0);
                self.bonus_hype = (self.bonus_hype + 4.0).min(25.0);
                let max_rebate = cost.saturating_sub(500).max(0);
                let rebate = self.monthly_interest_eur.max(1_500).min(max_rebate);
                self.cash_eur = self.cash_eur.saturating_add(rebate);
                self.push_audio(AudioCue::CoinPayout);
                self.emit_banter(AdvisorId::Hebel, "banter_lobby_investors", rebate, "");
            }
            FactionId::Creatives => {
                self.politics.adjust_approval(FactionId::Creatives, 14.0);
                self.politics.adjust_approval(FactionId::Senate, -2.0);
                self.bonus_hype = (self.bonus_hype + 6.0).min(25.0);
                self.politics.referendum_pct =
                    (self.politics.referendum_pct + 3.0).clamp(0.0, 100.0);
                let target_id = self
                    .grid
                    .buildings
                    .iter()
                    .filter(|b| b.owner == BuildingOwner::Player && b.kind != BuildingKind::Road)
                    .min_by_key(|b| (b.condition_pct, b.id.0))
                    .map(|b| b.id);
                if let Some(bid) = target_id
                    && let Some(bldg) = self.grid.building_mut(bid)
                {
                    bldg.condition_pct = bldg.condition_pct.saturating_add(5).min(100);
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.pending_vfx.push(SimVfxEvent::GoldBurst {
                        x: pos.x,
                        y: 3.0,
                        z: pos.z,
                        scale: 1.0,
                    });
                }
                self.push_audio(AudioCue::BuildPlace);
                self.emit_banter(AdvisorId::Matti, "banter_lobby_creatives", -cost, "");
            }
        }

        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.emit_popup(rathaus.x, 7.6, rathaus.z, &format!("-€{cost}"), "expense");
        self.recompute_derived();
        self.evaluate_end_conditions();
        let _unlocked = crate::achievements::evaluate_achievements(self);
        self.bump_revision();
        Ok(())
    }

    /// Computes the one-time EUR fee to rezone and annex the 56-tile southern landmark reserve.
    #[must_use]
    pub const fn reserve_annex_cost_eur(&self) -> i64 {
        let base = match self.scenario {
            crate::ids::ScenarioId::KreuzKiez => 18_000,
            crate::ids::ScenarioId::MitteSpitze => 22_000,
            crate::ids::ScenarioId::OstPlatte => 14_000,
        };
        if matches!(self.archetype, crate::ids::Archetype::SubsidyBaron) {
            scale_bps(base, 7_500)
        } else {
            base
        }
    }

    /// Irreversibly rezones all 56 `TerrainKind::Reserve` tiles (`x = 3..=16, z = 16..=19`) into
    /// unroaded buildable `TerrainKind::Land` once Senate approval reaches `>= 70%`.
    pub(super) fn cmd_annex_reserve(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 4 {
            return Err(SimError::InvalidCommand("senate_requires_stage_4"));
        }
        if self.reserve_annexed {
            return Err(SimError::InvalidCommand("reserve_already_annexed"));
        }
        if self.politics.approval(FactionId::Senate) + 0.01 < 70.0 {
            return Err(SimError::InvalidCommand("reserve_requires_senate_70"));
        }
        let cost = self.reserve_annex_cost_eur();
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        self.reserve_annexed = true;
        for cell in &mut self.grid.tiles {
            if cell.terrain == TerrainKind::Reserve {
                cell.terrain = TerrainKind::Land;
            }
        }
        self.achievements.decrees_enacted = self.achievements.decrees_enacted.saturating_add(1);
        self.politics.referendum_pct = (self.politics.referendum_pct + 12.0).clamp(0.0, 100.0);
        self.politics.scandal_pct = (self.politics.scandal_pct + 10.0).clamp(0.0, 100.0);
        self.politics.adjust_approval(FactionId::Tenants, -14.0);
        self.politics.adjust_approval(FactionId::Creatives, -12.0);
        self.politics.adjust_approval(FactionId::Investors, 15.0);
        self.bonus_hype = (self.bonus_hype + 10.0).min(25.0);
        for fx in [22.0_f32, 38.0, 54.0] {
            self.pending_vfx.push(SimVfxEvent::DustBurst {
                x: fx,
                y: 0.4,
                z: 70.0,
                scale: 2.2,
            });
            self.pending_vfx.push(SimVfxEvent::GoldBurst {
                x: fx,
                y: 2.4,
                z: 70.0,
                scale: 1.6,
            });
        }
        self.emit_popup(38.0, 6.2, 70.0, "REZONED · 56 LOTS!", "hype");
        self.push_audio(AudioCue::StampDecree);
        self.emit_banter(AdvisorId::Baerbel, "banter_reserve_annexed", -cost, "");
        self.emit_ticker("ticker_reserve_annexed", -cost, "");
        self.bump_building_revision();
        self.recompute_derived();
        self.evaluate_end_conditions();
        self.bump_revision();
        Ok(())
    }

    /// Computes the effective build cost in EUR, applying the `-35%` Road / U-Bahn civic discount
    /// when the Act IV *Stadtentwicklungs-Charta* is active.
    #[must_use]
    pub const fn effective_build_cost_eur(&self, kind: BuildingKind) -> i64 {
        let base = crate::ids::building_spec(kind).cost_eur;
        if self.planner.city_charter_active
            && matches!(kind, BuildingKind::Road | BuildingKind::UbahnStation)
        {
            scale_bps(base, 6_500)
        } else {
            base
        }
    }

    /// Computes the one-time EUR fee to commission *Spree-Brücke Ost* (`x = 17`, `Stage 5+`).
    #[must_use]
    pub const fn east_bridge_cost_eur(&self) -> i64 {
        let base = 24_000_i64;
        if matches!(self.archetype, crate::ids::Archetype::SubsidyBaron) {
            scale_bps(base, 7_500)
        } else {
            base
        }
    }

    /// Computes the one-time EUR fee to enact *Stadtentwicklungs-Charta* (`Stage 6+` / `Endless`).
    #[must_use]
    pub const fn city_charter_cost_eur(&self) -> i64 {
        let base = 45_000_i64;
        if matches!(self.archetype, crate::ids::Archetype::SubsidyBaron) {
            scale_bps(base, 7_500)
        } else {
            base
        }
    }

    /// Commissions the 3rd Spree crossing (*Spree-Brücke Ost* at column `x = 17`, rows `9..=10`),
    /// linking north-east and south-east avenues and lifting district hype (`Stage 5+`, `Senate >= 65%`).
    pub(super) fn cmd_build_east_bridge(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("east_bridge_requires_stage_5"));
        }
        if self.planner.east_bridge_built {
            return Err(SimError::InvalidCommand("east_bridge_already_built"));
        }
        if self.politics.approval(FactionId::Senate) + 0.01 < 65.0 {
            return Err(SimError::InvalidCommand("east_bridge_requires_senate_65"));
        }
        let cost = self.east_bridge_cost_eur();
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        self.planner.east_bridge_built = true;
        let north = crate::grid::spree_north_row(17);
        for tz in [north, north + 1] {
            if let Some(cell) = self.grid.tile_mut(17, tz) {
                cell.terrain = TerrainKind::Bridge;
            }
        }
        self.grid.recompute_networks();
        self.achievements.decrees_enacted = self.achievements.decrees_enacted.saturating_add(1);
        self.politics.adjust_approval(FactionId::Senate, 8.0);
        self.politics.adjust_approval(FactionId::Investors, 8.0);
        self.bonus_hype = (self.bonus_hype + 6.0).min(25.0);
        self.pending_vfx.push(SimVfxEvent::DustBurst {
            x: 70.0,
            y: 0.4,
            z: 40.0,
            scale: 2.0,
        });
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: 70.0,
            y: 2.6,
            z: 40.0,
            scale: 1.6,
        });
        self.emit_popup(70.0, 6.0, 40.0, "BRÜCKE OST OPEN!", "hype");
        self.push_audio(AudioCue::UpgradeDone);
        self.emit_banter(AdvisorId::Faxmann, "banter_east_bridge_built", -cost, "");
        self.emit_ticker("ticker_east_bridge_built", -cost, "");
        self.bump_building_revision();
        self.recompute_derived();
        self.evaluate_end_conditions();
        self.bump_revision();
        Ok(())
    }

    /// Enacts the Act IV *Stadtentwicklungs-Charta* (`Stage 6+` / `Endless`, `Senate >= 75%`),
    /// rezoning municipal parks (preserving the Rathaus forecourt) into buildable `Land` and
    /// discounting Road & U-Bahn construction by `35%`.
    pub(super) fn cmd_claim_city_charter(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 6 && self.phase != GamePhase::Endless {
            return Err(SimError::InvalidCommand("charter_requires_stage_6"));
        }
        if self.planner.city_charter_active {
            return Err(SimError::InvalidCommand("charter_already_active"));
        }
        if self.politics.approval(FactionId::Senate) + 0.01 < 75.0 {
            return Err(SimError::InvalidCommand("charter_requires_senate_75"));
        }
        let cost = self.city_charter_cost_eur();
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        self.planner.city_charter_active = true;
        for z in 0..crate::GRID_SIZE_U8 {
            for x in 0..crate::GRID_SIZE_U8 {
                let is_plaza = (x == RATHAUS_ORIGIN_X || x == RATHAUS_ORIGIN_X + 1)
                    && z == RATHAUS_ORIGIN_Z + 2;
                if !is_plaza
                    && let Some(cell) = self.grid.tile_mut(x, z)
                    && cell.terrain == TerrainKind::Park
                {
                    cell.terrain = TerrainKind::Land;
                }
            }
        }
        self.grid.recompute_networks();
        self.achievements.decrees_enacted = self.achievements.decrees_enacted.saturating_add(1);
        self.politics.referendum_pct = (self.politics.referendum_pct + 8.0).clamp(0.0, 100.0);
        self.politics.scandal_pct = (self.politics.scandal_pct + 8.0).clamp(0.0, 100.0);
        self.politics.adjust_approval(FactionId::Tenants, -10.0);
        self.politics.adjust_approval(FactionId::Investors, 12.0);
        self.bonus_hype = (self.bonus_hype + 12.0).min(30.0);
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: rathaus.x,
            y: 6.4,
            z: rathaus.z,
            scale: 2.2,
        });
        self.emit_popup(rathaus.x, 7.8, rathaus.z, "CITY PLANNER!", "hype");
        self.push_audio(AudioCue::StampDecree);
        self.emit_banter(AdvisorId::Hebel, "banter_city_charter", -cost, "");
        self.emit_ticker("ticker_city_charter", -cost, "");
        self.bump_building_revision();
        self.recompute_derived();
        self.evaluate_end_conditions();
        self.bump_revision();
        Ok(())
    }

    /// Passes on the active *Zwangsversteigerung*, awarding the `Altbau` to *`ImmoRex` AG*.
    pub(super) fn cmd_auction_pass(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        let auction = self
            .active_auction
            .clone()
            .ok_or(SimError::InvalidCommand("no_active_auction"))?;
        self.close_auction_to_rival(auction.building_id);
        Ok(())
    }

    fn close_auction_to_rival(&mut self, building_id: BuildingId) {
        if let Some(bldg) = self.grid.building_mut(building_id)
            && bldg.owner == BuildingOwner::Neutral
        {
            bldg.owner = BuildingOwner::Rival;
            bldg.rent_tier = RentTier::Greedy;
            self.bump_building_revision();
        }
        self.active_auction = None;
        self.auction_cooldown_months = roll_auction_cooldown(&mut self.rng);
        self.push_audio(AudioCue::RivalTaunt);
        self.push_toast("auction_lost", 0, ToastSeverity::Warning);
        self.recompute_derived();
        self.bump_revision();
    }
}

fn format_eur_signed(amount: i64) -> String {
    let sign = if amount < 0 { "−" } else { "+" };
    let digits = amount.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    let len = digits.len();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!("{sign}€{grouped}")
}
