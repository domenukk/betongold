//! Run-scoped prestige achievements and milestone counters for `BETONGOLD`.
//!
//! Unlocks grant **zero** cash bonus and queue **zero** audio cues so economy,
//! onboarding, and balance-tournament behavior remain strictly unchanged.

use serde::{Deserialize, Serialize};

use crate::{
    ids::{
        Archetype, BuildingKind, BuildingOwner, CourtyardSpec, GamePhase, RentTier, TenantGroup,
    },
    numeric::f32_to_i32_round,
    state::SimState,
};

/// Canonical achievement identifier (bit indices `0..=15` in `achievements_mask`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AchievementId {
    /// Any player residential building has `rent_tier > RentTier::Fair`.
    FirstRentHike = 0,
    /// Player owns at least one `BuildingKind::CityPark`.
    Greenwashing = 1,
    /// Player owns at least five non-road buildings.
    KiezCollector = 2,
    /// Player owns at least one `BuildingKind::Neubau`.
    LoopholeBuilder = 3,
    /// Player owns a super-block or has completed at least one merge.
    FirstMerge = 4,
    /// Any player building uses a non-standard `CourtyardSpec` or `Creatives`/`Expats` tenants.
    OatMilkWave = 5,
    /// Player has claimed at least one Berlin Senate subsidy.
    GrantHunter = 6,
    /// Player has enacted at least one decree or has any decree currently active.
    Lawmaker = 7,
    /// Player has taken a bank loan or currently holds a positive loan balance.
    Leveraged = 8,
    /// Player has taken a bank loan, held it across at least one month, and repaid it to zero.
    DebtFree = 9,
    /// Player has won at least one *Amtsgericht* courtroom case.
    CourtroomStar = 10,
    /// Player owns a `2x2` `BuildingKind::Superblock2x2`.
    MegaBlock = 11,
    /// District average rent reached at least `25.0 EUR/m^2`.
    #[serde(rename = "rent_shark_25")]
    RentShark25 = 12,
    /// Swiss Bank offshore balance reached at least `100,000 EUR`.
    SwissBunker = 13,
    /// Player reached any victory phase (`Victory`, `VictoryOffshore`, or `VictorySaint`).
    BerlinMogul = 14,
    /// Player suffered bankruptcy (`DefeatBankrupt`) as `Archetype::HonestCoop`.
    BankruptSaint = 15,
}

impl AchievementId {
    /// All 16 achievements in canonical bit order (`0..=15`).
    pub const ALL: [Self; 16] = [
        Self::FirstRentHike,
        Self::Greenwashing,
        Self::KiezCollector,
        Self::LoopholeBuilder,
        Self::FirstMerge,
        Self::OatMilkWave,
        Self::GrantHunter,
        Self::Lawmaker,
        Self::Leveraged,
        Self::DebtFree,
        Self::CourtroomStar,
        Self::MegaBlock,
        Self::RentShark25,
        Self::SwissBunker,
        Self::BerlinMogul,
        Self::BankruptSaint,
    ];

    /// Returns the single-bit mask (`1_u32 << index`) for this achievement.
    #[inline]
    #[must_use]
    pub const fn bit(self) -> u32 {
        1_u32 << (self as u32)
    }

    /// Returns the canonical `snake_case` slug matching `serde` serialization.
    #[inline]
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::FirstRentHike => "first_rent_hike",
            Self::Greenwashing => "greenwashing",
            Self::KiezCollector => "kiez_collector",
            Self::LoopholeBuilder => "loophole_builder",
            Self::FirstMerge => "first_merge",
            Self::OatMilkWave => "oat_milk_wave",
            Self::GrantHunter => "grant_hunter",
            Self::Lawmaker => "lawmaker",
            Self::Leveraged => "leveraged",
            Self::DebtFree => "debt_free",
            Self::CourtroomStar => "courtroom_star",
            Self::MegaBlock => "mega_block",
            Self::RentShark25 => "rent_shark_25",
            Self::SwissBunker => "swiss_bunker",
            Self::BerlinMogul => "berlin_mogul",
            Self::BankruptSaint => "bankrupt_saint",
        }
    }
}

/// Persisted run-scoped achievement bitmask and lifetime milestone counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AchievementProgress {
    /// Bitmask of unlocked [`AchievementId`] variants (bits `0..=15`).
    pub unlocked_mask: u32,
    /// Total bank credit line draws completed during this run.
    pub loans_taken: u32,
    /// Number of completed months during which the player carried a positive loan balance.
    #[serde(default)]
    pub loan_months_held: u32,
    /// Total satirical decrees enacted (toggled on) during this run.
    pub decrees_enacted: u32,
    /// Total super-block merges completed during this run.
    pub merges_completed: u32,
    /// Peak district average rent observed during this run, in EUR cents per square meter.
    pub max_rent_cents: u32,
    /// Cumulative gross monthly rent collected during active play in EUR.
    pub total_rent_collected_eur: i64,
}

/// Records monthly rent collected and loan holding duration during active play.
pub(crate) const fn record_monthly_progress(state: &mut SimState) {
    if !matches!(state.phase, GamePhase::Playing | GamePhase::Endless) {
        return;
    }
    if state.economy.monthly_income_eur > 0 {
        state.achievements.total_rent_collected_eur = state
            .achievements
            .total_rent_collected_eur
            .saturating_add(state.economy.monthly_income_eur);
    }
    if state.loan_balance_eur > 0 {
        state.achievements.loan_months_held = state.achievements.loan_months_held.saturating_add(1);
    }
}

/// Updates `max_rent_cents`, evaluates all 16 achievement predicates when eligible,
/// ORs newly unlocked bits into `state.achievements.unlocked_mask`, and returns the newly
/// unlocked bitmask.
pub(crate) fn evaluate_achievements(state: &mut SimState) -> u32 {
    let avg_rent = state.economy.avg_rent_eur_sqm;
    if avg_rent.is_finite() && avg_rent > 0.0 {
        let cents = u32::try_from(f32_to_i32_round(avg_rent * 100.0)).unwrap_or(0);
        state.achievements.max_rent_cents = state.achievements.max_rent_cents.max(cents);
    }

    if state.sandbox || state.phase == GamePhase::Title {
        return 0;
    }

    let any_decree_active = state.politics.decree_active.iter().any(|&active| active);
    let mut earned = scan_player_building_bits(state);
    set_if(
        &mut earned,
        AchievementId::Greenwashing,
        state.grid.count_player_kind(BuildingKind::CityPark) >= 1,
    );
    set_if(
        &mut earned,
        AchievementId::KiezCollector,
        state.grid.count_player_non_road() >= 5,
    );
    set_if(
        &mut earned,
        AchievementId::LoopholeBuilder,
        state.grid.count_player_kind(BuildingKind::Neubau) >= 1,
    );
    set_if(
        &mut earned,
        AchievementId::FirstMerge,
        state.grid.count_player_superblocks() >= 1 || state.achievements.merges_completed >= 1,
    );
    set_if(
        &mut earned,
        AchievementId::GrantHunter,
        state.subsidies_claimed_total >= 1,
    );
    set_if(
        &mut earned,
        AchievementId::Lawmaker,
        state.achievements.decrees_enacted >= 1 || any_decree_active,
    );
    set_if(
        &mut earned,
        AchievementId::Leveraged,
        state.achievements.loans_taken >= 1 || state.loan_balance_eur > 0,
    );
    set_if(
        &mut earned,
        AchievementId::DebtFree,
        state.achievements.loans_taken >= 1
            && state.achievements.loan_months_held >= 1
            && state.loan_balance_eur == 0,
    );
    set_if(
        &mut earned,
        AchievementId::CourtroomStar,
        state.courts_won >= 1,
    );
    set_if(
        &mut earned,
        AchievementId::RentShark25,
        avg_rent >= 25.0 || state.achievements.max_rent_cents >= 2_500,
    );
    set_if(
        &mut earned,
        AchievementId::SwissBunker,
        state.offshore_eur >= 100_000,
    );
    set_if(
        &mut earned,
        AchievementId::BerlinMogul,
        matches!(
            state.phase,
            GamePhase::Victory | GamePhase::VictoryOffshore | GamePhase::VictorySaint
        ),
    );
    set_if(
        &mut earned,
        AchievementId::BankruptSaint,
        state.phase == GamePhase::DefeatBankrupt && state.archetype == Archetype::HonestCoop,
    );
    let newly_unlocked = earned & !state.achievements.unlocked_mask;
    state.achievements.unlocked_mask |= newly_unlocked;
    newly_unlocked
}

fn scan_player_building_bits(state: &SimState) -> u32 {
    let mut bits = 0_u32;
    for bldg in &state.grid.buildings {
        if bldg.owner != BuildingOwner::Player {
            continue;
        }
        if bldg.kind.is_residential() && bldg.rent_tier > RentTier::Fair {
            bits |= AchievementId::FirstRentHike.bit();
        }
        if bldg.courtyard_spec != CourtyardSpec::Standard
            || matches!(
                bldg.tenant_group,
                TenantGroup::Creatives | TenantGroup::Expats
            )
        {
            bits |= AchievementId::OatMilkWave.bit();
        }
        if bldg.w == 2 && bldg.h == 2 && bldg.kind == BuildingKind::Superblock2x2 {
            bits |= AchievementId::MegaBlock.bit();
        }
    }
    bits
}

#[inline]
const fn set_if(mask: &mut u32, id: AchievementId, condition: bool) {
    if condition {
        *mask |= id.bit();
    }
}
