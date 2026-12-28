//! Berlin factions, satirical Senate subsidies, *Bananenrepublik* decrees,
//! the `Volksentscheid` expropriation referendum meter, and chapter unlocks.

use serde::{Deserialize, Serialize};

use crate::{
    ids::{Archetype, BuildingKind, FactionId, MEGA_TOWER_NET_WORTH_UNLOCK, SimError, ToolMode},
    numeric::{scale_bps, u32_to_f32},
};

/// Number of canonical Senate subsidies.
pub const SUBSIDY_COUNT: usize = 8;

/// Number of canonical satirical decrees.
pub const DECREE_COUNT: usize = 10;

/// Cooldown in months after lobbying a Berlin faction.
pub const FACTION_LOBBY_COOLDOWN_MONTHS: u8 = 3;

/// Computes the EUR cost to lobby any Berlin faction under `archetype`.
#[must_use]
pub const fn faction_lobby_cost_eur(archetype: Archetype) -> i64 {
    if matches!(archetype, Archetype::SubsidyBaron) {
        3_500
    } else {
        4_500
    }
}

/// Static definition of a Berlin Senate subsidy program.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubsidyDef {
    /// Canonical `snake_case` identifier.
    pub id: &'static str,
    /// Base cash payout in EUR before archetype bonus.
    pub base_payout_eur: i64,
    /// Cooldown in months after claiming.
    pub cooldown_months: u8,
    /// Earliest 1-based month when this subsidy unlocks.
    pub unlock_month: u32,
    /// Minimum Senate faction approval (`0..=100`) required to claim.
    pub min_senate_approval: f32,
    /// Immediate scandal increase (`0..=100`).
    pub scandal_delta: f32,
    /// Immediate Senate approval delta.
    pub senate_delta: f32,
    /// Immediate Tenants approval delta.
    pub tenants_delta: f32,
    /// Immediate Creatives approval delta.
    pub creatives_delta: f32,
    /// Whether claiming requires at least one creative venue (`Spaeti`/`MatchaBistro`/`KlangwerkClub`).
    pub requires_creative_venue: bool,
}

/// Static catalog of all 6 Berlin Senate subsidies.
pub const SUBSIDIES: [SubsidyDef; SUBSIDY_COUNT] = [
    SubsidyDef {
        id: "klima_fassade",
        base_payout_eur: 3_900,
        cooldown_months: 7,
        unlock_month: 1,
        min_senate_approval: 40.0,
        scandal_delta: 6.0,
        senate_delta: -2.0,
        tenants_delta: 0.0,
        creatives_delta: 1.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "sozial_alibi",
        base_payout_eur: 4_900,
        cooldown_months: 8,
        unlock_month: 1,
        min_senate_approval: 44.0,
        scandal_delta: 8.0,
        senate_delta: -3.0,
        tenants_delta: 3.0,
        creatives_delta: 0.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "digital_fax_hub",
        base_payout_eur: 6_100,
        cooldown_months: 8,
        unlock_month: 4,
        min_senate_approval: 48.0,
        scandal_delta: 9.0,
        senate_delta: -3.0,
        tenants_delta: -1.0,
        creatives_delta: 2.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "kultur_schirm",
        base_payout_eur: 7_000,
        cooldown_months: 9,
        unlock_month: 4,
        min_senate_approval: 46.0,
        scandal_delta: 7.0,
        senate_delta: -2.0,
        tenants_delta: 1.0,
        creatives_delta: 6.0,
        requires_creative_venue: true,
    },
    SubsidyDef {
        id: "denkmal_trick",
        base_payout_eur: 9_000,
        cooldown_months: 9,
        unlock_month: 7,
        min_senate_approval: 52.0,
        scandal_delta: 12.0,
        senate_delta: -4.0,
        tenants_delta: -2.0,
        creatives_delta: -1.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "eu_quartier_topf",
        base_payout_eur: 13_500,
        cooldown_months: 11,
        unlock_month: 10,
        min_senate_approval: 56.0,
        scandal_delta: 15.0,
        senate_delta: -5.0,
        tenants_delta: 0.0,
        creatives_delta: 2.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "biodiversitaet_fledermaus",
        base_payout_eur: 7_500,
        cooldown_months: 8,
        unlock_month: 7,
        min_senate_approval: 48.0,
        scandal_delta: 8.0,
        senate_delta: -2.0,
        tenants_delta: 2.0,
        creatives_delta: 4.0,
        requires_creative_venue: false,
    },
    SubsidyDef {
        id: "fernwaerme_mogelpackung",
        base_payout_eur: 11_000,
        cooldown_months: 10,
        unlock_month: 10,
        min_senate_approval: 50.0,
        scandal_delta: 13.0,
        senate_delta: -4.0,
        tenants_delta: -3.0,
        creatives_delta: 0.0,
        requires_creative_venue: false,
    },
];

/// Static definition of a satirical *Bananenrepublik*-style decree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecreeDef {
    /// Canonical `snake_case` identifier.
    pub id: &'static str,
    /// One-time activation cost in EUR before archetype discount.
    pub base_cost_eur: i64,
    /// Recurring monthly lobby/administration cost in EUR.
    pub monthly_cost_eur: i64,
    /// Earliest 1-based month when this decree unlocks.
    pub unlock_month: u32,
    /// Monthly scandal drift while active.
    pub monthly_scandal: f32,
    /// Monthly Tenants approval delta while active.
    pub monthly_tenants: f32,
    /// Monthly Senate approval delta while active.
    pub monthly_senate: f32,
    /// Monthly Investors approval delta while active.
    pub monthly_investors: f32,
    /// Monthly Creatives approval delta while active.
    pub monthly_creatives: f32,
}

/// Static catalog of all 6 satirical decrees.
pub const DECREES: [DecreeDef; DECREE_COUNT] = [
    DecreeDef {
        id: "moeblierungs_trick",
        base_cost_eur: 4_000,
        monthly_cost_eur: 250,
        unlock_month: 1,
        monthly_scandal: 0.4,
        monthly_tenants: -0.7,
        monthly_senate: -0.2,
        monthly_investors: 0.8,
        monthly_creatives: -0.3,
    },
    DecreeDef {
        id: "indexmiete_auto",
        base_cost_eur: 5_500,
        monthly_cost_eur: 300,
        unlock_month: 4,
        monthly_scandal: 0.3,
        monthly_tenants: -0.8,
        monthly_senate: 0.0,
        monthly_investors: 1.0,
        monthly_creatives: -0.2,
    },
    DecreeDef {
        id: "spaeti_steuer",
        base_cost_eur: 3_500,
        monthly_cost_eur: 0,
        unlock_month: 4,
        monthly_scandal: 0.2,
        monthly_tenants: -0.4,
        monthly_senate: 0.4,
        monthly_investors: 0.3,
        monthly_creatives: -1.1,
    },
    DecreeDef {
        id: "buerokratie_turbo",
        base_cost_eur: 6_500,
        monthly_cost_eur: 450,
        unlock_month: 4,
        monthly_scandal: 0.7,
        monthly_tenants: -0.3,
        monthly_senate: 0.2,
        monthly_investors: 0.9,
        monthly_creatives: -0.2,
    },
    DecreeDef {
        id: "eigenbedarf_express",
        base_cost_eur: 8_000,
        monthly_cost_eur: 500,
        unlock_month: 7,
        monthly_scandal: 1.0,
        monthly_tenants: -1.2,
        monthly_senate: -0.4,
        monthly_investors: 1.1,
        monthly_creatives: -0.5,
    },
    DecreeDef {
        id: "offshore_holding",
        base_cost_eur: 12_000,
        monthly_cost_eur: 600,
        unlock_month: 10,
        monthly_scandal: 1.3,
        monthly_tenants: -0.5,
        monthly_senate: -0.9,
        monthly_investors: 1.5,
        monthly_creatives: -0.3,
    },
    DecreeDef {
        id: "propaganda_litfass",
        base_cost_eur: 5_000,
        monthly_cost_eur: 350,
        unlock_month: 4,
        monthly_scandal: 0.6,
        monthly_tenants: 0.2,
        monthly_senate: 0.3,
        monthly_investors: 0.4,
        monthly_creatives: -0.5,
    },
    DecreeDef {
        id: "mietspiegel_frisieren",
        base_cost_eur: 9_500,
        monthly_cost_eur: 500,
        unlock_month: 7,
        monthly_scandal: 1.1,
        monthly_tenants: -0.9,
        monthly_senate: -0.5,
        monthly_investors: 1.4,
        monthly_creatives: -0.4,
    },
    DecreeDef {
        id: "polizei_sondergala",
        base_cost_eur: 7_500,
        monthly_cost_eur: 400,
        unlock_month: 7,
        monthly_scandal: 0.8,
        monthly_tenants: -0.7,
        monthly_senate: 0.5,
        monthly_investors: 0.6,
        monthly_creatives: -0.6,
    },
    DecreeDef {
        id: "denkmalschutz_ex",
        base_cost_eur: 10_500,
        monthly_cost_eur: 450,
        unlock_month: 10,
        monthly_scandal: 0.9,
        monthly_tenants: -0.4,
        monthly_senate: -0.3,
        monthly_investors: 1.3,
        monthly_creatives: -0.8,
    },
];

/// Compact boolean summary of currently active decrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Six independent canonical decree toggle flags"
)]
pub struct DecreeFlags {
    /// `moeblierungs_trick` active.
    pub moeblierungs_trick: bool,
    /// `indexmiete_auto` active.
    pub indexmiete_auto: bool,
    /// `spaeti_steuer` active.
    pub spaeti_steuer: bool,
    /// `buerokratie_turbo` active.
    pub buerokratie_turbo: bool,
    /// `eigenbedarf_express` active.
    pub eigenbedarf_express: bool,
    /// `offshore_holding` active.
    pub offshore_holding: bool,
    /// `propaganda_litfass` active (`-22%` unrest, `-1.0` referendum/mo).
    pub propaganda_litfass: bool,
    /// `mietspiegel_frisieren` active (`+14%` effective rent).
    pub mietspiegel_frisieren: bool,
    /// `polizei_sondergala` active (`-35%` protest cost, `+1` protest cleared).
    pub polizei_sondergala: bool,
    /// `denkmalschutz_ex` active (`-30%` renovate cost, `-20%` merge cost).
    pub denkmalschutz_ex: bool,
}

/// Live approval record for a single political faction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FactionState {
    /// Faction identifier.
    pub id: FactionId,
    /// Current approval percentage (`0.0..=100.0`).
    pub approval_pct: f32,
    /// Most recent monthly delta.
    pub delta: f32,
}

/// Result of claiming a subsidy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubsidyClaimOutcome {
    /// Cash awarded in EUR.
    pub payout_eur: i64,
    /// Scandal increase applied.
    pub scandal_delta: f32,
}

/// Result of toggling a decree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecreeToggleOutcome {
    /// New active state (`true` = enacted, `false` = repealed).
    pub active: bool,
    /// Upfront EUR charged (`0` when repealing).
    pub cost_charged_eur: i64,
}

/// Inputs passed to [`PoliticsState::step_month`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoliticsMonthInput {
    /// Player landlord archetype.
    pub archetype: Archetype,
    /// 1-based current elapsed month.
    pub month_number: u32,
    /// Average district unrest (`0..=100`).
    pub avg_unrest_pct: f32,
    /// Average district hype (`0..=100`).
    pub avg_hype_pct: f32,
    /// Average effective rent (`EUR/m^2`).
    pub avg_rent_eur_sqm: f32,
    /// Number of currently squatted buildings.
    pub squatted_count: u32,
    /// Number of currently active protests.
    pub active_protest_count: u32,
    /// Number of creative venues (`Spaeti`/`MatchaBistro`/`KlangwerkClub`).
    pub creative_venue_count: u32,
    /// Extra monthly scandal delta from *Ferienwohnung* vacation rentals.
    pub vacation_scandal_delta: f32,
    /// Referendum positive buildup multiplier from [`crate::ids::Difficulty`].
    pub referendum_mult: f32,
    /// Creatives approval drain from priced-out Kieze (Displacement Frontier Irony).
    pub kiez_creatives_drain: f32,
    /// Investors approval delta from emergent Kiez identities.
    pub kiez_investors_delta: f32,
    /// Extra referendum calming when *Oma Erna*'s 1904 lease is still intact.
    pub has_oma_erna: bool,
}

/// Persistent political state stored inside `SimState`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoliticsState {
    /// Four Berlin factions indexed by [`FactionId::index`].
    pub factions: [FactionState; 4],
    /// Remaining cooldown months for each entry in [`SUBSIDIES`].
    pub subsidy_cooldowns: [u8; SUBSIDY_COUNT],
    /// Remaining lobby cooldown months for each faction indexed by [`FactionId::index`].
    #[serde(default)]
    pub faction_lobby_cooldowns: [u8; 4],
    /// Active toggle flags for each entry in [`DECREES`].
    pub decree_active: [bool; DECREE_COUNT],
    /// `Volksentscheid` expropriation referendum meter (`0.0..=100.0`).
    pub referendum_pct: f32,
    /// Accumulated political scandal meter (`0.0..=100.0`).
    pub scandal_pct: f32,
    /// Transient bonus unrest from recent merges/events that decays smoothly each month.
    pub transient_unrest: f32,
}

impl PoliticsState {
    /// Initializes faction approvals and meters for a new run of `archetype`.
    #[must_use]
    pub const fn new_for_archetype(archetype: Archetype) -> Self {
        let senate_start = match archetype {
            Archetype::SubsidyBaron => 78.0,
            Archetype::HonestCoop => 62.0,
            Archetype::RentShark | Archetype::HipsterFlipper => 60.0,
        };
        let tenants_start = match archetype {
            Archetype::HonestCoop => 72.0,
            Archetype::RentShark => 50.0,
            Archetype::SubsidyBaron | Archetype::HipsterFlipper => 56.0,
        };
        let creatives_start = match archetype {
            Archetype::HipsterFlipper => 72.0,
            Archetype::RentShark => 48.0,
            Archetype::SubsidyBaron | Archetype::HonestCoop => 56.0,
        };
        let investors_start = match archetype {
            Archetype::RentShark => 68.0,
            Archetype::HonestCoop => 35.0,
            Archetype::SubsidyBaron => 62.0,
            Archetype::HipsterFlipper => 58.0,
        };
        Self {
            factions: [
                FactionState {
                    id: FactionId::Tenants,
                    approval_pct: tenants_start,
                    delta: 0.0,
                },
                FactionState {
                    id: FactionId::Senate,
                    approval_pct: senate_start,
                    delta: 0.0,
                },
                FactionState {
                    id: FactionId::Investors,
                    approval_pct: investors_start,
                    delta: 0.0,
                },
                FactionState {
                    id: FactionId::Creatives,
                    approval_pct: creatives_start,
                    delta: 0.0,
                },
            ],
            subsidy_cooldowns: [0; SUBSIDY_COUNT],
            faction_lobby_cooldowns: [0; 4],
            decree_active: [false; DECREE_COUNT],
            referendum_pct: 12.0,
            scandal_pct: 8.0,
            transient_unrest: 0.0,
        }
    }

    /// Returns the current approval percentage (`0..=100`) for `id`.
    #[must_use]
    pub const fn approval(&self, id: FactionId) -> f32 {
        self.factions[id.index()].approval_pct
    }

    /// Returns the remaining lobby cooldown in months for `faction` (`0` = ready).
    #[must_use]
    pub const fn lobby_cooldown(&self, faction: FactionId) -> u8 {
        self.faction_lobby_cooldowns[faction.index()]
    }

    /// Adds `delta` to `id`'s approval, clamping to `0.0..=100.0`.
    pub const fn adjust_approval(&mut self, id: FactionId, delta: f32) {
        let slot = &mut self.factions[id.index()];
        slot.approval_pct = (slot.approval_pct + delta).clamp(0.0, 100.0);
    }

    /// Returns typed boolean flags for all 10 decrees.
    #[must_use]
    pub const fn decree_flags(&self) -> DecreeFlags {
        DecreeFlags {
            moeblierungs_trick: self.decree_active[0],
            indexmiete_auto: self.decree_active[1],
            spaeti_steuer: self.decree_active[2],
            buerokratie_turbo: self.decree_active[3],
            eigenbedarf_express: self.decree_active[4],
            offshore_holding: self.decree_active[5],
            propaganda_litfass: self.decree_active[6],
            mietspiegel_frisieren: self.decree_active[7],
            polizei_sondergala: self.decree_active[8],
            denkmalschutz_ex: self.decree_active[9],
        }
    }

    /// Total monthly recurring cost of all active decrees in EUR.
    #[must_use]
    pub fn decree_monthly_cost_eur(&self, archetype: Archetype) -> i64 {
        let mut total = 0_i64;
        for idx in 0..DECREE_COUNT {
            if self.decree_active[idx] {
                total = total.saturating_add(DECREES[idx].monthly_cost_eur);
            }
        }
        if archetype == Archetype::SubsidyBaron {
            scale_bps(total, 7_500)
        } else {
            total
        }
    }

    /// Computes the payout in EUR for subsidy `def` under `archetype`.
    #[must_use]
    pub const fn subsidy_payout_eur(def: &SubsidyDef, archetype: Archetype) -> i64 {
        if matches!(archetype, Archetype::SubsidyBaron) {
            scale_bps(def.base_payout_eur, 14_000)
        } else {
            def.base_payout_eur
        }
    }

    /// Computes the upfront cost in EUR to enact decree `def` under `archetype`.
    #[must_use]
    pub const fn decree_cost_eur(def: &DecreeDef, archetype: Archetype) -> i64 {
        if matches!(archetype, Archetype::SubsidyBaron) {
            scale_bps(def.base_cost_eur, 7_500)
        } else {
            def.base_cost_eur
        }
    }

    /// Returns `true` when subsidy `idx` is unlocked, off cooldown, and satisfies gates.
    #[must_use]
    pub fn is_subsidy_available(
        &self,
        idx: usize,
        month_number: u32,
        creative_venue_count: u32,
    ) -> bool {
        let Some(def) = SUBSIDIES.get(idx) else {
            return false;
        };
        let cd = self.subsidy_cooldowns.get(idx).copied().unwrap_or(1);
        if month_number < def.unlock_month || cd > 0 {
            return false;
        }
        if self.approval(FactionId::Senate) < def.min_senate_approval {
            return false;
        }
        if def.requires_creative_venue && creative_venue_count == 0 {
            return false;
        }
        true
    }

    /// Claims a subsidy by slug, updating cooldowns, scandal, and faction approvals.
    ///
    /// # Errors
    /// Returns [`SimError::UnknownSubsidy`] or [`SimError::SubsidyUnavailable`].
    pub fn claim_subsidy(
        &mut self,
        subsidy_id: &str,
        archetype: Archetype,
        month_number: u32,
        creative_venue_count: u32,
    ) -> Result<SubsidyClaimOutcome, SimError> {
        let idx = SUBSIDIES
            .iter()
            .position(|d| d.id == subsidy_id)
            .ok_or(SimError::UnknownSubsidy)?;
        if !self.is_subsidy_available(idx, month_number, creative_venue_count) {
            return Err(SimError::SubsidyUnavailable);
        }
        let def = SUBSIDIES[idx];
        self.subsidy_cooldowns[idx] = def.cooldown_months;
        self.scandal_pct = (self.scandal_pct + def.scandal_delta).clamp(0.0, 100.0);
        self.adjust_approval(FactionId::Senate, def.senate_delta);
        self.adjust_approval(FactionId::Tenants, def.tenants_delta);
        self.adjust_approval(FactionId::Creatives, def.creatives_delta);
        Ok(SubsidyClaimOutcome {
            payout_eur: Self::subsidy_payout_eur(&def, archetype),
            scandal_delta: def.scandal_delta,
        })
    }

    /// Enacts or repeals a decree by slug.
    ///
    /// # Errors
    /// Returns [`SimError::UnknownDecree`], [`SimError::DecreeLocked`], or [`SimError::InsufficientFunds`].
    pub fn toggle_decree(
        &mut self,
        decree_id: &str,
        archetype: Archetype,
        month_number: u32,
        cash_eur: i64,
    ) -> Result<DecreeToggleOutcome, SimError> {
        let idx = DECREES
            .iter()
            .position(|d| d.id == decree_id)
            .ok_or(SimError::UnknownDecree)?;
        let def = DECREES[idx];
        if month_number < def.unlock_month {
            return Err(SimError::DecreeLocked);
        }
        if self.decree_active[idx] {
            self.decree_active[idx] = false;
            return Ok(DecreeToggleOutcome {
                active: false,
                cost_charged_eur: 0,
            });
        }
        let cost = Self::decree_cost_eur(&def, archetype);
        if cash_eur < cost {
            return Err(SimError::InsufficientFunds {
                required_eur: cost,
                available_eur: cash_eur,
            });
        }
        self.decree_active[idx] = true;
        Ok(DecreeToggleOutcome {
            active: true,
            cost_charged_eur: cost,
        })
    }

    /// Advances subsidy cooldowns, faction approvals, scandal, and the `Volksentscheid` meter by 1 month.
    pub fn step_month(&mut self, input: PoliticsMonthInput) {
        for cd in &mut self.subsidy_cooldowns {
            *cd = cd.saturating_sub(1);
        }
        for cd in &mut self.faction_lobby_cooldowns {
            *cd = cd.saturating_sub(1);
        }

        let high_scandal = self.scandal_pct >= 65.0;
        let mut d_scandal = -1.2_f32 + input.vacation_scandal_delta;
        let mut d_tenants = if input.avg_unrest_pct < 32.0 {
            1.4
        } else if input.avg_unrest_pct > 55.0 {
            -(input.avg_unrest_pct - 55.0) * 0.08
        } else {
            -0.2
        };
        let mut d_senate = if self.scandal_pct < 40.0 {
            1.2
        } else {
            -(self.scandal_pct - 40.0) * 0.06
        };
        if high_scandal {
            d_senate -= 1.2;
        }
        if input.archetype == Archetype::SubsidyBaron {
            d_senate += 0.6;
        }
        let mut d_investors =
            (input.avg_rent_eur_sqm - 14.0).mul_add(0.16, input.kiez_investors_delta);
        let mut d_creatives = u32_to_f32(input.creative_venue_count).mul_add(0.45, -0.3)
            + (input.avg_hype_pct - 40.0) * 0.03
            - (input.avg_rent_eur_sqm - 26.0).max(0.0) * 0.09
            + input.kiez_creatives_drain;

        for idx in 0..DECREE_COUNT {
            if self.decree_active[idx] {
                let def = DECREES[idx];
                d_scandal += def.monthly_scandal;
                d_tenants += def.monthly_tenants;
                d_senate += def.monthly_senate;
                d_investors += def.monthly_investors;
                d_creatives += def.monthly_creatives;
            }
        }

        self.scandal_pct = (self.scandal_pct + d_scandal).clamp(0.0, 100.0);

        let deltas = [d_tenants, d_senate, d_investors, d_creatives];
        for idx in 0..4 {
            let clamped_delta = deltas[idx].clamp(-8.0, 8.0);
            self.factions[idx].delta = clamped_delta;
            self.factions[idx].approval_pct =
                (self.factions[idx].approval_pct + clamped_delta).clamp(0.0, 100.0);
        }

        let effective_unrest = (input.avg_unrest_pct + self.transient_unrest).clamp(0.0, 100.0);
        let rent_backlash = (input.avg_rent_eur_sqm - 25.2).max(0.0) * 0.165;
        let mut d_ref = (effective_unrest - 34.5).max(0.0) * 0.104
            + rent_backlash
            + u32_to_f32(input.squatted_count) * 2.1
            + u32_to_f32(input.active_protest_count) * 1.9
            + (self.scandal_pct - 35.0).max(0.0) * 0.11;
        if high_scandal || self.scandal_pct >= 65.0 {
            d_ref += 0.8;
        }

        if effective_unrest < 32.5 {
            d_ref -= 1.85;
        }
        if self.approval(FactionId::Tenants) > 65.0 {
            d_ref -= 1.0;
        }
        if self.decree_flags().propaganda_litfass {
            d_ref -= 1.0;
        }
        if input.has_oma_erna {
            d_ref -= 0.4;
        }
        if d_ref > 0.0 {
            d_ref *= input.referendum_mult;
        }
        if input.month_number <= 2 {
            d_ref = d_ref.min(1.0);
        }
        if input.archetype == Archetype::HonestCoop && d_ref > 0.0 {
            d_ref *= 0.6;
        }
        self.referendum_pct = (self.referendum_pct + d_ref).clamp(0.0, 100.0);
        self.transient_unrest = (self.transient_unrest * 0.65 - 0.8).max(0.0);
    }

    /// Validates that all political floats are finite and within `[0.0, 100.0]`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        if !self.referendum_pct.is_finite()
            || !self.scandal_pct.is_finite()
            || !self.transient_unrest.is_finite()
        {
            return false;
        }
        for f in &self.factions {
            if !f.approval_pct.is_finite() || !f.delta.is_finite() {
                return false;
            }
        }
        true
    }

    /// Clamps political meters into safe canonical bounds after load.
    pub fn clamp_bounds(&mut self) {
        self.referendum_pct = self.referendum_pct.clamp(0.0, 100.0);
        self.scandal_pct = self.scandal_pct.clamp(0.0, 100.0);
        self.transient_unrest = self.transient_unrest.clamp(0.0, 60.0);
        for f in &mut self.factions {
            f.approval_pct = f.approval_pct.clamp(0.0, 100.0);
            f.delta = f.delta.clamp(-20.0, 20.0);
        }
    }
}

/// Returns the progressive campaign chapter (`1..=3`) for a 1-based `month_number`.
#[inline]
#[must_use]
pub const fn chapter_for_month(month_number: u32) -> u8 {
    if month_number < 4 {
        1
    } else if month_number < 7 {
        2
    } else {
        3
    }
}

/// Returns `true` when `kind` is unlocked for placement at `month_number` and `net_worth_eur`.
#[inline]
#[must_use]
pub const fn is_building_unlocked(
    kind: BuildingKind,
    month_number: u32,
    net_worth_eur: i64,
) -> bool {
    if matches!(kind, BuildingKind::MegaTower) {
        return month_number >= 10 || net_worth_eur >= MEGA_TOWER_NET_WORTH_UNLOCK;
    }
    month_number >= kind.spec().unlock_month
}

/// Returns `true` when `kind` is unlocked for placement at progression `stage` (`1..=6`).
#[inline]
#[must_use]
pub const fn is_building_unlocked_for_stage(kind: BuildingKind, stage: u8) -> bool {
    match kind {
        BuildingKind::Neubau | BuildingKind::CityPark => stage >= 2,
        BuildingKind::Road
        | BuildingKind::Spaeti
        | BuildingKind::Superblock2x1
        | BuildingKind::Superblock2x2 => stage >= 3,
        BuildingKind::Heizwerk
        | BuildingKind::Plattenbau
        | BuildingKind::MatchaBistro
        | BuildingKind::UbahnStation => stage >= 4,
        BuildingKind::Polizeiwache | BuildingKind::KlangwerkClub => stage >= 5,
        BuildingKind::MegaTower => stage >= 6,
        BuildingKind::Altbau | BuildingKind::Rathaus => false,
    }
}

/// Returns `true` when `tool` is unlocked for selection at progression `stage` (`1..=6`).
#[inline]
#[must_use]
pub const fn is_tool_unlocked_for_stage(tool: ToolMode, stage: u8) -> bool {
    match tool {
        ToolMode::Inspect => true,
        ToolMode::BuildAltbau => false,
        ToolMode::BuildNeubau | ToolMode::BuildCityPark => stage >= 2,
        ToolMode::BuildRoad | ToolMode::MergeBlock | ToolMode::BuildSpaeti | ToolMode::Demolish => {
            stage >= 3
        }
        ToolMode::BuildHeizwerk
        | ToolMode::BuildPlattenbau
        | ToolMode::BuildMatchaBistro
        | ToolMode::BuildUbahn => stage >= 4,
        ToolMode::BuildPolizeiwache | ToolMode::BuildKlangwerkClub => stage >= 5,
        ToolMode::BuildMegaTower => stage >= 6,
    }
}

/// Returns the ordered list of unlocked [`ToolMode`]s for progression `stage` (`1..=6`).
#[must_use]
pub fn unlocked_tools_for_stage(stage: u8) -> Vec<ToolMode> {
    let mut tools = Vec::with_capacity(14);
    tools.push(ToolMode::Inspect);
    if stage >= 2 {
        tools.push(ToolMode::BuildNeubau);
        tools.push(ToolMode::BuildCityPark);
    }
    if stage >= 3 {
        tools.push(ToolMode::BuildRoad);
        tools.push(ToolMode::MergeBlock);
        tools.push(ToolMode::BuildSpaeti);
        tools.push(ToolMode::Demolish);
    }
    if stage >= 4 {
        tools.push(ToolMode::BuildHeizwerk);
        tools.push(ToolMode::BuildUbahn);
        tools.push(ToolMode::BuildPlattenbau);
        tools.push(ToolMode::BuildMatchaBistro);
    }
    if stage >= 5 {
        tools.push(ToolMode::BuildPolizeiwache);
        tools.push(ToolMode::BuildKlangwerkClub);
    }
    if stage >= 6 {
        tools.push(ToolMode::BuildMegaTower);
    }
    tools
}

/// Returns the ordered list of currently unlocked [`ToolMode`]s for the bottom dock.
#[must_use]
pub fn unlocked_tools(month_number: u32, net_worth_eur: i64) -> Vec<ToolMode> {
    let mut tools = Vec::with_capacity(14);
    tools.push(ToolMode::Inspect);
    tools.push(ToolMode::BuildRoad);
    tools.push(ToolMode::BuildNeubau);
    tools.push(ToolMode::BuildCityPark);
    tools.push(ToolMode::BuildPlattenbau);
    tools.push(ToolMode::BuildSpaeti);
    if is_building_unlocked(BuildingKind::MatchaBistro, month_number, net_worth_eur) {
        tools.push(ToolMode::BuildMatchaBistro);
    }
    if is_building_unlocked(BuildingKind::UbahnStation, month_number, net_worth_eur) {
        tools.push(ToolMode::BuildUbahn);
    }
    if is_building_unlocked(BuildingKind::KlangwerkClub, month_number, net_worth_eur) {
        tools.push(ToolMode::BuildKlangwerkClub);
    }
    tools.push(ToolMode::BuildHeizwerk);
    if is_building_unlocked(BuildingKind::Polizeiwache, month_number, net_worth_eur) {
        tools.push(ToolMode::BuildPolizeiwache);
    }
    if is_building_unlocked(BuildingKind::MegaTower, month_number, net_worth_eur) {
        tools.push(ToolMode::BuildMegaTower);
    }
    tools.push(ToolMode::MergeBlock);
    tools.push(ToolMode::Demolish);
    tools
}
