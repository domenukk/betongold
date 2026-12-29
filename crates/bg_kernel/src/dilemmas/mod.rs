//! 30 branching satirical Berlin narrative dilemmas with 3 tagged choices and a delayed
//! boomerang-consequence queue (`DelayedEffect`).

mod catalog_a;
mod catalog_b;
mod catalog_c;

use crate::core::Xoshiro256PlusPlus;
use serde::{Deserialize, Serialize};

use crate::ids::AdvisorId;

/// Total number of authored satirical dilemmas.
pub const DILEMMA_COUNT: usize = 30;

/// Static delayed consequence scheduled `3..=5` months after picking a shady dilemma choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelayedSpec {
    /// Months until this consequence boomerangs.
    pub delay_months: u8,
    /// Cash delta in EUR (negative = fine/bill, positive = windfall).
    pub cash_delta: i64,
    /// `Volksentscheid` referendum delta.
    pub referendum_delta: f32,
    /// Political scandal delta.
    pub scandal_delta: f32,
    /// Tenants approval delta.
    pub tenants_delta: f32,
    /// Senate approval delta.
    pub senate_delta: f32,
    /// Creatives approval delta.
    pub creatives_delta: f32,
    /// Advisor delivering the follow-up quip.
    pub advisor: AdvisorId,
    /// Localization key for the follow-up banter & ticker headline.
    pub event_key: &'static str,
}

/// Static choice definition inside a [`DilemmaDef`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DilemmaChoiceDef {
    /// Canonical choice suffix key (e.g. `"a"`, `"b"`, `"c"` -> `dilemma.<id>.<suffix>`).
    pub id: &'static str,
    /// Upfront cost in EUR (negative = immediate payout/bribe received).
    pub cost_eur: i64,
    /// Delta applied to the Swiss Bank offshore account in EUR.
    pub offshore_delta: i64,
    /// Satirical tone tag (`"greedy" | "bribe" | "pr" | "absurd" | "fair"`).
    pub tag: &'static str,
    /// Immediate transient unrest delta.
    pub unrest_delta: f32,
    /// Immediate referendum delta.
    pub referendum_delta: f32,
    /// Immediate scandal delta.
    pub scandal_delta: f32,
    /// Immediate faction deltas (`[tenants, senate, investors, creatives]`).
    pub faction_deltas: [f32; 4],
    /// Optional delayed boomerang effect.
    pub delayed: Option<DelayedSpec>,
    /// Special side-effect hook identifier (`""` if none).
    pub special: &'static str,
}

/// Static definition of a branching satirical dilemma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DilemmaDef {
    /// Canonical `snake_case` dilemma ID synced with `web/` i18n.
    pub id: &'static str,
    /// Presenting advisor.
    pub advisor: AdvisorId,
    /// Earliest 1-based month this dilemma may appear.
    pub min_month: u32,
    /// Three distinct selectable choices.
    pub choices: [DilemmaChoiceDef; 3],
}

/// Live active dilemma waiting on player resolution (or expiry).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDilemma {
    /// Index into [`DILEMMAS`].
    pub def_index: u8,
    /// Remaining months before auto-dismissing with a mild default penalty.
    pub expires_months: u8,
}

/// Queued delayed effect waiting to fire in a future month.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingDelayedEffect {
    /// Remaining months before execution.
    pub months_left: u8,
    /// Cash delta in EUR.
    pub cash_delta: i64,
    /// Referendum delta.
    pub referendum_delta: f32,
    /// Scandal delta.
    pub scandal_delta: f32,
    /// Tenants approval delta.
    pub tenants_delta: f32,
    /// Senate approval delta.
    pub senate_delta: f32,
    /// Creatives approval delta.
    pub creatives_delta: f32,
    /// Speaking advisor.
    pub advisor: AdvisorId,
    /// Banter & ticker localization key.
    pub event_key: String,
}

impl PendingDelayedEffect {
    /// Converts a static [`DelayedSpec`] into a serializable queue entry.
    #[must_use]
    pub fn from_spec(spec: DelayedSpec) -> Self {
        Self {
            months_left: spec.delay_months,
            cash_delta: spec.cash_delta,
            referendum_delta: spec.referendum_delta,
            scandal_delta: spec.scandal_delta,
            tenants_delta: spec.tenants_delta,
            senate_delta: spec.senate_delta,
            creatives_delta: spec.creatives_delta,
            advisor: spec.advisor,
            event_key: String::from(spec.event_key),
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Const table builder keeping the 24-dilemma catalog compact and readable"
)]
pub(super) const fn ch(
    id: &'static str,
    cost_eur: i64,
    offshore_delta: i64,
    tag: &'static str,
    unrest_delta: f32,
    referendum_delta: f32,
    scandal_delta: f32,
    faction_deltas: [f32; 4],
    delayed: Option<DelayedSpec>,
    special: &'static str,
) -> DilemmaChoiceDef {
    DilemmaChoiceDef {
        id,
        cost_eur,
        offshore_delta,
        tag,
        unrest_delta,
        referendum_delta,
        scandal_delta,
        faction_deltas,
        delayed,
        special,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Const table builder keeping delayed consequence entries compact and readable"
)]
pub(super) const fn dl(
    delay_months: u8,
    cash_delta: i64,
    referendum_delta: f32,
    scandal_delta: f32,
    tenants_delta: f32,
    senate_delta: f32,
    creatives_delta: f32,
    advisor: AdvisorId,
    event_key: &'static str,
) -> DelayedSpec {
    DelayedSpec {
        delay_months,
        cash_delta,
        referendum_delta,
        scandal_delta,
        tenants_delta,
        senate_delta,
        creatives_delta,
        advisor,
        event_key,
    }
}

const fn build_dilemmas() -> [DilemmaDef; DILEMMA_COUNT] {
    let a = catalog_a::ENTRIES;
    let b = catalog_b::ENTRIES;
    let c = catalog_c::ENTRIES;
    [
        a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], b[0], b[1], b[2],
        b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], c[0], c[1], c[2], c[3], c[4], c[5],
    ]
}

/// Canonical catalog of all 30 branching satirical Berlin dilemmas.
pub const DILEMMAS: [DilemmaDef; DILEMMA_COUNT] = build_dilemmas();

/// Picks an eligible, unseen dilemma index deterministically (recycles after all 24 are seen).
#[must_use]
pub fn pick_next_dilemma(
    rng: &mut Xoshiro256PlusPlus,
    month_number: u32,
    seen_mask: u32,
    has_oma_erna: bool,
    offshore_eur: i64,
    has_rival: bool,
) -> Option<u8> {
    let mut fresh = Vec::with_capacity(DILEMMA_COUNT);
    let mut fallback = Vec::with_capacity(DILEMMA_COUNT);
    for (idx, def) in DILEMMAS.iter().enumerate() {
        if month_number < def.min_month {
            continue;
        }
        if def.id == "oma_erna_lease" && !has_oma_erna {
            continue;
        }
        if def.id == "offshore_audit" && offshore_eur < 10_000 {
            continue;
        }
        if def.id == "rival_merger" && !has_rival {
            continue;
        }
        let bit = 1_u32
            .checked_shl(u32::try_from(idx).unwrap_or(0))
            .unwrap_or(0);
        let idx_u8 = u8::try_from(idx).unwrap_or(0);
        if (seen_mask & bit) == 0 {
            fresh.push(idx_u8);
        } else {
            fallback.push(idx_u8);
        }
    }
    let pool = if fresh.is_empty() { &fallback } else { &fresh };
    if pool.is_empty() {
        return None;
    }
    let pick = rng.range_usize(0, pool.len() - 1);
    pool.get(pick).copied()
}

/// Looks up a dilemma definition by index.
#[must_use]
pub fn dilemma_def(index: u8) -> Option<&'static DilemmaDef> {
    DILEMMAS.get(usize::from(index))
}
