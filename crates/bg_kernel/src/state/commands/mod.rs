//! Command dispatch and gameplay action handlers for [`SimState`].

use crate::{
    economy::{demolish_refund_eur, repair_cost_eur},
    events::{
        CourtCaseInput, build_court_case, disaster_resolution_spec, judge_quirk_for_case,
        protest_dispersal_spec, rebuttal_key_for_claim,
    },
    grid::MergePlan,
    history::UndoRecord,
    ids::{
        AdvisorId, Archetype, AudioCue, BuildingCondition, BuildingId, BuildingKind, BuildingOwner,
        DisasterKind, FURNISHED_LOOPHOLE_COST_EUR, FactionId, GamePhase, MAX_MAINTENANCE_PCT,
        MIN_MAINTENANCE_PCT, ProtestMethod, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, RentTier,
        ScenarioId, SimError, TILE_SIZE_M, TileCoord, ToastSeverity, ToolMode,
        UPGRADE_DURATION_TICKS, building_spec, tile_center_world,
    },
    numeric::scale_bps,
    politics::{is_building_unlocked_for_stage, is_tool_unlocked_for_stage},
};

use super::{SimCommand, SimState, SimVfxEvent};

impl SimState {
    /// Dispatches a typed [`SimCommand`] to this simulation state.
    ///
    /// # Errors
    /// Returns a descriptive [`SimError`] without mutating financial state when invalid.
    pub fn apply_command(&mut self, cmd: SimCommand) -> Result<(), SimError> {
        let res = self.dispatch_command(cmd);
        if res.is_err() {
            self.push_audio(AudioCue::UiError);
        } else {
            let _unlocked = crate::achievements::evaluate_achievements(self);
        }
        res
    }

    fn dispatch_command(&mut self, cmd: SimCommand) -> Result<(), SimError> {
        match cmd {
            SimCommand::StartGame {
                archetype,
                seed,
                sandbox,
                scenario,
                mutator,
            } => {
                self.cmd_start_game(archetype, seed, sandbox, scenario, mutator);
                Ok(())
            }
            SimCommand::ContinueEndless => {
                if !self.phase.is_victory() {
                    return Err(SimError::InvalidPhase);
                }
                self.phase = GamePhase::Endless;
                self.newspaper = None;
                self.push_audio(AudioCue::UiClick);
                self.bump_revision();
                Ok(())
            }
            SimCommand::SetSpeed { speed } => {
                self.speed = speed.min(3);
                self.push_audio(AudioCue::UiClick);
                self.bump_revision();
                Ok(())
            }
            SimCommand::SetTool { tool } => {
                if tool == ToolMode::BuildAltbau {
                    return Err(SimError::InvalidCommand("altbau_cannot_be_built"));
                }
                if !is_tool_unlocked_for_stage(tool, self.unlock_stage) {
                    return Err(SimError::InvalidCommand("tool_locked"));
                }
                self.active_tool = tool;
                self.push_audio(AudioCue::UiClick);
                self.bump_revision();
                Ok(())
            }
            SimCommand::SetMaintenance { percent } => {
                let p = percent.clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
                self.maintenance_pct = p;
                self.budget_heating = p;
                self.budget_transit = p;
                self.budget_waste = p;
                self.recompute_derived();
                self.bump_revision();
                Ok(())
            }
            SimCommand::SelectBuilding { id } => {
                let bid = BuildingId(id);
                if self.grid.building(bid).is_none() {
                    return Err(SimError::BuildingNotFound(id));
                }
                self.selected_building = Some(bid);
                self.push_audio(AudioCue::UiClick);
                self.bump_revision();
                Ok(())
            }
            SimCommand::ClearSelection => {
                self.selected_building = None;
                self.bump_revision();
                Ok(())
            }
            SimCommand::TileAction { x, z } => self.cmd_tile_action(TileCoord::new(x, z)),
            SimCommand::MergePreviewOrExec { x, z, w, h } => {
                self.cmd_merge_exact(TileCoord::new(x, z), w, h)
            }
            SimCommand::SetRentTier { id, tier } => self.cmd_set_rent_tier(BuildingId(id), tier),
            SimCommand::LuxuryRenovate { id } => self.cmd_luxury_renovate(BuildingId(id)),
            SimCommand::ToggleFurnishedLoophole { id } => self.cmd_toggle_furnished(BuildingId(id)),
            SimCommand::RepairBuilding { id } => self.cmd_repair_building(BuildingId(id)),
            SimCommand::DemolishBuilding { id } => self.cmd_demolish_building(BuildingId(id)),
            SimCommand::ClaimSubsidy { subsidy_id } => self.cmd_claim_subsidy(&subsidy_id),
            SimCommand::ToggleDecree { decree_id } => self.cmd_toggle_decree(&decree_id),
            SimCommand::OpenCourtCase { building_id } => {
                self.cmd_open_court_case(BuildingId(building_id))
            }
            SimCommand::ResolveCourtChoice { choice_index } => {
                self.cmd_resolve_court(usize::from(choice_index))
            }
            SimCommand::ResolveProtest { method } => self.cmd_resolve_protest(method),
            SimCommand::ResolveDisaster { choice_index } => {
                self.cmd_resolve_disaster(usize::from(choice_index))
            }
            SimCommand::DismissTickerToast { toast_id } => {
                self.toasts.retain(|t| t.id != toast_id);
                self.bump_revision();
                Ok(())
            }
            ref v2 => self.dispatch_v2_command(v2),
        }
    }

    fn dispatch_v2_command(&mut self, cmd: &SimCommand) -> Result<(), SimError> {
        match cmd {
            SimCommand::ToggleVacationRental { id } => {
                self.cmd_toggle_vacation_rental(BuildingId(*id))
            }
            SimCommand::ToggleThrottleHeat { id } => self.cmd_toggle_throttle_heat(BuildingId(*id)),
            SimCommand::BuyoutRival { id } => self.cmd_buyout_rival(BuildingId(*id)),
            SimCommand::SabotageRival { id } => self.cmd_sabotage_rival(BuildingId(*id)),
            SimCommand::SetInfraBudgets {
                heating,
                transit,
                waste,
            } => {
                self.cmd_set_infra_budgets(*heating, *transit, *waste);
                Ok(())
            }
            SimCommand::ResolveDilemma { choice_index } => {
                self.cmd_resolve_dilemma(usize::from(*choice_index))
            }
            SimCommand::CourtAppealOrSettle { action } => self.cmd_court_appeal_or_settle(*action),
            SimCommand::SkimToOffshore { amount_eur } => self.cmd_skim_to_offshore(*amount_eur),
            SimCommand::FleeToOffshore => self.cmd_flee_to_offshore(),
            SimCommand::UndoLastBuild => self.cmd_undo_last_build(),
            SimCommand::DismissTutorial => {
                self.cmd_dismiss_tutorial();
                Ok(())
            }
            SimCommand::SetDifficulty { difficulty } => {
                self.cmd_set_difficulty(*difficulty);
                Ok(())
            }
            SimCommand::PaintTile { x, z } => {
                self.cmd_paint_tile(TileCoord::new(*x, *z));
                Ok(())
            }
            SimCommand::BuyNeutral { id } => self.cmd_buy_neutral(BuildingId(*id)),
            SimCommand::SellBuilding { id } => self.cmd_sell_building(BuildingId(*id)),
            SimCommand::SetAllInfraStance { percent } => {
                self.cmd_set_infra_budgets(*percent, *percent, *percent);
                self.push_audio(AudioCue::UiClick);
                Ok(())
            }
            SimCommand::SetTenantGroup { id, group } => {
                self.cmd_set_tenant_group(BuildingId(*id), *group)
            }
            SimCommand::SetCourtyardSpec { id, spec } => {
                self.cmd_set_courtyard_spec(BuildingId(*id), *spec)
            }
            SimCommand::TakeLoan { amount_eur } => self.cmd_take_loan(*amount_eur),
            SimCommand::RepayLoan { amount_eur } => self.cmd_repay_loan(*amount_eur),
            SimCommand::AuctionBid => self.cmd_auction_bid(),
            SimCommand::AuctionPass => self.cmd_auction_pass(),
            SimCommand::LobbyFaction { faction } => self.cmd_lobby_faction(*faction),
            SimCommand::AnnexReserve => self.cmd_annex_reserve(),
            SimCommand::BuildEastBridge => self.cmd_build_east_bridge(),
            SimCommand::ClaimCityCharter => self.cmd_claim_city_charter(),
            SimCommand::Restart => {
                self.cmd_start_game(
                    self.archetype,
                    self.seed.wrapping_add(1),
                    self.sandbox,
                    self.scenario,
                    self.planner.mutator,
                );
                Ok(())
            }
            SimCommand::ExpandToBorough { scenario } => self.cmd_expand_to_borough(*scenario),
            SimCommand::SelectBoardroomPivot { pivot } => self.cmd_select_boardroom_pivot(*pivot),
            SimCommand::SandboxAction { action } => self.cmd_sandbox_action(*action),
            SimCommand::ToggleCashFront { id } => self.cmd_toggle_cash_front(BuildingId(*id)),
            _ => Err(SimError::InvalidCommand("unhandled_command")),
        }
    }

    fn cmd_start_game(
        &mut self,
        archetype: Archetype,
        seed: u64,
        sandbox: bool,
        scenario: ScenarioId,
        mutator: crate::ids::RunMutator,
    ) {
        *self = if sandbox {
            Self::new_sandbox_with_scenario(archetype, seed, scenario)
        } else {
            Self::new_game_with_scenario(archetype, seed, scenario)
        };
        if mutator != crate::ids::RunMutator::None {
            self.apply_mutator_setup(mutator);
            self.recompute_derived();
        }
        self.push_audio(AudioCue::UiClick);
    }

    pub(super) fn require_playable(&self) -> Result<(), SimError> {
        if matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            Ok(())
        } else {
            Err(SimError::InvalidPhase)
        }
    }

    fn cmd_tile_action(&mut self, coord: TileCoord) -> Result<(), SimError> {
        if !coord.in_bounds() {
            return Err(SimError::OutOfBounds {
                x: coord.x,
                z: coord.z,
            });
        }
        match self.active_tool {
            ToolMode::Inspect => {
                self.selected_building = self.grid.building_at(coord.x, coord.z).map(|b| b.id);
                self.push_audio(AudioCue::UiClick);
                self.bump_revision();
                Ok(())
            }
            ToolMode::Demolish => {
                self.require_playable()?;
                let id = self
                    .grid
                    .building_at(coord.x, coord.z)
                    .map(|b| b.id)
                    .ok_or(SimError::BuildingNotFound(0))?;
                self.cmd_demolish_building(id)
            }
            ToolMode::MergeBlock => {
                self.require_playable()?;
                if self.unlock_stage < 3 {
                    return Err(SimError::InvalidCommand("merge_requires_stage_3"));
                }
                let plan = self
                    .grid
                    .find_best_merge_plan(coord, self.merge_discount_bps())
                    .ok_or(SimError::NoMergeCandidate)?;
                self.execute_merge_plan(&plan)
            }
            other => {
                self.require_playable()?;
                let kind = other
                    .building_kind()
                    .ok_or(SimError::InvalidCommand("not_build_tool"))?;
                self.cmd_place_building(kind, coord)
            }
        }
    }

    pub(super) fn cmd_place_building(
        &mut self,
        kind: BuildingKind,
        origin: TileCoord,
    ) -> Result<(), SimError> {
        if kind == BuildingKind::Altbau {
            return Err(SimError::InvalidCommand("altbau_cannot_be_built"));
        }
        if !is_building_unlocked_for_stage(kind, self.unlock_stage) {
            return Err(SimError::InvalidCommand("building_locked"));
        }
        let cost = self.effective_build_cost_eur(kind);
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        let variant = u8::try_from(self.grid.next_building_id % 3).unwrap_or(0);
        let id = self
            .grid
            .try_place_internal(kind, origin, variant, self.elapsed_months)?;
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.owner = BuildingOwner::Player;
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        self.last_undo = Some(UndoRecord {
            building_id: id,
            origin,
            refund_eur: cost,
            placed_tick: self.tick.0,
        });
        self.selected_building = if kind == BuildingKind::Road {
            None
        } else {
            Some(id)
        };

        let spec = building_spec(kind);
        let pos = tile_center_world(origin.x, origin.z, spec.w, spec.h);
        self.pending_vfx.push(SimVfxEvent::DustBurst {
            x: pos.x,
            y: 0.2,
            z: pos.z,
            scale: f32::from(spec.w.max(spec.h)),
        });
        if cost > 0 {
            self.pending_vfx.push(SimVfxEvent::FloatingMoney {
                x: pos.x,
                y: 3.5,
                z: pos.z,
                amount_eur: -cost,
            });
            if kind != BuildingKind::Road {
                self.emit_popup(pos.x, 4.0, pos.z, &format!("-€{cost}"), "expense");
            }
        }
        if kind != BuildingKind::Road {
            self.active_tool = ToolMode::Inspect;
        }
        self.push_audio(if kind == BuildingKind::Road {
            AudioCue::RoadPlace
        } else {
            AudioCue::BuildPlace
        });
        self.recompute_derived();
        self.advance_progression();
        self.evaluate_end_conditions();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_merge_exact(&mut self, origin: TileCoord, w: u8, h: u8) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 3 {
            return Err(SimError::InvalidCommand("merge_requires_stage_3"));
        }
        let plan = self
            .grid
            .find_merge_plan(origin, w, h, self.merge_discount_bps())?;
        self.execute_merge_plan(&plan)
    }

    fn execute_merge_plan(&mut self, plan: &MergePlan) -> Result<(), SimError> {
        if self.cash_eur < plan.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: plan.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        let inherited = if self.archetype == Archetype::HonestCoop {
            RentTier::Fair
        } else {
            RentTier::Greedy
        };
        let new_id = self
            .grid
            .execute_merge(plan, self.elapsed_months, inherited)?;
        self.cash_eur = self.cash_eur.saturating_sub(plan.cost_eur);
        self.achievements.merges_completed = self.achievements.merges_completed.saturating_add(1);
        self.politics.transient_unrest =
            (self.politics.transient_unrest + plan.unrest_spike).min(60.0);
        self.politics.adjust_approval(FactionId::Tenants, -4.0);
        self.politics.adjust_approval(FactionId::Investors, 5.0);
        self.selected_building = Some(new_id);
        if self.active_tool == ToolMode::MergeBlock {
            self.active_tool = ToolMode::Inspect;
        }

        let pos = tile_center_world(plan.origin.x, plan.origin.z, plan.w, plan.h);
        self.pending_vfx.push(SimVfxEvent::MergeBurst {
            x: pos.x,
            y: 1.0,
            z: pos.z,
            w: f32::from(plan.w) * TILE_SIZE_M,
            h: f32::from(plan.h) * TILE_SIZE_M,
        });
        self.pending_vfx.push(SimVfxEvent::FloatingMoney {
            x: pos.x,
            y: 6.5,
            z: pos.z,
            amount_eur: -plan.cost_eur,
        });
        self.push_audio(AudioCue::MergeBlock);
        self.push_toast("merge_complete", -plan.cost_eur, ToastSeverity::Success);
        self.advance_tutorial(1);
        self.emit_banter(AdvisorId::Hebel, "banter_merge", -plan.cost_eur, "");
        self.emit_ticker("ticker_merge", -plan.cost_eur, "");
        self.emit_popup(pos.x, 7.0, pos.z, "ZUSAMMENGELEGT!", "hype");
        self.recompute_derived();
        self.advance_progression();
        self.evaluate_end_conditions();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_set_rent_tier(&mut self, id: BuildingId, tier: RentTier) -> Result<(), SimError> {
        self.require_playable()?;
        if self.archetype == Archetype::HonestCoop && tier != RentTier::Fair {
            return Err(SimError::InvalidCommand("coop_rent_cap"));
        }
        if tier == RentTier::Ultra {
            if self.unlock_stage < 6 {
                return Err(SimError::InvalidCommand("ultra_requires_stage_6"));
            }
            if !self.politics.decree_flags().indexmiete_auto {
                return Err(SimError::InvalidCommand("ultra_requires_indexmiete"));
            }
        }
        let bldg = self
            .grid
            .building_mut(id)
            .ok_or(SimError::BuildingNotFound(id.0))?;
        if bldg.owner != BuildingOwner::Player {
            return Err(SimError::InvalidOwner);
        }
        if !bldg.kind.is_residential() {
            return Err(SimError::NotResidential);
        }
        let prev = bldg.rent_tier;
        if prev == tier {
            return Ok(());
        }
        bldg.rent_tier = tier;
        let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let raised = tier > prev;
        let ref_delta = if raised {
            match tier {
                RentTier::Greedy => 2.0_f32,
                RentTier::Shark | RentTier::Ultra => 5.0,
                RentTier::Fair => 0.0,
            }
        } else if tier == RentTier::Fair {
            -1.5
        } else {
            0.0
        };
        let ref_cap = if self.unlock_stage < 4 { 25.0 } else { 100.0 };
        self.politics.referendum_pct =
            (self.politics.referendum_pct + ref_delta).clamp(0.0, ref_cap);
        self.push_audio(if raised {
            AudioCue::RentHike
        } else {
            AudioCue::RentLower
        });
        if raised {
            self.advance_tutorial(0);
            let popup_label = if tier == RentTier::Shark {
                "ANGRY"
            } else {
                "MIETE +"
            };
            self.emit_popup(pos.x, 5.2, pos.z, popup_label, "unrest");
            if tier == RentTier::Ultra {
                self.emit_banter(AdvisorId::Baerbel, "banter_ultra_rent", 0, "");
                self.emit_ticker("ticker_ultra_rent", 0, "");
            }
        }
        self.recompute_derived();
        self.advance_progression();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_luxury_renovate(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 2 {
            return Err(SimError::InvalidCommand("renovate_requires_stage_2"));
        }
        let cost = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !bldg.kind.is_residential() || bldg.kind == BuildingKind::MegaTower {
                return Err(SimError::NotResidential);
            }
            if bldg.luxury || bldg.condition == BuildingCondition::Upgrading {
                return Err(SimError::AlreadyLuxury);
            }
            if bldg.condition != BuildingCondition::Normal {
                return Err(SimError::InvalidCondition);
            }
            self.renovate_cost(bldg)
        };
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        let center = if let Some(bldg) = self.grid.building_mut(id) {
            bldg.condition = BuildingCondition::Upgrading;
            bldg.upgrade_ticks_left = UPGRADE_DURATION_TICKS;
            tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h)
        } else {
            tile_center_world(8, 8, 1, 1)
        };
        self.politics.transient_unrest = (self.politics.transient_unrest + 3.5).min(60.0);
        self.pending_vfx.push(SimVfxEvent::DustBurst {
            x: center.x,
            y: 3.0,
            z: center.z,
            scale: 1.0,
        });
        self.push_audio(AudioCue::UpgradeStart);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_toggle_furnished(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("furnished_requires_stage_5"));
        }
        let decree_active = self.politics.decree_flags().moeblierungs_trick;
        let fee = if decree_active {
            0
        } else {
            FURNISHED_LOOPHOLE_COST_EUR
        };
        let enabling = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !bldg.kind.is_residential() {
                return Err(SimError::NotResidential);
            }
            !bldg.furnished
        };
        if enabling && self.cash_eur < fee {
            return Err(SimError::InsufficientFunds {
                required_eur: fee,
                available_eur: self.cash_eur,
            });
        }
        if enabling {
            self.cash_eur = self.cash_eur.saturating_sub(fee);
        }
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.furnished = enabling;
        }
        self.push_audio(AudioCue::StampDecree);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_repair_building(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        let cost = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !matches!(
                bldg.condition,
                BuildingCondition::PipeBurst | BuildingCondition::LizardFrozen
            ) {
                return Err(SimError::InvalidCondition);
            }
            repair_cost_eur(bldg, self.archetype)
        };
        if self.cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(cost);
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.condition = BuildingCondition::Normal;
            bldg.condition_age_months = 0;
            bldg.condition_pct = bldg.condition_pct.saturating_add(25).clamp(70, 100);
        }
        self.push_audio(AudioCue::BuildPlace);
        self.push_toast("building_repaired", -cost, ToastSeverity::Success);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_demolish_building(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 3 {
            return Err(SimError::InvalidCommand("demolish_requires_stage_3"));
        }
        let bldg = self
            .grid
            .building(id)
            .ok_or(SimError::BuildingNotFound(id.0))?;
        if bldg.owner != BuildingOwner::Player {
            return Err(SimError::InvalidOwner);
        }
        if !building_spec(bldg.kind).demolishable {
            return Err(SimError::NotDemolishable);
        }
        let demolished_kind = bldg.kind;
        let refund = demolish_refund_eur(demolished_kind);
        let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let scale = f32::from(bldg.w.max(bldg.h));
        let _removed = self.grid.remove_building(id)?;
        if demolished_kind == BuildingKind::Altbau {
            self.politics.adjust_approval(FactionId::Creatives, -6.0);
        }
        self.cash_eur = self.cash_eur.saturating_add(refund);
        if self.selected_building == Some(id) {
            self.selected_building = None;
        }
        if self
            .active_court
            .as_ref()
            .is_some_and(|c| c.building_id == id)
        {
            self.active_court = None;
        }
        self.pending_vfx.push(SimVfxEvent::DemolishRubble {
            x: pos.x,
            y: 0.4,
            z: pos.z,
            scale,
        });
        if refund > 0 {
            self.pending_vfx.push(SimVfxEvent::FloatingMoney {
                x: pos.x,
                y: 2.8,
                z: pos.z,
                amount_eur: refund,
            });
        }
        self.push_audio(AudioCue::Demolish);
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    fn cmd_claim_subsidy(&mut self, subsidy_id: &str) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 4 {
            return Err(SimError::InvalidCommand("senate_requires_stage_4"));
        }
        let scandal_before = self.politics.scandal_pct;
        let outcome = self.politics.claim_subsidy(
            subsidy_id,
            self.archetype,
            self.month_number(),
            self.grid.count_player_creative_venues(),
        )?;
        if self.has_pivot(crate::ids::BoardroomPivotId::JerseyBriefkasten) {
            let extra_scandal = (self.politics.scandal_pct - scandal_before).max(0.0) * 0.5;
            self.politics.scandal_pct =
                (self.politics.scandal_pct + extra_scandal).clamp(0.0, 100.0);
        }
        let payout = scale_bps(outcome.payout_eur, self.difficulty.subsidy_bps());
        let audited = scandal_before >= 52.0 && (self.rng.next_u32() % 100) < 35;
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.subsidies_claimed_total = self.subsidies_claimed_total.saturating_add(1);
        self.advance_tutorial(2);

        if audited {
            let clawback = scale_bps(payout, 4_500);
            let net_payout = payout.saturating_sub(clawback);
            self.cash_eur = self.cash_eur.saturating_add(net_payout);
            self.politics.referendum_pct = (self.politics.referendum_pct + 5.0).clamp(0.0, 100.0);
            self.pending_vfx.push(SimVfxEvent::FloatingMoney {
                x: rathaus.x,
                y: 8.0,
                z: rathaus.z,
                amount_eur: net_payout,
            });
            self.push_audio(AudioCue::DisasterAlert);
            self.push_toast("subsidy_audit_hit", -clawback, ToastSeverity::Warning);
            self.emit_banter(
                AdvisorId::Faxmann,
                "banter_subsidy_audit",
                -clawback,
                subsidy_id,
            );
            self.emit_ticker("ticker_subsidy", net_payout, subsidy_id);
            self.emit_popup(
                rathaus.x,
                8.2,
                rathaus.z,
                &format!("PRÜFUNG -€{clawback}"),
                "alert",
            );
        } else {
            self.cash_eur = self.cash_eur.saturating_add(payout);
            self.pending_vfx.push(SimVfxEvent::GoldBurst {
                x: rathaus.x,
                y: 6.0,
                z: rathaus.z,
                scale: 1.4,
            });
            self.pending_vfx.push(SimVfxEvent::FloatingMoney {
                x: rathaus.x,
                y: 8.0,
                z: rathaus.z,
                amount_eur: payout,
            });
            self.push_audio(AudioCue::CoinPayout);
            self.push_toast("subsidy_claimed", payout, ToastSeverity::Success);
            self.emit_banter(AdvisorId::Faxmann, "banter_subsidy", payout, subsidy_id);
            self.emit_ticker("ticker_subsidy", payout, subsidy_id);
            self.emit_popup(rathaus.x, 8.2, rathaus.z, &format!("+€{payout}"), "income");
        }
        self.recompute_derived();
        self.advance_progression();
        self.evaluate_end_conditions();
        self.bump_revision();
        Ok(())
    }

    fn cmd_toggle_decree(&mut self, decree_id: &str) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 4 {
            return Err(SimError::InvalidCommand("senate_requires_stage_4"));
        }
        let outcome = self.politics.toggle_decree(
            decree_id,
            self.archetype,
            self.month_number(),
            self.cash_eur,
        )?;
        self.cash_eur = self.cash_eur.saturating_sub(outcome.cost_charged_eur);
        if outcome.active {
            self.achievements.decrees_enacted = self.achievements.decrees_enacted.saturating_add(1);
        }
        self.push_audio(AudioCue::StampDecree);
        self.push_toast(
            if outcome.active {
                "decree_enacted"
            } else {
                "decree_repealed"
            },
            -outcome.cost_charged_eur,
            ToastSeverity::Info,
        );
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    fn cmd_open_court_case(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("court_requires_stage_5"));
        }
        let bldg = self
            .grid
            .building(id)
            .ok_or(SimError::BuildingNotFound(id.0))?;
        if bldg.owner != BuildingOwner::Player {
            return Err(SimError::InvalidOwner);
        }
        if bldg.condition != BuildingCondition::Squatted {
            return Err(SimError::InvalidCondition);
        }
        let label = format!(
            "{} ({}, {})",
            building_spec(bldg.kind).label,
            bldg.x,
            bldg.z
        );
        let condition_pct = bldg.condition_pct;
        let quirk = judge_quirk_for_case(self.seed, id, self.elapsed_months);
        let mut case = build_court_case(
            &label,
            CourtCaseInput {
                building_id: id,
                senate_approval: self.politics.approval(FactionId::Senate),
                eigenbedarf_express: self.politics.decree_flags().eigenbedarf_express,
                archetype: self.archetype,
                judge_quirk: quirk,
                cousin_claims_used: self.cousin_claims_used,
                building_condition_pct: condition_pct,
            },
        );
        if self.has_pivot(crate::ids::BoardroomPivotId::EigenbedarfKanzlei) {
            for claim in &mut case.claims {
                claim.win_pct = claim.win_pct.saturating_add(15).min(99);
                claim.cost_eur = scale_bps(claim.cost_eur, 6_000);
            }
        }
        self.active_court = Some(case);
        self.push_audio(AudioCue::UiClick);
        self.bump_revision();
        Ok(())
    }

    fn cmd_resolve_court(&mut self, choice_index: usize) -> Result<(), SimError> {
        self.require_playable()?;
        let Some(case) = self.active_court.clone() else {
            return Err(SimError::NoActiveCourt);
        };
        let claim = case
            .claims
            .get(choice_index)
            .ok_or(SimError::InvalidChoice)?
            .clone();
        if self.cash_eur < claim.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: claim.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(claim.cost_eur);
        self.politics.scandal_pct =
            (self.politics.scandal_pct + claim.scandal_delta).clamp(0.0, 100.0);
        if claim.id == "eigenbedarf_cousin" {
            self.cousin_claims_used = self.cousin_claims_used.saturating_add(1);
        }
        let roll = self.rng.next_u32() % 100;
        let win_pct = u32::from(claim.win_pct);
        if roll < win_pct {
            self.active_court = None;
            self.finish_court_verdict(case.building_id, true);
            return Ok(());
        }
        // Marginal miss (within 22 points of win_pct) enters Round-2 courtroom rebuttal duel!
        if case.round == 1 && roll < win_pct.saturating_add(22).min(98) {
            if let Some(active) = &mut self.active_court {
                active.round = 2;
                active.last_claim_id = Some(claim.id.clone());
                active.rebuttal_key = Some(String::from(rebuttal_key_for_claim(&claim.id)));
            }
            self.push_audio(AudioCue::GavelLose);
            self.emit_banter(AdvisorId::Streng, rebuttal_key_for_claim(&claim.id), 0, "");
            self.bump_revision();
            return Ok(());
        }
        self.active_court = None;
        self.finish_court_verdict(case.building_id, false);
        Ok(())
    }

    fn cmd_resolve_protest(&mut self, method: ProtestMethod) -> Result<(), SimError> {
        self.require_playable()?;
        if self.active_protest_count == 0 {
            return Err(SimError::NoActiveProtest);
        }
        let has_precinct = self.grid.count_player_kind(BuildingKind::Polizeiwache) > 0;
        let gala_decree = self.politics.decree_flags().polizei_sondergala;
        let mut spec = protest_dispersal_spec(method, has_precinct, self.archetype);
        if gala_decree {
            spec.cost_eur = scale_bps(spec.cost_eur, 6_500);
            if method == ProtestMethod::PoliceGala {
                spec.removed_protests = spec.removed_protests.saturating_add(1);
            }
        }
        if self.cash_eur < spec.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: spec.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(spec.cost_eur);
        self.active_protest_count = self
            .active_protest_count
            .saturating_sub(spec.removed_protests);
        self.politics.transient_unrest =
            (self.politics.transient_unrest + spec.unrest_delta).clamp(0.0, 60.0);
        self.politics.referendum_pct =
            (self.politics.referendum_pct + spec.referendum_delta).clamp(0.0, 100.0);
        self.politics.scandal_pct =
            (self.politics.scandal_pct + spec.scandal_delta).clamp(0.0, 100.0);
        self.politics
            .adjust_approval(FactionId::Tenants, spec.tenants_delta);
        self.politics
            .adjust_approval(FactionId::Creatives, spec.creatives_delta);

        self.push_audio(if spec.uses_police {
            AudioCue::PoliceSiren
        } else {
            AudioCue::StampDecree
        });
        self.push_toast("protest_dispersed", -spec.cost_eur, ToastSeverity::Info);
        self.recompute_derived();
        let target = self.desired_crowd_target();
        self.agents.sync_counts(&self.grid, target);
        self.bump_revision();
        Ok(())
    }

    fn cmd_resolve_disaster(&mut self, choice_index: usize) -> Result<(), SimError> {
        self.require_playable()?;
        let Some(disaster) = self.active_disaster.clone() else {
            return Err(SimError::NoActiveDisaster);
        };
        let spec =
            disaster_resolution_spec(&disaster, choice_index).ok_or(SimError::InvalidChoice)?;
        if self.cash_eur < spec.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: spec.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(spec.cost_eur);
        self.cash_eur = self.cash_eur.saturating_add(spec.cultural_squat_grant_eur);
        self.politics.transient_unrest =
            (self.politics.transient_unrest + spec.unrest_delta).clamp(0.0, 60.0);
        self.politics.referendum_pct =
            (self.politics.referendum_pct + spec.referendum_delta).clamp(0.0, 100.0);
        self.politics.scandal_pct =
            (self.politics.scandal_pct + spec.scandal_delta).clamp(0.0, 100.0);
        self.politics
            .adjust_approval(FactionId::Tenants, spec.tenants_delta);
        self.politics
            .adjust_approval(FactionId::Senate, spec.senate_delta);
        self.politics
            .adjust_approval(FactionId::Creatives, spec.creatives_delta);

        if spec.clears_target_condition {
            for bldg in &mut self.grid.buildings {
                if bldg.x == disaster.target_x
                    && bldg.z == disaster.target_z
                    && matches!(
                        bldg.condition,
                        BuildingCondition::PipeBurst | BuildingCondition::LizardFrozen
                    )
                {
                    bldg.condition = BuildingCondition::Normal;
                    bldg.condition_age_months = 0;
                }
            }
            self.bump_building_revision();
        }
        if disaster.kind == DisasterKind::ExpropriationRally && choice_index == 0 {
            self.active_protest_count = self.active_protest_count.saturating_sub(1);
        }

        if spec.clears_immediately {
            self.active_disaster = None;
            self.disaster_cooldown_months = self.next_disaster_cooldown();
        } else if let Some(active) = &mut self.active_disaster {
            active.months_left = spec.remaining_months;
        }

        self.push_audio(AudioCue::StampDecree);
        self.push_toast("disaster_resolved", -spec.cost_eur, ToastSeverity::Info);
        self.recompute_derived();
        let target = self.desired_crowd_target();
        self.agents.sync_counts(&self.grid, target);
        self.bump_revision();
        Ok(())
    }

    pub(super) const fn merge_discount_bps(&self) -> i64 {
        let flags = self.politics.decree_flags();
        let turbo = if flags.buerokratie_turbo { 1_500 } else { 0 };
        let denkmal = if flags.denkmalschutz_ex { 2_000 } else { 0 };
        let syndikat = if self.has_pivot(crate::ids::BoardroomPivotId::BetonSyndikat) {
            3_000
        } else {
            0
        };
        let total = turbo + denkmal + syndikat;
        if total > 6_000 { 6_000 } else { total }
    }
}
