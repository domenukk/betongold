# BETONGOLD

A 3D Berlin city-builder and landlord management sim written in Rust (Bevy 0.20, WebGPU/WebGL2) with a TypeScript HUD.

**[Play in Browser](https://dmnk.co/betongold/)**

![BETONGOLD gameplay](docs/screenshots/gameplay.jpg)

Manage Berlin residential blocks along the Spree, merge adjacent lots into larger developments, balance rent hikes against utility upkeep and building condition, lobby Senate factions, and handle eviction trials in court before the expropriation referendum reaches 100%.

| Title & Landlord Archetypes | Sunlit Berlin Diorama |
| :---: | :---: |
| ![Title screen](docs/screenshots/title.jpg) | ![Spree diorama](docs/screenshots/diorama.jpg) |
| **Amtsgericht Mitte Eviction Trial** | **Senate Cabinet & Spree-Bank** |
| ![Courtroom trial](docs/screenshots/courtroom.jpg) | ![Senate cabinet](docs/screenshots/senate.jpg) |

## Workspace Layout

| Path | Role |
| :--- | :--- |
| `crates/bg_kernel` | Headless deterministic 60 Hz simulation (`#![forbid(unsafe_code)]`, zero Bevy deps) |
| `crates/bg_forge` | Procedural `.glb` architectural mesh cooker and PBR surface generator |
| `crates/bg_audio` | Runtime 48 kHz stereo procedural SFX and Berlin ambience synth (`tonband`) |
| `crates/bg_render` | Bevy 0.20 3D diorama renderer and `wgsl-tmpl` shaders |
| `crates/bg_app` | Dual WASM entrypoint (`webgpu` + `webgl2`) and native Vulkan capture CLI |
| `web/` | Strict TypeScript HUD, SVG overlays, and bilingual (`EN`/`DE`) UI |
| `scripts/` | TypeScript build, local dev server, and headless browser E2E checks |

## Prerequisites

- Rust `1.97+` with the `wasm32-unknown-unknown` target
- `wasm-bindgen-cli` `0.2.130` (and optional `wasm-opt` for `--release` size optimization)
- Node.js `24+` and TypeScript (`tsc`)

## Build & Run

```sh
# 1. Run simulation and workspace tests
cargo test --workspace

# 2. Compile scripts and build the WebGPU + WebGL2 web bundle (add --release for wasm-opt)
tsc -p scripts/tsconfig.json
node dist/scripts/build_web.js

# 3. Serve locally (defaults to 0.0.0.0:8852)
node dist/scripts/serve.js --port 8852

# Optional: export all 37 procedural 3D meshes as standalone .glb files
cargo run -p bg_forge --features cli --bin bg_forge_cook --release -- --out-dir assets/models
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See [ASSETS_ATTRIBUTION.md](ASSETS_ATTRIBUTION.md) for asset provenance.
