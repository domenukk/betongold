//! Berlin disasters/events, fair monthly pacing, the interactive *Amtsgericht*
//! (`Raeumungsklage`) courtroom case generator, and protest dispersal methods.

pub mod auction;

use crate::core::Xoshiro256PlusPlus;
use serde::{Deserialize, Serialize};

pub use self::auction::{
    AUCTION_MIN_INCREMENT_EUR, ActiveAuction, roll_auction_cooldown, try_spawn_auction,
};

use crate::{
    ids::{
        Archetype, BuildingId, CourtAppealAction, DisasterKind, FactionId, ProtestMethod,
        ToastSeverity,
    },
    numeric::{f32_to_u8_clamp, scale_bps},
};

/// Active Berlin disaster or event awaiting resolution or expiration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveDisaster {
    /// Event category.
    pub kind: DisasterKind,
    /// Remaining months before the event expires naturally.
    pub months_left: u8,
    /// Epicenter tile column (`0..16`).
    pub target_x: u8,
    /// Epicenter tile row (`0..16`).
    pub target_z: u8,
    /// Normalized intensity (`0.0..=1.0`).
    pub severity: f32,
    /// EUR costs for choice `0` (decisive fix) and choice `1` (cheap mitigation / ride out).
    pub choice_costs: Vec<i64>,
}

/// Single selectable legal claim inside an *Amtsgericht* eviction lawsuit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CourtClaim {
    /// Canonical localization key (`eigenbedarf_cousin`, `brandschutz_gutachten`, `gutachter_honorar`).
    pub id: String,
    /// Legal/bribe fee in EUR.
    pub cost_eur: i64,
    /// Transparent probability of winning (`15..=96`).
    pub win_pct: u8,
    /// Immediate scandal increase applied when filing this claim.
    pub scandal_delta: f32,
}

/// Judge personality quirk assigned deterministically per *Amtsgericht* hearing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JudgeQuirk {
    /// Sympathetic to family-use (*Eigenbedarf*) claims (`+10%` cousin win rate).
    #[default]
    CharlottenburgLandlord,
    /// Obsessed with fire-code binders (`+10%` inspect win rate, `-1.0` scandal).
    FireCodeStickler,
    /// Fond of paid legal symposiums (`+6%` bribe win rate, `-4.0` scandal).
    SymposiumFan,
    /// Skeptical activist judge penalizing landlord eviction claims (`-8% / -5% / -2%`).
    CargoBikeActivist,
}

/// Inputs passed to [`build_court_case`] for odds, judge personality, and neglect modifiers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CourtCaseInput {
    /// Squatted building ID under litigation.
    pub building_id: BuildingId,
    /// Current Senate faction approval (`0.0..=100.0`).
    pub senate_approval: f32,
    /// Whether the `eigenbedarf_express` decree is active.
    pub eigenbedarf_express: bool,
    /// Active landlord archetype.
    pub archetype: Archetype,
    /// Deterministic judge personality quirk for this hearing.
    pub judge_quirk: JudgeQuirk,
    /// Number of prior `eigenbedarf_cousin` claims already filed this run.
    pub cousin_claims_used: u8,
    /// Physical building condition percentage (`15..=100`).
    pub building_condition_pct: u8,
}

/// Open *Amtsgericht* courtroom case targeting a squatted building (1 or 2 rounds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveCourtCase {
    /// Squatted building ID under litigation.
    pub building_id: BuildingId,
    /// Display label of the target building.
    pub building_label: String,
    /// Three selectable Round-1 legal claims.
    pub claims: Vec<CourtClaim>,
    /// Current hearing round (`1` = opening claim, `2` = rebuttal/appeal duel).
    #[serde(default = "default_round_one")]
    pub round: u8,
    /// Witty Round-2 rebuttal localization key (`rebuttal_cousin_dog`, etc.).
    #[serde(default)]
    pub rebuttal_key: Option<String>,
    /// Claim ID played in Round 1.
    #[serde(default)]
    pub last_claim_id: Option<String>,
    /// EUR cost of `appeal_bribe` in Round 2.
    #[serde(default)]
    pub appeal_bribe_cost: i64,
    /// Transparent win % of `appeal_bribe` in Round 2 (`appeal_loophole` uses `-18%`).
    #[serde(default)]
    pub appeal_win_pct: u8,
    /// Guaranteed relocation settlement cost in EUR.
    #[serde(default)]
    pub settle_cost: i64,
    /// Presiding judge personality quirk.
    #[serde(default)]
    pub judge_quirk: JudgeQuirk,
    /// Prior `eigenbedarf_cousin` claims filed before this hearing.
    #[serde(default)]
    pub cousin_claims_used: u8,
    /// `true` when building condition `< 70%` boosts `brandschutz_gutachten` by `+10%`.
    #[serde(default)]
    pub hazard_bonus_active: bool,
}

const fn default_round_one() -> u8 {
    1
}

/// Active faction mission/demand with countdown and EUR/approval reward.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveFactionDemand {
    /// Canonical localization key.
    pub id: String,
    /// Sponsoring faction.
    pub faction: FactionId,
    /// Short target label/key.
    pub target_label: String,
    /// Remaining months before expiry.
    pub months_left: u8,
    /// Cash reward in EUR upon completion.
    pub reward_eur: i64,
    /// Target numeric threshold interpreted by `id`.
    pub target_value: i64,
    /// Computed completion progress (`0.0..=100.0`).
    pub progress_pct: f32,
}

/// Transient ticker toast surfaced in `HudSnapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastItem {
    /// Monotonic toast ID.
    pub id: u32,
    /// Localization key.
    pub key: String,
    /// Optional numeric payload (EUR, month, building count).
    pub param_i64: i64,
    /// Visual tone.
    pub severity: ToastSeverity,
    /// Remaining ticks before automatic expiry.
    pub ttl_ticks: u32,
}

/// Weighted entry for deterministic disaster rolling.
#[derive(Debug, Clone, Copy)]
struct WeightedDisaster {
    kind: DisasterKind,
    weight: u32,
}

/// Inputs used to decide whether a new disaster fires at the end of a month.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisasterRollInput {
    /// 1-based current elapsed month.
    pub month_number: u32,
    /// Infrastructure maintenance slider (`40..=120`).
    pub maintenance_pct: u8,
    /// Average effective unrest (`0..=100`).
    pub unrest_pct: f32,
    /// Average effective hype (`0..=100`).
    pub hype_pct: f32,
    /// Average rent (`EUR/m^2`).
    pub avg_rent_eur_sqm: f32,
    /// Whether at least one building is eligible to be squatted/frozen/burst.
    pub has_target_residential: bool,
    /// Whether at least one building is currently upgrading.
    pub has_upgrading: bool,
}

/// Effects of dispersing a protest rally with a [`ProtestMethod`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProtestDispersalSpec {
    /// EUR cost.
    pub cost_eur: i64,
    /// Number of active protest rallies cleared.
    pub removed_protests: u32,
    /// Unrest reduction applied to transient unrest.
    pub unrest_delta: f32,
    /// `Volksentscheid` referendum delta.
    pub referendum_delta: f32,
    /// Scandal delta.
    pub scandal_delta: f32,
    /// Tenants approval delta.
    pub tenants_delta: f32,
    /// Creatives approval delta.
    pub creatives_delta: f32,
    /// Whether to trigger the police siren audio cue instead of a stamp.
    pub uses_police: bool,
}

/// Effects of picking choice `0` or `1` on an active disaster.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisasterResolutionSpec {
    /// EUR charged.
    pub cost_eur: i64,
    /// Whether the disaster ends immediately.
    pub clears_immediately: bool,
    /// New `months_left` when not cleared immediately.
    pub remaining_months: u8,
    /// Whether affected `PipeBurst` / `LizardFrozen` conditions are cleared.
    pub clears_target_condition: bool,
    /// Whether a squatted building gets converted into a cultural grant instead of staying squatted.
    pub cultural_squat_grant_eur: i64,
    /// Transient unrest delta.
    pub unrest_delta: f32,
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
}

/// Computes the weighted probability and picks a disaster kind, or `None` when the month stays calm.
#[must_use]
pub fn roll_monthly_disaster(
    rng: &mut Xoshiro256PlusPlus,
    input: DisasterRollInput,
) -> Option<DisasterKind> {
    if input.month_number <= 2 {
        return None;
    }

    let mut trigger_prob = 0.24_f32;
    if input.unrest_pct > 55.0 {
        trigger_prob += 0.14;
    }
    if input.maintenance_pct < 68 {
        trigger_prob += 0.14;
    }
    if input.month_number >= 10 {
        trigger_prob += 0.06;
    }
    if !rng.chance(trigger_prob.min(0.62)) {
        return None;
    }

    let pipe_weight = if input.maintenance_pct < 60 {
        42
    } else if input.maintenance_pct < 75 {
        24
    } else {
        8
    };
    let squat_weight = if input.has_target_residential && input.unrest_pct > 44.0 {
        16 + u32::from(f32_to_u8_clamp((input.unrest_pct - 44.0) * 0.7))
    } else {
        4
    };
    let rally_weight = if input.unrest_pct > 42.0 {
        14 + u32::from(f32_to_u8_clamp((input.unrest_pct - 42.0) * 0.6))
    } else {
        5
    };
    let freeze_weight = if input.avg_rent_eur_sqm > 20.0 { 22 } else { 8 };
    let lizard_weight = if input.has_upgrading { 26 } else { 9 };
    let fest_weight = if input.hype_pct > 46.0 { 22 } else { 12 };
    let strike_weight = 14_u32;

    let table = [
        WeightedDisaster {
            kind: DisasterKind::PipeBurstRain,
            weight: pipe_weight,
        },
        WeightedDisaster {
            kind: DisasterKind::SquatterWave,
            weight: if input.has_target_residential {
                squat_weight
            } else {
                0
            },
        },
        WeightedDisaster {
            kind: DisasterKind::ExpropriationRally,
            weight: rally_weight,
        },
        WeightedDisaster {
            kind: DisasterKind::RentFreeze,
            weight: freeze_weight,
        },
        WeightedDisaster {
            kind: DisasterKind::SandLizard,
            weight: if input.has_target_residential {
                lizard_weight
            } else {
                0
            },
        },
        WeightedDisaster {
            kind: DisasterKind::StreetFestival,
            weight: fest_weight,
        },
        WeightedDisaster {
            kind: DisasterKind::BvxStrike,
            weight: strike_weight,
        },
    ];

    let mut total = 0_u32;
    for entry in table {
        total = total.saturating_add(entry.weight);
    }
    if total == 0 {
        return None;
    }
    let roll = rng.next_u32() % total;
    let mut accum = 0_u32;
    for entry in table {
        accum = accum.saturating_add(entry.weight);
        if roll < accum {
            return Some(entry.kind);
        }
    }
    Some(DisasterKind::BvxStrike)
}

/// Builds an [`ActiveDisaster`] payload for `kind` at `(target_x, target_z)`.
#[must_use]
pub fn make_disaster(
    kind: DisasterKind,
    target_x: u8,
    target_z: u8,
    archetype: Archetype,
) -> ActiveDisaster {
    let base_costs: [i64; 2] = match kind {
        DisasterKind::BvxStrike => [4_200, 900],
        DisasterKind::SquatterWave => [0, 0],
        DisasterKind::ExpropriationRally => [3_600, 800],
        DisasterKind::RentFreeze => [4_500, 1_200],
        DisasterKind::SandLizard => [2_900, 1_000],
        DisasterKind::PipeBurstRain => [3_400, 1_100],
        DisasterKind::StreetFestival => [1_500, 0],
    };
    let cost_scale = match archetype {
        Archetype::SubsidyBaron => 7_800,
        Archetype::HipsterFlipper if kind == DisasterKind::PipeBurstRain => 6_500,
        _ => 10_000,
    };
    let months_left = match kind {
        DisasterKind::BvxStrike | DisasterKind::RentFreeze => 3,
        DisasterKind::StreetFestival
        | DisasterKind::PipeBurstRain
        | DisasterKind::SquatterWave
        | DisasterKind::ExpropriationRally
        | DisasterKind::SandLizard => 2,
    };
    let severity = match kind {
        DisasterKind::StreetFestival => 0.45,
        DisasterKind::SandLizard | DisasterKind::BvxStrike => 0.65,
        DisasterKind::RentFreeze | DisasterKind::PipeBurstRain => 0.78,
        DisasterKind::SquatterWave | DisasterKind::ExpropriationRally => 0.88,
    };
    ActiveDisaster {
        kind,
        months_left,
        target_x,
        target_z,
        severity,
        choice_costs: vec![
            scale_bps(base_costs[0], cost_scale),
            scale_bps(base_costs[1], cost_scale),
        ],
    }
}

/// Returns the resolution effects for `choice_index` (`0` or `1`) on `disaster`.
#[must_use]
pub fn disaster_resolution_spec(
    disaster: &ActiveDisaster,
    choice_index: usize,
) -> Option<DisasterResolutionSpec> {
    let cost_eur = disaster.choice_costs.get(choice_index).copied()?;
    let fast = choice_index == 0;
    let spec = match disaster.kind {
        DisasterKind::BvxStrike => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: fast,
            remaining_months: 1,
            clears_target_condition: false,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { -4.0 } else { 3.0 },
            referendum_delta: if fast { -2.0 } else { 1.5 },
            scandal_delta: if fast { 2.0 } else { 0.0 },
            tenants_delta: if fast { 3.0 } else { -2.0 },
            senate_delta: if fast { 2.0 } else { -1.0 },
            creatives_delta: 0.0,
        },
        DisasterKind::SquatterWave => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: true,
            remaining_months: 0,
            clears_target_condition: false,
            cultural_squat_grant_eur: if fast { 4_500 } else { 0 },
            unrest_delta: if fast { -8.0 } else { -2.0 },
            referendum_delta: if fast { -4.0 } else { 1.0 },
            scandal_delta: if fast { -2.0 } else { 2.0 },
            tenants_delta: if fast { 5.0 } else { -3.0 },
            senate_delta: if fast { 4.0 } else { 0.0 },
            creatives_delta: if fast { 8.0 } else { -2.0 },
        },
        DisasterKind::ExpropriationRally => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: fast,
            remaining_months: 1,
            clears_target_condition: false,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { -10.0 } else { -3.0 },
            referendum_delta: if fast { -6.0 } else { -1.0 },
            scandal_delta: if fast { 1.0 } else { 3.0 },
            tenants_delta: if fast { 6.0 } else { -4.0 },
            senate_delta: if fast { 2.0 } else { -1.0 },
            creatives_delta: if fast { 3.0 } else { -2.0 },
        },
        DisasterKind::RentFreeze => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: fast,
            remaining_months: 1,
            clears_target_condition: false,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { 4.0 } else { -3.0 },
            referendum_delta: if fast { 2.5 } else { -2.0 },
            scandal_delta: if fast { 6.0 } else { 0.0 },
            tenants_delta: if fast { -5.0 } else { 4.0 },
            senate_delta: if fast { -3.0 } else { 2.0 },
            creatives_delta: 0.0,
        },
        DisasterKind::SandLizard => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: true,
            remaining_months: 0,
            clears_target_condition: fast,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { -2.0 } else { 1.0 },
            referendum_delta: if fast { -1.0 } else { 0.0 },
            scandal_delta: if fast { 0.0 } else { 5.0 },
            tenants_delta: if fast { 1.0 } else { -1.0 },
            senate_delta: if fast { 3.0 } else { -2.0 },
            creatives_delta: if fast { 2.0 } else { -2.0 },
        },
        DisasterKind::PipeBurstRain => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: fast,
            remaining_months: 1,
            clears_target_condition: fast,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { -8.0 } else { 3.0 },
            referendum_delta: if fast { -3.0 } else { 1.5 },
            scandal_delta: if fast { -1.0 } else { 2.0 },
            tenants_delta: if fast { 5.0 } else { -4.0 },
            senate_delta: 1.0,
            creatives_delta: 0.0,
        },
        DisasterKind::StreetFestival => DisasterResolutionSpec {
            cost_eur,
            clears_immediately: !fast,
            remaining_months: 2,
            clears_target_condition: false,
            cultural_squat_grant_eur: 0,
            unrest_delta: if fast { -4.0 } else { 3.0 },
            referendum_delta: if fast { -3.0 } else { 1.0 },
            scandal_delta: if fast { -1.0 } else { 0.0 },
            tenants_delta: if fast { 4.0 } else { -1.0 },
            senate_delta: if fast { 2.0 } else { 0.0 },
            creatives_delta: if fast { 8.0 } else { 2.0 },
        },
    };
    Some(spec)
}

/// Deterministically selects a [`JudgeQuirk`] from run seed, building ID, and elapsed months.
#[must_use]
pub fn judge_quirk_for_case(seed: u64, building_id: BuildingId, elapsed_months: u32) -> JudgeQuirk {
    let mut h = seed
        ^ u64::from(building_id.0).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(elapsed_months).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    match h % 4 {
        0 => JudgeQuirk::CharlottenburgLandlord,
        1 => JudgeQuirk::FireCodeStickler,
        2 => JudgeQuirk::SymposiumFan,
        _ => JudgeQuirk::CargoBikeActivist,
    }
}

/// Generates the 3 transparent *Amtsgericht* courtroom eviction claims for a squatted building.
#[must_use]
pub fn build_court_case(building_label: &str, input: CourtCaseInput) -> ActiveCourtCase {
    let mut cost_bps = 10_000_i64;
    if input.eigenbedarf_express {
        cost_bps = scale_bps(cost_bps, 7_500);
    }
    if input.archetype == Archetype::SubsidyBaron {
        cost_bps = scale_bps(cost_bps, 7_500);
    }
    let senate_bonus = (input.senate_approval - 50.0) * 0.25;
    let decree_bonus = if input.eigenbedarf_express { 18.0 } else { 0.0 };

    let mut raw_a = 58.0 + senate_bonus + decree_bonus;
    let mut raw_b = 76.0 + senate_bonus + decree_bonus;
    let mut raw_c = senate_bonus.mul_add(0.5, 90.0) + decree_bonus;
    let scandal_a = 2.0_f32;
    let mut scandal_b = 4.0_f32;
    let mut scandal_c = 11.0_f32;

    match input.judge_quirk {
        JudgeQuirk::CharlottenburgLandlord => raw_a += 10.0,
        JudgeQuirk::FireCodeStickler => {
            raw_b += 10.0;
            scandal_b -= 1.0;
        }
        JudgeQuirk::SymposiumFan => {
            raw_c += 6.0;
            scandal_c -= 4.0;
        }
        JudgeQuirk::CargoBikeActivist => {
            raw_a -= 8.0;
            raw_b -= 5.0;
            raw_c -= 2.0;
        }
    }

    raw_a -= f32::from(input.cousin_claims_used) * 12.0;
    let hazard_bonus_active = input.building_condition_pct < 70;
    if hazard_bonus_active {
        raw_b += 10.0;
    }

    let win_a = f32_to_u8_clamp(raw_a.clamp(15.0, 96.0));
    let win_b = f32_to_u8_clamp(raw_b.clamp(20.0, 96.0));
    let win_c = f32_to_u8_clamp(raw_c.clamp(30.0, 97.0));

    let bribe_cost = scale_bps(4_800, cost_bps);
    let settle_cost = scale_bps(7_200, cost_bps);
    let appeal_win =
        f32_to_u8_clamp((78.0 + senate_bonus * 0.6 + decree_bonus * 0.5).clamp(35.0, 95.0));

    ActiveCourtCase {
        building_id: input.building_id,
        building_label: String::from(building_label),
        claims: vec![
            CourtClaim {
                id: String::from("eigenbedarf_cousin"),
                cost_eur: scale_bps(2_200, cost_bps),
                win_pct: win_a,
                scandal_delta: scandal_a,
            },
            CourtClaim {
                id: String::from("brandschutz_gutachten"),
                cost_eur: scale_bps(4_200, cost_bps),
                win_pct: win_b,
                scandal_delta: scandal_b,
            },
            CourtClaim {
                id: String::from("gutachter_honorar"),
                cost_eur: scale_bps(6_400, cost_bps),
                win_pct: win_c,
                scandal_delta: scandal_c,
            },
        ],
        round: 1,
        rebuttal_key: None,
        last_claim_id: None,
        appeal_bribe_cost: bribe_cost,
        appeal_win_pct: appeal_win,
        settle_cost,
        judge_quirk: input.judge_quirk,
        cousin_claims_used: input.cousin_claims_used,
        hazard_bonus_active,
    }
}

/// Returns the witty Round-2 rebuttal key matching a Round-1 claim ID.
#[must_use]
pub fn rebuttal_key_for_claim(claim_id: &str) -> &'static str {
    match claim_id {
        "eigenbedarf_cousin" => "rebuttal_cousin_dog",
        "brandschutz_gutachten" => "rebuttal_fax_expired",
        _ => "rebuttal_receipt_found",
    }
}

/// Round-2 appeal resolution parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppealSpec {
    /// EUR fee charged.
    pub cost_eur: i64,
    /// Win percentage (`100` for `Settle`).
    pub win_pct: u8,
    /// Scandal delta on attempt.
    pub scandal_delta: f32,
}

/// Returns cost, win odds, and scandal delta for a Round-2 courtroom [`CourtAppealAction`].
#[must_use]
pub const fn appeal_spec(case: &ActiveCourtCase, action: CourtAppealAction) -> AppealSpec {
    match action {
        CourtAppealAction::AppealBribe => AppealSpec {
            cost_eur: case.appeal_bribe_cost,
            win_pct: case.appeal_win_pct,
            scandal_delta: 9.0,
        },
        CourtAppealAction::AppealLoophole => AppealSpec {
            cost_eur: scale_bps(case.appeal_bribe_cost, 4_500),
            win_pct: if case.appeal_win_pct > 25 {
                case.appeal_win_pct - 18
            } else {
                20
            },
            scandal_delta: 2.0,
        },
        CourtAppealAction::Settle => AppealSpec {
            cost_eur: case.settle_cost,
            win_pct: 100,
            scandal_delta: -2.0,
        },
    }
}

/// Picks a new deterministic [`ActiveFactionDemand`].
#[must_use]
pub fn roll_faction_demand(
    rng: &mut Xoshiro256PlusPlus,
    month_number: u32,
    current_creative: u32,
    current_superblocks: u32,
) -> ActiveFactionDemand {
    let pick = rng.next_u32() % 4;
    match pick {
        0 => ActiveFactionDemand {
            id: String::from("demand_tenants_heating"),
            faction: FactionId::Tenants,
            target_label: String::from("heating_90"),
            months_left: 4,
            reward_eur: 5_500,
            target_value: 90,
            progress_pct: 0.0,
        },
        1 => ActiveFactionDemand {
            id: String::from("demand_creatives_venue"),
            faction: FactionId::Creatives,
            target_label: String::from("add_creative"),
            months_left: 5,
            reward_eur: 7_500,
            target_value: i64::from(current_creative.saturating_add(1)),
            progress_pct: 0.0,
        },
        2 if month_number >= 4 => ActiveFactionDemand {
            id: String::from("demand_investors_superblock"),
            faction: FactionId::Investors,
            target_label: String::from("add_superblock"),
            months_left: 6,
            reward_eur: 11_000,
            target_value: i64::from(current_superblocks.saturating_add(1)),
            progress_pct: 0.0,
        },
        _ => ActiveFactionDemand {
            id: String::from("demand_senate_low_scandal"),
            faction: FactionId::Senate,
            target_label: String::from("scandal_under_30"),
            months_left: 4,
            reward_eur: 6_500,
            target_value: 30,
            progress_pct: 0.0,
        },
    }
}

/// Computes the cost and impact of dispersing a protest rally using `method`.
#[must_use]
pub const fn protest_dispersal_spec(
    method: ProtestMethod,
    has_polizeiwache: bool,
    archetype: Archetype,
) -> ProtestDispersalSpec {
    let base_cost = match method {
        ProtestMethod::PrMatcha => 1_800,
        ProtestMethod::PermitMaze => 1_200,
        ProtestMethod::PoliceGala => {
            if has_polizeiwache {
                2_000
            } else {
                3_200
            }
        }
    };
    let cost_eur = match archetype {
        Archetype::SubsidyBaron => scale_bps(base_cost, 7_500),
        _ => base_cost,
    };
    match method {
        ProtestMethod::PrMatcha => ProtestDispersalSpec {
            cost_eur,
            removed_protests: 1,
            unrest_delta: -6.0,
            referendum_delta: -3.5,
            scandal_delta: 0.0,
            tenants_delta: 3.0,
            creatives_delta: 3.0,
            uses_police: false,
        },
        ProtestMethod::PermitMaze => ProtestDispersalSpec {
            cost_eur,
            removed_protests: 1,
            unrest_delta: -3.0,
            referendum_delta: -2.5,
            scandal_delta: 3.0,
            tenants_delta: -2.0,
            creatives_delta: -1.0,
            uses_police: false,
        },
        ProtestMethod::PoliceGala => ProtestDispersalSpec {
            cost_eur,
            removed_protests: if has_polizeiwache { 3 } else { 2 },
            unrest_delta: if has_polizeiwache { -12.0 } else { -9.0 },
            referendum_delta: if has_polizeiwache { -8.0 } else { -5.5 },
            scandal_delta: if has_polizeiwache { 7.0 } else { 9.5 },
            tenants_delta: -7.0,
            creatives_delta: -4.0,
            uses_police: true,
        },
    }
}
