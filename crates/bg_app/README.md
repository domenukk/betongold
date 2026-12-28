# `bg_app`

Ring-3 entrypoint crate for **BETONGOLD**.

## Contents

- `src/lib.rs` — Fixed-timestep (`60 Hz`, max 4 steps/frame) simulation driver plugin, bridge sync systems, and `#[cfg(target_arch = "wasm32")]` `wasm_bindgen` exports matching `docs/CONTRACTS.md` §5 (`boot_betongold`, command dispatch, view options, snapshot polling, save/load, procedural audio synthesis, deterministic stepping).
- `src/bridge/mod.rs` — Zero-`unsafe` synchronized command/snapshot queue connecting browser JS calls to Bevy ECS systems without dropping `AudioCue` events between polls.
- `src/views/mod.rs` — Typed `views.json` manifest loader for canonical camera shots.
- `src/capture/mod.rs` & `src/bin/betongold_capture.rs` — Native headless Linux Vulkan (`software_lavapipe`) offscreen screenshot and video-frame capture CLI, preset verifier, CPU benchmark (`6,000` ticks), and balance tournament runner.

## Verification Commands

```bash
cargo fmt --check
cargo clippy -p bg_app --all-targets -j 4 -- -D warnings
cargo check -p bg_app --lib --target wasm32-unknown-unknown --features webgpu -j 4
cargo check -p bg_app --lib --target wasm32-unknown-unknown --features webgl2 -j 4
cargo build -p bg_app --bin betongold_capture --profile perf-dev -j 4
```
