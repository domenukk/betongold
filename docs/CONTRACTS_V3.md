# BETONGOLD — Contracts v3 (Wave 8: Deslop, Slow-Burn Onboarding & Clear Ownership)

Directly addresses live playtest feedback:
- *"Too much text, too many things happening at the same time"*
- *"I lost like after 3 minutes"*
- *"A lot of buttons that I have no clue what they do"*
- *"I didn't even know what my house is / houses are"*
- *"We need to start slow and build this up, not immediately have to do everything"*

## 1. Calm Pacing & Fair Early Economy

- `TICKS_PER_MONTH = 960` (`16.0 s` per month at `1×`, `8.0 s` at `2×`, `4.0 s` at `4×` / UI `3×`).
- `UPGRADE_DURATION_TICKS = 360` (`6.0 s` at `1×` — snappy & satisfying even with calmer months!).
- **Civic upkeep bug fix:** `BuildingOwner::Civic` (starter city roads & `Rotes Rathaus`) and `BuildingOwner::Neutral` (city/neighbor-owned for-sale buildings) cost the player **`€0/mo`**. Only `BuildingOwner::Player` pays upkeep and generates player rent!
- **Starter state (`new_starter()`):**
  - Player owns **EXACTLY 1 `Altbau`** at **`(6, 6)`** (named *Your House* / *Dein Haus*, `variant = 0`, `RentTier::Fair`, `€8.50/m²`, `monthly_rent ≈ €1,050`, `monthly_upkeep ≈ €220`, **net `≈ +€830/mo` POSITIVE**!).
  - Starting cash: **`€42,000`**.
  - Adjacent tiles ready for instant fun & merging:
    - `(7, 6)` = **`Neutral` (For Sale)** `Altbau` (`buy_price = €16,000`) — right beside your house!
    - `(6, 5)` = **Empty buildable `Land`** — ready to build a brand-new `Altbau` (`€14,000`)!
    - `(7, 5)` = **`Neutral` (For Sale)** `Altbau` (`buy_price = €16,000`)!
    - `(6, 4)` = `Neutral` `Spaeti` (or empty lot), plus `~12` more `Neutral` neighborhood `Altbau`/`Plattenbau` blocks framing the sunlit Kreuz-Kiez (so the world looks alive, NEVER an empty wasteland!), and **0 rival blocks** at Stage 1 (rival enters at Stage 5!).
  - `Oma Erna` 1904 lease starts on `(7, 5)` (neutral until bought or revealed in Stage 4+ dilemma — never surprises the player on Stage 1!).
  - **Idle safety invariant:** Doing **nothing** for `12` consecutive months (`~3.2` real minutes at `1×` speed!) from a fresh `Standard` game MUST leave the player alive (`GamePhase::Playing`), with **0 dilemmas, 0 disasters, 0 rivals, `cash_eur >= 45_000`, `referendum_pct <= 15.0`**.
- **Quarterly `Grundsteuer` fix:** Changed from insane `18.8%` of asset value to realistic **`2.5%` of player property value per quarter** (reduced to `1.2%` with `offshore_holding`), ONLY active at **`unlock_stage >= 4`**! (Also tune `Altbau` upkeep `220`, `Plattenbau` `240`, `Heizwerk` `420`, `Road` `0` for civic / `12` for player-built.)

## 2. `BuildingOwner` (add `Neutral`)

`#[serde(rename_all = "snake_case")]`
`player` | `neutral` | `rival` | `civic`
- `neutral`: city/neighbor-owned building you can click to **Buy** (`buy_neutral` command, `buy_price_eur` = `1.15×` base cost). Rendered slightly desaturated/muted (`0.78×` saturation) with NO roof pennant so **player's vivid gold-trimmed buildings pop immediately**!
- `minimap_codes`: add `14` = `neutral` building (soft warm gray-tan), keeping `6`/`7` = bright gold/terracotta **player** buildings, `10` = burgundy rival!

## 3. Six-Stage Organic Progression (`unlock_stage: u8`, `1..=6`)

Each stage advances **automatically when the player completes its crisp 1-action milestone** (zero countdown panic in Stages 1–3!). `StartGame` also accepts optional `sandbox: bool` (default `false`; when `true`, starts at `unlock_stage = 6` with everything unlocked!). All 7 `views.json` presets keep `unlock_stage = 6`.

| Stage | Goal Key | Goal Progress | Newly Unlocked | Hazards / AI Active |
| :--- | :--- | :--- | :--- | :--- |
| **1** | `goal_raise_rent` | Raise rent on your house (`0/1`) | Click your glowing house -> **Rent** (`Fair`/`Greedy`/`Shark`) | None |
| **2** | `goal_own_three` | Own 3 houses (`1/3`) | **`Build`** (`Altbau`, `Road`), **Buy** `Neutral` neighbors, **`Renovate`** in house card | None |
| **3** | `goal_merge_block` | Merge adjacent houses (`0/1`) | **`Merge`**, **`Späti`** in `Build`, **`Sell`** in house card | None |
| **4** | `goal_claim_grant` | Claim 1 Senate grant (`0/1`) | **`Senat`** (3 tabs: `Grants`, `Decrees`, `Empire`), **`Volksentscheid`** bar, **`Minimap`**, **`Heizwerk`**, **`Plattenbau`**, **`Matcha-Bistro`**, **`Upkeep`** 3-tier stance, gentle dilemmas (1 per ~5 mo, auto-paused!) | Mild unrest, `Grundsteuer` (2.5%/qtr) |
| **5** | `goal_reach_300k` | Net worth `€300k` | **`Polizeiwache`**, **`Klangwerk-Club`**, **`Möbliert`** (birch stool), **`Ferienwohnung`**, **`Cut Heat`**, **Overlay** toggle (`Rent`/`Hype`/`Unrest`/`Power`), **Protests**, **Squatters & Court**, **Rival *ImmoRex AG*** | Disasters, protests, squatters, rival (up to 14 lots) |
| **6** | `goal_win_berlin` | `€550k` & `€30/m²` (or Tower / Zürich) | **`MegaTower`**, **`Ultra`** rent tier, **`Zürich Vault`** offshore wire | Full Act III referendum showdown |

## 4. Additive `SimCommand` & `HudSnapshot` Fields (all backwards-compatible!)

### New `SimCommand` variants
- `{"cmd": "buy_neutral", "id": 5}` (buys a `BuildingOwner::Neutral` building; converts to `Player` with golden burst + floating `-€16,000` + `coin_payout` cue!)
- `{"cmd": "sell_building", "id": 5}` (sells a `Player` building back to `Neutral` for `75%` of value — keeps the city pretty instead of blowing holes! `demolish_building` still clears a tile to buildable `Land`.)
- `{"cmd": "set_start_sandbox", "sandbox": true}` (or optional `#[serde(default)] sandbox: bool` on `StartGame`)
- `{"cmd": "set_all_infra_stance", "percent": 50 | 85 | 115}` (sets `heating = transit = waste = percent` cleanly in 1 click!)
- `{"cmd": "auto_pause_for_modal", "paused": true}` (or handled cleanly in `web/src/main.ts` saving/restoring `speed` when opening/closing Dilemma, Court, Senat, or Menu!)

### New `HudSnapshot` fields (all `#[serde(default)]` for backwards compat)
- `unlock_stage: u8` (`1..=6`)
- `goal_key: String` (`goal_raise_rent`, `goal_own_three`, `goal_merge_block`, `goal_claim_grant`, `goal_reach_300k`, `goal_win_berlin`)
- `goal_current: i64`
- `goal_target: i64`
- `player_building_count: u32` (non-road buildings owned strictly by `Player`!)
- `starter_focus_x: f32`, `starter_focus_z: f32` (world coords of starter house `(26.0, 26.0)` so camera & golden beacon lock right onto it!)
- `beacon_building_id: Option<u32>` (the house currently pulsing with a gentle golden arrow in Stage 1, or the next buyable neighbor in Stage 2 if player has enough cash!)
- On `BuildingSnapshot`:
  - `buy_price_eur: i64` (for `Neutral` buildings)
  - `sell_refund_eur: i64` (for `Player` buildings)
  - `rent_preview_fair: i64`, `rent_preview_greedy: i64`, `rent_preview_shark: i64`, `rent_preview_ultra: i64` (exact monthly EUR delta shown right on each Rent button so the player never has to guess!)

## 5. Strict UI Deslop Rules (`web/`)

1. **Every visible button has a clear 1–2 word text label** (NO unlabeled mystery monochrome icon strip!).
2. **Maximum visible chrome per stage:**
   - **Title:** `BETONGOLD`, 5-word tagline, big **`PLAY`** button, `Continue` (if saved), tiny **`EN | DE`** pill, tiny **`Options`** link (expands 4 landlords + difficulty + Sandbox toggle on demand).
   - **Stage 1:** Top-left: `€42,000 (+€830/mo)` · `1 House` · `|| 1× 2× 3×`. Top-center: crisp 3–5 word goal pill (`Click your house`). Top-right: **`Sound`** · **`Menu`**. Bottom: **EMPTY** (just the live sunlit Berlin street + bouncing gold beacon over your 1 glowing house!).
   - **Stage 2+:** Bottom dock reveals ONLY unlocked labeled buttons: `Select`, `Build` (`+`), `Merge` (Stage 3+), `Senat` (Stage 4+), `Map` / minimap (Stage 4+), `Overlay` (Stage 5+).
3. **Word budgets (strict!):**
   - Dilemma body: **`<= 16` words** + **3 crisp buttons (`<= 4` words each)** + numeric effect chips (`+€15k`, `−8% Mood`, `+10% Scandal`).
   - Advisor quip (floating, max 1 at a time, auto-fades in `4.5 s`): **`<= 12` words**.
   - **Cut the scrolling `SPREE-KURIER` news ticker** during play!
   - **Cut the 5-tab Senat modal -> 3 tabs:** `Grants`, `Decrees`, `Empire` (1 clean 3-button `Upkeep` stance `Cheap 50% / Normal 85% / Plush 115%`, 4 compact faction bars, Zürich Vault [Stage 6+], sparkline).
   - **Auto-pause** sim whenever Dilemma, Courtroom, Senat, or Menu is open; restore previous speed on close!
   - Move `Save / Export / Import`, `Language (EN/DE)`, `Mood`, `Camera`, `Audio sliders`, `Fullscreen`, `New Game`, `Controls` cleanly inside **`Menu`**!
