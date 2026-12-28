//! Additive v2 command handlers, reactive banter/ticker/popup emitters, and score/grade math.

use crate::{
    dilemmas::{PendingDelayedEffect, dilemma_def},
    events::appeal_spec,
    history::{AdvisorBanter, BANTER_TTL_TICKS, FloatingPopup, MAX_TICKER_ITEMS, TickerItem},
    ids::{
        AdvisorId, AudioCue, BuildingCondition, BuildingId, BuildingOwner, CourtAppealAction,
        Difficulty, FactionId, GamePhase, MAX_MAINTENANCE_PCT, MIN_MAINTENANCE_PCT,
        OFFSHORE_TARGET_EUR, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, SABOTAGE_RIVAL_COST_EUR, SimError,
        TileCoord, ToastSeverity, ToolMode, UNDO_WINDOW_TICKS, tile_center_world,
    },
    kiez::kiez_for_building,
    numeric::f32_to_i64_round,
    rival::rival_buyout_cost_eur,
};

use super::{SimState, SimVfxEvent};

const MAX_POPUPS: usize = 24;

#[derive(Debug, Clone, Copy)]
struct ToggleTarget {
    enabling: bool,
    pos: crate::ids::WorldPos2,
}

#[derive(Debug, Clone, Copy)]
struct BuyoutTarget {
    cost: i64,
    pos: crate::ids::WorldPos2,
    kiez_slug: &'static str,
}

impl SimState {
    pub(super) fn cmd_toggle_vacation_rental(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("vacation_requires_stage_5"));
        }
        let target = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Player {
                return Err(SimError::InvalidOwner);
            }
            if !bldg.kind.is_residential() || bldg.has_oma_erna {
                return Err(SimError::NotResidential);
            }
            ToggleTarget {
                enabling: !bldg.vacation_rental,
                pos: tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h),
            }
        };
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.vacation_rental = target.enabling;
        }
        self.push_audio(AudioCue::StampDecree);
        if target.enabling {
            self.emit_banter(AdvisorId::Hebel, "banter_vacation_on", 0, "");
            self.emit_ticker("ticker_vacation_on", 0, "");
            self.emit_popup(target.pos.x, 5.5, target.pos.z, "FEWO +85%", "hype");
        }
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_toggle_throttle_heat(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("heat_requires_stage_5"));
        }
        let target = {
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
            ToggleTarget {
                enabling: !bldg.heat_throttled,
                pos: tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h),
            }
        };
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.heat_throttled = target.enabling;
        }
        self.push_audio(AudioCue::UiClick);
        if target.enabling {
            self.emit_banter(AdvisorId::Baerbel, "banter_heat_throttled", 0, "");
            self.emit_popup(target.pos.x, 5.2, target.pos.z, "HEIZUNG -50%", "unrest");
        }
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_buyout_rival(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("rival_requires_stage_5"));
        }
        let turbo = self.politics.decree_flags().buerokratie_turbo;
        let target = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Rival {
                return Err(SimError::InvalidOwner);
            }
            BuyoutTarget {
                cost: rival_buyout_cost_eur(bldg, turbo),
                pos: tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h),
                kiez_slug: kiez_for_building(bldg).as_str(),
            }
        };
        if self.cash_eur < target.cost {
            return Err(SimError::InsufficientFunds {
                required_eur: target.cost,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(target.cost);
        self.rival_cash_eur = self.rival_cash_eur.saturating_add(target.cost / 2);
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.owner = BuildingOwner::Player;
            bldg.condition = BuildingCondition::Normal;
        }
        self.rivals_bought = self.rivals_bought.saturating_add(1);
        self.selected_building = Some(id);
        self.politics.adjust_approval(FactionId::Investors, 5.0);
        self.pending_vfx.push(SimVfxEvent::GoldBurst {
            x: target.pos.x,
            y: 4.5,
            z: target.pos.z,
            scale: 1.25,
        });
        self.push_audio(AudioCue::RivalTaunt);
        self.emit_banter(
            AdvisorId::Quadratmeter,
            "banter_rival_bought",
            target.cost,
            target.kiez_slug,
        );
        self.emit_ticker("ticker_rival_bought", target.cost, target.kiez_slug);
        self.emit_popup(
            target.pos.x,
            6.0,
            target.pos.z,
            &format!("-€{}", target.cost),
            "expense",
        );
        self.recompute_derived();
        self.advance_progression();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_sabotage_rival(&mut self, id: BuildingId) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 5 {
            return Err(SimError::InvalidCommand("rival_requires_stage_5"));
        }
        let pos = {
            let bldg = self
                .grid
                .building(id)
                .ok_or(SimError::BuildingNotFound(id.0))?;
            if bldg.owner != BuildingOwner::Rival {
                return Err(SimError::InvalidOwner);
            }
            tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h)
        };
        if self.cash_eur < SABOTAGE_RIVAL_COST_EUR {
            return Err(SimError::InsufficientFunds {
                required_eur: SABOTAGE_RIVAL_COST_EUR,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(SABOTAGE_RIVAL_COST_EUR);
        if let Some(bldg) = self.grid.building_mut(id) {
            bldg.condition = BuildingCondition::LizardFrozen;
            bldg.condition_age_months = 0;
        }
        self.politics.scandal_pct = (self.politics.scandal_pct + 5.5).clamp(0.0, 100.0);
        self.push_audio(AudioCue::RivalTaunt);
        self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_sabotaged", 0, "");
        self.emit_ticker("ticker_rival_sabotaged", 0, "");
        self.emit_popup(pos.x, 5.5, pos.z, "ZAUNEIDECHSE!", "alert");
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_set_infra_budgets(&mut self, heating: u8, transit: u8, waste: u8) {
        self.budget_heating = heating.clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        self.budget_transit = transit.clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        self.budget_waste = waste.clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        let sum = u16::from(self.budget_heating)
            + u16::from(self.budget_transit)
            + u16::from(self.budget_waste);
        self.maintenance_pct = u8::try_from(sum / 3).unwrap_or(self.maintenance_pct);
        self.recompute_derived();
        self.bump_revision();
    }

    pub(super) fn cmd_resolve_dilemma(&mut self, choice_index: usize) -> Result<(), SimError> {
        self.require_playable()?;
        let Some(active) = self.active_dilemma.clone() else {
            return Err(SimError::NoActiveDilemma);
        };
        let def = dilemma_def(active.def_index).ok_or(SimError::NoActiveDilemma)?;
        let choice = *def
            .choices
            .get(choice_index)
            .ok_or(SimError::InvalidChoice)?;
        if choice.cost_eur > 0 && self.cash_eur < choice.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: choice.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(choice.cost_eur);
        self.offshore_eur = self
            .offshore_eur
            .saturating_add(choice.offshore_delta)
            .max(0);
        self.politics.transient_unrest =
            (self.politics.transient_unrest + choice.unrest_delta).clamp(0.0, 60.0);
        self.politics.referendum_pct =
            (self.politics.referendum_pct + choice.referendum_delta).clamp(0.0, 100.0);
        self.politics.scandal_pct =
            (self.politics.scandal_pct + choice.scandal_delta).clamp(0.0, 100.0);
        for (idx, &fid) in FactionId::ALL.iter().enumerate() {
            self.politics
                .adjust_approval(fid, choice.faction_deltas[idx]);
        }
        if let Some(delayed) = choice.delayed {
            self.delayed_effects
                .push(PendingDelayedEffect::from_spec(delayed));
        }
        self.apply_dilemma_special(choice.special);

        self.active_dilemma = None;
        self.dilemma_cooldown_months = if self.unlock_stage <= 4 {
            u8::try_from(self.rng.range_usize(5, 6)).unwrap_or(5)
        } else {
            u8::try_from(self.rng.range_usize(4, 6)).unwrap_or(5)
        };
        self.dilemmas_resolved = self.dilemmas_resolved.saturating_add(1);
        self.push_audio(AudioCue::StampDecree);
        self.emit_ticker(def.id, -choice.cost_eur, choice.id);
        self.emit_banter(def.advisor, def.id, -choice.cost_eur, choice.id);
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        if choice.cost_eur != 0 {
            let delta = -choice.cost_eur;
            let label = if delta > 0 {
                format!("+€{delta}")
            } else {
                format!("-€{}", delta.abs())
            };
            self.emit_popup(
                rathaus.x,
                7.0,
                rathaus.z,
                &label,
                if delta > 0 { "income" } else { "expense" },
            );
        }
        self.recompute_derived();
        self.advance_progression();
        self.evaluate_end_conditions();
        self.bump_revision();
        Ok(())
    }

    fn apply_dilemma_special(&mut self, special: &str) {
        match special {
            "hype_boost" => {
                self.bonus_hype = (self.bonus_hype + 8.0).min(24.0);
                if self.unlock_stage >= 5 && self.economy.avg_hype_pct >= 62.0 {
                    let flipped = self.try_flip_neutral_spaeti_to_matcha(None);
                    if flipped {
                        self.bump_building_revision();
                    }
                }
            }
            "gentrify_spaeti" => {
                if self.try_flip_neutral_spaeti_to_matcha(None) {
                    self.bump_building_revision();
                }
            }
            "clear_oma_erna" => {
                for bldg in &mut self.grid.buildings {
                    if bldg.has_oma_erna {
                        bldg.has_oma_erna = false;
                    }
                }
                self.bump_building_revision();
            }
            "weaken_rival" => {
                if let Some(bldg) = self
                    .grid
                    .buildings
                    .iter_mut()
                    .find(|b| b.owner == BuildingOwner::Rival)
                {
                    bldg.condition = BuildingCondition::LizardFrozen;
                    bldg.condition_age_months = 0;
                    self.bump_building_revision();
                }
            }
            _ => {}
        }
    }

    pub(super) fn cmd_court_appeal_or_settle(
        &mut self,
        action: CourtAppealAction,
    ) -> Result<(), SimError> {
        self.require_playable()?;
        let Some(case) = self.active_court.clone() else {
            return Err(SimError::NoActiveCourt);
        };
        if case.round != 2 {
            return Err(SimError::InvalidChoice);
        }
        let spec = appeal_spec(&case, action);
        if self.cash_eur < spec.cost_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: spec.cost_eur,
                available_eur: self.cash_eur,
            });
        }
        self.cash_eur = self.cash_eur.saturating_sub(spec.cost_eur);
        self.politics.scandal_pct =
            (self.politics.scandal_pct + spec.scandal_delta).clamp(0.0, 100.0);
        let won = spec.win_pct >= 100 || (self.rng.next_u32() % 100) < u32::from(spec.win_pct);
        self.active_court = None;
        self.finish_court_verdict(case.building_id, won);
        Ok(())
    }

    pub(super) fn finish_court_verdict(&mut self, building_id: BuildingId, won: bool) {
        let mut pos = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        if let Some(bldg) = self.grid.building_mut(building_id) {
            pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
            if won {
                bldg.condition = BuildingCondition::Normal;
                bldg.condition_age_months = 0;
            }
        }
        self.pending_vfx.push(SimVfxEvent::CourtConfetti {
            x: pos.x,
            y: 6.0,
            z: pos.z,
            won,
        });
        if won {
            self.courts_won = self.courts_won.saturating_add(1);
            self.politics.referendum_pct = (self.politics.referendum_pct - 2.5).clamp(0.0, 100.0);
            self.push_audio(AudioCue::GavelWin);
            self.push_toast("court_won", 0, ToastSeverity::Success);
            self.emit_banter(AdvisorId::Streng, "banter_court_won", 0, "");
            self.emit_ticker("ticker_court_won", 0, "");
            self.emit_popup(pos.x, 6.0, pos.z, "GERAEUMT!", "income");
            self.bump_building_revision();
        } else {
            self.courts_lost = self.courts_lost.saturating_add(1);
            self.politics.referendum_pct = (self.politics.referendum_pct + 4.5).clamp(0.0, 100.0);
            self.push_audio(AudioCue::GavelLose);
            self.push_toast("court_lost", 0, ToastSeverity::Danger);
            self.emit_banter(AdvisorId::Streng, "banter_court_lost", 0, "");
            self.emit_ticker("ticker_court_lost", 0, "");
            self.bump_revision();
        }
        self.recompute_derived();
        let target = self.desired_crowd_target();
        self.agents.sync_counts(&self.grid, target);
        self.evaluate_end_conditions();
    }

    /// Returns the live *Finanzamt* audit risk percentage (`18..=75`) for an offshore wire.
    #[must_use]
    pub fn offshore_audit_risk_pct(&self) -> u8 {
        let raw = self
            .politics
            .scandal_pct
            .mul_add(0.45, 18.0)
            .clamp(18.0, 75.0);
        crate::numeric::f32_to_u8_clamp(raw)
    }

    pub(super) fn cmd_skim_to_offshore(&mut self, amount_eur: i64) -> Result<(), SimError> {
        const AUDIT_FINE_EUR: i64 = 45_000;
        self.require_playable()?;
        if self.unlock_stage < 6 {
            return Err(SimError::InvalidCommand("offshore_requires_stage_6"));
        }
        if self.offshore_cooldown_months > 0 {
            return Err(SimError::InvalidCommand("offshore_cooldown"));
        }
        if amount_eur <= 0 {
            return Err(SimError::InvalidChoice);
        }
        if self.cash_eur < amount_eur {
            return Err(SimError::InsufficientFunds {
                required_eur: amount_eur,
                available_eur: self.cash_eur,
            });
        }
        let risk = self.offshore_audit_risk_pct();
        let caught = (self.rng.next_u32() % 100) < u32::from(risk);
        let rathaus = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, 2, 2);
        self.offshore_cooldown_months = 4;

        if caught {
            // Lose the skimmed batch + pay 18,000 EUR Finanzamt fine!
            self.cash_eur = self
                .cash_eur
                .saturating_sub(amount_eur)
                .saturating_sub(AUDIT_FINE_EUR);
            self.politics.scandal_pct = (self.politics.scandal_pct + 12.0).clamp(0.0, 100.0);
            self.raids_suffered = self.raids_suffered.saturating_add(1);
            self.push_audio(AudioCue::RaidSiren);
            self.push_toast("offshore_audit", -AUDIT_FINE_EUR, ToastSeverity::Danger);
            self.emit_banter(
                AdvisorId::Streng,
                "banter_offshore_audit",
                -AUDIT_FINE_EUR,
                "",
            );
            self.emit_ticker("ticker_offshore_audit", -AUDIT_FINE_EUR, "");
            self.emit_popup(rathaus.x, 8.2, rathaus.z, "AUDIT! -€45k", "alert");
        } else {
            self.cash_eur = self.cash_eur.saturating_sub(amount_eur);
            self.offshore_eur = self.offshore_eur.saturating_add(amount_eur);
            let scandal_bump = if self.politics.decree_flags().offshore_holding {
                2.4
            } else {
                4.5
            };
            self.politics.scandal_pct =
                (self.politics.scandal_pct + scandal_bump).clamp(0.0, 100.0);
            self.push_audio(AudioCue::OffshoreSkim);
            self.emit_popup(
                rathaus.x,
                8.0,
                rathaus.z,
                &format!("OFFSHORE +€{}k", amount_eur / 1_000),
                "offshore",
            );
            self.emit_banter(AdvisorId::Hebel, "banter_offshore_skim", amount_eur, "");
            self.emit_ticker("ticker_offshore_skim", amount_eur, "");
        }
        self.recompute_derived();
        self.bump_revision();
        Ok(())
    }

    pub(super) fn cmd_flee_to_offshore(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        if self.unlock_stage < 6 {
            return Err(SimError::InvalidCommand("offshore_requires_stage_6"));
        }
        if self.offshore_eur < OFFSHORE_TARGET_EUR {
            return Err(SimError::InsufficientFunds {
                required_eur: OFFSHORE_TARGET_EUR,
                available_eur: self.offshore_eur,
            });
        }
        self.trigger_offshore_victory();
        Ok(())
    }

    pub(super) fn trigger_offshore_victory(&mut self) {
        self.phase = GamePhase::VictoryOffshore;
        self.newspaper = Some(self.build_newspaper("victory_offshore", "victory_offshore"));
        self.push_audio(AudioCue::VictoryFanfare);
        self.emit_ticker("ticker_victory_offshore", self.offshore_eur, "");
        self.bump_revision();
    }

    pub(super) fn cmd_undo_last_build(&mut self) -> Result<(), SimError> {
        self.require_playable()?;
        let Some(rec) = self.last_undo else {
            return Err(SimError::NothingToUndo);
        };
        if self.tick.0.saturating_sub(rec.placed_tick) > UNDO_WINDOW_TICKS {
            self.last_undo = None;
            return Err(SimError::NothingToUndo);
        }
        let bldg = self
            .grid
            .building(rec.building_id)
            .ok_or(SimError::NothingToUndo)?;
        if bldg.origin() != rec.origin || bldg.owner != BuildingOwner::Player {
            self.last_undo = None;
            return Err(SimError::NothingToUndo);
        }
        let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let _removed = self.grid.remove_building(rec.building_id)?;
        self.cash_eur = self.cash_eur.saturating_add(rec.refund_eur);
        self.last_undo = None;
        if self.selected_building == Some(rec.building_id) {
            self.selected_building = None;
        }
        self.push_audio(AudioCue::UndoPop);
        self.emit_popup(
            pos.x,
            3.0,
            pos.z,
            &format!("+€{}", rec.refund_eur),
            "income",
        );
        self.recompute_derived();
        self.bump_building_revision();
        Ok(())
    }

    pub(super) fn cmd_dismiss_tutorial(&mut self) {
        self.tutorial_step = 3;
        self.bump_revision();
    }

    pub(super) fn cmd_set_difficulty(&mut self, difficulty: Difficulty) {
        self.difficulty = difficulty;
        self.push_audio(AudioCue::UiClick);
        self.bump_revision();
    }

    pub(super) fn cmd_paint_tile(&mut self, coord: TileCoord) {
        if !matches!(self.phase, GamePhase::Playing | GamePhase::Endless) || !coord.in_bounds() {
            return;
        }
        let Some(kind) = self.active_tool.building_kind() else {
            if self.active_tool == ToolMode::Demolish
                && let Some(bldg) = self.grid.building_at(coord.x, coord.z)
                && bldg.owner == BuildingOwner::Player
                && self.cmd_demolish_building(bldg.id).is_ok()
            {
                // Demolished silently during drag.
            }
            return;
        };
        if !self.grid.check_placement(kind, coord).valid {
            return;
        }
        if self.cmd_place_building(kind, coord).is_ok() {
            // Painted cleanly.
        }
    }

    /// Returns `true` when `undo_last_build` is currently eligible.
    #[must_use]
    pub const fn can_undo(&self) -> bool {
        let Some(rec) = self.last_undo else {
            return false;
        };
        self.tick.0.saturating_sub(rec.placed_tick) <= UNDO_WINDOW_TICKS
    }

    /// Advances the 3-step onboarding tutorial when the player completes `expected_step`.
    pub(super) fn advance_tutorial(&mut self, expected_step: u8) {
        if self.tutorial_step == expected_step {
            self.tutorial_step = expected_step.saturating_add(1).min(3);
        }
    }

    /// Emits a transient floating advisor banter quip.
    pub(super) fn emit_banter(
        &mut self,
        advisor: AdvisorId,
        key: &str,
        param_i64: i64,
        param_str: &str,
    ) {
        let id = self.next_event_seq;
        self.next_event_seq = self.next_event_seq.saturating_add(1);
        self.active_banter = Some(AdvisorBanter {
            id,
            advisor,
            key: String::from(key),
            param_i64,
            param_str: String::from(param_str),
            ttl_ticks: BANTER_TTL_TICKS,
        });
        if advisor != AdvisorId::Quadratmeter {
            self.push_audio(AudioCue::AdvisorChime);
        }
    }

    /// Pushes a rolling *Spree-Kurier* ticker headline.
    pub(super) fn emit_ticker(&mut self, key: &str, param_i64: i64, param_str: &str) {
        let id = self.next_event_seq;
        self.next_event_seq = self.next_event_seq.saturating_add(1);
        if self.ticker_items.len() >= MAX_TICKER_ITEMS {
            self.ticker_items.remove(0);
        }
        self.ticker_items.push(TickerItem {
            id,
            key: String::from(key),
            param_i64,
            param_str: String::from(param_str),
        });
    }

    /// Spawns a transient floating world-space popup (projected by `bg_render`).
    pub(super) fn emit_popup(
        &mut self,
        world_x: f32,
        world_y: f32,
        world_z: f32,
        text: &str,
        kind: &str,
    ) {
        let id = self.next_event_seq;
        self.next_event_seq = self.next_event_seq.saturating_add(1);
        if self.floating_popups.len() >= MAX_POPUPS {
            self.floating_popups.remove(0);
        }
        self.floating_popups.push(FloatingPopup {
            id,
            world_x,
            world_y,
            world_z,
            age_ticks: 0,
            text: String::from(text),
            kind: String::from(kind),
        });
    }

    /// Computes numeric campaign score points.
    #[must_use]
    pub fn score_points(&self) -> u64 {
        let nw = self
            .economy
            .net_worth_eur
            .max(0)
            .saturating_add(self.offshore_eur.max(0))
            / 10;
        let rent = f32_to_i64_round(self.economy.avg_rent_eur_sqm * 400.0).max(0);
        let feats = i64::from(self.rivals_bought) * 4_000
            + i64::from(self.dilemmas_resolved) * 1_200
            + i64::from(self.courts_won) * 1_500
            + i64::from(self.grid.count_player_superblocks()) * 6_000;
        let phase_bonus = match self.phase {
            GamePhase::VictorySaint => 60_000_i64,
            GamePhase::VictoryOffshore => 40_000,
            GamePhase::Victory | GamePhase::Endless => 30_000,
            _ => 0,
        };
        let speed_bonus = if matches!(
            self.phase,
            GamePhase::Victory | GamePhase::VictoryOffshore | GamePhase::Endless
        ) {
            i64::from(60_u32.saturating_sub(self.elapsed_months)) * 450
        } else {
            0
        };
        let diff_bonus = match self.difficulty {
            Difficulty::Relaxed => 0,
            Difficulty::Standard => 10_000,
            Difficulty::BerlinHell => 25_000,
        };
        let total = nw
            .saturating_add(rent)
            .saturating_add(feats)
            .saturating_add(phase_bonus)
            .saturating_add(speed_bonus)
            .saturating_add(diff_bonus)
            .max(0);
        u64::try_from(total).unwrap_or(u64::MAX)
    }

    /// Returns the letter grade (`"S"`, `"A"`, `"B"`, `"C"`, or `"D"`).
    #[must_use]
    pub fn grade(&self) -> &'static str {
        let s = self.score_points();
        if s >= 120_000 {
            "S"
        } else if s >= 90_000 {
            "A"
        } else if s >= 65_000 {
            "B"
        } else if s >= 40_000 {
            "C"
        } else {
            "D"
        }
    }
}
