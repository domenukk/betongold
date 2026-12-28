//! Six named Berlin micro-districts (`KiezId`), emergent identity calculation (`KiezIdentity`),
//! gameplay modifiers, and the Displacement Frontier Irony mechanic.

use serde::{Deserialize, Serialize};

use crate::{
    grid::{Building, CityGrid},
    ids::{BuildingKind, BuildingOwner, KiezId, KiezIdentity, tile_center_world},
    numeric::{u32_to_f32, usize_to_u16_sat},
};

/// Computed state for a single Berlin micro-district.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KiezState {
    /// District identifier.
    pub id: KiezId,
    /// Emergent dynamic identity derived from rent, hype, unrest, and building mix.
    pub identity: KiezIdentity,
    /// Unit-weighted average effective rent (`EUR/m^2`) in this Kiez.
    pub avg_rent: f32,
    /// Mean gentrification hype (`0.0..=100.0`) across tiles in this Kiez.
    pub avg_hype: f32,
    /// Mean unrest (`0.0..=100.0`) across residential buildings in this Kiez.
    pub unrest: f32,
    /// Number of non-road player-owned buildings in this Kiez.
    pub player_buildings: u16,
    /// Number of rival-owned (`ImmoRex AG`) buildings in this Kiez.
    pub rival_buildings: u16,
    /// Consecutive months where `avg_rent > 24.0` without `kultur_schirm` active.
    pub displacement_months: u16,
    /// Creative-venue hype multiplier (`0.40..=1.25`) reflecting Displacement Frontier & identity.
    pub creative_hype_mult: f32,
    /// Cumulative hype decay penalty (`0.0..=30.0`) when expats outnumber creatives in this Kiez.
    #[serde(default)]
    pub hype_decay_penalty: f32,
}

impl KiezState {
    /// Creates a baseline working-class state for `id`.
    #[must_use]
    pub const fn new(id: KiezId) -> Self {
        Self {
            id,
            identity: KiezIdentity::WorkingClass,
            avg_rent: 0.0,
            avg_hype: 20.0,
            unrest: 0.0,
            player_buildings: 0,
            rival_buildings: 0,
            displacement_months: 0,
            creative_hype_mult: 1.0,
            hype_decay_penalty: 0.0,
        }
    }
}

/// Real gameplay multipliers derived from a Kiez's emergent [`KiezIdentity`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KiezModifiers {
    /// Multiplier applied to base residential rent.
    pub rent_mult: f32,
    /// Additional multiplier applied to luxury-renovated buildings.
    pub luxury_rent_mult: f32,
    /// Additional multiplier applied to merged super-blocks.
    pub superblock_rent_mult: f32,
    /// Multiplier applied to local unrest buildup.
    pub unrest_mult: f32,
    /// Multiplier applied to desperate applicant queue counts.
    pub applicant_mult: f32,
    /// Multiplier applied to creative venue (`Spaeti`/`Club`) hype aura.
    pub club_hype_mult: f32,
    /// Monthly investor approval nudge.
    pub investor_delta: f32,
}

/// Returns the deterministic [`KiezModifiers`] for an emergent [`KiezIdentity`].
#[must_use]
pub const fn identity_modifiers(identity: KiezIdentity) -> KiezModifiers {
    match identity {
        KiezIdentity::WorkingClass => KiezModifiers {
            rent_mult: 1.0,
            luxury_rent_mult: 1.0,
            superblock_rent_mult: 1.0,
            unrest_mult: 0.95,
            applicant_mult: 0.95,
            club_hype_mult: 1.05,
            investor_delta: 0.0,
        },
        KiezIdentity::Bohemian => KiezModifiers {
            rent_mult: 1.04,
            luxury_rent_mult: 1.05,
            superblock_rent_mult: 1.0,
            unrest_mult: 0.92,
            applicant_mult: 1.12,
            club_hype_mult: 1.25,
            investor_delta: 0.1,
        },
        KiezIdentity::Gentrifying => KiezModifiers {
            rent_mult: 1.08,
            luxury_rent_mult: 1.06,
            superblock_rent_mult: 1.05,
            unrest_mult: 1.10,
            applicant_mult: 1.20,
            club_hype_mult: 1.0,
            investor_delta: 0.25,
        },
        KiezIdentity::YuppieFortress => KiezModifiers {
            rent_mult: 1.08,
            luxury_rent_mult: 1.18,
            superblock_rent_mult: 1.08,
            unrest_mult: 0.85,
            applicant_mult: 1.28,
            club_hype_mult: 0.80,
            investor_delta: 0.40,
        },
        KiezIdentity::RebelZone => KiezModifiers {
            rent_mult: 0.85,
            luxury_rent_mult: 0.90,
            superblock_rent_mult: 0.90,
            unrest_mult: 1.40,
            applicant_mult: 0.72,
            club_hype_mult: 1.15,
            investor_delta: -0.45,
        },
        KiezIdentity::LuxuryEnclave => KiezModifiers {
            rent_mult: 1.10,
            luxury_rent_mult: 1.15,
            superblock_rent_mult: 1.22,
            unrest_mult: 0.90,
            applicant_mult: 1.35,
            club_hype_mult: 0.75,
            investor_delta: 0.65,
        },
    }
}

/// Maps any tile coordinate `(x, z)` on the `16x16` grid to its canonical [`KiezId`].
#[inline]
#[must_use]
pub const fn kiez_for_tile(x: u8, z: u8) -> KiezId {
    if x < 5 {
        if z <= 10 {
            KiezId::UferWest
        } else {
            KiezId::IndustrieSpitze
        }
    } else if x < 10 {
        if z <= 10 {
            KiezId::KreuzKern
        } else {
            KiezId::SpreeSued
        }
    } else if z < 9 {
        KiezId::OstPlatte
    } else if x == 10 && z >= 11 {
        KiezId::SpreeSued
    } else {
        KiezId::SuedKiez
    }
}

/// Returns the [`KiezId`] owning `bldg` based on its anchor coordinate.
#[inline]
#[must_use]
pub const fn kiez_for_building(bldg: &Building) -> KiezId {
    kiez_for_tile(bldg.x, bldg.z)
}

/// Returns the world-space approximate center of a Kiez for advisor banter/popups.
#[must_use]
pub fn kiez_world_center(id: KiezId) -> crate::ids::WorldPos2 {
    match id {
        KiezId::UferWest => tile_center_world(2, 5, 1, 1),
        KiezId::KreuzKern => tile_center_world(7, 5, 1, 1),
        KiezId::OstPlatte => tile_center_world(12, 4, 1, 1),
        KiezId::IndustrieSpitze => tile_center_world(2, 13, 1, 1),
        KiezId::SpreeSued => tile_center_world(7, 13, 1, 1),
        KiezId::SuedKiez => tile_center_world(13, 12, 1, 1),
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct KiezAccum {
    hype_sum: f32,
    tile_count: u32,
    rent_weighted: f32,
    units: u32,
    unrest_sum: f32,
    res_count: u32,
    luxury_count: u32,
    superblock_count: u32,
    creative_count: u32,
    squatted_count: u32,
    player_buildings: usize,
    rival_buildings: usize,
}

/// Creates the initial 6-element [`KiezState`] array.
#[must_use]
pub const fn default_kieze() -> [KiezState; 6] {
    [
        KiezState::new(KiezId::UferWest),
        KiezState::new(KiezId::KreuzKern),
        KiezState::new(KiezId::OstPlatte),
        KiezState::new(KiezId::IndustrieSpitze),
        KiezState::new(KiezId::SpreeSued),
        KiezState::new(KiezId::SuedKiez),
    ]
}

/// Recomputes metrics and emergent identities for all 6 Kieze from `grid`.
pub fn recompute_kieze(kieze: &mut [KiezState; 6], grid: &CityGrid) {
    let mut acc = [KiezAccum::default(); 6];
    for z in 0..crate::ids::GRID_SIZE_U8 {
        for x in 0..crate::ids::GRID_SIZE_U8 {
            let Some(cell) = grid.tile(x, z) else {
                continue;
            };
            if cell.terrain == crate::ids::TerrainKind::Reserve {
                continue;
            }
            if (x >= 16 || z >= 16)
                && !cell.building_id.is_some_and(|bid| {
                    grid.building(bid).is_some_and(|b| {
                        matches!(b.owner, BuildingOwner::Player | BuildingOwner::Rival)
                    })
                })
            {
                continue;
            }
            let idx = kiez_for_tile(x, z).index();
            acc[idx].hype_sum += cell.hype;
            acc[idx].tile_count = acc[idx].tile_count.saturating_add(1);
        }
    }

    for bldg in &grid.buildings {
        if bldg.kind == BuildingKind::Road {
            continue;
        }
        let idx = kiez_for_building(bldg).index();
        match bldg.owner {
            BuildingOwner::Player => {
                acc[idx].player_buildings = acc[idx].player_buildings.saturating_add(1);
            }
            BuildingOwner::Rival => {
                acc[idx].rival_buildings = acc[idx].rival_buildings.saturating_add(1);
            }
            BuildingOwner::Civic | BuildingOwner::Neutral => continue,
        }
        if bldg.kind.is_creative_venue() {
            acc[idx].creative_count = acc[idx].creative_count.saturating_add(1);
        }
        if bldg.condition == crate::ids::BuildingCondition::Squatted {
            acc[idx].squatted_count = acc[idx].squatted_count.saturating_add(1);
        }
        if bldg.kind.is_residential() {
            let units = bldg.effective_units();
            acc[idx].units = acc[idx].units.saturating_add(units);
            acc[idx].rent_weighted = bldg
                .effective_rent_eur_sqm
                .mul_add(u32_to_f32(units), acc[idx].rent_weighted);
            acc[idx].unrest_sum += bldg.local_unrest;
            acc[idx].res_count = acc[idx].res_count.saturating_add(1);
            if bldg.luxury {
                acc[idx].luxury_count = acc[idx].luxury_count.saturating_add(1);
            }
            if bldg.kind.is_superblock() || bldg.kind == BuildingKind::MegaTower {
                acc[idx].superblock_count = acc[idx].superblock_count.saturating_add(1);
            }
        }
    }

    for idx in 0..6 {
        let a = acc[idx];
        let avg_hype = if a.tile_count > 0 {
            a.hype_sum / u32_to_f32(a.tile_count)
        } else {
            20.0
        };
        let avg_rent = if a.units > 0 {
            a.rent_weighted / u32_to_f32(a.units)
        } else {
            0.0
        };
        let unrest = if a.res_count > 0 {
            a.unrest_sum / u32_to_f32(a.res_count)
        } else {
            0.0
        };
        let identity = classify_identity(&a, avg_rent, avg_hype, unrest);
        let disp_decay =
            f32::from(u8::try_from(kieze[idx].displacement_months.min(20)).unwrap_or(20)) * 0.03;
        let base_creative = identity_modifiers(identity).club_hype_mult;
        kieze[idx].identity = identity;
        kieze[idx].avg_rent = avg_rent;
        kieze[idx].avg_hype = avg_hype.clamp(0.0, 100.0);
        kieze[idx].unrest = unrest.clamp(0.0, 100.0);
        kieze[idx].player_buildings = usize_to_u16_sat(a.player_buildings);
        kieze[idx].rival_buildings = usize_to_u16_sat(a.rival_buildings);
        kieze[idx].creative_hype_mult = (base_creative - disp_decay).clamp(0.40, 1.30);
    }
}

fn classify_identity(a: &KiezAccum, avg_rent: f32, avg_hype: f32, unrest: f32) -> KiezIdentity {
    if a.squatted_count >= 2 || unrest >= 58.0 {
        return KiezIdentity::RebelZone;
    }
    if a.superblock_count >= 2 && avg_rent >= 26.0 {
        return KiezIdentity::LuxuryEnclave;
    }
    if a.res_count >= 3 && a.luxury_count.saturating_mul(2) >= a.res_count && avg_rent >= 24.0 {
        return KiezIdentity::YuppieFortress;
    }
    if avg_rent >= 17.5 && avg_hype >= 36.0 {
        return KiezIdentity::Gentrifying;
    }
    if a.creative_count >= 1 && avg_hype >= 30.0 && avg_rent < 18.0 {
        return KiezIdentity::Bohemian;
    }
    KiezIdentity::WorkingClass
}

/// Monthly Displacement Frontier Irony step: returns total creatives approval drain and investor delta.
#[derive(Debug, Clone, Copy, Default)]
pub struct KiezMonthEffects {
    /// Creatives approval drain from priced-out Kieze (`<= 0.0`).
    pub creatives_drain: f32,
    /// Investors approval delta from Kiez identities.
    pub investors_delta: f32,
}

/// Advances monthly displacement counters for all 6 Kieze.
#[must_use]
pub fn step_kiez_displacement(
    kieze: &mut [KiezState; 6],
    kultur_shield_active: bool,
) -> KiezMonthEffects {
    let mut effects = KiezMonthEffects::default();
    for kiez in kieze.iter_mut() {
        effects.investors_delta += identity_modifiers(kiez.identity).investor_delta;
        if kiez.avg_rent > 24.0 && !kultur_shield_active {
            kiez.displacement_months = kiez.displacement_months.saturating_add(1).min(24);
            effects.creatives_drain -= 0.45;
        } else {
            kiez.displacement_months = kiez.displacement_months.saturating_sub(1);
        }
    }
    effects
}

/// Steps the Wave 11 `Creatives` vs `Expats` displacement wave: whenever expats outnumber
/// creatives inside a Kiez, its hype bonus decays by `2.0/mo` (recovering `1.5/mo` otherwise).
pub fn step_kiez_authenticity(kieze: &mut [KiezState; 6], grid: &CityGrid) {
    use crate::ids::TenantGroup;
    let mut creatives = [0_u16; 6];
    let mut expats = [0_u16; 6];
    for bldg in &grid.buildings {
        if bldg.owner != BuildingOwner::Player || !bldg.kind.is_residential() {
            continue;
        }
        let idx = kiez_for_building(bldg).index();
        match bldg.tenant_group {
            TenantGroup::Creatives => creatives[idx] = creatives[idx].saturating_add(1),
            TenantGroup::Expats => expats[idx] = expats[idx].saturating_add(1),
            TenantGroup::Locals => {}
        }
    }
    for idx in 0..6 {
        let cur = kieze[idx].hype_decay_penalty;
        kieze[idx].hype_decay_penalty = if expats[idx] > creatives[idx] {
            (cur + 2.0).min(30.0)
        } else {
            (cur - 1.5).max(0.0)
        };
    }
}
