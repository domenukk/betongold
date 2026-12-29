//! Canonical `BLAKE3` state checksumming and validated JSON save/load persistence.

use crate::core::LockstepHasher;
use serde::{Deserialize, Serialize};

use crate::{
    ids::{
        BANKRUPTCY_QUARTERS_LIMIT, BANKRUPTCY_THRESHOLD_EUR, GamePhase, MAX_MAINTENANCE_PCT,
        MIN_MAINTENANCE_PCT, SCHEMA_VERSION, SimError, TICKS_PER_MONTH,
    },
    market::is_margin_call_active,
    numeric::canonical_f32_bits,
};

use super::SimState;

const CHECKSUM_DOMAIN: &[u8] = b"betongold::sim_state::v1";
const MAX_SAVE_BYTES: usize = 512 * 1024;

/// Versioned envelope emitted by [`SimState::export_save_json`].
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SaveEnvelope {
    schema_version: u32,
    state: SimState,
}

impl SimState {
    /// Computes the first 16 lowercase hex characters of the canonical `BLAKE3` state digest.
    #[must_use]
    pub fn checksum_hex(&self) -> String {
        const HEX: [char; 16] = [
            '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
        ];
        let mut h = LockstepHasher::new();
        h.update(CHECKSUM_DOMAIN);
        h.update(&self.seed.to_le_bytes());
        h.update(&self.tick.0.to_le_bytes());
        h.update(&self.elapsed_months.to_le_bytes());
        h.update(&self.month_tick.to_le_bytes());
        h.update(&self.cash_eur.to_le_bytes());
        h.update(&self.offshore_eur.to_le_bytes());
        h.update(&self.rival_cash_eur.to_le_bytes());
        h.update(&[
            self.bankrupt_quarters,
            self.maintenance_pct,
            self.budget_heating,
            self.budget_transit,
            self.budget_waste,
            self.speed,
            self.difficulty as u8,
            self.tutorial_step,
            self.unlock_stage,
            u8::from(self.sandbox),
            self.scenario as u8,
            self.market_phase as u8,
            self.market_months_left,
            self.referendum_countdown_months.unwrap_or(0),
            self.referendum_cooldown_months,
            self.auction_cooldown_months,
            u8::from(self.active_auction.is_some()),
            self.cousin_claims_used,
            u8::from(self.reserve_annexed),
            u8::from(self.planner.east_bridge_built),
            u8::from(self.planner.city_charter_active),
            self.planner.mutator as u8,
            self.planner.boroughs_conquered_mask,
            self.planner.empire_tier,
            self.planner.pivots_mask,
        ]);
        h.update(&self.achievements.loan_months_held.to_le_bytes());
        h.update(&self.loan_balance_eur.to_le_bytes());
        h.update(&[self.archetype as u8, self.phase as u8]);
        h.update(&canonical_f32_bits(self.politics.referendum_pct));
        h.update(&canonical_f32_bits(self.politics.scandal_pct));
        h.update(&canonical_f32_bits(self.politics.transient_unrest));
        for f in &self.politics.factions {
            h.update(&canonical_f32_bits(f.approval_pct));
        }
        for cd in &self.politics.subsidy_cooldowns {
            h.update(&[*cd]);
        }
        for cd in &self.politics.faction_lobby_cooldowns {
            h.update(&[*cd]);
        }
        for act in &self.politics.decree_active {
            h.update(&[u8::from(*act)]);
        }
        h.update(&self.active_protest_count.to_le_bytes());
        h.update(&self.subsidies_claimed_total.to_le_bytes());
        h.update(&self.grid.next_building_id.to_le_bytes());
        for b in &self.grid.buildings {
            h.update(&b.id.0.to_le_bytes());
            h.update(&[b.kind as u8, b.x, b.z, b.variant, b.rent_tier as u8]);
            h.update(&[
                u8::from(b.luxury),
                u8::from(b.furnished),
                b.condition as u8,
                b.owner as u8,
                u8::from(b.vacation_rental),
                u8::from(b.heat_throttled),
                u8::from(b.cash_front),
                u8::from(b.has_oma_erna),
                b.tenant_group as u8,
                b.courtyard_spec as u8,
                u8::from(b.spec_chosen),
                b.occupancy_pct,
                b.condition_pct,
            ]);
            h.update(&b.upgrade_ticks_left.to_le_bytes());
        }
        let digest = h.finalize();
        let bytes = digest.as_bytes();
        let mut out = String::with_capacity(16);
        for &byte in bytes.iter().take(8) {
            out.push(HEX[usize::from(byte >> 4)]);
            out.push(HEX[usize::from(byte & 0x0F)]);
        }
        out
    }

    /// Serializes this state into a versioned JSON save string.
    ///
    /// # Errors
    /// Returns [`SimError::InvalidSave`] if JSON serialization fails.
    pub fn export_save_json(&self) -> Result<String, SimError> {
        let envelope = SaveEnvelope {
            schema_version: SCHEMA_VERSION,
            state: self.clone(),
        };
        serde_json::to_string(&envelope).map_err(|_| SimError::InvalidSave("serialize_failed"))
    }

    /// Deserializes and strictly validates a JSON save string, applying an anti-death-loop guard.
    ///
    /// # Errors
    /// Returns [`SimError::InvalidSave`] if the JSON is malformed, wrong schema, or corrupt.
    pub fn import_save_json(json: &str) -> Result<Self, SimError> {
        if json.len() > MAX_SAVE_BYTES {
            return Err(SimError::InvalidSave("save_too_large"));
        }
        let envelope: SaveEnvelope =
            serde_json::from_str(json).map_err(|_| SimError::InvalidSave("parse_failed"))?;
        if envelope.schema_version != SCHEMA_VERSION {
            return Err(SimError::InvalidSave("unsupported_schema_version"));
        }
        let mut state = envelope.state;
        if state.month_tick >= TICKS_PER_MONTH
            || state.speed > 3
            || state.maintenance_pct < MIN_MAINTENANCE_PCT
            || state.maintenance_pct > MAX_MAINTENANCE_PCT
        {
            return Err(SimError::InvalidSave("scalar_out_of_bounds"));
        }
        if state.grid.tiles.len() == 16 * 16 {
            migrate_legacy_16x16_grid(&mut state.grid, state.reserve_annexed);
        }
        if !state.grid.is_consistent() || !state.politics.is_valid() || !state.agents.is_valid() {
            return Err(SimError::InvalidSave("corrupt_state"));
        }
        if let Some(d) = &state.active_disaster
            && (!d.severity.is_finite() || d.choice_costs.len() != 2)
        {
            return Err(SimError::InvalidSave("invalid_disaster"));
        }
        if let Some(c) = &state.active_court {
            if c.claims.len() != 3 || state.grid.building(c.building_id).is_none() {
                return Err(SimError::InvalidSave("invalid_court_case"));
            }
            for cl in &c.claims {
                if !cl.scandal_delta.is_finite() {
                    return Err(SimError::InvalidSave("invalid_court_claim"));
                }
            }
        }
        state.budget_heating = state
            .budget_heating
            .clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        state.budget_transit = state
            .budget_transit
            .clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        state.budget_waste = state
            .budget_waste
            .clamp(MIN_MAINTENANCE_PCT, MAX_MAINTENANCE_PCT);
        state.offshore_eur = state.offshore_eur.max(0);
        if !state.bonus_hype.is_finite() {
            state.bonus_hype = 0.0;
        }
        state.tutorial_step = state.tutorial_step.min(3);
        state.unlock_stage = state.unlock_stage.clamp(1, 6);
        if let Some(a) = &state.active_auction
            && state.grid.building(a.building_id).is_none()
        {
            state.active_auction = None;
        }
        state.loan_balance_eur = state.loan_balance_eur.max(0);
        for bldg in &mut state.grid.buildings {
            bldg.occupancy_pct = bldg.occupancy_pct.clamp(10, 100);
            bldg.condition_pct = bldg.condition_pct.clamp(15, 100);
        }
        state.politics.clamp_bounds();
        if let Some(sel) = state.selected_building
            && state.grid.building(sel).is_none()
        {
            state.selected_building = None;
        }
        state.hover_tile = state.hover_tile.filter(|t| t.in_bounds());

        // Anti-death-loop guard: never reload directly into a guaranteed same-frame defeat.
        if state.phase == GamePhase::Playing {
            if state.politics.referendum_pct >= 99.5 {
                state.politics.referendum_pct = 90.0;
            }
            if state.bankrupt_quarters >= BANKRUPTCY_QUARTERS_LIMIT {
                state.bankrupt_quarters = BANKRUPTCY_QUARTERS_LIMIT - 1;
                state.cash_eur = state.cash_eur.max(BANKRUPTCY_THRESHOLD_EUR + 1_000);
            }
        }

        state.margin_call_active =
            is_margin_call_active(state.loan_balance_eur, state.loan_limit_eur);
        state.recompute_derived();
        state.agents.rebuild_spatial_and_samples();
        Ok(state)
    }
}

fn migrate_legacy_16x16_grid(grid: &mut crate::grid::CityGrid, reserve_annexed: bool) {
    let base = crate::grid::CityGrid::new_empty();
    let old_tiles = core::mem::replace(&mut grid.tiles, base.tiles);
    for oz in 0..16_u8 {
        for ox in 0..16_u8 {
            let old_idx = usize::from(oz) * 16 + usize::from(ox);
            if let Some(old_cell) = old_tiles.get(old_idx).copied()
                && let Some(dst) = grid.tile_mut(ox, oz)
            {
                *dst = old_cell;
            }
        }
    }
    if reserve_annexed {
        for cell in &mut grid.tiles {
            if cell.terrain == crate::ids::TerrainKind::Reserve {
                cell.terrain = crate::ids::TerrainKind::Land;
            }
        }
    }
    grid.recompute_networks();
}
