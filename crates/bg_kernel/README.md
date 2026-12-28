# `bg_kernel` — Ring-0 Deterministic Simulation Kernel

Zero-Bevy, `#![forbid(unsafe_code)]`, fixed-`60 Hz` deterministic simulation kernel for **BETONGOLD**.

## Core Deterministic Primitives (`core`)

- `Xoshiro256PlusPlus` & `derive_sub_seed` — domain-isolated RNG streams (`"bg_gameplay"` vs `"bg_agents"`).
- `SimTick` & `ActorId` — canonical monotonic tick and actor identifiers.
- `FlatSpatialHash2d` — zero-allocation 2-pass CSR spatial hash for deterministic pedestrian/protester separation.
- `LockstepHasher` (`BLAKE3`) — canonical little-endian state checksums (`checksum_hex`).

## Modules

- `ids` — canonical world/sim constants (`GRID_SIZE = 16`, `TILE_SIZE_M = 4.0`, `GROUND_Y_M = 0.0`, `WATER_Y_M = -0.85`, `SIM_HZ = 60`, `TICKS_PER_MONTH = 240`), enums (`snake_case` serde), `BuildingSpec` catalog, `TileCoord`, `BuildingId`, `SimError`.
- `grid` — `16x16` Berlin map with S-curving Spree river (`z = 11..12` west to `z = 9..10` east), twin-tower hero bridge (`x = 5`), tram bridge (`x = 12`), `2x2` *Rotes Rathaus* (`(8, 4)`), placement validation, BFS connectivity, `Heizwerk` utility radius (`6`), and the `2x1`/`2x2` super-block merge (`Zusammenlegen`) solver (supporting absorbing redundant inner `Road` tiles).
- `economy` — per-tile gentrification hype & unrest fields, monthly rent/upkeep valuation, archetype modifiers, `Mietendeckel` + `Moebliert` loophole, net worth, and bankruptcy tracker.
- `politics` — 4 factions (`tenants`, `senate`, `investors`, `creatives`), 8 Senate subsidies, 10 satirical decrees, `Volksentscheid` referendum meter, and chapter unlocks (`Month 1 / 4 / 7 / 10`).
- `dilemmas` — 24 branching satirical Berlin narrative dilemmas (3 tagged choices + delayed boomerang consequence queue) across 6 illustrated advisors (`AdvisorId`).
- `kiez` — 6 named Berlin micro-districts (`KiezId`), emergent identities (`KiezIdentity`), real gameplay multipliers, and the Displacement Frontier Irony mechanic.
- `rival` — autonomous rival landlord AI (*Graf von Quadratmeter* / `ImmoRex AG`), sabotage (`4,500 EUR`), and hostile buyouts (`1.8x` / `1.45x` with `buerokratie_turbo`).
- `history` — 18-month sparkline history ring, 256-byte minimap codes & quantized heatmap, single-build undo (`180` ticks), reactive advisor banter, *Spree-Kurier* ticker, and floating world-space popup anchors.
- `events` — all 7 Berlin disasters with fair pacing (grace window in Months 1–2), 2-choice resolution, *Amtsgericht* 3-claim `Raeumungsklage` courtroom generator, and 3 protest dispersal methods.
- `agents` — fixed-capacity (`MAX_AGENTS = 96`) `SoA` autonomous agent layer (`commuters`, `protesters`, `police_vans`, `trams`, `barges`) exposing `AgentRenderSample` (`y = 0.0` ground, `y = -0.85` barges).
- `state` — `SimState`, `SimCommand`, `SimVfxEvent`, strongly typed `HudSnapshot` (+ all sub-structs matching `docs/CONTRACTS.md` §4), `step_tick`, `step_fast_month`, `apply_command`, `compute_hover_preview`, `checksum_hex`, and validated `export_save_json` / `import_save_json` with anti-death-loop protection.
- `presets` — deterministic `--gamestate` presets (`hero_kreuzkiez`, `superblock_luxury`, `crisis_protest`, `endgame_empire`, `title_diorama`, `near_victory`, `near_defeat`).
- `balance` — fast headless deterministic bot tournament (`AggressiveShark`, `SubsidyPlayer`, `Gentrifier`, `CautiousNewcomer`, plus `HonestCoop` hard-mode benchmark).
