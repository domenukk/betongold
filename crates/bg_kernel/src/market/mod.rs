//! Four-phase macro Berlin real-estate market cycle, bank credit line math,
//! and hover synergy-link previews (`docs/CONTRACTS_V5.md`).

use crate::core::Xoshiro256PlusPlus;
use serde::Serialize;

use crate::{
    grid::Building,
    ids::{BuildingOwner, GRID_SIZE_U8, HEIZWERK_RADIUS, MarketPhase, TenantGroup, ToolMode},
    numeric::scale_bps,
    state::SimState,
};

/// Default initial duration in months for the opening [`MarketPhase::Boom`].
pub const DEFAULT_MARKET_PHASE_MONTHS: u8 = 7;

/// Maximum number of synergy preview links returned by [`compute_synergy_links`].
pub const MAX_SYNERGY_LINKS: usize = 12;

/// Minimum phase duration in months when rolling the next macro market phase.
const MIN_PHASE_MONTHS: usize = 12;

/// Maximum phase duration in months when rolling the next macro market phase.
const MAX_PHASE_MONTHS: usize = 16;

/// Loan-to-value ratio (`60%`) applied to player property assets for the credit line limit.
const LOAN_LTV_BPS: i64 = 6_000;

/// Rounding quantum (`€10,000`) for the bank credit line limit.
const LOAN_LIMIT_STEP_EUR: i64 = 10_000;

/// Maximum APR percentage while the `buerokratie_turbo` fixed-rate decree is enacted.
const FIXED_RATE_APR_CAP_PCT: u8 = 7;

/// Monthly loan principal amortization rate in basis points (`300` = `3%`).
pub const LOAN_AMORTIZATION_BPS: i64 = 300;

/// Single projected synergy link emitted for hover placement previews in `bg_render`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SynergyPreviewItem {
    /// Affected player residential building ID.
    pub target_id: u32,
    /// Anchor column (`0..16`).
    pub target_x: u8,
    /// Anchor row (`0..16`).
    pub target_z: u8,
    /// Footprint width in tiles (`1` or `2`).
    pub target_w: u8,
    /// Footprint depth in tiles (`1` or `2`).
    pub target_h: u8,
    /// Signed percentage impact (e.g. `+28`, `-15`).
    pub delta_pct: i16,
    /// Synergy category (`"hype" | "value" | "power" | "smog" | "noise" | "calm"`).
    pub kind: &'static str,
}

/// Rolls the next macro market phase duration (`12..=16` months) deterministically.
#[must_use]
pub fn roll_market_phase_months(rng: &mut Xoshiro256PlusPlus) -> u8 {
    u8::try_from(rng.range_usize(MIN_PHASE_MONTHS, MAX_PHASE_MONTHS))
        .unwrap_or(DEFAULT_MARKET_PHASE_MONTHS)
}

/// Computes the effective annual loan APR percentage (`buerokratie_turbo` caps APR at `7%`).
#[must_use]
pub const fn effective_loan_apr_pct(phase: MarketPhase, buerokratie_turbo: bool) -> u8 {
    let base = phase.apr_pct();
    if buerokratie_turbo && base > FIXED_RATE_APR_CAP_PCT {
        FIXED_RATE_APR_CAP_PCT
    } else {
        base
    }
}

/// Computes the maximum bank credit line (`60%` of player property value, rounded to `€10k`).
#[must_use]
pub const fn compute_loan_limit_eur(asset_value_eur: i64, unlock_stage: u8) -> i64 {
    if unlock_stage < 4 || asset_value_eur <= 0 {
        return 0;
    }
    let raw = scale_bps(asset_value_eur, LOAN_LTV_BPS);
    raw.saturating_add(LOAN_LIMIT_STEP_EUR / 2) / LOAN_LIMIT_STEP_EUR * LOAN_LIMIT_STEP_EUR
}

const fn loan_collateral_bps(phase: MarketPhase) -> i64 {
    match phase {
        MarketPhase::Boom => 10_000,
        MarketPhase::Bubble => 14_500,
        MarketPhase::RateHike => 8_500,
        MarketPhase::Recession => 6_500,
    }
}

/// Computes the maximum bank credit line (`60%` of property collateral adjusted for the active
/// [`MarketPhase`], rounded to `€10k`).
#[must_use]
pub const fn compute_loan_limit_for_phase(
    asset_value_eur: i64,
    unlock_stage: u8,
    phase: MarketPhase,
) -> i64 {
    if unlock_stage < 4 || asset_value_eur <= 0 {
        return 0;
    }
    let appraised = scale_bps(asset_value_eur, loan_collateral_bps(phase));
    let raw = scale_bps(appraised, LOAN_LTV_BPS);
    raw.saturating_add(LOAN_LIMIT_STEP_EUR / 2) / LOAN_LIMIT_STEP_EUR * LOAN_LIMIT_STEP_EUR
}

/// Returns `true` when `loan_balance_eur` exceeds `115%` of `loan_limit_eur`.
#[must_use]
pub const fn is_margin_call_active(loan_balance_eur: i64, loan_limit_eur: i64) -> bool {
    if loan_balance_eur <= 0 {
        return false;
    }
    let limit = if loan_limit_eur < 0 {
        0
    } else {
        loan_limit_eur
    };
    loan_balance_eur > limit.saturating_mul(115) / 100
}

/// Applies the `1.8x` margin-call penalty multiplier to `base_apr_pct` (rounded to nearest `%`).
#[must_use]
pub fn apply_margin_call_apr(base_apr_pct: u8) -> u8 {
    let scaled = u16::from(base_apr_pct).saturating_mul(18).saturating_add(5) / 10;
    u8::try_from(scaled).unwrap_or(u8::MAX)
}

/// Computes monthly bank loan principal amortization (`3%` of `loan_balance_eur`, capped at balance).
#[must_use]
pub const fn compute_monthly_amortization_eur(loan_balance_eur: i64) -> i64 {
    if loan_balance_eur <= 0 {
        return 0;
    }
    let raw = scale_bps(loan_balance_eur, LOAN_AMORTIZATION_BPS);
    let step = if raw < 1 { 1 } else { raw };
    if step > loan_balance_eur {
        loan_balance_eur
    } else {
        step
    }
}

/// Computes monthly bank credit line interest in EUR (`loan_balance * apr / 1200`).
#[must_use]
pub const fn compute_monthly_interest_eur(loan_balance_eur: i64, apr_pct: u8) -> i64 {
    if loan_balance_eur <= 0 || apr_pct == 0 {
        return 0;
    }
    loan_balance_eur.saturating_mul(apr_pct as i64) / 1_200
}

/// Applies the market-phase buy multiplier (Stage 4+ only) and scenario buyout bps, rounded to `€500`.
#[must_use]
pub const fn scale_neutral_buy_price(
    base_price_eur: i64,
    phase: MarketPhase,
    scenario_buy_bps: i64,
    unlock_stage: u8,
) -> i64 {
    if base_price_eur <= 0 {
        return 0;
    }
    let after_scenario = scale_bps(base_price_eur, scenario_buy_bps);
    let raw = if unlock_stage >= 4 {
        scale_bps(after_scenario, phase.buy_bps())
    } else {
        after_scenario
    };
    let rounded = (raw.saturating_add(250) / 500).saturating_mul(500);
    if rounded < 500 { 500 } else { rounded }
}

/// Applies the market-phase resale multiplier to a base player sell refund (Stage 4+ only).
#[must_use]
pub const fn scale_player_sell_refund(
    base_refund_eur: i64,
    phase: MarketPhase,
    unlock_stage: u8,
) -> i64 {
    if base_refund_eur <= 0 {
        return 0;
    }
    if unlock_stage >= 4 {
        scale_bps(base_refund_eur, phase.resale_bps())
    } else {
        base_refund_eur
    }
}

/// Advances the 4-phase market cycle by one month (active only when `unlock_stage >= 4`).
///
/// Returns `Some(new_phase)` when a phase transition occurs.
pub fn step_market_month(
    phase: &mut MarketPhase,
    months_left: &mut u8,
    unlock_stage: u8,
    rng: &mut Xoshiro256PlusPlus,
) -> Option<MarketPhase> {
    if unlock_stage < 4 {
        *phase = MarketPhase::Boom;
        if *months_left == 0 {
            *months_left = DEFAULT_MARKET_PHASE_MONTHS;
        }
        return None;
    }
    if *months_left == 0 {
        *months_left = roll_market_phase_months(rng);
        return None;
    }
    if *months_left <= 1 {
        let next = phase.next();
        *phase = next;
        *months_left = roll_market_phase_months(rng);
        Some(next)
    } else {
        *months_left = months_left.saturating_sub(1);
        None
    }
}

/// Returns the minimum squared Euclidean tile distance from `(tx, tz)` to any tile of `bldg`.
#[must_use]
pub(crate) fn min_dist_sq_to_building(tx: u8, tz: u8, bldg: &Building) -> i32 {
    let px = i32::from(tx);
    let pz = i32::from(tz);
    let min_x = i32::from(bldg.x);
    let max_x = i32::from(bldg.x.saturating_add(bldg.w).saturating_sub(1));
    let min_z = i32::from(bldg.z);
    let max_z = i32::from(bldg.z.saturating_add(bldg.h).saturating_sub(1));
    let dx = if px < min_x {
        min_x - px
    } else if px > max_x {
        px - max_x
    } else {
        0
    };
    let dz = if pz < min_z {
        min_z - pz
    } else if pz > max_z {
        pz - max_z
    } else {
        0
    };
    dx * dx + dz * dz
}

/// Computes up to 12 affected nearby `Player` residential buildings when hovering to place a
/// venue, park, U-Bahn station, or `Heizwerk` at `(x, z)` (`docs/CONTRACTS_V5.md` §4).
#[must_use]
pub fn compute_synergy_links(
    sim: &SimState,
    tool: ToolMode,
    x: u8,
    z: u8,
) -> Vec<SynergyPreviewItem> {
    if x >= GRID_SIZE_U8 || z >= GRID_SIZE_U8 {
        return Vec::new();
    }
    let mut ranked: Vec<(i16, i32, SynergyPreviewItem)> = Vec::with_capacity(16);
    let heiz_r = i32::from(HEIZWERK_RADIUS);
    for bldg in &sim.grid.buildings {
        if bldg.owner != BuildingOwner::Player || !bldg.kind.is_residential() {
            continue;
        }
        let dist_sq = min_dist_sq_to_building(x, z, bldg);
        if dist_sq == 0 {
            continue;
        }
        let effect = match tool {
            ToolMode::BuildSpaeti if dist_sq <= 9 => Some((16_i16, "hype")),
            ToolMode::BuildMatchaBistro if dist_sq <= 9 => Some((24_i16, "hype")),
            ToolMode::BuildKlangwerkClub if dist_sq <= 16 => {
                if dist_sq <= 2 && (bldg.tenant_group == TenantGroup::Expats || bldg.luxury) {
                    Some((-12_i16, "noise"))
                } else {
                    Some((34_i16, "hype"))
                }
            }
            ToolMode::BuildCityPark if dist_sq <= 9 => Some((18_i16, "value")),
            ToolMode::BuildUbahn if dist_sq <= 25 => Some((28_i16, "value")),
            ToolMode::BuildHeizwerk if dist_sq <= 4 => Some((-15_i16, "smog")),
            ToolMode::BuildHeizwerk if dist_sq <= heiz_r * heiz_r && !bldg.powered => {
                Some((40_i16, "power"))
            }
            _ => None,
        };
        if let Some((delta_pct, kind)) = effect {
            ranked.push((
                delta_pct.abs(),
                dist_sq,
                SynergyPreviewItem {
                    target_id: bldg.id.0,
                    target_x: bldg.x,
                    target_z: bldg.z,
                    target_w: bldg.w,
                    target_h: bldg.h,
                    delta_pct,
                    kind,
                },
            ));
        }
    }
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.target_id.cmp(&b.2.target_id))
    });
    ranked
        .into_iter()
        .take(MAX_SYNERGY_LINKS)
        .map(|entry| entry.2)
        .collect()
}
