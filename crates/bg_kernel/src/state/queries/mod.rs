//! Read-only hover preview, heatmap query, world-pin anchor, and HUD snapshot builders.

use crate::{
    dilemmas::dilemma_def,
    economy::{demolish_refund_eur, preview_monthly_rent_eur, repair_cost_eur},
    history::{encode_minimap_codes, quantize_heatmap},
    ids::{
        Archetype, AudioCue, BuildingCondition, BuildingKind, BuildingOwner, GRID_SIZE_U8,
        HeatmapMode, OFFSHORE_TARGET_EUR, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, RentTier,
        SCHEMA_VERSION, SQM_PER_UNIT, TICKS_PER_MONTH, TILE_COUNT, TileCoord, ToolMode,
        WorldPinKind, building_spec, tile_center_world, tile_index,
    },
    kiez::kiez_for_building,
    market::is_margin_call_active,
    numeric::{f32_to_i32_round, scale_bps, u32_to_f32},
    politics::{
        DECREE_COUNT, DECREES, PoliticsState, SUBSIDIES, SUBSIDY_COUNT, chapter_for_month,
        faction_lobby_cost_eur, is_building_unlocked_for_stage, unlocked_tools_for_stage,
    },
    rival::rival_buyout_cost_eur,
};

use super::{
    ActiveDilemmaSnapshot, AdvisorBanterSnapshot, AuctionSnapshot, BuildingSnapshot,
    CourtCaseSnapshot, CourtClaimSnapshot, DecreeSnapshot, DilemmaChoiceSnapshot, DisasterSnapshot,
    FactionDemandSnapshot, FactionSnapshot, FloatingPopupAnchor, HistoryPointSnapshot,
    HoverPreviewSnapshot, HudSnapshot, KiezSnapshot, RunStatsSnapshot, SimState, SubsidySnapshot,
    TickerItemSnapshot, ToastSnapshot, ViewSnapshotMeta, WorldPinAnchor,
};

impl SimState {
    /// Computes the ghost hover preview for the active tool at `tile`.
    #[must_use]
    pub fn compute_hover_preview(&self, tile: TileCoord) -> HoverPreviewSnapshot {
        match self.active_tool {
            ToolMode::Inspect => HoverPreviewSnapshot {
                x: tile.x,
                z: tile.z,
                w: 1,
                h: 1,
                valid: tile.in_bounds(),
                cost_eur: 0,
                upkeep_delta_eur: 0,
                rent_delta_eur: 0,
                reason_code: String::from("ok"),
            },
            ToolMode::Demolish => self.preview_demolish(tile),
            ToolMode::MergeBlock => self.preview_merge(tile),
            other => self.preview_build(tile, other),
        }
    }

    fn preview_demolish(&self, tile: TileCoord) -> HoverPreviewSnapshot {
        if let Some(bldg) = self.grid.building_at(tile.x, tile.z) {
            let ok = self.unlock_stage >= 3
                && building_spec(bldg.kind).demolishable
                && bldg.owner == BuildingOwner::Player;
            HoverPreviewSnapshot {
                x: bldg.x,
                z: bldg.z,
                w: bldg.w,
                h: bldg.h,
                valid: ok,
                cost_eur: if ok {
                    -demolish_refund_eur(bldg.kind)
                } else {
                    0
                },
                upkeep_delta_eur: if ok { -bldg.monthly_upkeep_eur } else { 0 },
                rent_delta_eur: if ok { -bldg.monthly_rent_eur } else { 0 },
                reason_code: String::from(if ok {
                    "ok"
                } else if bldg.kind == BuildingKind::Rathaus {
                    "cannot_demolish_landmark"
                } else {
                    "cannot_demolish"
                }),
            }
        } else {
            HoverPreviewSnapshot {
                x: tile.x,
                z: tile.z,
                w: 1,
                h: 1,
                valid: false,
                cost_eur: 0,
                upkeep_delta_eur: 0,
                rent_delta_eur: 0,
                reason_code: String::from("nothing_to_demolish"),
            }
        }
    }

    fn preview_merge(&self, tile: TileCoord) -> HoverPreviewSnapshot {
        if self.unlock_stage < 3 {
            return HoverPreviewSnapshot {
                x: tile.x,
                z: tile.z,
                w: 2,
                h: 1,
                valid: false,
                cost_eur: 0,
                upkeep_delta_eur: 0,
                rent_delta_eur: 0,
                reason_code: String::from("locked"),
            };
        }
        if let Some(plan) = self
            .grid
            .find_best_merge_plan(tile, self.merge_discount_bps())
        {
            let affordable = self.cash_eur >= plan.cost_eur;
            HoverPreviewSnapshot {
                x: plan.origin.x,
                z: plan.origin.z,
                w: plan.w,
                h: plan.h,
                valid: affordable,
                cost_eur: plan.cost_eur,
                upkeep_delta_eur: plan.upkeep_delta_eur,
                rent_delta_eur: plan.rent_delta_eur,
                reason_code: String::from(if affordable {
                    "ok"
                } else {
                    "insufficient_funds"
                }),
            }
        } else {
            HoverPreviewSnapshot {
                x: tile.x,
                z: tile.z,
                w: 2,
                h: 1,
                valid: false,
                cost_eur: 0,
                upkeep_delta_eur: 0,
                rent_delta_eur: 0,
                reason_code: String::from("no_merge_cluster"),
            }
        }
    }

    fn preview_build(&self, tile: TileCoord, tool: ToolMode) -> HoverPreviewSnapshot {
        let Some(kind) = tool.building_kind() else {
            return HoverPreviewSnapshot {
                x: tile.x,
                z: tile.z,
                w: 1,
                h: 1,
                valid: false,
                cost_eur: 0,
                upkeep_delta_eur: 0,
                rent_delta_eur: 0,
                reason_code: String::from("invalid_tool"),
            };
        };
        let spec = building_spec(kind);
        let check = self.grid.check_placement(kind, tile);
        let unlocked = is_building_unlocked_for_stage(kind, self.unlock_stage);
        let build_cost = self.effective_build_cost_eur(kind);
        let affordable = self.cash_eur >= build_cost;
        let reason = if !unlocked {
            "locked"
        } else if !check.valid {
            check.reason_code
        } else if !affordable {
            "insufficient_funds"
        } else {
            "ok"
        };
        let upkeep_delta = scale_bps(
            spec.base_upkeep_eur,
            i64::from(self.maintenance_pct).saturating_mul(100),
        );
        let est_rent = if spec.residential {
            i64::from(spec.base_units)
                * SQM_PER_UNIT
                * i64::from(f32_to_i32_round(spec.base_rent_eur_sqm))
        } else {
            0
        };
        HoverPreviewSnapshot {
            x: tile.x,
            z: tile.z,
            w: spec.w,
            h: spec.h,
            valid: reason == "ok",
            cost_eur: build_cost,
            upkeep_delta_eur: upkeep_delta,
            rent_delta_eur: est_rent,
            reason_code: String::from(reason),
        }
    }

    /// Returns a normalized heatmap intensity in `0.0..=1.0` for tile `(x, z)` under `mode`.
    #[must_use]
    pub fn tile_heatmap_value(&self, x: u8, z: u8, mode: HeatmapMode) -> f32 {
        let Some(cell) = self.grid.tile(x, z) else {
            return 0.0;
        };
        match mode {
            HeatmapMode::None => 0.0,
            HeatmapMode::Hype => (cell.hype / 100.0).clamp(0.0, 1.0),
            HeatmapMode::Unrest => (cell.unrest / 100.0).clamp(0.0, 1.0),
            HeatmapMode::Utility => {
                if cell.powered {
                    1.0
                } else {
                    0.0
                }
            }
            HeatmapMode::Rent => {
                let Some(id) = cell.building_id else {
                    return 0.0;
                };
                let Some(bldg) = self.grid.building(id) else {
                    return 0.0;
                };
                if !bldg.kind.is_residential() {
                    return 0.0;
                }
                ((bldg.effective_rent_eur_sqm - 8.0) / 42.0).clamp(0.0, 1.0)
            }
        }
    }

    /// Returns the list of unprojected 3D world-space alert pins for `bg_render` to project.
    #[must_use]
    pub fn world_pin_anchors(&self) -> Vec<WorldPinAnchor> {
        let mut pins = Vec::new();
        for bldg in &self.grid.buildings {
            if bldg.owner != BuildingOwner::Player {
                continue;
            }
            let kind = match bldg.condition {
                BuildingCondition::Squatted => Some(WorldPinKind::Squatted),
                BuildingCondition::PipeBurst => Some(WorldPinKind::PipeBurst),
                BuildingCondition::LizardFrozen => Some(WorldPinKind::LizardFrozen),
                BuildingCondition::Upgrading => Some(WorldPinKind::Upgrading),
                BuildingCondition::Normal => None,
            };
            if let Some(pin_kind) = kind {
                let pos = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                pins.push(WorldPinAnchor {
                    kind: pin_kind,
                    building_id: bldg.id.0,
                    label: String::from(building_spec(bldg.kind).label),
                    world_x: pos.x,
                    world_y: 6.2,
                    world_z: pos.z,
                });
            }
        }
        if self.active_protest_count > 0 {
            let plaza = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z + 2, 2, 1);
            pins.push(WorldPinAnchor {
                kind: WorldPinKind::Protest,
                building_id: 0,
                label: format!("protest:{}", self.active_protest_count),
                world_x: plaza.x,
                world_y: 4.5,
                world_z: plaza.z,
            });
        }
        pins
    }

    fn build_subsidy_snapshots(&self, month_num: u32) -> Vec<SubsidySnapshot> {
        let creative_count = self.grid.count_player_creative_venues();
        let stage_ok = self.unlock_stage >= 4;
        let mut subsidies = Vec::with_capacity(SUBSIDY_COUNT);
        for (idx, def) in SUBSIDIES.iter().enumerate() {
            subsidies.push(SubsidySnapshot {
                id: String::from(def.id),
                payout_eur: PoliticsState::subsidy_payout_eur(def, self.archetype),
                cooldown_months: self.politics.subsidy_cooldowns[idx],
                unlocked: stage_ok && month_num >= def.unlock_month,
                scandal_delta: def.scandal_delta,
                available: stage_ok
                    && self
                        .politics
                        .is_subsidy_available(idx, month_num, creative_count),
            });
        }
        subsidies
    }

    fn build_decree_snapshots(&self, month_num: u32) -> Vec<DecreeSnapshot> {
        let stage_ok = self.unlock_stage >= 4;
        let mut decrees = Vec::with_capacity(DECREE_COUNT);
        for (idx, def) in DECREES.iter().enumerate() {
            let monthly = if self.archetype == Archetype::SubsidyBaron {
                scale_bps(def.monthly_cost_eur, 7_500)
            } else {
                def.monthly_cost_eur
            };
            decrees.push(DecreeSnapshot {
                id: String::from(def.id),
                cost_eur: PoliticsState::decree_cost_eur(def, self.archetype),
                monthly_cost_eur: monthly,
                active: self.politics.decree_active[idx],
                unlocked: stage_ok && month_num >= def.unlock_month,
            });
        }
        decrees
    }

    /// Returns unprojected 3D world anchors for live floating popups (`bg_render` projects them).
    #[must_use]
    pub fn floating_popup_anchors(&self) -> Vec<FloatingPopupAnchor> {
        self.floating_popups
            .iter()
            .map(|p| FloatingPopupAnchor {
                id: p.id,
                world_x: p.world_x,
                world_y: p.world_y,
                world_z: p.world_z,
                age_frac: p.age_frac(),
                text: p.text.clone(),
                kind: p.kind.clone(),
            })
            .collect()
    }

    fn build_minimap_heat(&self, mode: HeatmapMode) -> Vec<u8> {
        let mut buf = [0.0_f32; TILE_COUNT];
        if mode != HeatmapMode::None {
            for z in 0..GRID_SIZE_U8 {
                for x in 0..GRID_SIZE_U8 {
                    if let Some(idx) = tile_index(x, z) {
                        buf[idx] = self.tile_heatmap_value(x, z, mode);
                    }
                }
            }
        }
        quantize_heatmap(&buf)
    }

    fn build_active_dilemma_snapshot(&self) -> Option<ActiveDilemmaSnapshot> {
        let active = self.active_dilemma.as_ref()?;
        let def = dilemma_def(active.def_index)?;
        let choices = def
            .choices
            .iter()
            .enumerate()
            .map(|(i, c)| DilemmaChoiceSnapshot {
                index: u8::try_from(i).unwrap_or(0),
                id: String::from(c.id),
                cost_eur: c.cost_eur,
                offshore_delta: c.offshore_delta,
                tag: String::from(c.tag),
            })
            .collect();
        Some(ActiveDilemmaSnapshot {
            id: String::from(def.id),
            advisor: def.advisor,
            choices,
            expires_months: active.expires_months,
        })
    }

    fn build_selected_snapshot(&self) -> Option<BuildingSnapshot> {
        let id = self.selected_building?;
        let b = self.grid.building(id)?;
        let spec = building_spec(b.kind);
        let flags = self.politics.decree_flags();
        let is_player = b.owner == BuildingOwner::Player;
        let is_neutral = b.owner == BuildingOwner::Neutral;
        let ctx = self.economy_context();
        let ren_cost = if is_player
            && spec.residential
            && b.kind != BuildingKind::MegaTower
            && !b.luxury
            && b.condition == BuildingCondition::Normal
        {
            self.renovate_cost(b)
        } else {
            0
        };
        let buy_price_eur = if is_neutral {
            self.neutral_buy_price(b.kind, b.luxury)
        } else {
            0
        };
        let sell_refund_eur = if is_player {
            self.player_sell_refund(b)
        } else {
            0
        };
        Some(BuildingSnapshot {
            id: b.id.0,
            kind: b.kind,
            x: b.x,
            z: b.z,
            w: b.w,
            h: b.h,
            rent_tier: b.rent_tier,
            luxury: b.luxury,
            furnished: b.furnished || (is_player && flags.moeblierungs_trick),
            condition: b.condition,
            rent_eur_sqm: b.effective_rent_eur_sqm,
            monthly_rent_eur: b.monthly_rent_eur,
            monthly_upkeep_eur: b.monthly_upkeep_eur,
            hype: b.local_hype,
            unrest: b.local_unrest,
            powered: b.powered,
            connected: b.connected,
            renovate_cost_eur: ren_cost,
            repair_cost_eur: if is_player {
                repair_cost_eur(b, self.archetype)
            } else {
                0
            },
            can_demolish: spec.demolishable && is_player,
            owner: b.owner,
            vacation_rental: b.vacation_rental,
            heat_throttled: b.heat_throttled,
            buyout_cost_eur: rival_buyout_cost_eur(b, flags.buerokratie_turbo),
            applicants: b.applicants,
            listing_seed: b.listing_seed,
            kiez: kiez_for_building(b),
            age_months: self.elapsed_months.saturating_sub(b.built_month),
            has_oma_erna: b.has_oma_erna,
            buy_price_eur,
            sell_refund_eur,
            rent_preview_fair: preview_monthly_rent_eur(&self.grid, b, RentTier::Fair, ctx),
            rent_preview_greedy: preview_monthly_rent_eur(&self.grid, b, RentTier::Greedy, ctx),
            rent_preview_shark: preview_monthly_rent_eur(&self.grid, b, RentTier::Shark, ctx),
            rent_preview_ultra: preview_monthly_rent_eur(&self.grid, b, RentTier::Ultra, ctx),
            tenant_group: b.tenant_group,
            courtyard_spec: b.courtyard_spec,
            occupancy_pct: b.occupancy_pct,
            condition_pct: b.condition_pct,
            willingness_eur_sqm: b.willingness_eur_sqm,
            spec_chosen: b.spec_chosen,
            lage: crate::economy::compute_building_lage(&self.grid, b).0,
            lage_flags: crate::economy::compute_building_lage(&self.grid, b).1,
            cash_front: b.cash_front,
        })
    }

    fn build_auction_snapshot(&self) -> Option<AuctionSnapshot> {
        let a = self.active_auction.as_ref()?;
        let ctx = self.economy_context();
        let (kind, luxury, units, market_val, est_rent, willingness, lage, lage_flags) =
            self.grid.building(a.building_id).map_or_else(
                || {
                    (
                        BuildingKind::Altbau,
                        false,
                        8_u16,
                        self.neutral_buy_price(BuildingKind::Altbau, false),
                        0_i64,
                        16.0_f32,
                        crate::ids::LocationTier::Medium,
                        0_u16,
                    )
                },
                |b| {
                    let (tier, flags) = crate::economy::compute_building_lage(&self.grid, b);
                    let spec = building_spec(b.kind);
                    let preview_tier = if self.archetype == Archetype::HonestCoop {
                        RentTier::Fair
                    } else {
                        RentTier::Greedy
                    };
                    let est = preview_monthly_rent_eur(&self.grid, b, preview_tier, ctx);
                    (
                        b.kind,
                        b.luxury,
                        u16::try_from(spec.base_units).unwrap_or(0),
                        self.neutral_buy_price(b.kind, b.luxury),
                        est,
                        b.willingness_eur_sqm,
                        tier,
                        flags,
                    )
                },
            );
        Some(AuctionSnapshot {
            building_id: a.building_id.0,
            building_label: a.building_label.clone(),
            kiez: a.kiez,
            x: a.x,
            z: a.z,
            current_bid_eur: a.current_bid_eur,
            next_bid_eur: a.next_bid_eur(),
            min_increment_eur: a.min_increment_eur,
            player_leading: a.player_leading,
            rounds_left: a.rounds_left,
            months_left: a.months_left,
            building_kind: kind,
            luxury,
            units,
            market_value_eur: market_val,
            est_monthly_rent_eur: est_rent,
            willingness_eur_sqm: willingness,
            lage,
            lage_flags,
        })
    }

    fn build_court_snapshot(&self) -> Option<CourtCaseSnapshot> {
        let c = self.active_court.as_ref()?;
        Some(CourtCaseSnapshot {
            building_id: c.building_id.0,
            building_label: c.building_label.clone(),
            claims: c
                .claims
                .iter()
                .map(|cl| CourtClaimSnapshot {
                    id: cl.id.clone(),
                    cost_eur: cl.cost_eur,
                    win_pct: cl.win_pct,
                    scandal_delta: cl.scandal_delta,
                })
                .collect(),
            round: c.round,
            rebuttal_key: c.rebuttal_key.clone(),
            last_claim_id: c.last_claim_id.clone(),
            appeal_bribe_cost: c.appeal_bribe_cost,
            appeal_win_pct: c.appeal_win_pct,
            settle_cost: c.settle_cost,
            judge_quirk: c.judge_quirk,
            cousin_claims_used: c.cousin_claims_used,
            hazard_bonus_active: c.hazard_bonus_active,
        })
    }

    fn build_disaster_snapshot(&self) -> Option<DisasterSnapshot> {
        let d = self.active_disaster.as_ref()?;
        Some(DisasterSnapshot {
            kind: d.kind,
            months_left: d.months_left,
            target_x: d.target_x,
            target_z: d.target_z,
            severity: d.severity,
            choice_costs: d.choice_costs.clone(),
        })
    }

    fn build_banter_snapshot(&self) -> Option<AdvisorBanterSnapshot> {
        let b = self.active_banter.as_ref()?;
        Some(AdvisorBanterSnapshot {
            id: b.id,
            advisor: b.advisor,
            key: b.key.clone(),
            param_i64: b.param_i64,
            param_str: b.param_str.clone(),
        })
    }

    fn build_demand_snapshot(&self) -> Option<FactionDemandSnapshot> {
        let d = self.active_demand.as_ref()?;
        Some(FactionDemandSnapshot {
            id: d.id.clone(),
            faction: d.faction,
            target_label: d.target_label.clone(),
            progress_pct: d.progress_pct,
            months_left: d.months_left,
            reward_eur: d.reward_eur,
        })
    }

    fn build_ticker_snapshots(&self) -> Vec<TickerItemSnapshot> {
        self.ticker_items
            .iter()
            .map(|t| TickerItemSnapshot {
                id: t.id,
                key: t.key.clone(),
                param_i64: t.param_i64,
                param_str: t.param_str.clone(),
            })
            .collect()
    }

    fn build_faction_snapshots(&self) -> Vec<FactionSnapshot> {
        let lobby_cost_eur = faction_lobby_cost_eur(self.archetype);
        self.politics
            .factions
            .iter()
            .map(|f| FactionSnapshot {
                id: f.id,
                approval_pct: f.approval_pct,
                delta: f.delta,
                lobby_cooldown_months: self.politics.lobby_cooldown(f.id),
                lobby_cost_eur,
            })
            .collect()
    }

    fn build_toast_snapshots(&self) -> Vec<ToastSnapshot> {
        self.toasts
            .iter()
            .map(|t| ToastSnapshot {
                id: t.id,
                key: t.key.clone(),
                param_i64: t.param_i64,
                severity: t.severity,
            })
            .collect()
    }

    /// Builds a complete [`HudSnapshot`] matching `docs/CONTRACTS.md` §4 & `CONTRACTS_V3.md`, draining `pending_audio`.
    pub fn build_hud_snapshot(&mut self, meta: ViewSnapshotMeta) -> HudSnapshot {
        let pending_audio = self.drain_audio();
        self.assemble_hud_snapshot(meta, pending_audio)
    }

    fn assemble_hud_snapshot(
        &self,
        meta: ViewSnapshotMeta,
        pending_audio: Vec<AudioCue>,
    ) -> HudSnapshot {
        let mut snap = self.assemble_hud_core(meta, pending_audio);
        self.populate_hud_v5(&mut snap);
        snap
    }

    fn populate_hud_v5(&self, snap: &mut HudSnapshot) {
        let (target_eur, target_rent) = self.victory_targets();
        let goal = self.goal_progress();
        snap.victory_target_eur = target_eur;
        snap.victory_target_rent = target_rent;
        snap.unlock_stage = self.unlock_stage;
        snap.goal_key = String::from(goal.key);
        snap.goal_current = goal.current;
        snap.goal_target = goal.target;
        snap.player_building_count = self.grid.count_player_non_road();
        snap.starter_focus_x = self.starter_focus_x();
        snap.starter_focus_z = self.starter_focus_z();
        snap.beacon_building_id = self.beacon_building_id;
        snap.scenario = self.scenario;
        snap.market_phase = self.market_phase;
        snap.market_months_left = self.market_months_left;
        snap.loan_balance_eur = self.loan_balance_eur;
        snap.loan_limit_eur = self.loan_limit_eur;
        snap.loan_apr_pct = self.loan_apr_pct;
        snap.monthly_interest_eur = self.monthly_interest_eur;
        snap.monthly_debt_service_eur = self.monthly_debt_service_eur;
        snap.margin_call_active = is_margin_call_active(self.loan_balance_eur, self.loan_limit_eur);
        snap.power_used = self.power_used;
        snap.power_capacity = self.power_capacity;
        snap.referendum_countdown_months = self.referendum_countdown_months;
        snap.avg_occupancy_pct = self.economy.avg_occupancy_pct;
        snap.active_auction = self.build_auction_snapshot();
        snap.achievements_mask = self.achievements.unlocked_mask;
        snap.reserve = super::snapshots::LandmarkReserveSnapshot {
            annexed: self.reserve_annexed,
            cost_eur: self.reserve_annex_cost_eur(),
            min_senate_pct: 70.0,
            east_bridge_built: self.planner.east_bridge_built,
            east_bridge_cost_eur: self.east_bridge_cost_eur(),
            city_charter_active: self.planner.city_charter_active,
            city_charter_cost_eur: self.city_charter_cost_eur(),
            mutator: self.planner.mutator,
            boroughs_conquered_mask: self.planner.boroughs_conquered_mask,
            empire_tier: self.planner.empire_tier,
            pivots_mask: self.planner.pivots_mask,
            pending_pivots: self.planner.pending_pivots,
            mode: if self.sandbox {
                crate::ids::RunMode::Sandbox
            } else {
                crate::ids::RunMode::Campaign
            },
        };
        snap.run_stats = RunStatsSnapshot {
            loans_taken: self.achievements.loans_taken,
            decrees_enacted: self.achievements.decrees_enacted,
            merges_completed: self.achievements.merges_completed,
            subsidies_claimed: self.subsidies_claimed_total,
            parks_owned: self.grid.count_player_kind(BuildingKind::CityPark),
            neubau_owned: self.grid.count_player_kind(BuildingKind::Neubau),
            max_rent_eur_sqm: u32_to_f32(self.achievements.max_rent_cents) / 100.0,
            total_rent_collected_eur: self.achievements.total_rent_collected_eur,
        };
    }

    fn assemble_hud_core(
        &self,
        meta: ViewSnapshotMeta,
        pending_audio: Vec<AudioCue>,
    ) -> HudSnapshot {
        let m = self.month_number();
        HudSnapshot {
            schema_version: SCHEMA_VERSION,
            tick: self.tick.0,
            revision: self.revision,
            checksum_hex: self.checksum_hex(),
            phase: self.phase,
            archetype: self.archetype,
            speed: self.speed,
            year: self.year(),
            month: self.month_of_year(),
            month_progress: (u32_to_f32(self.month_tick) / u32_to_f32(TICKS_PER_MONTH))
                .clamp(0.0, 1.0),
            chapter: chapter_for_month(m),
            cash_eur: self.cash_eur,
            net_worth_eur: self.economy.net_worth_eur,
            monthly_income_eur: self.economy.monthly_income_eur,
            monthly_upkeep_eur: self.economy.monthly_upkeep_eur,
            monthly_net_eur: self.economy.monthly_net_eur,
            avg_rent_eur_sqm: self.economy.avg_rent_eur_sqm,
            total_units: self.economy.total_units,
            building_count: self.grid.count_player_non_road(),
            superblock_count: self.grid.count_player_superblocks(),
            unrest_pct: self.effective_unrest_pct(),
            referendum_pct: self.politics.referendum_pct,
            scandal_pct: self.politics.scandal_pct,
            avg_hype_pct: self.economy.avg_hype_pct,
            maintenance_pct: self.maintenance_pct,
            active_tool: self.active_tool,
            unlocked_tools: unlocked_tools_for_stage(self.unlock_stage),
            factions: self.build_faction_snapshots(),
            subsidies: self.build_subsidy_snapshots(m),
            decrees: self.build_decree_snapshots(m),
            selected: self.build_selected_snapshot(),
            hover_preview: self.hover_tile.map(|t| self.compute_hover_preview(t)),
            active_court: self.build_court_snapshot(),
            active_disaster: self.build_disaster_snapshot(),
            active_protest_count: self.active_protest_count,
            polizeiwache_count: u16::try_from(
                self.grid.count_player_kind(BuildingKind::Polizeiwache),
            )
            .unwrap_or(u16::MAX),
            squatted_count: self
                .grid
                .count_player_condition(BuildingCondition::Squatted),
            pipe_burst_count: self
                .grid
                .count_player_condition(BuildingCondition::PipeBurst),
            toasts: self.build_toast_snapshots(),
            pending_audio,
            world_pins: meta.world_pins,
            newspaper: self.newspaper.clone(),
            camera_mode: meta.camera_mode,
            mood: meta.mood,
            heatmap: meta.heatmap,
            ready: meta.ready,
            renderer_backend: meta.renderer_backend,
            frame_count: meta.frame_count,
            act: self.act(),
            difficulty: String::from(self.difficulty.as_str()),
            offshore_eur: self.offshore_eur,
            offshore_target_eur: OFFSHORE_TARGET_EUR,
            offshore_cooldown_months: self.offshore_cooldown_months,
            offshore_audit_risk_pct: self.offshore_audit_risk_pct(),
            budget_heating: self.budget_heating,
            budget_transit: self.budget_transit,
            budget_waste: self.budget_waste,
            rival_buildings: self.rival_buildings,
            rival_net_worth_eur: self.rival_net_worth_eur,
            active_dilemma: self.build_active_dilemma_snapshot(),
            active_banter: self.build_banter_snapshot(),
            active_demand: self.build_demand_snapshot(),
            ticker_headlines: self.ticker_items.iter().map(|t| t.key.clone()).collect(),
            ticker_items: self.build_ticker_snapshots(),
            kieze: self.build_kiez_snapshots(),
            history: self.build_history_snapshots(),
            minimap_codes: encode_minimap_codes(&self.grid),
            minimap_heat: self.build_minimap_heat(meta.heatmap),
            camera_yaw_rad: meta.camera_yaw_rad,
            camera_target_x: meta.camera_target_x,
            camera_target_z: meta.camera_target_z,
            floating_popups: meta.floating_popups,
            can_undo: self.can_undo(),
            tutorial_step: self.tutorial_step,
            score_points: self.score_points(),
            grade: String::from(self.grade()),
            dilemmas_resolved: self.dilemmas_resolved,
            courts_won: self.courts_won,
            courts_lost: self.courts_lost,
            raids_suffered: self.raids_suffered,
            rivals_bought: self.rivals_bought,
            ..HudSnapshot::default()
        }
    }

    fn build_kiez_snapshots(&self) -> Vec<KiezSnapshot> {
        self.kieze
            .iter()
            .map(|k| KiezSnapshot {
                id: k.id,
                identity: k.identity,
                avg_rent: k.avg_rent,
                avg_hype: k.avg_hype,
                unrest: k.unrest,
                player_buildings: k.player_buildings,
                rival_buildings: k.rival_buildings,
            })
            .collect()
    }

    fn build_history_snapshots(&self) -> Vec<HistoryPointSnapshot> {
        self.history
            .iter()
            .map(|h| HistoryPointSnapshot {
                month_abs: h.month_abs,
                cash_eur: h.cash_eur,
                net_eur: h.net_eur,
                avg_rent: h.avg_rent,
                referendum_pct: h.referendum_pct,
            })
            .collect()
    }
}
