//! Six-stage organic progression (`1..=6`), golden onboarding beacon targeting,
//! sandbox initialization, and neutral-property buy/sell commands (`docs/CONTRACTS_V3.md`).

use crate::{
    ids::{
        AdvisorId, Archetype, AudioCue, BuildingCondition, BuildingId, BuildingKind, BuildingOwner,
        GamePhase, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, RentTier, STARTER_TILE_X, STARTER_TILE_Z,
        ScenarioId, SimError, TileCoord, ToastSeverity, tile_center_world,
    },
    rival::spawn_stage5_rival,
};

use super::{SimState, SimVfxEvent};

/// One-time celebratory "Kiez-Bonus" granted when advancing from Stage 3 into Stage 4.
pub(crate) const STAGE_4_KIEZ_BONUS_EUR: i64 = 8_000;

/// Snapshot of the player's current organic progression milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoalProgress {
    /// Canonical localization key (`goal_raise_rent` .. `goal_win_berlin`).
    pub key: &'static str,
    /// Current progress count/value toward `target`.
    pub current: i64,
    /// Target count/value required to advance.
    pub target: i64,
}

impl SimState {
    /// Starts a sandbox campaign at Stage 6 with all tools unlocked, 6 starter houses,
    /// 2 rival blocks, and `95,000 EUR` starting cash (`kreuz_kiez`).
    #[must_use]
    pub fn new_sandbox(archetype: Archetype, seed: u64) -> Self {
        Self::new_sandbox_with_scenario(archetype, seed, ScenarioId::KreuzKiez)
    }

    /// Starts a sandbox campaign at Stage 6 for a specific [`ScenarioId`].
    #[must_use]
    pub fn new_sandbox_with_scenario(
        archetype: Archetype,
        seed: u64,
        scenario: ScenarioId,
    ) -> Self {
        let mut state = Self::new_game_with_scenario(archetype, seed, scenario);
        state.unlock_stage = 6;
        state.sandbox = true;
        state.cash_eur = 95_000;
        state.tutorial_step = 3;
        state.politics.referendum_pct = 10.0;
        state.politics.scandal_pct = 4.0;
        state.dilemma_cooldown_months = 2;
        state.disaster_cooldown_months = 3;

        // Convert 4 adjacent neutral Altbauten + build (6, 5) for 6 total player houses.
        let convert_coords = [(7_u8, 6_u8), (7, 5), (4, 6), (10, 6)];
        for (x, z) in convert_coords {
            if let Some(id) = state.grid.building_at(x, z).map(|b| b.id)
                && let Some(bldg) = state.grid.building_mut(id)
            {
                bldg.owner = BuildingOwner::Player;
            }
        }
        if let Ok(id) =
            state
                .grid
                .try_place_internal(BuildingKind::Altbau, TileCoord::new(6, 5), 1, 0)
            && let Some(bldg) = state.grid.building_mut(id)
        {
            bldg.owner = BuildingOwner::Player;
        }

        // Civic Heizwerks on the industrial edges keep the sandbox starter district powered.
        for (x, z) in [(1_u8, 9_u8), (15, 6)] {
            if let Ok(id) =
                state
                    .grid
                    .try_place_internal(BuildingKind::Heizwerk, TileCoord::new(x, z), 0, 0)
                && let Some(bldg) = state.grid.building_mut(id)
            {
                bldg.owner = BuildingOwner::Civic;
            }
        }

        let _spawned = spawn_stage5_rival(&mut state.grid, 0);
        state.recompute_derived();
        let target = state.desired_crowd_target();
        state.agents.populate_for_target(&state.grid, target);
        state
    }

    /// World-space `X` coordinate of the starter player `Altbau` (`26.0 m`).
    #[inline]
    #[must_use]
    pub fn starter_focus_x(&self) -> f32 {
        tile_center_world(STARTER_TILE_X, STARTER_TILE_Z, 1, 1).x
    }

    /// World-space `Z` coordinate of the starter player `Altbau` (`26.0 m`).
    #[inline]
    #[must_use]
    pub fn starter_focus_z(&self) -> f32 {
        tile_center_world(STARTER_TILE_X, STARTER_TILE_Z, 1, 1).z
    }

    /// Returns the active stage milestone key, current value, and target value.
    #[must_use]
    pub fn goal_progress(&self) -> GoalProgress {
        match self.unlock_stage {
            1 => GoalProgress {
                key: "goal_raise_rent",
                current: i64::from(self.has_raised_any_rent()),
                target: 1,
            },
            2 => GoalProgress {
                key: "goal_own_three",
                current: i64::from(self.grid.count_player_non_road()),
                target: 3,
            },
            3 => GoalProgress {
                key: "goal_merge_block",
                current: i64::from(self.grid.count_player_superblocks()),
                target: 1,
            },
            4 => GoalProgress {
                key: "goal_claim_grant",
                current: i64::from(self.subsidies_claimed_total),
                target: 1,
            },
            5 => GoalProgress {
                key: "goal_reach_300k",
                current: self.economy.net_worth_eur.max(0),
                target: 300_000,
            },
            _ => GoalProgress {
                key: "goal_win_berlin",
                current: self.economy.net_worth_eur.max(0),
                target: self.victory_targets().0,
            },
        }
    }

    /// Returns `true` if any player-owned residential building is priced above `Fair`.
    #[must_use]
    pub(super) fn has_raised_any_rent(&self) -> bool {
        self.grid.buildings.iter().any(|b| {
            b.owner == BuildingOwner::Player
                && b.kind.is_residential()
                && b.rent_tier > RentTier::Fair
        })
    }

    /// Advances `unlock_stage` whenever the active milestone is met, firing stage-entry hooks.
    pub(super) fn advance_progression(&mut self) {
        if !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            return;
        }
        let mut changed = false;
        while self.unlock_stage < 6 {
            let goal = self.goal_progress();
            if goal.current < goal.target {
                break;
            }
            self.unlock_stage = self.unlock_stage.saturating_add(1).min(6);
            self.on_enter_stage(self.unlock_stage);
            changed = true;
        }
        if changed {
            self.recompute_derived();
            self.bump_building_revision();
        }
    }

    fn on_enter_stage(&mut self, stage: u8) {
        let stage_i64 = i64::from(stage);
        self.push_toast("stage_unlock", stage_i64, ToastSeverity::Success);
        match stage {
            2 => {
                self.advance_tutorial(0);
                self.emit_banter(AdvisorId::Hebel, "banter_stage_2", 2, "");
            }
            3 => {
                self.emit_banter(AdvisorId::Hebel, "banter_stage_3", 3, "");
            }
            4 => {
                self.advance_tutorial(1);
                self.cash_eur = self.cash_eur.saturating_add(STAGE_4_KIEZ_BONUS_EUR);
                self.push_audio(AudioCue::CoinPayout);
                let bonus_pos = self
                    .selected_building
                    .and_then(|id| self.grid.building(id))
                    .map_or_else(
                        || tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2),
                        |b| tile_center_world(b.x, b.z, b.w, b.h),
                    );
                self.emit_popup(bonus_pos.x, 8.4, bonus_pos.z, "+€8,000", "income");
                self.politics.referendum_pct = self.politics.referendum_pct.max(10.0);
                self.dilemma_cooldown_months = self.dilemma_cooldown_months.max(2);
                self.demand_cooldown_months = self.demand_cooldown_months.max(2);
                if !self.has_oma_erna()
                    && let Some(id) = self.grid.building_at(7, 5).map(|b| b.id)
                    && let Some(bldg) = self.grid.building_mut(id)
                    && bldg.kind == BuildingKind::Altbau
                {
                    bldg.has_oma_erna = true;
                }
                self.emit_banter(AdvisorId::Faxmann, "banter_stage_4", 4, "");
            }
            5 => {
                self.advance_tutorial(2);
                self.disaster_cooldown_months = self.disaster_cooldown_months.max(3);
                if self.rival_buildings == 0 {
                    let spawned = spawn_stage5_rival(&mut self.grid, self.elapsed_months);
                    if spawned > 0 {
                        self.rival_buildings = spawned;
                        self.push_audio(AudioCue::RivalTaunt);
                        self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_enter", 0, "");
                        self.emit_ticker("ticker_rival_enter", i64::from(spawned), "");
                    }
                }
            }
            6 => {
                self.emit_banter(AdvisorId::Hebel, "banter_stage_6", 6, "");
                self.maybe_start_referendum_countdown(self.month_number());
            }
            _ => {}
        }
    }

    /// Recomputes `beacon_building_id` (Stage 1 = starter house, Stage 2 = nearest affordable
    /// neutral house, Stage 3+ or non-`Playing` = `None`).
    pub(super) fn refresh_beacon(&mut self) {
        if self.phase != GamePhase::Playing {
            self.beacon_building_id = None;
            return;
        }
        self.beacon_building_id = match self.unlock_stage {
            1 => self
                .grid
                .building_at(STARTER_TILE_X, STARTER_TILE_Z)
                .filter(|b| b.owner == BuildingOwner::Player)
                .or_else(|| {
                    self.grid
                        .buildings
                        .iter()
                        .find(|b| b.owner == BuildingOwner::Player && b.kind.is_residential())
                })
                .map(|b| b.id.0),
            2 => self.nearest_affordable_neutral_id(),
            _ => None,
        };
    }

    fn nearest_affordable_neutral_id(&self) -> Option<u32> {
        let sx = i32::from(STARTER_TILE_X);
        let sz = i32::from(STARTER_TILE_Z);
        let mut best: Option<(i32, u32)> = None;
        for bldg in &self.grid.buildings {
            if bldg.owner != BuildingOwner::Neutral || !bldg.kind.is_residential() {
                continue;
            }
            let price = self.neutral_buy_price(bldg.kind, bldg.luxury);
            if price <= 0 || self.cash_eur < price {
                continue;
            }
            let dx = i32::from(bldg.x) - sx;
            let dz = i32::from(bldg.z) - sz;
            let dist_sq = dx * dx + dz * dz;
            let candidate = (dist_sq, bldg.id.0);
            if best.is_none_or(|prev| candidate < prev) {
                best = Some(candidate);
            }
        }
        best.map(|entry| entry.1)
    }

    /// Returns the next disaster cooldown in months based on progression stage.
    pub(super) fn next_disaster_cooldown(&mut self) -> u8 {
        if self.unlock_stage <= 5 {
            u8::try_from(self.rng.range_usize(6, 8)).unwrap_or(6)
        } else {
            u8::try_from(self.rng.range_usize(5, 7)).unwrap_or(5)
        }
    }

    /// Purchases a `BuildingOwner::Neutral` building (valid from Stage 2 onward).
    pub(super) fn cmd_buy_neutral(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 2 {
            return Err(SimError::InvalidCommand("buy_requires_stage_2"));
        }
        if self
            .active_auction
            .as_ref()
            .is_some_and(|a| a.building_id == id)
        {
            return Err(SimError::InvalidCommand("building_in_active_auction"));
        }
        let (price, pos) = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Neutral {
                return Err(SimError::InvalidOwner);
            }
            let price = self.neutral_buy_price(bldg.kind, bldg.luxury);
            if price <= 0 {
                return Err(SimError::InvalidOwner);
            }
            (price, tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h))
        };
        if self.cash_eur < price {
            return Err(SimError::InsufficientFunds {
                required_eur: price,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(price);
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.owner = BuildingOwner::Player;
            bldg.built_month = self.elapsed_months;
        }
        self.selected_building = Some(id);
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: pos.x,
            y: 4.2,
            z: pos.z,
            scale: 1.15,
        });
        self.pending_vfx.push(SimVfxEvent::FloatingMoney {
            x: pos.x,
            y: 5.5,
            z: pos.z,
            amount_eur: -price,
        });
        self.emit_popup(pos.x, 5.8, pos.z, &format!("-€{price}"), "expense");
        self.push_audio(AudioCue::CoinPayout);
        self.push_toast("neutral_bought", -price, ToastSeverity::Success);
        self.recompute_derived();
        self.advance_progression();
        self.evaluate_end_conditions();
        self.bump_building_revision();
        Ok(())
    }

    /// Sells a player-owned building back to `BuildingOwner::Neutral` for `75%` of invested value
    /// (valid from Stage 3 onward).
    pub(super) fn cmd_sell_building(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 3 {
            return Err(SimError::InvalidCommand("sell_requires_stage_3"));
        }
        let (refund, pos) = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !(bldg.kind.is_residential() || bldg.kind.is_creative_venue())
                || matches!(bldg.kind, BuildingKind::MegaTower)
            {
                return Err(SimError::NotDemolishable);
            }
            if !matches!(
                bldg.condition,
                BuildingCondition::Normal | BuildingCondition::PipeBurst
            ) {
                return Err(SimError::InvalidCondition);
            }
            let refund = self.player_sell_refund(bldg);
            if refund <= 0 {
                return Err(SimError::NotDemolishable);
            }
            (refund, tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h))
        };
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.owner = BuildingOwner::Neutral;
            bldg.rent_tier = RentTier::Fair;
            bldg.vacation_rental = false;
            bldg.heat_throttled = false;
            bldg.cash_front = false;
            bldg.condition = BuildingCondition::Normal;
            bldg.condition_age_months = 0;
        }
        self.cash_eur = self.cash_eur.saturating_add(refund);
        if self.selected_building == Some(id) {
            self.selected_building = None;
        }
        self.pending_vfx.push(SimVfxEvent::FloatingMoney {
            x: pos.x,
            y: 5.0,
            z: pos.z,
            amount_eur: refund,
        });
        self.emit_popup(pos.x, 5.2, pos.z, &format!("+€{refund}"), "income");
        self.push_audio(AudioCue::CoinPayout);
        self.push_toast("building_sold", refund, ToastSeverity::Info);
        self.recompute_derived();
        self.advance_progression();
        self.bump_building_revision();
        Ok(())
    }
}
