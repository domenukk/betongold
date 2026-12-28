# `bg_forge`

Ring-1 pure-Rust (`#![forbid(unsafe_code)]`) procedural `.glb` and PBR texture cooker for **BETONGOLD**.

## Coordinate & Scale Contract

- Right-handed `+Y` up, `-Z` forward, `1 unit = 1 m`.
- Every mesh rests flush on local `y = 0.0`, centered horizontally at `(0, 0, 0)`.
- Footprints: `1×1` = `3.75 × 3.75 m`, `2×1` = `7.75 × 3.75 m`, `2×2` = `7.75 × 7.75 m`, `spree_bridge` = `4.0 × 8.4 m`.
- **Bridge & pier embed offsets:** `AssetMeshId::SpreeBridge` and `AssetMeshId::QuayPier` rest flush on local `y = 0.0` (matching the `-2.6 m` riverbed). Spawn at `id.suggested_spawn_y()` (`-2.6 m` for both) so piers/pilings seat on the riverbed, the bridge roadway and pier landing steps align with `GROUND_Y_M = 0.0`, and the moored rowboat floats at `WATER_Y_M = -0.85`.
- All meshes carry outward CCW winding, finite unit normals, clamped `[0, 1]` UVs, and baked linear RGBA `COLOR_0` ground-contact and underside vertex AO.
- All semantic `MaterialSlot` albedos stay within calibrated `sRGB 30–240`.

## Public API

- `AssetMeshId`: all 37 canonical IDs (`ALL`, `as_str`, `from_name`, `file_name`, `is_building`, `footprint_tiles`, `footprint_m`, `suggested_spawn_y`), including `ParkedCar`, `QuayPier`, `ParkFountain`, `CafeSet`, `BikeRack`, `Litfass`, `Ampel`, `CityPark`, and `UbahnStation`.
- `build_mesh_data(id) -> ForgeMeshAsset`: direct in-memory material-bucketed triangle buffers for zero-404 Bevy `Mesh` construction on WASM and native.
- `encode_glb_bytes(id)` / `cook_all_glbs(out_dir) -> Result<CookReport, ForgeError>`: self-contained validated `glTF` 2.0 `.glb` export.
- `MaterialSlot` & `MaterialSlotSpec`: 43 semantic PBR material slots (incl. `FoliageCard` for alpha-tested leaf-sprig cards with linear-RGB `COLOR_0` crown gradients, `WindowLit`, `WindowDark`, `WindowClub`, `WindowBeacon`, `GlassCrown`, `Plaster*`, `Brick*`, `Roof*`, `CopperPatina`, `Metal*`, `Foliage*`, `WaterBasin`, `TramYellow`, etc.) with `EmissiveRole` and `ProceduralTextureKind` hints.
- `generate_texture_set(kind)` / `generate_all_textures()`: deterministic seamlessly tileable `256×256` `RGBA8` PBR texture triads (`albedo`, `normal`, `roughness`) for `Plaster`, `Cobble`, `Brick`, `RoofTile`, and `Concrete`.

## Cooking `.glb` Files

```bash
cargo run -p bg_forge --features cli --bin bg_forge_cook -- --out-dir assets/models
```
