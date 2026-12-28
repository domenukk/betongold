# `bg_render`

Ring-1/2 Bevy `0.20.1` tactile Berlin architectural diorama renderer for **BETONGOLD** (`#![forbid(unsafe_code)]`, `WebGPU` primary, `WebGL2` fallback, native `software_lavapipe` Vulkan).

## Modules

- `config/`: `RenderBackend`, `BetongoldRenderConfig`, `OffscreenRenderTarget`, `RenderError`, and pedantic-safe math helpers.
- `shaders/`: Runtime `wgsl-tmpl` template expansion, stable `uuid_handle!` handles, and WebGL2-safe `ExtendedMaterial<StandardMaterial, ...>` wrappers for `shaders/{spree_water,berlin_facade,berlin_ground}.tmpl.wgsl` (1 uniform buffer at `@group(3) @binding(100)`, zero extra textures/samplers, validated with `naga` `wgsl-in`).
- `materials/`: `BerlinMaterialPalette` & `ForgeMeshCatalog` uploading all 28 `bg_forge` meshes and 5 procedural `RGBA8` PBR texture triads, with `Normal` / `Weathered` / `Selected` facade variants and dynamic `WindowLit` / `WindowClub` / `WindowBeacon` emissive animation.
- `lighting/`: Four lookdev-calibrated Berlin moods (`Midday`, `Golden`, `Night`, `Rain`), directional PCF shadows with cascade bounds covering the `64×64 m` district, non-crushed `GlobalAmbientLight`, `ClearColor`, `DistanceFog`, `Exposure`, `Bloom::NATURAL`, gradient sky dome, and budgeted local `PointLight` pools.
- `camera/`: Smooth critically-damped `DioramaCamera` controller (`WASD`/arrows yaw-relative pan, middle/right drag `> 5 px` threshold, `Q`/`E` orbit, cursor-anchored zoom `12..115 m`, 3 presets, `set_exact_pose` override for `views.json` captures).
- `world/`: `16×16` terrain tiles, recessed Spree river ribbon with per-vertex shore/pier distance UVs, dressed stone embankments with coping & cast-iron railings, road markings/crosswalks/tram rails, twin-tower hero & east tram bridges, sealed 360° horizon ring with `AlexTurm` at `(32, 0, -34)`, incremental `SimState` building sync, scaffolds, rotating tower cranes, squatter banners, pop-in animations, streetlamps, and linden trees.
- `crowds/`: Syncs `AgentRenderSample`s (`Commuter`, `Protester`, `PoliceVan` with flashing blue beacon `PointLight`, `Tram`, `Barge` with trailing foam wake).
- `vfx/`: Fixed-capacity pooled 3D particles (`DustBurst`, `GoldBurst`, `MergeBurst`, `DemolishRubble`, `SteamPlume`, `CourtConfetti`, `FloatingMoney`), continuous pipe-burst/Heizwerk steam, diagonal rain streaks, and expanding protest rings.
- `picking/`: Exact `y = GROUND_Y_M` cursor raycasting, floating translucent build/merge ghost footprint, click/short-right-click dispatch, and zero-lag `WorldPinSnapshot` projection from the exact same `Camera` and `GlobalTransform`.
- `overlay/`: Toggleable colorblind-friendly sequential per-tile heatmap quads (`Rent`, `Hype`, `Unrest`, `Utility`) at `y = 0.04 m`.
- `plugin/`: `BetongoldRenderPlugin`, `RenderViewState`, and `SimWorldResource`.
