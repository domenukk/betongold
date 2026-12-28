# BETONGOLD — Contracts v2 (Additive `/goal` $70 Steam Expansion)

All v1 fields/commands remain valid; this document specifies the exact additive fields/commands/cues/assets shared across `bg_kernel`, `bg_forge`, `bg_audio`, `bg_render`, `bg_app`, and `web/`.

## 1. New Enums (`#[serde(rename_all = "snake_case")]`)

### `AdvisorId`
`hebel` | `baerbel` | `faxmann` | `matti` | `streng` | `quadratmeter`
Portraits live in `web/art/portrait_<id>.webp` (copied by `build_web.ts` into `dist/web/art/`).

### `KiezId` (6 named Berlin micro-districts covering the 16×16 grid)
- `ufer_west` (`x 0..5, z 0..10`)
- `kreuz_kern` (`x 5..10, z 0..10`) — contains Rotes Rathaus
- `ost_platte` (`x 10..16, z 0..9`)
- `industrie_spitze` (`x 0..5, z 11..16`)
- `spree_sued` (`x 5..11, z 11..16`)
- `sued_kiez` (`x 11..16, z 9..16`)

### `KiezIdentity` (emergent dynamic district identity)
`working_class` | `bohemian` | `gentrifying` | `yuppie_fortress` | `rebel_zone` | `luxury_enclave`

### `BuildingOwner`
`player` | `rival` | `civic` (Rathaus & roads)

### `RentTier` (add 4th tier!)
`fair` (`1.0×`) | `greedy` (`1.65×`) | `shark` (`2.45×`) | `ultra` (`3.30×`, unlocked when decree `indexmiete_auto` is active!)

### `GamePhase` (add 2 new endings!)
`title` | `playing` | `victory` | `victory_offshore` | `victory_saint` | `defeat_expropriated` | `defeat_bankrupt` | `endless`

### `AudioCue` (add 7 new cues -> 30 total)
`dilemma_pop` | `advisor_chime` | `rival_taunt` | `offshore_skim` | `raid_siren` | `undo_pop` | `music_tense` (16 s seamless loop blended in when `referendum_pct >= 62%` or during a crisis!)

### `DilemmaChoiceSnapshot`
`{ index: u8, id: String, cost_eur: i64, offshore_delta: i64, tag: String }` (tags like `"greedy"`, `"bribe"`, `"pr"`, `"absurd"`, `"fair"`)

### `ActiveDilemmaSnapshot`
`{ id: String, advisor: AdvisorId, choices: Vec<DilemmaChoiceSnapshot>, expires_months: u8 }`

### `AdvisorBanterSnapshot`
`{ id: u64, advisor: AdvisorId, key: String, param_i64: i64, param_str: String }` (latest reactive quip shown briefly in a crisp floating advisor strip with portrait, dismissible, auto-fades after ~6 s!)

### `FactionDemandSnapshot`
`{ id: String, faction: FactionId, target_label: String, progress_pct: f32, months_left: u8, reward_eur: i64 }`

### `KiezSnapshot`
`{ id: KiezId, identity: KiezIdentity, avg_rent: f32, avg_hype: f32, unrest: f32, player_buildings: u16, rival_buildings: u16 }`

### `HistoryPointSnapshot`
`{ month_abs: u32, cash_eur: i64, net_eur: i64, avg_rent: f32, referendum_pct: f32 }` (last 18 months for sparkline!)

### `MinimapTileSnapshot` (or compact string / `Vec<u8>` of 256 packed color-code bytes so JSON stays tiny!)
`minimap_codes: Vec<u8>` (length 256, row-major `z * 16 + x`):
- `0` empty land, `1` water, `2` bridge, `3` park, `4` road, `5` rathaus, `6` player residential, `7` player luxury/superblock, `8` player hype (`spaeti`/`matcha`/`club`), `9` player utility/police, `10` rival building, `11` squatted, `12` pipe burst / hazard, `13` mega_tower.
Plus `minimap_heat: Vec<u8>` (length 256, `0..=100` for active heatmap overlay, quantized!).

### `FloatingPopupSnapshot` (projected world-space animated numbers/tags!)
`{ id: u64, sx: f32, sy: f32, age_frac: f32, text: String, kind: String }` (`"income" | "expense" | "hype" | "unrest" | "alert" | "offshore"`)

## 2. Additive `SimCommand` Variants
- `{"cmd": "toggle_vacation_rental", "id": 12}` (*Ferienwohnung* — `+85%` revenue, `+scandal`, *Zweckentfremdung* raid risk!)
- `{"cmd": "toggle_throttle_heat", "id": 12}` (*Wärme drosseln* — `-50%` upkeep, `+unrest`, `+pipe_burst` risk!)
- `{"cmd": "buyout_rival", "id": 12}` (hostile takeover of a rival *ImmoRex AG* building!)
- `{"cmd": "sabotage_rival", "id": 12}` (plant a *Lärmgutachten* / *Zauneidechse* rumor on rival block!)
- `{"cmd": "set_infra_budgets", "heating": 40..=120, "transit": 40..=120, "waste": 40..=120}` (still keeps `set_maintenance` setting all 3 together for backwards compat!)
- `{"cmd": "resolve_dilemma", "choice_index": 0 | 1 | 2}`
- `{"cmd": "court_appeal_or_settle", "action": "appeal_bribe" | "appeal_loophole" | "settle"}` (Round 2 of courtroom duel when Round 1 hits rebuttal!)
- `{"cmd": "skim_to_offshore", "amount_eur": 10000}` (stash personal funds in the *Zürich-Spree* Swiss Bank Account — raises scandal!)
- `{"cmd": "flee_to_offshore"}` (available once `offshore_eur >= 250_000` -> triggers `victory_offshore` *Goldener Fallschirm* ending!)
- `{"cmd": "undo_last_build"}` (reverses the last single placement within 180 ticks, full refund!)
- `{"cmd": "dismiss_tutorial"}`
- `{"cmd": "set_difficulty", "difficulty": "relaxed" | "standard" | "berlin_hell"}`
- `{"cmd": "paint_tile", "x": 4, "z": 5}` (idempotent silent version of `tile_action` for click-drag road/building painting — ignores already-occupied tiles without error spam!)

## 3. Additive `HudSnapshot` Fields
- `act: u8` (`1..=3`), `difficulty: String`
- `offshore_eur: i64`, `offshore_target_eur: i64` (`250_000`)
- `budget_heating: u8`, `budget_transit: u8`, `budget_waste: u8`
- `rival_buildings: u32`, `rival_net_worth_eur: i64`
- `active_dilemma: Option<ActiveDilemmaSnapshot>`
- `active_banter: Option<AdvisorBanterSnapshot>`
- `active_demand: Option<FactionDemandSnapshot>`
- `ticker_headlines: Vec<String>` (rolling last 5 satirical *Spree-Kurier* headline keys/formatted EN/DE lines — keyed `key` or `ticker_items: Vec<TickerItemSnapshot>` `{ id: u64, key: String, param_i64: i64, param_str: String }`)
- `kieze: Vec<KiezSnapshot>` (6 districts)
- `history: Vec<HistoryPointSnapshot>` (up to 18 months)
- `minimap_codes: Vec<u8>` (256 bytes)
- `minimap_heat: Vec<u8>` (256 bytes)
- `camera_yaw_rad: f32`, `camera_target_x: f32`, `camera_target_z: f32`
- `floating_popups: Vec<FloatingPopupSnapshot>`
- `can_undo: bool`
- `tutorial_step: u8` (`0` = hike rent, `1` = merge block, `2` = claim subsidy, `3` = done/dismissed)
- `score_points: u64`, `grade: String` (`"S" | "A" | "B" | "C" | "D"`)
- `dilemmas_resolved: u32`, `courts_won: u32`, `courts_lost: u32`, `raids_suffered: u32`, `rivals_bought: u32`
- On `BuildingSnapshot`: add `owner: BuildingOwner`, `vacation_rental: bool`, `heat_throttled: bool`, `buyout_cost_eur: i64`, `applicants: u16`, `listing_seed: u32`, `kiez: KiezId`, `age_months: u32`, `has_oma_erna: bool`
- On `CourtCaseSnapshot`: add `round: u8` (`1` or `2`), `rebuttal_key: Option<String>`, `last_claim_id: Option<String>`, `appeal_bribe_cost: i64`, `appeal_win_pct: u8`, `settle_cost: i64`
