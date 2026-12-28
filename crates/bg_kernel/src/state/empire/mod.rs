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
        next.apply_mutator_setup(mutator);
        // Skip Stage-1 tutorial friction on subsequent boroughs so experienced moguls start expanding right away!
        next.unlock_stage = 2;
        next.tutorial_step = 3;
        next.recompute_derived();
        let target = next.desired_crowd_target();
        next.agents.populate_for_target(&next.grid, target);
        next.emit_banter(AdvisorId::Hebel, "banter_borough_expanded", carry_cash, "");
        next.push_toast("borough_expanded", carry_cash, ToastSeverity::Success);
        next.push_audio(AudioCue::VictoryFanfare);
        *self = next;
        Ok(())
    }
}
