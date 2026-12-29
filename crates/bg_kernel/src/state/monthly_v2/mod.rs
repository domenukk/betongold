//! Additive v2 monthly simulation steps (raids, throttled-heat bursts, rival AI, dilemmas,
//! delayed consequences, faction demands, and history recording) plus per-tick UI decay.

use crate::{
    dilemmas::{ActiveDilemma, dilemma_def, pick_next_dilemma},
    events::roll_faction_demand,
    history::{HistoryPoint, POPUP_TTL_TICKS, push_history},
    ids::{
        AdvisorId, AudioCue, BuildingCondition, BuildingOwner, FactionId, ToastSeverity,
        VACATION_RAID_FINE_EUR, tile_center_world,
    },
    rival::step_rival_month_with_cap,
    scenarios::scenario_config,
};

use super::SimState;

impl SimState {
    /// Decays active advisor banter and floating world-space popups on each `60 Hz` tick.
    pub(super) fn decay_v2_ephemeral(&mut self) {
        if let Some(banter) = &mut self.active_banter {
            if banter.ttl_ticks <= 1 {
                self.active_banter = None;
                self.bump_revision();
            } else {
                banter.ttl_ticks = banter.ttl_ticks.saturating_sub(1);
            }
        }
        self.floating_popups.retain_mut(|p| {
            p.age_ticks = p.age_ticks.saturating_add(1);
            p.world_y += 0.028;
            p.age_ticks < POPUP_TTL_TICKS
        });
    }

    /// Runs monthly v2 systems: vacation raids, throttled-heat bursts, rival AI, dilemmas,
    /// delayed effects, faction demands, and sparkline history.
    pub(super) fn step_v2_month(&mut self, month_num: u32, _emit_visual_popups: bool) {
        self.bonus_hype = (self.bonus_hype * 0.72 - 0.5).max(0.0);
        self.offshore_cooldown_months = self.offshore_cooldown_months.saturating_sub(1);
        self.step_delayed_effects();
        if self.unlock_stage >= 5 {
            self.check_vacation_raids(month_num);
            self.check_throttled_heat_bursts(month_num);
        }
        if self.unlock_stage >= 5
            || matches!(self.planner.mutator, crate::ids::RunMutator::RivalBlitz)
        {
            self.step_rival_ai(month_num);
        }
        if self.unlock_stage >= 4 {
            self.step_dilemmas(month_num);
            self.step_faction_demand(month_num);
        }
        push_history(
            &mut self.history,
            HistoryPoint {
                month_abs: month_num,
                cash_eur: self.cash_eur,
                net_eur: self.economy.monthly_net_eur,
                avg_rent: self.economy.avg_rent_eur_sqm,
                referendum_pct: self.politics.referendum_pct,
            },
        );
    }

    fn check_vacation_raids(&mut self, month_num: u32) {
        if month_num <= 2 {
            return;
        }
        let protected = self.politics.approval(FactionId::Senate) >= 72.0
            || self.politics.decree_flags().offshore_holding;
        if protected {
            return;
        }
        let mut fewo_ids = Vec::new();
        for bldg in &self.grid.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.vacation_rental {
                fewo_ids.push(bldg.id);
            }
        }
        for id in fewo_ids {
            if self.rng.chance(0.14) {
                self.cash_eur = self.cash_eur.saturating_sub(VACATION_RAID_FINE_EUR);
                self.raids_suffered = self.raids_suffered.saturating_add(1);
                self.politics.scandal_pct = (self.politics.scandal_pct + 6.0).clamp(0.0, 100.0);
                if let Some(bldg) = self.grid.building_mut(id) {
                    bldg.vacation_rental = false;
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.emit_popup(pos.x, 6.2, pos.z, "RAID! -€12k", "alert");
                }
                self.push_audio(AudioCue::RaidSiren);
                self.push_toast(
                    "vacation_raid",
                    -VACATION_RAID_FINE_EUR,
                    ToastSeverity::Danger,
                );
                self.emit_banter(
                    AdvisorId::Streng,
                    "banter_raid",
                    -VACATION_RAID_FINE_EUR,
                    "",
                );
                self.emit_ticker("ticker_raid", -VACATION_RAID_FINE_EUR, "");
                self.bump_building_revision();
                break;
            }
        }
    }

    fn check_throttled_heat_bursts(&mut self, month_num: u32) {
        if month_num <= 2 {
            return;
        }
        let base_prob = if self.budget_heating < 60 { 0.08 } else { 0.03 };
        let mut candidates = Vec::new();
        for bldg in &self.grid.buildings {
            if bldg.owner == BuildingOwner::Player
                && bldg.kind.is_residential()
                && bldg.condition == BuildingCondition::Normal
                && bldg.heat_throttled
            {
                candidates.push(bldg.id);
            }
        }
        for id in candidates {
            if self.rng.chance(base_prob * 2.5) {
                if let Some(bldg) = self.grid.building_mut(id) {
                    bldg.condition = BuildingCondition::PipeBurst;
                    bldg.condition_age_months = 0;
                    let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                    self.emit_popup(pos.x, 5.5, pos.z, "ROHRBRUCH!", "alert");
                }
                self.push_audio(AudioCue::PipeBurst);
                self.emit_banter(AdvisorId::Baerbel, "banter_pipe_burst", 0, "");
                self.bump_building_revision();
                break;
            }
        }
    }

    fn step_delayed_effects(&mut self) {
        let mut ready = Vec::new();
        self.delayed_effects.retain_mut(|eff| {
            if eff.months_left <= 1 {
                ready.push(eff.clone());
                false
            } else {
                eff.months_left = eff.months_left.saturating_sub(1);
                true
            }
        });
        for eff in ready {
            self.cash_eur = self.cash_eur.saturating_add(eff.cash_delta);
            self.politics.referendum_pct =
                (self.politics.referendum_pct + eff.referendum_delta).clamp(0.0, 100.0);
            self.politics.scandal_pct =
                (self.politics.scandal_pct + eff.scandal_delta).clamp(0.0, 100.0);
            self.politics
                .adjust_approval(FactionId::Tenants, eff.tenants_delta);
            self.politics
                .adjust_approval(FactionId::Senate, eff.senate_delta);
            self.politics
                .adjust_approval(FactionId::Creatives, eff.creatives_delta);
            self.emit_banter(eff.advisor, &eff.event_key, eff.cash_delta, "");
            self.emit_ticker(&eff.event_key, eff.cash_delta, "");
            self.push_toast(
                &eff.event_key,
                eff.cash_delta,
                if eff.cash_delta < 0 {
                    ToastSeverity::Warning
                } else {
                    ToastSeverity::Success
                },
            );
        }
    }

    fn step_rival_ai(&mut self, month_num: u32) {
        let max_override = scenario_config(self.scenario).rival_max_override;
        let base_speed = self.difficulty.rival_speed_bps();
        let rival_speed = if matches!(self.planner.mutator, crate::ids::RunMutator::RivalBlitz) {
            base_speed.saturating_mul(13) / 10
        } else {
            base_speed
        };
        let mut rival_rng = crate::core::Xoshiro256PlusPlus::from_seed(
            crate::core::derive_sub_seed(self.seed, "bg_rival", u64::from(self.elapsed_months)),
        );
        let outcome = step_rival_month_with_cap(
            &mut self.grid,
            &mut rival_rng,
            month_num,
            self.elapsed_months,
            &mut self.rival_cash_eur,
            rival_speed,
            max_override,
        );
        self.rival_buildings = outcome.rival_buildings;
        self.rival_net_worth_eur = outcome.rival_net_worth_eur;
        if self.rival_buildings >= 14 {
            self.rival_dominance_months = self.rival_dominance_months.saturating_add(1);
        } else {
            self.rival_dominance_months = 0;
        }
        if outcome.lobbied_senate {
            let senate_drop = if self.archetype == crate::ids::Archetype::SubsidyBaron {
                1.5
            } else {
                3.0
            };
            let senate_slot = &mut self.politics.factions[FactionId::Senate.index()];
            senate_slot.approval_pct = (senate_slot.approval_pct - senate_drop).max(15.0);
            let inv_slot = &mut self.politics.factions[FactionId::Investors.index()];
            inv_slot.approval_pct = (inv_slot.approval_pct - 2.5).max(15.0);
            let ref_bump = if self.archetype == crate::ids::Archetype::SubsidyBaron {
                0.8
            } else {
                1.5
            };
            self.politics.referendum_pct = (self.politics.referendum_pct + ref_bump).min(100.0);
            self.push_audio(AudioCue::RivalTaunt);
            self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_lobby", 0, "");
            self.emit_ticker("ticker_rival_lobby", 0, "");
            self.push_toast("rival_lobby", 0, ToastSeverity::Warning);
        }
        if outcome.poached_hype {
            self.bonus_hype = (self.bonus_hype - 2.0).max(-8.0);
            self.push_audio(AudioCue::RivalTaunt);
            self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_taunt", 0, "");
            self.emit_ticker("ticker_rival_taunt", i64::from(self.rival_buildings), "");
        }
        if let Some(id) = outcome.merged_id {
            self.push_audio(AudioCue::RivalTaunt);
            self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_merged", 0, "");
            self.emit_ticker("ticker_rival_merged", 0, "");
            self.push_toast("rival_merged", 0, ToastSeverity::Warning);
            if let Some(b) = self.grid.building(id) {
                let p = tile_center_world(b.x, b.z, b.w, b.h);
                self.emit_popup(p.x, 6.2, p.z, "IMMOREX TOWER!", "alert");
            }
            self.bump_building_revision();
        } else if let Some(id) = outcome.built_id {
            self.push_audio(AudioCue::RivalTaunt);
            let (banter_key, ticker_key, pop) = if outcome.sniped_lot {
                ("banter_rival_sniped", "ticker_rival_sniped", "SNIPED!")
            } else {
                ("banter_rival_built", "ticker_rival_built", "IMMOREX AG")
            };
            self.emit_banter(AdvisorId::Quadratmeter, banter_key, 0, "");
            self.emit_ticker(ticker_key, 0, "");
            if let Some(b) = self.grid.building(id) {
                let p = tile_center_world(b.x, b.z, b.w, b.h);
                self.emit_popup(p.x, 5.5, p.z, pop, "alert");
            }
            self.bump_building_revision();
        } else if outcome.upgraded_id.is_some() {
            self.emit_banter(AdvisorId::Quadratmeter, "banter_rival_upgraded", 0, "");
            self.bump_building_revision();
        } else if outcome.hiked_id.is_some() {
            self.bump_building_revision();
        }
    }

    fn step_dilemmas(&mut self, month_num: u32) {
        if let Some(active) = &mut self.active_dilemma {
            if active.expires_months <= 1 {
                self.active_dilemma = None;
                self.dilemma_cooldown_months = if self.unlock_stage <= 4 { 5 } else { 4 };
                self.politics.scandal_pct = (self.politics.scandal_pct + 2.0).clamp(0.0, 100.0);
            } else {
                active.expires_months = active.expires_months.saturating_sub(1);
            }
            return;
        }
        if self.active_court.is_some() || month_num < 3 {
            return;
        }
        if self.dilemma_cooldown_months > 0 {
            self.dilemma_cooldown_months = self.dilemma_cooldown_months.saturating_sub(1);
            return;
        }
        let has_oma = self.has_oma_erna();
        let has_rival = self.rival_buildings > 0;
        let mut dilemma_rng = crate::core::Xoshiro256PlusPlus::from_seed(
            crate::core::derive_sub_seed(self.seed, "bg_dilemma", u64::from(month_num)),
        );
        if let Some(idx) = pick_next_dilemma(
            &mut dilemma_rng,
            month_num,
            self.dilemma_seen_mask,
            has_oma,
            self.offshore_eur,
            has_rival,
        ) {
            let bit = 1_u32.checked_shl(u32::from(idx)).unwrap_or(0);
            self.dilemma_seen_mask |= bit;
            self.active_dilemma = Some(ActiveDilemma {
                def_index: idx,
                expires_months: 4,
            });
            self.push_audio(AudioCue::DilemmaPop);
            if let Some(def) = dilemma_def(idx) {
                self.emit_ticker(def.id, 0, "new");
            }
        }
    }

    fn step_faction_demand(&mut self, month_num: u32) {
        if let Some(mut demand) = self.active_demand.clone() {
            let pct = self.compute_demand_progress(&demand.id, demand.target_value);
            demand.progress_pct = pct;
            if pct >= 100.0 {
                self.cash_eur = self.cash_eur.saturating_add(demand.reward_eur);
                self.politics.adjust_approval(demand.faction, 8.0);
                self.push_audio(AudioCue::CoinPayout);
                self.push_toast(
                    "demand_completed",
                    demand.reward_eur,
                    ToastSeverity::Success,
                );
                self.emit_ticker("ticker_demand_done", demand.reward_eur, &demand.id);
                self.active_demand = None;
                self.demand_cooldown_months = 4;
                return;
            }
            if demand.months_left <= 1 {
                self.politics.adjust_approval(demand.faction, -6.0);
                self.push_toast("demand_failed", 0, ToastSeverity::Warning);
                self.active_demand = None;
                self.demand_cooldown_months = 3;
            } else {
                demand.months_left = demand.months_left.saturating_sub(1);
                self.active_demand = Some(demand);
            }
            return;
        }
        if month_num < 4 {
            return;
        }
        if self.demand_cooldown_months > 0 {
            self.demand_cooldown_months = self.demand_cooldown_months.saturating_sub(1);
            return;
        }
        let creative = self.grid.count_player_creative_venues();
        let superblocks = self.grid.count_player_superblocks();
        self.active_demand = Some(roll_faction_demand(
            &mut self.rng,
            month_num,
            creative,
            superblocks,
        ));
    }

    fn compute_demand_progress(&self, id: &str, target: i64) -> f32 {
        let tgt = crate::numeric::i64_to_f32_sat(target.max(1));
        match id {
            "demand_tenants_heating" => {
                ((f32::from(self.budget_heating) / tgt) * 100.0).clamp(0.0, 100.0)
            }
            "demand_creatives_venue" => {
                ((crate::numeric::u32_to_f32(self.grid.count_player_creative_venues()) / tgt)
                    * 100.0)
                    .clamp(0.0, 100.0)
            }
            "demand_investors_superblock" => {
                ((crate::numeric::u32_to_f32(self.grid.count_player_superblocks()) / tgt) * 100.0)
                    .clamp(0.0, 100.0)
            }
            _ => {
                if self.politics.scandal_pct <= tgt {
                    100.0
                } else {
                    ((tgt / self.politics.scandal_pct.max(1.0)) * 100.0).clamp(0.0, 99.0)
                }
            }
        }
    }
}
