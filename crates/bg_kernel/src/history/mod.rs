//! 18-month financial/referendum sparkline history, 256-byte minimap encoding,
//! undo snapshot for single placements, reactive banter, and *Spree-Kurier* ticker records.

use serde::{Deserialize, Serialize};

use crate::{
    grid::CityGrid,
    ids::{
        AdvisorId, BuildingCondition, BuildingId, BuildingKind, BuildingOwner, GRID_SIZE_U8,
        TILE_COUNT, TerrainKind, TileCoord, tile_index,
    },
    numeric::f32_to_u8_clamp,
};

/// Maximum monthly points retained in the sparkline ring buffer.
pub const MAX_HISTORY_POINTS: usize = 18;

/// Maximum rolling *Spree-Kurier* ticker items retained.
pub const MAX_TICKER_ITEMS: usize = 5;

/// Lifetime in fixed ticks of a floating world-space popup (`1.5 s` at `60 Hz`).
pub const POPUP_TTL_TICKS: u16 = 90;

/// Lifetime in fixed ticks of an active advisor banter card (`~6.0 s` at `60 Hz`).
pub const BANTER_TTL_TICKS: u16 = 360;

/// Single monthly data point for the 18-month sparkline chart.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HistoryPoint {
    /// Absolute elapsed month (`1`-based).
    pub month_abs: u32,
    /// Liquid cash balance at month end in EUR.
    pub cash_eur: i64,
    /// Net monthly cash flow in EUR.
    pub net_eur: i64,
    /// Unit-weighted average effective rent (`EUR/m^2`).
    pub avg_rent: f32,
    /// `Volksentscheid` referendum meter (`0.0..=100.0`).
    pub referendum_pct: f32,
}

/// Active reactive advisor quip shown briefly in the floating banter strip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvisorBanter {
    /// Monotonic banter identifier.
    pub id: u64,
    /// Speaking advisor.
    pub advisor: AdvisorId,
    /// Localization key.
    pub key: String,
    /// Optional numeric parameter.
    pub param_i64: i64,
    /// Optional string parameter (e.g. Kiez or building slug).
    pub param_str: String,
    /// Remaining display ticks before auto-hiding.
    pub ttl_ticks: u16,
}

/// Rolling *Spree-Kurier* satirical news ticker entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickerItem {
    /// Monotonic ticker identifier.
    pub id: u64,
    /// Localization key.
    pub key: String,
    /// Optional numeric payload.
    pub param_i64: i64,
    /// Optional string payload.
    pub param_str: String,
}

/// Reversible record of the most recent single player building placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoRecord {
    /// Placed building ID to remove on undo.
    pub building_id: BuildingId,
    /// Exact anchor tile (sanity check).
    pub origin: TileCoord,
    /// Full EUR refund restored on undo.
    pub refund_eur: i64,
    /// Tick when the placement occurred (expires after `UNDO_WINDOW_TICKS`).
    pub placed_tick: u64,
}

/// Live transient world-space floating popup tracked in `SimState` (skipped in saves).
#[derive(Debug, Clone, PartialEq)]
pub struct FloatingPopup {
    /// Monotonic popup identifier.
    pub id: u64,
    /// World `X` in meters.
    pub world_x: f32,
    /// World `Y` in meters (rises gently as `age_ticks` advances).
    pub world_y: f32,
    /// World `Z` in meters.
    pub world_z: f32,
    /// Elapsed ticks (`0..POPUP_TTL_TICKS`).
    pub age_ticks: u16,
    /// Short display text (e.g. `"+€1,850"`, `"BESETZT!"`).
    pub text: String,
    /// Tone tag (`"income" | "expense" | "hype" | "unrest" | "alert" | "offshore"`).
    pub kind: String,
}

impl FloatingPopup {
    /// Returns normalized lifetime in `0.0..=1.0`.
    #[inline]
    #[must_use]
    pub fn age_frac(&self) -> f32 {
        (f32::from(self.age_ticks) / f32::from(POPUP_TTL_TICKS)).clamp(0.0, 1.0)
    }
}

/// Pushes a monthly point into `history`, trimming to [`MAX_HISTORY_POINTS`].
pub fn push_history(history: &mut Vec<HistoryPoint>, point: HistoryPoint) {
    if history.len() >= MAX_HISTORY_POINTS {
        let excess = history.len() - MAX_HISTORY_POINTS + 1;
        let _removed: Vec<HistoryPoint> = history.drain(0..excess).collect();
    }
    history.push(point);
}

/// Encodes the `16x16` grid into 256 compact minimap color codes matching `docs/CONTRACTS_V3.md`.
///
/// * `0` empty land, `1` water, `2` bridge, `3` park, `4` road, `5` rathaus,
/// * `6` player residential, `7` player luxury/superblock, `8` player hype venue,
/// * `9` player utility/police, `10` rival building, `11` squatted, `12` pipe burst / hazard,
/// * `13` `mega_tower`, `14` neutral (for-sale) building.
#[must_use]
pub fn encode_minimap_codes(grid: &CityGrid) -> Vec<u8> {
    let mut codes = vec![0_u8; TILE_COUNT];
    for z in 0..GRID_SIZE_U8 {
        for x in 0..GRID_SIZE_U8 {
            let Some(idx) = tile_index(x, z) else {
                continue;
            };
            let Some(cell) = grid.tile(x, z) else {
                continue;
            };
            let base = match cell.terrain {
                TerrainKind::Land => 0_u8,
                TerrainKind::Water => 1_u8,
                TerrainKind::Bridge => 2_u8,
                TerrainKind::Park => 3_u8,
                TerrainKind::Landmark => 5_u8,
                TerrainKind::Reserve => 16_u8,
            };
            let code = if let Some(id) = cell.building_id
                && let Some(bldg) = grid.building(id)
            {
                classify_building_code(bldg)
            } else {
                base
            };
            if let Some(slot) = codes.get_mut(idx) {
                *slot = code;
            }
        }
    }
    codes
}

const fn classify_building_code(bldg: &crate::grid::Building) -> u8 {
    match bldg.condition {
        BuildingCondition::Squatted => return 11,
        BuildingCondition::PipeBurst | BuildingCondition::LizardFrozen => return 12,
        BuildingCondition::Normal | BuildingCondition::Upgrading => {}
    }
    if matches!(bldg.owner, BuildingOwner::Rival) {
        return 10;
    }
    if matches!(bldg.owner, BuildingOwner::Neutral) {
        return 14;
    }
    match bldg.kind {
        BuildingKind::Road => 4,
        BuildingKind::Rathaus => 5,
        BuildingKind::MegaTower => 13,
        BuildingKind::Superblock2x1 | BuildingKind::Superblock2x2 => 7,
        BuildingKind::Altbau | BuildingKind::Neubau | BuildingKind::Plattenbau => {
            if bldg.luxury {
                7
            } else {
                6
            }
        }
        BuildingKind::Spaeti | BuildingKind::MatchaBistro | BuildingKind::KlangwerkClub => 8,
        BuildingKind::Heizwerk | BuildingKind::Polizeiwache => 9,
        BuildingKind::CityPark => 3,
        BuildingKind::UbahnStation => 15,
    }
}

/// Quantizes a slice of normalized `[0.0, 1.0]` heatmap values into `0..=100` bytes.
#[must_use]
pub fn quantize_heatmap(values: &[f32; TILE_COUNT]) -> Vec<u8> {
    let mut out = Vec::with_capacity(TILE_COUNT);
    for &v in values {
        out.push(f32_to_u8_clamp((v.clamp(0.0, 1.0)) * 100.0));
    }
    out
}
