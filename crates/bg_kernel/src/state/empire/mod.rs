//! Wave 23 replayability run mutators, late-game margin-call insolvency enforcement,
//! and multi-district Berlin empire expansion (`ExpandToBorough`).

use crate::{
    ids::{
        AdvisorId, AudioCue, BANKRUPTCY_THRESHOLD_EUR, GamePhase, MarketPhase, RATHAUS_ORIGIN_X,
        RATHAUS_ORIGIN_Z, RunMutator, ScenarioId, SimError, ToastSeverity, tile_center_world,
    },
    numeric::scale_bps,
    rival::spawn_stage5_rival,
};

use super::SimState;

/// Hard single-quarter insolvency cliff in EUR at Stage 4+ (immediate bailiff foreclosure).
const SEVERE_INSOLVENCY_EUR: i64 = -20_000;

/// Minimum and maximum war-chest EUR carried when expanding into a new Berlin borough.
const BOROUGH_CARRY_MIN_EUR: i64 = 28_000;
const BOROUGH_CARRY_MAX_EUR: i64 = 60_000;

/// Quarterly dividend per conquered borough during `Boom`/`Bubble` (`-3,000` capital call in downturns).
const BOROUGH_DIVIDEND_EUR: i64 = 4_000;
const BOROUGH_CAPITAL_CALL_EUR: i64 = 3_000;

impl SimState {
    /// Applies initial setup effects for the active [`RunMutator`] on a fresh campaign run.
    pub(super) fn apply_mutator_setup(&mut self, mutator: RunMutator) {
        self.planner.mutator = mutator;
        match mutator {
            RunMutator::None | RunMutator::Mietendeckel => {}
            RunMutator::Zinsschock => {
                self.market_phase = MarketPhase::RateHike;
                self.market_months_left = 12;
                self.loan_apr_pct = MarketPhase::RateHike.apr_pct();
            }
            RunMutator::RivalBlitz => {
                if self.rival_buildings == 0 {
                    let spawned = spawn_stage5_rival(&mut self.grid, 0);
                    self.rival_buildings = spawned;
                    self.rival_cash_eur = self.rival_cash_eur.max(24_000);
                }
                self.auction_cooldown_months = 4;
            }
        }
    }

    /// Marks the active scenario's bit inside `planner.boroughs_conquered_mask`.
    pub(super) fn mark_current_borough_conquered(&mut self) {
        self.planner.boroughs_conquered_mask |= self.scenario.mask_bit();
    }

    /// Executes quarterly property tax (*Grundsteuer*), multi-borough holding dividends / capital
    /// calls, and late-game margin-call insolvency checks.
    pub(super) fn step_quarterly_settlement(&mut self, sync_agents: bool) {
        if self.unlock_stage >= 4 {
            let grundsteuer = self.compute_quarterly_grundsteuer();
            if grundsteuer > 0 {
                self.cash_eur = self.cash_eur.saturating_sub(grundsteuer);
                if sync_agents && grundsteuer >= 1_500 {
                    let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
                    self.emit_popup(r.x, 7.2, r.z, &format!("STEUER -€{grundsteuer}"), "expense");
                    self.push_toast("grundsteuer_paid", -grundsteuer, ToastSeverity::Info);
                }
            }
        }
        self.apply_quarterly_holding_dividends(sync_agents);
        self.apply_quarterly_bankruptcy_and_margin_teeth(sync_agents);
    }

    /// Applies quarterly subsidiary holding dividends (`+€4k/borough` in `Boom`/`Bubble`) or
    /// capital calls (`-€3k/borough` in `RateHike`/`Recession`) for conquered Berlin boroughs.
    pub(super) fn apply_quarterly_holding_dividends(&mut self, sync_agents: bool) {
        let count = i64::from(self.planner.boroughs_conquered_mask.count_ones());
        if count <= 0 || self.unlock_stage < 2 {
            return;
        }
        let delta = match self.market_phase {
            MarketPhase::Boom | MarketPhase::Bubble => count.saturating_mul(BOROUGH_DIVIDEND_EUR),
            MarketPhase::RateHike | MarketPhase::Recession => {
                -count.saturating_mul(BOROUGH_CAPITAL_CALL_EUR)
            }
        };
        self.cash_eur = self.cash_eur.saturating_add(delta);
        if sync_agents {
            let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
            let label = if delta >= 0 {
                format!("HOLDING +€{delta}")
            } else {
                format!("CAPITAL CALL -€{}", delta.abs())
            };
            self.emit_popup(
                r.x,
                7.9,
                r.z,
                &label,
                if delta >= 0 { "income" } else { "alert" },
            );
        }
    }

    /// Enforces tougher late-game bankruptcy teeth at quarter end:
    /// - Margin-call surcharge (`2.5%` of excess debt above collateral limit at Stage 5+).
    /// - Negative cash during an active Margin Call counts toward bankruptcy immediately.
    /// - Cash below `-€20,000` at Stage 4+ triggers immediate insolvency.
    pub(super) fn apply_quarterly_bankruptcy_and_margin_teeth(&mut self, sync_agents: bool) {
        if self.unlock_stage >= 5 && self.margin_call_active {
            let excess = self.loan_balance_eur.saturating_sub(self.loan_limit_eur);
            let fee = scale_bps(excess.max(0), 250);
            if fee > 0 {
                self.cash_eur = self.cash_eur.saturating_sub(fee);
                if sync_agents {
                    let r = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
                    self.emit_popup(r.x, 7.6, r.z, &format!("MARGIN -€{fee}"), "alert");
                }
            }
        }

        let severe_cliff = self.unlock_stage >= 4 && self.cash_eur < SEVERE_INSOLVENCY_EUR;
        let margin_bleed = self.unlock_stage >= 5 && self.margin_call_active && self.cash_eur < 0;

        if severe_cliff {
            self.bankrupt_quarters = crate::ids::BANKRUPTCY_QUARTERS_LIMIT;
            self.push_toast("bankruptcy_warning", self.cash_eur, ToastSeverity::Danger);
        } else if self.cash_eur < BANKRUPTCY_THRESHOLD_EUR || margin_bleed {
            self.bankrupt_quarters = self.bankrupt_quarters.saturating_add(1);
            self.push_toast("bankruptcy_warning", self.cash_eur, ToastSeverity::Danger);
        } else {
            self.bankrupt_quarters = 0;
        }
    }

    /// Expands the player's Berlin real-estate empire into `next_scenario` after winning a
    /// district, entering Endless, or enacting the Act IV *Stadtentwicklungs-Charta*.
    ///
    /// Carries forward the player's archetype, difficulty, mutator, achievements, conquered-borough
    /// mask, incremented empire tier, and a 25% war chest (`€35k..€120k`) into the new borough.
    pub(super) fn cmd_expand_to_borough(
        &mut self,
        next_scenario: ScenarioId,
    ) -> Result<(), SimError> {
        let eligible = self.phase.is_victory()
            || self.phase == GamePhase::Endless
            || (self.phase == GamePhase::Playing
                && self.unlock_stage >= 6
                && self.planner.city_charter_active);
        if !eligible {
            return Err(SimError::InvalidCommand("borough_expand_locked"));
        }
        let mut conquered = self.planner.boroughs_conquered_mask;
        if self.phase.is_victory() || self.phase == GamePhase::Endless {
            conquered |= self.scenario.mask_bit();
        }
        let next_tier = self.planner.empire_tier.saturating_add(1).min(5);
        let carry_cash = scale_bps(self.economy.net_worth_eur.max(0), 2_500)
            .clamp(BOROUGH_CARRY_MIN_EUR, BOROUGH_CARRY_MAX_EUR);
        let archetype = self.archetype;
        let difficulty = self.difficulty;
        let mutator = self.planner.mutator;
        let achievements = self.achievements;
        let next_seed = self.seed.wrapping_add(u64::from(next_tier) * 7_919 + 137);

        let mut next = Self::new_game_with_scenario(archetype, next_seed, next_scenario);
        next.difficulty = difficulty;
        next.cash_eur = carry_cash.max(archetype.starting_cash_eur());
        next.achievements = achievements;
        next.planner.boroughs_conquered_mask = conquered;
        next.planner.empire_tier = next_tier;
        next.planner.pivots_mask = self.planner.pivots_mask;
        next.apply_mutator_setup(mutator);
        // Skip Stage-1 tutorial friction on subsequent boroughs so experienced moguls start expanding right away!
        next.unlock_stage = 2;
        next.tutorial_step = 3;
        next.maybe_roll_annual_boardroom_pivot(true);
        next.recompute_derived();
        let target = next.desired_crowd_target();
        next.agents.populate_for_target(&next.grid, target);
        next.emit_banter(AdvisorId::Hebel, "banter_borough_expanded", carry_cash, "");
        next.push_toast("borough_expanded", carry_cash, ToastSeverity::Success);
        next.push_audio(AudioCue::VictoryFanfare);
        *self = next;
        Ok(())
    }

    /// Returns `true` when permanent Boardroom Pivot `pivot` is active on this run.
    #[inline]
    #[must_use]
    pub const fn has_pivot(&self, pivot: crate::ids::BoardroomPivotId) -> bool {
        (self.planner.pivots_mask & pivot.mask_bit()) != 0
    }

    /// Rolls 3 distinct unpicked annual *Geschäftsmodell* Boardroom Pivots at the end of Years
    /// 1, 2, or 3 (or immediately on borough expansion when `force == true`).
    pub(super) fn maybe_roll_annual_boardroom_pivot(&mut self, force: bool) {
        if !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            return;
        }
        if self.planner.pending_pivots.iter().any(Option::is_some) {
            return;
        }
        if self.planner.pivots_mask.count_ones() >= 3 {
            return;
        }
        if !force
            && (self.sandbox
                || self.unlock_stage < 3
                || self.elapsed_months == 0
                || !self.elapsed_months.is_multiple_of(12))
        {
            return;
        }
        let mut pool = Vec::with_capacity(6);
        for p in crate::ids::BoardroomPivotId::ALL {
            if !self.has_pivot(p) {
                pool.push(p);
            }
        }
        if pool.len() < 3 {
            return;
        }
        let mut pivot_rng = crate::core::Xoshiro256PlusPlus::from_seed(
            crate::core::derive_sub_seed(self.seed, "bg_pivot", u64::from(self.elapsed_months)),
        );
        let mut chosen = [None; 3];
        for slot in &mut chosen {
            let idx = pivot_rng.range_usize(0, pool.len() - 1);
            *slot = Some(pool.swap_remove(idx));
        }
        self.planner.pending_pivots = chosen;
        self.push_audio(AudioCue::DilemmaPop);
    }

    /// Permanently activates `pivot` from the currently open 3-card Boardroom Pivot draft.
    pub(super) fn cmd_select_boardroom_pivot(
        &mut self,
        pivot: crate::ids::BoardroomPivotId,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        if !self.planner.pending_pivots.contains(&Some(pivot)) {
            return Err(SimError::InvalidChoice);
        }
        self.planner.pivots_mask |= pivot.mask_bit();
        self.planner.pending_pivots = [None; 3];
        if pivot == crate::ids::BoardroomPivotId::EigenbedarfKanzlei {
            let cur = self.politics.approval(crate::ids::FactionId::Tenants);
            if cur > 50.0 {
                self.politics
                    .adjust_approval(crate::ids::FactionId::Tenants, 50.0 - cur);
            }
        }
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.pending_vfx.push(super::SimVfxEvent::GoldBurst {
            x: rathaus.x,
            y: 6.0,
            z: rathaus.z,
            scale: 1.6,
        });
        self.emit_popup(rathaus.x, 7.4, rathaus.z, "STRATEGY LOCKED!", "hype");
        self.push_audio(AudioCue::StampDecree);
        self.emit_banter(AdvisorId::Hebel, "banter_boardroom_pivot", 0, "");
        self.push_toast("boardroom_pivot_locked", 0, ToastSeverity::Success);
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    /// Executes a creative playground action strictly when `self.sandbox == true`.
    pub(super) fn cmd_sandbox_action(
        &mut self,
        action: crate::ids::SandboxActionKind,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        if !self.sandbox {
            return Err(SimError::InvalidCommand("sandbox_only"));
        }
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        match action {
            crate::ids::SandboxActionKind::AddCash => {
                self.cash_eur = self.cash_eur.saturating_add(100_000);
                self.emit_popup(rathaus.x, 7.2, rathaus.z, "+€100,000", "income");
                self.push_audio(AudioCue::CoinPayout);
            }
            crate::ids::SandboxActionKind::CalmCity => {
                self.politics.referendum_pct = 0.0;
                self.politics.scandal_pct = 0.0;
                self.politics.transient_unrest = 0.0;
                self.active_protest_count = 0;
                self.referendum_countdown_months = None;
                self.emit_popup(rathaus.x, 7.2, rathaus.z, "KIEZ CALM!", "hype");
                self.push_audio(AudioCue::AdvisorChime);
            }
            crate::ids::SandboxActionKind::CycleMarket => {
                self.market_phase = match self.market_phase {
                    MarketPhase::Boom => MarketPhase::Bubble,
                    MarketPhase::Bubble => MarketPhase::RateHike,
                    MarketPhase::RateHike => MarketPhase::Recession,
                    MarketPhase::Recession => MarketPhase::Boom,
                };
                self.market_months_left = 8;
                self.push_audio(AudioCue::StampDecree);
            }
            crate::ids::SandboxActionKind::UnlockMasterplan => {
                self.reserve_annexed = true;
                self.planner.east_bridge_built = true;
                self.planner.city_charter_active = true;
                let north = crate::grid::spree_north_row(17);
                for tz in [north, north + 1] {
                    if let Some(cell) = self.grid.tile_mut(17, tz) {
                        cell.terrain = crate::ids::TerrainKind::Bridge;
                    }
                }
                for z in 0..crate::ids::GRID_SIZE_U8 {
                    for x in 0..crate::ids::GRID_SIZE_U8 {
                        let is_rathaus_plaza = (x == 8 || x == 9) && z == 6;
                        if is_rathaus_plaza {
                            continue;
                        }
                        if let Some(cell) = self.grid.tile_mut(x, z)
                            && matches!(
                                cell.terrain,
                                crate::ids::TerrainKind::Reserve | crate::ids::TerrainKind::Park
                            )
                        {
                            cell.terrain = crate::ids::TerrainKind::Land;
                        }
                    }
                }
                self.grid.recompute_networks();
                self.push_audio(AudioCue::UpgradeDone);
                self.bump_building_revision();
            }
            crate::ids::SandboxActionKind::TriggerChaos => {
                let month_num = self.month_number().max(12);
                let has_oma = self.has_oma_erna();
                if self.active_dilemma.is_none()
                    && let Some(idx) = crate::dilemmas::pick_next_dilemma(
                        &mut self.rng,
                        month_num,
                        self.dilemma_seen_mask,
                        has_oma,
                        self.offshore_eur,
                        self.rival_buildings > 0,
                    )
                {
                    self.active_dilemma = Some(crate::dilemmas::ActiveDilemma {
                        def_index: idx,
                        expires_months: 4,
                    });
                    if let Some(bit) = 1_u32.checked_shl(u32::from(idx)) {
                        self.dilemma_seen_mask |= bit;
                    }
                    self.push_audio(AudioCue::DilemmaPop);
                } else {
                    self.trigger_disaster(crate::ids::DisasterKind::ExpropriationRally);
                }
            }
        }
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    /// Toggles *Nur Barzahlung* (cash-only money-laundering front) on a player shop (`Stage 5+`).
    pub(super) fn cmd_toggle_cash_front(
        &mut self,
        id: crate::ids::BuildingId,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("cash_front_requires_stage_5"));
        }
        let (now_on, pos) = {
            let bldg = self
                .grid
                .building_mut(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != crate::ids::BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !bldg.kind.is_creative_venue() {
                return Err(SimError::InvalidCommand("requires_commercial_venue"));
            }
            bldg.cash_front = !bldg.cash_front;
            (
                bldg.cash_front,
                tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h),
            )
        };
        self.push_audio(if now_on {
            AudioCue::OffshoreSkim
        } else {
            AudioCue::UiClick
        });
        if now_on {
            self.emit_popup(pos.x, 5.4, pos.z, "NUR BARZAHLUNG!", "hype");
            self.push_toast("cash_front_on", 0, ToastSeverity::Info);
        } else {
            self.push_toast("cash_front_off", 0, ToastSeverity::Info);
        }
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    /// Processes monthly Swiss offshore laundering and *Steuerfahndung* tax-raid risk across
    /// active *Nur Barzahlung* commercial venues (`Stage 5+`).
    pub(super) fn step_cash_front_laundering(&mut self) {
        if self.unlock_stage < 5 || !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            return;
        }
        let mut total_laundered = 0_i64;
        let mut active_shops: Vec<(f32, f32)> = Vec::new();
        for bldg in &self.grid.buildings {
            if bldg.owner == crate::ids::BuildingOwner::Player
                && bldg.kind.is_creative_venue()
                && bldg.cash_front
                && bldg.condition == crate::ids::BuildingCondition::Normal
            {
                total_laundered = total_laundered
                    .saturating_add(crate::economy::cash_front_launder_eur(bldg.kind));
                let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                active_shops.push((pos.x, pos.z));
            }
        }
        if active_shops.is_empty() {
            return;
        }
        let cap = crate::ids::OFFSHORE_TARGET_EUR.saturating_mul(2);
        let effective_cap = cap.max(self.offshore_eur);
        self.offshore_eur = self
            .offshore_eur
            .saturating_add(total_laundered)
            .min(effective_cap);
        let scandal_add = crate::numeric::usize_to_f32(active_shops.len()) * 1.4;
        self.politics.scandal_pct = (self.politics.scandal_pct + scandal_add).clamp(0.0, 100.0);
        if let Some(&(px, pz)) = active_shops.first() {
            self.emit_popup(
                px,
                5.2,
                pz,
                &format!("+€{total_laundered} ZÜRICH"),
                "income",
            );
        }
        if self.politics.scandal_pct >= 32.0 {
            let mut raid_rng =
                crate::core::Xoshiro256PlusPlus::from_seed(crate::core::derive_sub_seed(
                    self.seed,
                    "bg_launder",
                    u64::from(self.elapsed_months),
                ));
            for &(px, pz) in &active_shops {
                if raid_rng.chance(0.06) {
                    let fine = 12_000_i64;
                    self.cash_eur = self.cash_eur.saturating_sub(fine);
                    self.politics.scandal_pct = (self.politics.scandal_pct + 6.0).clamp(0.0, 100.0);
                    self.raids_suffered = self.raids_suffered.saturating_add(1);
                    self.emit_popup(px, 5.8, pz, "STEUERFAHNDUNG!", "alert");
                    self.push_audio(AudioCue::RaidSiren);
                    self.emit_banter(AdvisorId::Faxmann, "banter_cash_front_raid", -fine, "");
                    self.push_toast("cash_front_raid", -fine, ToastSeverity::Warning);
                    break;
                }
            }
        }
    }
}
