//! Deterministic `16x16` Berlin map, placement validation, BFS connectivity, utility coverage,
//! and the `2x1` / `2x2` super-block merge (`Zusammenlegen`) solver.

mod merge;

use core::f32::consts::{FRAC_PI_2, PI};
use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::ids::{
    BuildingCondition, BuildingId, BuildingKind, BuildingOwner, CourtyardSpec, GRID_SIZE_U8,
    HERO_BRIDGE_X, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, RentTier, SimError, TILE_COUNT,
    TRAM_BRIDGE_X, TenantGroup, TerrainKind, TileCoord, building_spec, tile_index,
};

/// Cardinal neighbor offset (replaces anonymous tuples).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TileOffset {
    dx: i8,
    dz: i8,
}

const CARDINAL_OFFSETS: [TileOffset; 4] = [
    TileOffset { dx: 1, dz: 0 },
    TileOffset { dx: -1, dz: 0 },
    TileOffset { dx: 0, dz: 1 },
    TileOffset { dx: 0, dz: -1 },
];

/// Single tile cell on the `16x16` Berlin map.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TileCell {
    /// Underlying terrain kind.
    pub terrain: TerrainKind,
    /// Identifier of the building occupying this tile, if any.
    pub building_id: Option<BuildingId>,
    /// Computed gentrification hype (`0.0..=100.0`).
    pub hype: f32,
    /// Computed local unrest (`0.0..=100.0`).
    pub unrest: f32,
    /// Whether this tile is inside an active `Heizwerk` coverage radius.
    pub powered: bool,
    /// Whether this tile is connected by road to the bridges or *Rotes Rathaus*.
    pub connected: bool,
}

impl Default for TileCell {
    fn default() -> Self {
        Self {
            terrain: TerrainKind::Land,
            building_id: None,
            hype: 20.0,
            unrest: 0.0,
            powered: false,
            connected: false,
        }
    }
}

/// Live building entity placed on the grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Building flags mirror the canonical inter-crate contract without bitmask obfuscation"
)]
pub struct Building {
    /// Stable monotonic building identifier.
    pub id: BuildingId,
    /// Building category.
    pub kind: BuildingKind,
    /// North-west anchor column (`0..16`).
    pub x: u8,
    /// North-west anchor row (`0..16`).
    pub z: u8,
    /// Footprint width along `+X` in tiles.
    pub w: u8,
    /// Footprint depth along `+Z` in tiles.
    pub h: u8,
    /// Deterministic architectural/palette variant index (`0..3`).
    pub variant: u8,
    /// Current rent tier (meaningful for residential buildings).
    pub rent_tier: RentTier,
    /// Whether `Luxussanierung` renovation has completed.
    pub luxury: bool,
    /// Whether the birch-stool `Moebliert` loophole is active.
    pub furnished: bool,
    /// Current operational condition.
    pub condition: BuildingCondition,
    /// Remaining fixed ticks until an active upgrade completes.
    pub upgrade_ticks_left: u32,
    /// Elapsed month index when constructed or merged.
    pub built_month: u32,
    /// Cached monthly gross rent in EUR.
    pub monthly_rent_eur: i64,
    /// Cached monthly upkeep in EUR.
    pub monthly_upkeep_eur: i64,
    /// Cached effective rent rate in `EUR/m^2`.
    pub effective_rent_eur_sqm: f32,
    /// Cached local tile hype score (`0.0..=100.0`).
    pub local_hype: f32,
    /// Cached local unrest score (`0.0..=100.0`).
    pub local_unrest: f32,
    /// Whether any tile of this building is powered by a `Heizwerk`.
    pub powered: bool,
    /// Whether this building touches the connected road network.
    pub connected: bool,
    /// Consecutive months spent in an abnormal condition (`Squatted`, `PipeBurst`, `LizardFrozen`).
    pub condition_age_months: u16,
    /// Building ownership (`Player`, `Rival`, or `Civic`).
    #[serde(default)]
    pub owner: BuildingOwner,
    /// Whether this residential block operates as a *Ferienwohnung* vacation rental.
    #[serde(default)]
    pub vacation_rental: bool,
    /// Whether heating is throttled (`-50%` upkeep, `+unrest`, `+2.5x` burst risk).
    #[serde(default)]
    pub heat_throttled: bool,
    /// Whether this commercial shop operates as a *Nur Barzahlung* (cash-only laundering front).
    #[serde(default)]
    pub cash_front: bool,
    /// Desperate viewing-queue applicant count (`12..=480`).
    #[serde(default)]
    pub applicants: u16,
    /// Deterministic per-building seed for procedural satirical apartment listings.
    #[serde(default)]
    pub listing_seed: u32,
    /// `true` on *Oma Erna*'s iconic 1904 rent-controlled apartment block (`2.10 EUR/m^2`).
    #[serde(default)]
    pub has_oma_erna: bool,
    /// Target tenant demographic (`locals`, `creatives`, `expats`).
    #[serde(default)]
    pub tenant_group: TenantGroup,
    /// Courtyard specialization for merged `2x1` / `2x2` super-blocks.
    #[serde(default)]
    pub courtyard_spec: CourtyardSpec,
    /// `true` once the player has used the free first courtyard specialization pick.
    #[serde(default)]
    pub spec_chosen: bool,
    /// Current tenant occupancy percentage (`10..=100`).
    #[serde(default = "default_occupancy_pct")]
    pub occupancy_pct: u8,
    /// Physical building condition percentage (`15..=100`).
    #[serde(default = "default_condition_pct")]
    pub condition_pct: u8,
    /// Cached tenant willingness-to-pay in `EUR/m^2`.
    #[serde(default)]
    pub willingness_eur_sqm: f32,
}

const fn default_occupancy_pct() -> u8 {
    100
}

const fn default_condition_pct() -> u8 {
    95
}

impl Building {
    /// Returns the north-west anchor tile coordinate.
    #[inline]
    #[must_use]
    pub const fn origin(&self) -> TileCoord {
        TileCoord::new(self.x, self.z)
    }

    /// Returns effective residential unit capacity (including `Microlofts` `+55%` on super-blocks).
    #[inline]
    #[must_use]
    pub const fn effective_units(&self) -> u32 {
        let base = building_spec(self.kind).base_units;
        if base == 0 {
            return 0;
        }
        if self.kind.is_superblock() && matches!(self.courtyard_spec, CourtyardSpec::Microlofts) {
            base.saturating_mul(155).saturating_add(50) / 100
        } else {
            base
        }
    }

    /// Returns a compact deterministic state hash used by renderers for incremental sync.
    #[must_use]
    pub const fn visual_state_tag(&self) -> u32 {
        const fn bit(flag: bool) -> u32 {
            if flag { 1_u32 } else { 0_u32 }
        }
        let cond = match self.condition {
            BuildingCondition::Normal => 0_u32,
            BuildingCondition::Upgrading => 1_u32,
            BuildingCondition::Squatted => 2_u32,
            BuildingCondition::PipeBurst => 3_u32,
            BuildingCondition::LizardFrozen => 4_u32,
        };
        let tier = match self.rent_tier {
            RentTier::Fair => 0_u32,
            RentTier::Greedy => 1_u32,
            RentTier::Shark => 2_u32,
            RentTier::Ultra => 3_u32,
        };
        let owner_bits = match self.owner {
            BuildingOwner::Player => 0_u32,
            BuildingOwner::Rival => 1_u32,
            BuildingOwner::Civic => 2_u32,
            BuildingOwner::Neutral => 3_u32,
        };
        let lux = bit(self.luxury);
        let furn = bit(self.furnished);
        let pwr = bit(self.powered);
        let linked = bit(self.connected);
        let vac = bit(self.vacation_rental);
        let heat = bit(self.heat_throttled);
        let erna = bit(self.has_oma_erna);
        let spec_bits = self.courtyard_spec.tag_bits();
        let group_bits = self.tenant_group.tag_bits();
        let wear_band = (self.condition_pct / 25) as u32;
        cond | (tier << 4)
            | (lux << 7)
            | (furn << 8)
            | (pwr << 9)
            | (linked << 10)
            | ((self.variant as u32) << 12)
            | (owner_bits << 16)
            | (vac << 18)
            | (heat << 19)
            | (erna << 20)
            | (spec_bits << 21)
            | (group_bits << 23)
            | (wear_band << 25)
    }
}

/// Exact validated plan for merging `1x1` parcels into a `2x1` or `2x2` super-block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergePlan {
    /// North-west anchor coordinate of the merged super-block.
    pub origin: TileCoord,
    /// Merged footprint width (`2`).
    pub w: u8,
    /// Merged footprint depth (`1` or `2`).
    pub h: u8,
    /// Resulting building kind (`Superblock2x1` or `Superblock2x2`).
    pub target_kind: BuildingKind,
    /// Net merge cost in EUR (after salvage discount from absorbed parcels).
    pub cost_eur: i64,
    /// Estimated monthly upkeep change (`new - absorbed`).
    pub upkeep_delta_eur: i64,
    /// Estimated monthly gross rent change (`new - absorbed`).
    pub rent_delta_eur: i64,
    /// Building IDs removed when executing this merge.
    pub absorbed_ids: Vec<BuildingId>,
    /// Immediate unrest spike applied on merge.
    pub unrest_spike: f32,
}

/// Result of checking whether a building footprint can be placed at an origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacementCheck {
    /// `true` when placement is legal.
    pub valid: bool,
    /// Machine-readable localization reason key (`"ok"` when valid).
    pub reason_code: &'static str,
}

/// Candidate merge search metadata.
#[derive(Debug, Clone)]
pub(super) struct MergeCandidate {
    pub(super) plan: MergePlan,
    pub(super) residential_count: u8,
    pub(super) exact_origin: bool,
}

/// Full `16x16` Berlin map state and building registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CityGrid {
    /// Row-major `20x20` tile buffer (`len == TILE_COUNT`).
    pub tiles: Vec<TileCell>,
    /// Placed buildings stored in deterministic ID order.
    pub buildings: Vec<Building>,
    /// Next building ID to allocate.
    pub next_building_id: u32,
}

/// Returns the northernmost Spree water row (`z`) for a given column `x`.
///
/// The Spree is 2 tiles wide (`z_north..=z_north + 1`), curving gently from `z = 11..12`
/// in the west to `z = 9..10` in the east.
#[inline]
#[must_use]
pub const fn spree_north_row(x: u8) -> u8 {
    if x <= 6 {
        11
    } else if x <= 9 {
        10
    } else {
        9
    }
}

/// Returns `true` when `(x, z)` lies inside the 2-tile Spree river channel (including bridges).
#[inline]
#[must_use]
pub const fn is_spree_channel(x: u8, z: u8) -> bool {
    let north = spree_north_row(x);
    z == north || z == north + 1
}

/// Returns `true` when `(x, z)` is one of the two fixed Spree bridges.
#[inline]
#[must_use]
pub const fn is_bridge_tile(x: u8, z: u8) -> bool {
    (x == HERO_BRIDGE_X || x == TRAM_BRIDGE_X) && is_spree_channel(x, z)
}

/// Returns the normalized terrain skeleton of the `16x16` Berlin map (no buildings yet).
#[must_use]
fn build_base_tiles() -> Vec<TileCell> {
    let mut tiles = vec![TileCell::default(); TILE_COUNT];
    for z in 0..GRID_SIZE_U8 {
        for x in 0..GRID_SIZE_U8 {
            let Some(idx) = tile_index(x, z) else {
                continue;
            };
            let terrain = if is_bridge_tile(x, z) {
                TerrainKind::Bridge
            } else if is_spree_channel(x, z) {
                TerrainKind::Water
            } else if is_rathaus_tile(x, z) {
                TerrainKind::Landmark
            } else if is_reserve_tile(x, z) {
                TerrainKind::Reserve
            } else if is_default_park_tile(x, z) {
                TerrainKind::Park
            } else {
                TerrainKind::Land
            };
            if let Some(cell) = tiles.get_mut(idx) {
                cell.terrain = terrain;
            }
        }
    }
    tiles
}

const fn is_rathaus_tile(x: u8, z: u8) -> bool {
    x >= RATHAUS_ORIGIN_X
        && x < RATHAUS_ORIGIN_X + 2
        && z >= RATHAUS_ORIGIN_Z
        && z < RATHAUS_ORIGIN_Z + 2
}

/// Returns `true` when `(x, z)` belongs to the southern 56-tile protected landmark reserve
/// (*Tempelhofer Feld* / *Tiergarten-Süd* / *Gleisdreieck-Brache*, `x = 3..=16, z = 16..=19`).
#[inline]
#[must_use]
pub const fn is_reserve_tile(x: u8, z: u8) -> bool {
    x >= 3 && x <= 16 && z >= 16 && z < GRID_SIZE_U8
}

const fn is_default_park_tile(x: u8, z: u8) -> bool {
    // Rathaus civic plaza (south of Rathaus) & south Spree promenade
    ((x == 8 || x == 9) && (z == 6 || z == 12))
        // Hero bridge north flanks (4, 10) & (6, 10) + west riverfront pocket
        || ((x == 1 || x == 3 || x == 4 || x == 6) && z == 10)
        // Tram bridge north & south promenade flanks
        || ((x == 11 || x == 13) && (z == 8 || z == 11))
        // Leafy riverside promenade keeping the street close-up sightline unobstructed
        || (x == 7 && (z == 8 || z == 9))
        || ((x == 8 || x == 9) && z == 9)
        // East riverfront edge
        || (x == 15 && z == 8)
}

/// Shifts a tile coordinate by a signed offset, returning `None` if out of bounds.
#[must_use]
pub(crate) fn offset_coord(x: u8, z: u8, dx: i8, dz: i8) -> Option<TileCoord> {
    let nx = i16::from(x) + i16::from(dx);
    let nz = i16::from(z) + i16::from(dz);
    if nx < 0 || nz < 0 || nx >= i16::from(GRID_SIZE_U8) || nz >= i16::from(GRID_SIZE_U8) {
        return None;
    }
    let ux = u8::try_from(nx).ok()?;
    let uz = u8::try_from(nz).ok()?;
    Some(TileCoord::new(ux, uz))
}

impl CityGrid {
    /// Creates an empty Berlin terrain grid containing only the pre-placed *Rotes Rathaus*.
    #[must_use]
    pub fn new_empty() -> Self {
        let mut grid = Self {
            tiles: build_base_tiles(),
            buildings: Vec::with_capacity(64),
            next_building_id: 1,
        };
        let rathaus_id = grid.insert_building_unchecked(
            BuildingKind::Rathaus,
            TileCoord::new(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z),
            0,
            0,
        );
        grid.next_building_id = grid.next_building_id.max(rathaus_id.0.saturating_add(1));
        grid.recompute_networks();
        grid
    }

    /// Creates the default slow-burn playable Berlin starter Kiez (bridges, civic avenues,
    /// Rathaus, 1 player-owned `Altbau` at `(6, 6)`, and warm `Neutral` for-sale neighbors).
    #[must_use]
    pub fn new_starter() -> Self {
        let mut grid = Self::new_empty();
        grid.lay_backbone_roads();
        grid.place_starter_buildings();
        grid.recompute_networks();
        grid
    }

    fn place_if_free(
        &mut self,
        kind: BuildingKind,
        origin: TileCoord,
        variant: u8,
    ) -> Option<BuildingId> {
        if self.check_placement(kind, origin).valid {
            Some(self.insert_building_unchecked(kind, origin, variant, 0))
        } else {
            None
        }
    }

    /// Lays edge-to-edge main Berlin avenues crossing both bridges plus secondary cross-streets.
    pub fn lay_backbone_roads(&mut self) {
        for x in 0..GRID_SIZE_U8 {
            self.place_if_free(BuildingKind::Road, TileCoord::new(x, 3), 0);
            self.place_if_free(BuildingKind::Road, TileCoord::new(x, 7), 0);
            self.place_if_free(BuildingKind::Road, TileCoord::new(x, 13), 0);
        }
        for z in 0..16_u8 {
            self.place_if_free(BuildingKind::Road, TileCoord::new(HERO_BRIDGE_X, z), 0);
            self.place_if_free(BuildingKind::Road, TileCoord::new(TRAM_BRIDGE_X, z), 0);
        }
        for cross_x in [2_u8, 14_u8, 17_u8] {
            let north_water = spree_north_row(cross_x);
            for z in 0..north_water {
                self.place_if_free(BuildingKind::Road, TileCoord::new(cross_x, z), 0);
            }
            for z in (north_water + 2)..16_u8 {
                self.place_if_free(BuildingKind::Road, TileCoord::new(cross_x, z), 0);
            }
        }
    }

    fn place_neutral(&mut self, kind: BuildingKind, x: u8, z: u8, variant: u8) {
        if let Some(id) = self.place_if_free(kind, TileCoord::new(x, z), variant)
            && let Some(bldg) = self.building_mut(id)
        {
            bldg.owner = BuildingOwner::Neutral;
            bldg.rent_tier = RentTier::Fair;
        }
    }

    fn place_starter_buildings(&mut self) {
        // Player starts with EXACTLY 1 cozy Altbau at (6, 6). Tile (6, 5) stays empty buildable Land.
        if let Some(id) = self.place_if_free(BuildingKind::Altbau, TileCoord::new(6, 6), 0)
            && let Some(bldg) = self.building_mut(id)
        {
            bldg.owner = BuildingOwner::Player;
            bldg.rent_tier = RentTier::Fair;
        }

        // Immediate for-sale Kreuz-Kiez neighbors (has_oma_erna stays false until Stage 4).
        self.place_neutral(BuildingKind::Altbau, 7, 6, 1);
        self.place_neutral(BuildingKind::Altbau, 7, 5, 2);
        self.place_neutral(BuildingKind::Spaeti, 6, 4, 0);

        // Surrounding warm Neutral neighborhood across Kreuz-Kiez & south Ufer-Viertel.
        // Tiles (10, 14) and (11, 14) remain free for the Stage-5 ImmoRex AG rival spawn.
        let neutral_neighbors = [
            (BuildingKind::Altbau, 7_u8, 4_u8, 0_u8),
            (BuildingKind::Altbau, 4, 6, 1),
            (BuildingKind::Altbau, 3, 6, 2),
            (BuildingKind::Altbau, 4, 5, 0),
            (BuildingKind::Altbau, 10, 6, 1),
            (BuildingKind::Altbau, 10, 5, 2),
            (BuildingKind::Plattenbau, 11, 6, 0),
            (BuildingKind::Plattenbau, 11, 5, 0),
            (BuildingKind::Altbau, 6, 2, 2),
            (BuildingKind::Altbau, 7, 2, 1),
            (BuildingKind::Altbau, 13, 6, 0),
            (BuildingKind::Spaeti, 9, 8, 0),
            (BuildingKind::Altbau, 6, 14, 1),
            (BuildingKind::Altbau, 7, 14, 2),
            (BuildingKind::Plattenbau, 3, 14, 0),
            (BuildingKind::Altbau, 13, 14, 0),
            (BuildingKind::Altbau, 16, 6, 1),
            (BuildingKind::Altbau, 18, 6, 2),
            (BuildingKind::Plattenbau, 18, 5, 0),
            (BuildingKind::Altbau, 16, 2, 0),
            (BuildingKind::Altbau, 18, 12, 1),
            (BuildingKind::Altbau, 16, 14, 2),
            (BuildingKind::Altbau, 18, 14, 0),
            (BuildingKind::Plattenbau, 1, 17, 0),
            (BuildingKind::Altbau, 18, 17, 1),
        ];
        for (kind, x, z, variant) in neutral_neighbors {
            self.place_neutral(kind, x, z, variant);
        }
    }

    /// Returns an immutable reference to the tile at `(x, z)`, if in bounds.
    #[inline]
    #[must_use]
    pub fn tile(&self, x: u8, z: u8) -> Option<&TileCell> {
        let idx = tile_index(x, z)?;
        self.tiles.get(idx)
    }

    /// Returns a mutable reference to the tile at `(x, z)`, if in bounds.
    #[inline]
    pub fn tile_mut(&mut self, x: u8, z: u8) -> Option<&mut TileCell> {
        let idx = tile_index(x, z)?;
        self.tiles.get_mut(idx)
    }

    /// Looks up a building by its [`BuildingId`].
    #[must_use]
    pub fn building(&self, id: BuildingId) -> Option<&Building> {
        self.buildings
            .binary_search_by_key(&id, |b| b.id)
            .ok()
            .and_then(|idx| self.buildings.get(idx))
    }

    /// Looks up a mutable building by its [`BuildingId`].
    pub fn building_mut(&mut self, id: BuildingId) -> Option<&mut Building> {
        self.buildings
            .binary_search_by_key(&id, |b| b.id)
            .ok()
            .and_then(|idx| self.buildings.get_mut(idx))
    }

    /// Returns the building occupying tile `(x, z)`, if any.
    #[must_use]
    pub fn building_at(&self, x: u8, z: u8) -> Option<&Building> {
        let id = self.tile(x, z)?.building_id?;
        self.building(id)
    }

    /// Checks whether `kind` may be placed with its north-west corner at `origin`.
    #[must_use]
    pub fn check_placement(&self, kind: BuildingKind, origin: TileCoord) -> PlacementCheck {
        let spec = building_spec(kind);
        if origin.x.saturating_add(spec.w) > GRID_SIZE_U8
            || origin.z.saturating_add(spec.h) > GRID_SIZE_U8
            || origin.x >= GRID_SIZE_U8
            || origin.z >= GRID_SIZE_U8
        {
            return PlacementCheck {
                valid: false,
                reason_code: "out_of_bounds",
            };
        }
        for dz in 0..spec.h {
            for dx in 0..spec.w {
                let Some(cell) = self.tile(origin.x + dx, origin.z + dz) else {
                    return PlacementCheck {
                        valid: false,
                        reason_code: "out_of_bounds",
                    };
                };
                if cell.terrain != TerrainKind::Land {
                    let code = match cell.terrain {
                        TerrainKind::Water => "water",
                        TerrainKind::Bridge => "bridge",
                        TerrainKind::Park => "park",
                        TerrainKind::Landmark => "landmark",
                        TerrainKind::Reserve => "protected_reserve",
                        TerrainKind::Land => "not_buildable",
                    };
                    return PlacementCheck {
                        valid: false,
                        reason_code: code,
                    };
                }
                if cell.building_id.is_some() {
                    return PlacementCheck {
                        valid: false,
                        reason_code: "occupied",
                    };
                }
            }
        }
        if kind == BuildingKind::UbahnStation && !self.has_adjacent_road(origin.x, origin.z) {
            return PlacementCheck {
                valid: false,
                reason_code: "needs_road",
            };
        }
        PlacementCheck {
            valid: true,
            reason_code: "ok",
        }
    }

    /// Places a building if the footprint is valid and returns its new [`BuildingId`].
    ///
    /// # Errors
    /// Returns [`SimError::OutOfBounds`], [`SimError::InvalidTerrain`], or [`SimError::TileOccupied`].
    pub fn try_place_internal(
        &mut self,
        kind: BuildingKind,
        origin: TileCoord,
        variant: u8,
        built_month: u32,
    ) -> Result<BuildingId, SimError> {
        let check = self.check_placement(kind, origin);
        if !check.valid {
            return Err(match check.reason_code {
                "out_of_bounds" => SimError::OutOfBounds {
                    x: origin.x,
                    z: origin.z,
                },
                "water" | "bridge" | "park" | "landmark" | "not_buildable" => {
                    SimError::InvalidTerrain
                }
                "needs_road" => SimError::InvalidCommand("ubahn_needs_road"),
                _ => SimError::TileOccupied,
            });
        }
        Ok(self.insert_building_unchecked(kind, origin, variant, built_month))
    }

    pub(super) fn insert_building_unchecked(
        &mut self,
        kind: BuildingKind,
        origin: TileCoord,
        variant: u8,
        built_month: u32,
    ) -> BuildingId {
        let spec = building_spec(kind);
        let id = BuildingId(self.next_building_id);
        self.next_building_id = self.next_building_id.saturating_add(1);
        for dz in 0..spec.h {
            for dx in 0..spec.w {
                if let Some(cell) = self.tile_mut(origin.x + dx, origin.z + dz) {
                    cell.building_id = Some(id);
                }
            }
        }
        let default_owner = if matches!(kind, BuildingKind::Road | BuildingKind::Rathaus) {
            BuildingOwner::Civic
        } else {
            BuildingOwner::Player
        };
        let listing_seed =
            id.0.wrapping_mul(2_654_435_761)
                .wrapping_add(u32::from(origin.x) * 97 + u32::from(origin.z) * 193);
        self.buildings.push(Building {
            id,
            kind,
            x: origin.x,
            z: origin.z,
            w: spec.w,
            h: spec.h,
            variant,
            rent_tier: RentTier::Fair,
            luxury: false,
            furnished: false,
            condition: BuildingCondition::Normal,
            upgrade_ticks_left: 0,
            built_month,
            monthly_rent_eur: 0,
            monthly_upkeep_eur: spec.base_upkeep_eur,
            effective_rent_eur_sqm: spec.base_rent_eur_sqm,
            local_hype: 20.0,
            local_unrest: 0.0,
            powered: false,
            connected: false,
            condition_age_months: 0,
            owner: default_owner,
            vacation_rental: false,
            heat_throttled: false,
            cash_front: false,
            applicants: 0,
            listing_seed,
            has_oma_erna: false,
            tenant_group: TenantGroup::Locals,
            courtyard_spec: CourtyardSpec::Standard,
            spec_chosen: false,
            occupancy_pct: default_occupancy_pct(),
            condition_pct: default_condition_pct(),
            willingness_eur_sqm: 14.0,
        });
        id
    }

    /// Removes a building by ID and clears its occupied tiles.
    ///
    /// # Errors
    /// Returns [`SimError::BuildingNotFound`] if `id` is missing.
    pub fn remove_building(&mut self, id: BuildingId) -> Result<Building, SimError> {
        let pos = self
            .buildings
            .binary_search_by_key(&id, |b| b.id)
            .map_err(|_| SimError::BuildingNotFound(id.0))?;
        let removed = self.buildings.remove(pos);
        for dz in 0..removed.h {
            for dx in 0..removed.w {
                if let Some(cell) = self.tile_mut(removed.x + dx, removed.z + dz)
                    && cell.building_id == Some(id)
                {
                    cell.building_id = None;
                }
            }
        }
        Ok(removed)
    }

    /// Recomputes BFS road connectivity and `Heizwerk` utility coverage across the entire map.
    pub fn recompute_networks(&mut self) {
        self.recompute_connectivity();
        self.recompute_utility();
    }

    pub(crate) fn is_road_or_bridge(&self, x: u8, z: u8) -> bool {
        let Some(cell) = self.tile(x, z) else {
            return false;
        };
        if cell.terrain == TerrainKind::Bridge {
            return true;
        }
        if let Some(id) = cell.building_id
            && let Some(bldg) = self.building(id)
        {
            return bldg.kind == BuildingKind::Road;
        }
        false
    }

    fn has_adjacent_road(&self, x: u8, z: u8) -> bool {
        CARDINAL_OFFSETS.iter().any(|off| {
            offset_coord(x, z, off.dx, off.dz).is_some_and(|c| self.is_road_or_bridge(c.x, c.z))
        })
    }

    fn recompute_connectivity(&mut self) {
        let mut visited = [false; TILE_COUNT];
        let mut queue = VecDeque::with_capacity(TILE_COUNT);

        for z in 0..GRID_SIZE_U8 {
            for x in 0..GRID_SIZE_U8 {
                let Some(idx) = tile_index(x, z) else {
                    continue;
                };
                if is_bridge_tile(x, z) {
                    if let Some(slot) = visited.get_mut(idx) {
                        *slot = true;
                    }
                    queue.push_back(TileCoord::new(x, z));
                }
                if is_rathaus_tile(x, z) {
                    for off in CARDINAL_OFFSETS {
                        if let Some(nb) = offset_coord(x, z, off.dx, off.dz)
                            && self.is_road_or_bridge(nb.x, nb.z)
                            && let Some(nidx) = nb.index()
                            && let Some(slot) = visited.get_mut(nidx)
                            && !*slot
                        {
                            *slot = true;
                            queue.push_back(nb);
                        }
                    }
                }
            }
        }

        while let Some(cur) = queue.pop_front() {
            for off in CARDINAL_OFFSETS {
                let Some(nb) = offset_coord(cur.x, cur.z, off.dx, off.dz) else {
                    continue;
                };
                let Some(nidx) = nb.index() else {
                    continue;
                };
                if visited.get(nidx).copied().unwrap_or(true) {
                    continue;
                }
                if self.is_road_or_bridge(nb.x, nb.z) {
                    if let Some(slot) = visited.get_mut(nidx) {
                        *slot = true;
                    }
                    queue.push_back(nb);
                }
            }
        }

        for z in 0..GRID_SIZE_U8 {
            for x in 0..GRID_SIZE_U8 {
                let Some(idx) = tile_index(x, z) else {
                    continue;
                };
                let mut connected =
                    visited.get(idx).copied().unwrap_or(false) || is_rathaus_tile(x, z);
                if !connected {
                    for off in CARDINAL_OFFSETS {
                        if let Some(nb) = offset_coord(x, z, off.dx, off.dz)
                            && let Some(nidx) = nb.index()
                            && visited.get(nidx).copied().unwrap_or(false)
                        {
                            connected = true;
                            break;
                        }
                    }
                }
                if let Some(cell) = self.tiles.get_mut(idx) {
                    cell.connected = connected;
                }
            }
        }

        for bldg in &mut self.buildings {
            if matches!(bldg.kind, BuildingKind::Rathaus) {
                bldg.connected = true;
                continue;
            }
            let mut ok = false;
            for dz in 0..bldg.h {
                for dx in 0..bldg.w {
                    if let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz)
                        && self.tiles.get(idx).is_some_and(|c| c.connected)
                    {
                        ok = true;
                    }
                }
            }
            bldg.connected = ok;
        }
    }

    fn recompute_utility(&mut self) {
        let mut powered = [false; TILE_COUNT];
        for bldg in &self.buildings {
            let spec = building_spec(bldg.kind);
            if spec.utility_radius == 0 || bldg.condition == BuildingCondition::LizardFrozen {
                continue;
            }
            let r = i32::from(spec.utility_radius);
            let r_sq = r * r;
            let cx = i32::from(bldg.x);
            let cz = i32::from(bldg.z);
            for z in 0..GRID_SIZE_U8 {
                for x in 0..GRID_SIZE_U8 {
                    let dx = i32::from(x) - cx;
                    let dz = i32::from(z) - cz;
                    if dx * dx + dz * dz <= r_sq
                        && let Some(idx) = tile_index(x, z)
                        && let Some(slot) = powered.get_mut(idx)
                    {
                        *slot = true;
                    }
                }
            }
        }

        for (idx, cell) in self.tiles.iter_mut().enumerate() {
            cell.powered = powered.get(idx).copied().unwrap_or(false);
        }

        for bldg in &mut self.buildings {
            if matches!(
                bldg.kind,
                BuildingKind::Heizwerk
                    | BuildingKind::Rathaus
                    | BuildingKind::Road
                    | BuildingKind::CityPark
                    | BuildingKind::UbahnStation
            ) {
                bldg.powered = true;
                continue;
            }
            let mut ok = false;
            for dz in 0..bldg.h {
                for dx in 0..bldg.w {
                    if let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz)
                        && powered.get(idx).copied().unwrap_or(false)
                    {
                        ok = true;
                    }
                }
            }
            bldg.powered = ok;
        }
    }

    /// Counts buildings matching `kind`.
    #[must_use]
    pub fn count_kind(&self, kind: BuildingKind) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.kind == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts merged super-blocks (`2x1` and `2x2`).
    #[must_use]
    pub fn count_superblocks(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.kind.is_superblock() {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts buildings currently matching `condition`.
    #[must_use]
    pub fn count_condition(&self, condition: BuildingCondition) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.condition == condition {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts buildings that are creative venues (`Spaeti`, `MatchaBistro`, `KlangwerkClub`).
    #[must_use]
    pub fn count_creative_venues(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.kind.is_creative_venue() {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts non-road buildings owned strictly by [`BuildingOwner::Player`].
    #[must_use]
    pub fn count_player_non_road(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.kind != BuildingKind::Road {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts player-owned buildings matching `kind`.
    #[must_use]
    pub fn count_player_kind(&self, kind: BuildingKind) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.kind == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts player-owned merged super-blocks (`2x1` and `2x2`).
    #[must_use]
    pub fn count_player_superblocks(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.kind.is_superblock() {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts player-owned buildings currently matching `condition`.
    #[must_use]
    pub fn count_player_condition(&self, condition: BuildingCondition) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.condition == condition {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Counts player-owned creative venues (`Spaeti`, `MatchaBistro`, `KlangwerkClub`).
    #[must_use]
    pub fn count_player_creative_venues(&self) -> u32 {
        let mut count = 0_u32;
        for bldg in &self.buildings {
            if bldg.owner == BuildingOwner::Player && bldg.kind.is_creative_venue() {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Returns a cardinal yaw in radians (`0.0`, `PI/2`, `PI`, `3*PI/2`) rotating a `-Z`-forward
    /// building facade (per `docs/CONTRACTS.md`) toward the nearest adjacent `Road` or `Bridge`
    /// tile, defaulting to `PI` (`+Z` south / toward the Spree).
    ///
    /// * `0.0` -> faces `-Z` (north)
    /// * `FRAC_PI_2` -> faces `-X` (west)
    /// * `PI` -> faces `+Z` (south / river)
    /// * `3.0 * FRAC_PI_2` -> faces `+X` (east)
    #[must_use]
    pub fn building_facing_yaw(&self, x: u8, z: u8, w: u8, h: u8) -> f32 {
        building_facing_yaw(self, x, z, w, h)
    }

    /// Validates that every tile reference points to an existing building and vice versa.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        if self.tiles.len() != TILE_COUNT {
            return false;
        }
        for cell in &self.tiles {
            if !cell.hype.is_finite() || !cell.unrest.is_finite() {
                return false;
            }
        }
        let mut prev_id = 0_u32;
        let mut claimed = [false; TILE_COUNT];
        for bldg in &self.buildings {
            if bldg.id.0 <= prev_id || bldg.id.0 >= self.next_building_id {
                return false;
            }
            prev_id = bldg.id.0;
            if !bldg.effective_rent_eur_sqm.is_finite()
                || !bldg.local_hype.is_finite()
                || !bldg.local_unrest.is_finite()
            {
                return false;
            }
            let spec = building_spec(bldg.kind);
            if bldg.w != spec.w || bldg.h != spec.h {
                return false;
            }
            if bldg.x.saturating_add(bldg.w) > GRID_SIZE_U8
                || bldg.z.saturating_add(bldg.h) > GRID_SIZE_U8
            {
                return false;
            }
            for dz in 0..bldg.h {
                for dx in 0..bldg.w {
                    let Some(idx) = tile_index(bldg.x + dx, bldg.z + dz) else {
                        return false;
                    };
                    if claimed.get(idx).copied().unwrap_or(true) {
                        return false;
                    }
                    if let Some(slot) = claimed.get_mut(idx) {
                        *slot = true;
                    }
                    if self.tiles.get(idx).and_then(|c| c.building_id) != Some(bldg.id) {
                        return false;
                    }
                }
            }
        }
        for (idx, cell) in self.tiles.iter().enumerate() {
            if cell.building_id.is_some() != claimed.get(idx).copied().unwrap_or(false) {
                return false;
            }
        }
        true
    }
}

/// Returns a cardinal yaw in radians (`0.0`, `PI/2`, `PI`, `3*PI/2`) rotating a `-Z`-forward
/// building facade (per `docs/CONTRACTS.md`) toward the nearest adjacent `Road` or `Bridge` tile,
/// defaulting to `PI` (`+Z` south / toward the Spree).
///
/// Asymmetric `2x1` footprints only return `PI` (south) or `0.0` (north) so their `2`-tile width
/// stays aligned along `+X`. *Rotes Rathaus* always faces `PI` (south plaza).
#[must_use]
pub fn building_facing_yaw(grid: &CityGrid, x: u8, z: u8, w: u8, h: u8) -> f32 {
    if grid
        .building_at(x, z)
        .is_some_and(|b| b.kind == BuildingKind::Rathaus)
    {
        return PI;
    }
    let south = (0..w).any(|dx| {
        offset_coord(
            x.saturating_add(dx),
            z.saturating_add(h).saturating_sub(1),
            0,
            1,
        )
        .is_some_and(|c| grid.is_road_or_bridge(c.x, c.z))
    });
    let north = (0..w).any(|dx| {
        offset_coord(x.saturating_add(dx), z, 0, -1)
            .is_some_and(|c| grid.is_road_or_bridge(c.x, c.z))
    });
    if w != h {
        return if south || !north { PI } else { 0.0 };
    }
    let east = (0..h).any(|dz| {
        offset_coord(
            x.saturating_add(w).saturating_sub(1),
            z.saturating_add(dz),
            1,
            0,
        )
        .is_some_and(|c| grid.is_road_or_bridge(c.x, c.z))
    });
    let west = (0..h).any(|dz| {
        offset_coord(x, z.saturating_add(dz), -1, 0)
            .is_some_and(|c| grid.is_road_or_bridge(c.x, c.z))
    });
    if south {
        PI
    } else if east {
        3.0 * FRAC_PI_2
    } else if west {
        FRAC_PI_2
    } else if north {
        0.0
    } else {
        nearest_road_yaw(grid, x, z, w, h)
    }
}

fn nearest_road_yaw(grid: &CityGrid, x: u8, z: u8, w: u8, h: u8) -> f32 {
    let cx = i16::from(x) * 2 + i16::from(w);
    let cz = i16::from(z) * 2 + i16::from(h);
    let mut best_dist = i16::MAX;
    let mut best_yaw = PI;
    for rz in 0..GRID_SIZE_U8 {
        for rx in 0..GRID_SIZE_U8 {
            if !grid.is_road_or_bridge(rx, rz) {
                continue;
            }
            let dx = i16::from(rx) * 2 + 1 - cx;
            let dz = i16::from(rz) * 2 + 1 - cz;
            let dist = dx.abs() + dz.abs();
            if dist < best_dist {
                best_dist = dist;
                best_yaw = if dz.abs() >= dx.abs() {
                    if dz >= 0 { PI } else { 0.0 }
                } else if dx >= 0 {
                    3.0 * FRAC_PI_2
                } else {
                    FRAC_PI_2
                };
            }
        }
    }
    best_yaw
}
