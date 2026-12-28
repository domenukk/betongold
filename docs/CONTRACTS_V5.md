# BETONGOLD — Contracts v5 (Wave 11: True Deep Strategy, Ideal Start & Replayability)

Zero bloat on Stage 1! Stage 1 stays ultra-clean (1 glowing full-color house, serene gypsum neighbors, bouncing SVG click beacon, empty bottom dock). Deep interlocking strategy unlocks smoothly across Stages 2–6.

## 1. Ideal Zero-Dead-Wait Start (`bg_kernel`)

- Starting cash: **`€48,000`** (`SubsidyBaron`: `€54,000`, `HonestCoop`: `€40,000`).
- Starter `Altbau` at `(6, 6)` earns `≈ +€900/mo` net at `Fair`, **`≈ +€1,480/mo` at `Greedy`**.
- **First-merge pacing:** Buy `(7, 6)` for `€15,000` + build `(6, 5)` for `€13,000` → leaves **`€20,000` cash** (even BEFORE any monthly tick!). `2×1` merge costs **`€12,000`** (`2×2` costs **`€24,000`**) → player can **immediately** merge with **ZERO idle waiting**!
- **Real starting choice:** In Stage 2, player can pick *how* to grow: buy a neutral neighbor (`€15k`), build a new `Altbau` (`€13k`), place a `Stadtpark` (`€3k`), or renovate (`€8k`) — all immediately affordable!

## 2. New Enums (`#[serde(rename_all = "snake_case")]`)

### `TenantGroup` (per residential building — unlocked Stage 2/3+, default `locals`)
- `locals`: calm, loyal (`1.0×` rent, `−20%` unrest, steady in recession, `+10%` near `Spaeti`/`Park`).
- `creatives`: **`1.15×` rent, radiates `+3.5` Hype/tile to surrounding 3 tiles!** (loves `Spaeti`/`KlangwerkClub`, hates `Shark` rent).
- `expats`: **`1.65×` rent**, requires `hype >= 42` or `luxury` or `Ubahn` to stay full; if `expats` outnumber `creatives` in a Kiez, **slowly drains Kiez authenticity/hype** (true gentrification wave!).

### `CourtyardSpec` (chosen when clicking/upgrading a merged `2×1`/`2×2` superblock, default `standard`)
- `standard` (base merged block)
- `garden` (*Grüner Hof*): `−30%` unrest, `+15` local hype, boosts `locals`/`creatives` occupancy.
- `concierge` (*Tiefgarage & Concierge*): `+45%` rent, boosts `expats` willingness-to-pay, `+20%` unrest.
- `microlofts` (*Co-Living Mikrolofts*): `+55%` unit capacity, bypasses `Mietendeckel` rent freeze, `+2` scandal/mo & `+25%` unrest.

### `MarketPhase` (4-phase macro Berlin housing cycle, shifts every `12–16` months, active Stage 4+)
- `boom`: rent willingness `1.15×`, buy/build `1.0×`, loan APR `5%`, resale `1.05×`.
- `bubble`: rent willingness `1.32×`, buy/build `1.28×`, loan APR `7%`, **resale `1.35×`** (ideal for flipping!).
- `rate_hike`: rent willingness `1.05×`, buy/build `0.95×`, **loan APR `14%`** (punishes over-leverage!).
- `recession`: rent willingness `0.85×`, **buy/build `0.72×`** (30% fire-sale!), loan APR `6%`, resale `0.80×`.

### `ScenarioId` (3 replayable Berlin district maps, selected in Title → Options, default `kreuz_kiez`)
- `kreuz_kiez`: classic Spree bend, balanced (`victory: €550k / €30/m²`).
- `mitte_spitze`: affluent north-bank, strict Denkmalschutz (`+30%` renovate cost), higher base hype (`+15`), aggressive rival (`max 16`), `victory: €820k / €38/m²`.
- `ost_platte`: dense cheap *Plattenbau* blocks, low starting hype (`−12`), cheap neutral buyouts (`0.75×`), fierce *Mieterverein* (`+25%` unrest), `victory: €500k / €26/m²`.

### New `BuildingKind` variants (`12 -> 14`, plus matching `ToolMode::BuildCityPark`, `ToolMode::BuildUbahn`)
- `city_park` (`1×1`, `€3,000`, upkeep `€60`, unlocks **Stage 2**!): `+18%` land value / hype in radius `3`, `−15%` nearby unrest!
- `ubahn_station` (`1×1`, `€18,000`, upkeep `€320`, unlocks **Stage 4**!, must be adjacent to road): `+28%` willingness-to-pay in radius `5`, frozen during `bvx_strike`!
- `Heizwerk` capacity: each player `Heizwerk` supplies **`140` residential units** (tracked as `power_used: u32`, `power_capacity: u32`), AND emits **`−15%` smog** on residential tiles within radius `2` (city grid covers Stages 1–3 automatically!).

## 3. Real Occupancy, Wear & Bank Leverage

- **`occupancy_pct: u8` (`10..=100`):** computed monthly from `rent_eur_sqm` vs `willingness_to_pay_eur_sqm` (from base + hype + riverfront `+25%` + park `+18%` + ubahn `+28%` − smog `−15%` + `TenantGroup` + `CourtyardSpec` + `MarketPhase` + `luxury`). Overpricing an un-hyped block drains occupancy smoothly (`−8..−18%/mo`) so you earn *less* unless you gentrify first!
- **`condition_pct: u8` (`15..=100`):** decays slowly under `Cheap` upkeep (`50%`) or `heat_throttled`, recovers under `Plush` (`115%`), increases `pipe_burst`/`squatted` risk when `< 45%`, and feeds directly into `berlin_facade.tmpl.wgsl` grime weathering!
- **Vacancy (`Leerstand`) fine:** At Stage 5+, any player residential building with `occupancy_pct < 35%` incurs a `€250/mo` vacancy fine unless `kultur_schirm` is active.
- **Bank Credit Line (unlocked Stage 4+):**
  - `loan_balance_eur: i64`, `loan_limit_eur: i64` (`60%` of player property value, rounded to `€10k`), `loan_apr_pct: u8` (driven by `MarketPhase`, or capped at `6%` if decree `buerokratie_turbo` / fixed-rate active!), `monthly_interest_eur: i64`.
  - `SimCommand::TakeLoan { amount_eur }` (e.g. `50_000`) & `SimCommand::RepayLoan { amount_eur }`.
  - **Real foreclosure/bankruptcy:** Over-leveraging before `Rate Hike` creates genuine bankruptcy risk (fixes the 0% bankruptcy curve on non-coop bots!).
- **Binding Act III *Volksentscheid* Election Countdown:**
  - When `unlock_stage == 6` (or `month_abs >= 48` & `unlock_stage >= 5`), `referendum_countdown_months: Option<u8>` starts at `12` and ticks down to `0`! If `referendum_pct >= 50.0` at Vote Day → `DefeatExpropriated` (unless `offshore_eur >= 250_000` → `VictoryOffshore`!). If `< 50.0` → referendum defeated (`−25%` unrest, `+€40k` investor rally, +24 mo cooldown)!

## 4. Additive `SimCommand` & `HudSnapshot` & `OverlayFramePayload`

### New `SimCommand` variants
- `{"cmd": "set_tenant_group", "id": 12, "group": "locals" | "creatives" | "expats"}`
- `{"cmd": "set_courtyard_spec", "id": 12, "spec": "garden" | "concierge" | "microlofts"}` (one-time switch fee `€6,000` after first free pick on a merged block!)
- `{"cmd": "take_loan", "amount_eur": 50000}`
- `{"cmd": "repay_loan", "amount_eur": 50000}`
- `StartGame` adds `#[serde(default)] scenario: ScenarioId`.

### Additive `HudSnapshot` fields (all `#[serde(default)]`)
- `scenario: ScenarioId`
- `market_phase: MarketPhase`, `market_months_left: u8`
- `loan_balance_eur: i64`, `loan_limit_eur: i64`, `loan_apr_pct: u8`, `monthly_interest_eur: i64`
- `power_used: u32`, `power_capacity: u32`
- `referendum_countdown_months: Option<u8>`
- `avg_occupancy_pct: u8`
- On `BuildingSnapshot`: `tenant_group: TenantGroup`, `courtyard_spec: CourtyardSpec`, `occupancy_pct: u8`, `condition_pct: u8`, `willingness_eur_sqm: f32`, `spec_chosen: bool`

### New `OverlayFramePayload` field: `synergy_links: Vec<SynergyLinkOverlay>`
When hovering to place a `BuildSpaeti`, `BuildMatchaBistro`, `BuildKlangwerkClub`, `BuildCityPark`, `BuildUbahn`, or `BuildHeizwerk` (and `!clean_hud`), project up to `12` links from the hovered tile `(from_sx, from_sy)` to affected nearby `Player` buildings `(to_sx, to_sy)`:
`{ from_sx: f32, from_sy: f32, to_sx: f32, to_sy: f32, delta_pct: i16, kind: "hype" | "value" | "power" | "smog" | "noise" | "calm" }`
Web renders these as **crisp animated dashed SVG curved arcs** on a full-screen `pointer-events: none` `<svg>` layer with tiny pill badges (`+28%`, `−15%`)!

## 5. New `bg_forge` Assets (`35 -> 37`)
- `AssetMeshId::CityPark` (`"city_park"`, `3.75×3.75 m`): sculpted Berlin pocket park — raised curved stone planter rim, warm gravel cross-path, 2 timber benches, cozy wooden pergola, and 3 asymmetric `FoliageCard` mini-trees + flower beds!
- `AssetMeshId::UbahnStation` (`"ubahn_station"`, `3.75×3.75 m`): iconic Berlin *U-Bahn* street entrance — recessed granite stair descent framed by sleek dark-iron balustrade, arched glass-and-steel weather canopy, and a crisp slender cobalt-blue-and-white tall `U` transit pylon!
