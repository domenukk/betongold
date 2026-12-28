//! `2x1` and `2x2` super-block merge (`Zusammenlegen`) solver and execution.

use crate::{
    ids::{
        BuildingCondition, BuildingId, BuildingKind, BuildingOwner, GRID_SIZE_U8, RentTier,
        SQM_PER_UNIT, SimError, TerrainKind, TileCoord, building_spec,
    },
    numeric::{f32_to_i64_round, scale_bps, u32_to_f32},
};

use super::{CityGrid, MergeCandidate, MergePlan};

impl CityGrid {
    /// Evaluates whether the exact rectangle `(origin, w, h)` can merge into a super-block.
    ///
    /// Supports `2x2` (`Superblock2x2`, up to 2 absorbed inner `Road` tiles + at least 2 `1x1`
    /// residential parcels) and `2x1` (`Superblock2x1`, 2 adjacent `1x1` residential parcels).
    ///
    /// # Errors
    /// Returns [`SimError::NoMergeCandidate`] if the footprint cannot be merged.
    pub fn find_merge_plan(
        &self,
        origin: TileCoord,
        w: u8,
        h: u8,
        discount_bps: i64,
    ) -> Result<MergePlan, SimError> {
        self.evaluate_merge_candidate(origin, w, h, discount_bps, true)
            .map(|c| c.plan)
            .ok_or(SimError::NoMergeCandidate)
    }

    /// Finds the best valid `2x2` or `2x1` merge plan containing or anchored near `cursor`.
    #[must_use]
    pub fn find_best_merge_plan(&self, cursor: TileCoord, discount_bps: i64) -> Option<MergePlan> {
        let mut best: Option<MergeCandidate> = None;
        let sizes = [TileCoord::new(2, 2), TileCoord::new(2, 1)];
        for size in sizes {
            let w = size.x;
            let h = size.z;
            for oz in 0..h {
                for ox in 0..w {
                    let Some(cx) = cursor.x.checked_sub(ox) else {
                        continue;
                    };
                    let Some(cz) = cursor.z.checked_sub(oz) else {
                        continue;
                    };
                    let origin = TileCoord::new(cx, cz);
                    let exact = origin == cursor;
                    if let Some(cand) =
                        self.evaluate_merge_candidate(origin, w, h, discount_bps, exact)
                    {
                        let replace = match &best {
                            None => true,
                            Some(prev) => is_better_merge(&cand, prev),
                        };
                        if replace {
                            best = Some(cand);
                        }
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        best.map(|c| c.plan)
    }

    fn evaluate_merge_candidate(
        &self,
        origin: TileCoord,
        w: u8,
        h: u8,
        discount_bps: i64,
        exact_origin: bool,
    ) -> Option<MergeCandidate> {
        let target_kind = if w == 2 && h == 2 {
            BuildingKind::Superblock2x2
        } else if w == 2 && h == 1 {
            BuildingKind::Superblock2x1
        } else {
            return None;
        };
        if origin.x.saturating_add(w) > GRID_SIZE_U8 || origin.z.saturating_add(h) > GRID_SIZE_U8 {
            return None;
        }

        let mut absorbed_ids = Vec::with_capacity(4);
        let mut residential_count = 0_u8;
        let mut road_count = 0_u8;
        let mut salvage_eur = 0_i64;
        let mut old_rent_eur = 0_i64;
        let mut old_upkeep_eur = 0_i64;
        let mut hype_sum = 0.0_f32;
        let mut tile_count = 0_u8;

        for dz in 0..h {
            for dx in 0..w {
                let cell = self.tile(origin.x + dx, origin.z + dz)?;
                if cell.terrain != TerrainKind::Land {
                    return None;
                }
                let id = cell.building_id?;
                let bldg = self.building(id)?;
                if bldg.w != 1 || bldg.h != 1 {
                    return None;
                }
                if bldg.kind == BuildingKind::Road && bldg.owner == BuildingOwner::Player {
                    road_count = road_count.saturating_add(1);
                } else if bldg.owner == BuildingOwner::Player
                    && bldg.kind.is_mergeable_residential()
                {
                    if !matches!(
                        bldg.condition,
                        BuildingCondition::Normal | BuildingCondition::PipeBurst
                    ) {
                        return None;
                    }
                    residential_count = residential_count.saturating_add(1);
                    let spec = building_spec(bldg.kind);
                    salvage_eur = salvage_eur.saturating_add(scale_bps(spec.cost_eur, 3_000));
                } else {
                    return None;
                }
                old_rent_eur = old_rent_eur.saturating_add(bldg.monthly_rent_eur);
                old_upkeep_eur = old_upkeep_eur.saturating_add(bldg.monthly_upkeep_eur);
                hype_sum += cell.hype;
                tile_count = tile_count.saturating_add(1);
                if !absorbed_ids.contains(&id) {
                    absorbed_ids.push(id);
                }
            }
        }

        if residential_count < 2 {
            return None;
        }
        if target_kind == BuildingKind::Superblock2x1 && road_count > 0 {
            return None;
        }

        let target_spec = building_spec(target_kind);
        let min_cost = if target_kind == BuildingKind::Superblock2x2 {
            10_000
        } else {
            5_000
        };
        let raw_cost = target_spec
            .cost_eur
            .saturating_sub(salvage_eur)
            .max(min_cost);
        let cost_eur = scale_bps(raw_cost, 10_000_i64.saturating_sub(discount_bps).max(4_000));

        let avg_hype = hype_sum / f32::from(tile_count.max(1));
        let hype_mult = avg_hype.mul_add(0.005, 1.0);
        let units_f = f32::from(u16::try_from(target_spec.base_units).unwrap_or(0));
        let sqm_unit = u32_to_f32(u32::try_from(SQM_PER_UNIT).unwrap_or(12));
        let est_new_rent =
            f32_to_i64_round(units_f * sqm_unit * target_spec.base_rent_eur_sqm * hype_mult);
        let base_unrest = if target_kind == BuildingKind::Superblock2x2 {
            15.0
        } else {
            9.0
        };
        let unrest_spike = f32::from(road_count).mul_add(2.5, base_unrest);

        Some(MergeCandidate {
            plan: MergePlan {
                origin,
                w,
                h,
                target_kind,
                cost_eur,
                upkeep_delta_eur: target_spec.base_upkeep_eur.saturating_sub(old_upkeep_eur),
                rent_delta_eur: est_new_rent.saturating_sub(old_rent_eur),
                absorbed_ids,
                unrest_spike,
            },
            residential_count,
            exact_origin,
        })
    }

    /// Executes a previously validated [`MergePlan`] and returns the new super-block [`BuildingId`].
    ///
    /// # Errors
    /// Returns [`SimError::BuildingNotFound`] if any absorbed building no longer exists.
    pub fn execute_merge(
        &mut self,
        plan: &MergePlan,
        built_month: u32,
        inherited_tier: RentTier,
    ) -> Result<BuildingId, SimError> {
        let mut any_luxury = false;
        let mut any_furnished = false;
        let mut best_group = crate::ids::TenantGroup::Locals;
        for &id in &plan.absorbed_ids {
            let removed = self.remove_building(id)?;
            if removed.luxury {
                any_luxury = true;
            }
            if removed.furnished {
                any_furnished = true;
            }
            if removed.tenant_group > best_group {
                best_group = removed.tenant_group;
            }
        }
        let new_id = self.insert_building_unchecked(plan.target_kind, plan.origin, 0, built_month);
        if let Some(bldg) = self.building_mut(new_id) {
            bldg.rent_tier = inherited_tier;
            bldg.luxury = any_luxury;
            bldg.furnished = any_furnished;
            bldg.tenant_group = best_group;
        }
        self.recompute_networks();
        Ok(new_id)
    }
}

const fn is_better_merge(cand: &MergeCandidate, prev: &MergeCandidate) -> bool {
    if cand.residential_count != prev.residential_count {
        return cand.residential_count > prev.residential_count;
    }
    if cand.exact_origin != prev.exact_origin {
        return cand.exact_origin;
    }
    if cand.plan.origin.z != prev.plan.origin.z {
        return cand.plan.origin.z < prev.plan.origin.z;
    }
    cand.plan.origin.x < prev.plan.origin.x
}
