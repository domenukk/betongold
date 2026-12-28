# BETONGOLD — Berlin Landlord Tycoon (Phase 0 Taste Lock)

> *"Kaltmiete kennt kein Limit."* — A satirical Berlin city-builder and rent-empire tycoon (SimCity meets Tropico), built in pure Rust with Bevy 0.20 and WebGPU/WebGL2.

## Verbatim User Prompt

> A satirical SimCity × Tropico housing-market game set in Berlin:
>
> The game is a Sim City clone that plays in berlin. It should be a satirical take on the housing market and high rent situation, where you can chose to be one of the bad guys and try to get the rent up any way you like Ja, also es gibt dann die Aufständler, die dich enteignen wollen und dann musst du die quasi zerschlagen, die Aufstände. Du willst halt die Mieten von den Wohnungen möglichst nach oben treiben, musst aber immer noch Infrastrukturkosten zahlen und die willst du dann möglichst niedrig halten. Du kannst halt Straßen und Viertel zusammenlegen und dann musst du dir von deinem Staat irgendwelche Subventionen holen. Das ist dann so dein Income. Noch Ideen? Noch Ideen? Wir können auch so Naturkatastrophen einbauen, die Also so Streiks und sowas. Zum Beispiel ja Streiks, du kannst Besetzte Häuser, besetzte Häuser. Da musst du Rechtsstreite gewinnen gegen die und die Polizei schmieren. So Sachen. Ja so Tropico Style so ein bisschen, wo du dann halt so eine Bananenrepublik Ding machst.

## Phase 0 Profile

- **Genre:** `city_builder_management_sim` (SimCity spatial infrastructure + Tropico satirical faction/decree politics)
- **Art Style:** `tactile_diorama_minimal` (architectural Berlin maquette: beveled Gründerzeit Altbau cornices, recessed warm-lit windows, terracotta/slate roofs, ochre/cream/mint/dusty-rose plaster, Plattenbau concrete slabs, Spree emerald-slate river, twin-tower red-brick bridge, iconic Alex-Turm silhouette on the horizon, warm U-Bahn yellow accents, zero asset-store soup)
- **Asset Pipeline:** `hybrid` (pure-Rust `bg_forge` architectural `.glb` generator with pierced recessed windows, baked vertex AO, & alpha-tested leaf-card foliage + bespoke `512×512` seamless cohesive Berlin PBR albedo plates paired with Sobel tangent-space normal/roughness/AO mip chains + 6 bespoke editorial gouache advisor portraits + `wgsl-tmpl` custom shaders incl. 3D interior parallax windows; zero scans, zero `offline_fallback` shams, zero trademarks)
- **Scope:** `indie` (recalibrated after 3 bounded visual leaps to match the standalone `~34 MB` WebGPU/WebGL2 stylized architectural diorama architecture)
- **Targets:** `web` (`WebGPU` primary + `WebGL2` fallback) + `desktop_native` (Linux Vulkan interactive & headless `software_lavapipe` capture)
- **Target Release Year:** `2027`
- **Target Score:** `8.0/10` (stylized indie architectural diorama bar across all 5 pillars: Visuals & Art Direction, Gameplay & Feel, Content & Level Design, Audio & Vibe, Performance/UX & Stability)
- **Language:** Bilingual UI toggle (`EN` / `DE`, defaulting to `EN` with iconic authentic Berlin terms like `Altbau`, `Plattenbau`, `Späti`, `Kiez`, `Eigenbedarf`, `Luxussanierung`, `Mietendeckel`, `Volksentscheid`, `Räumungsklage`)

## Creative Anchor

- **3 Core Verbs:**
  1. **Squeeze & Merge (`Verdichten & Zusammenlegen`):** Zone Berlin blocks, raise rent tiers (`Fair` / `Greedy` / `Shark`), trigger `Luxussanierung` & `Möbliert` loopholes, and fuse adjacent `1×1` parcels + redundant inner streets into towering `2×1` or `2×2` *Luxus-Quartier* super-blocks (huge rent boost, lower per-unit upkeep, rising unrest).
  2. **Skimp & Balance (`Sparen & Versorgen`):** Keep power/heat (`Heizwerk`), water/pipes, and roads/trams connected while dialing the *Maintenance Slider* (`40%`–`120%`) — saving cash risks visible grime, dimmed lamps, pipe bursts, mold, and squatter takeovers.
  3. **Scheme & Suppress (`Tricksen & Regieren`):** Collect absurd Berlin Senate subsidies, pass *Bananenrepublik*-style decrees, balance 4 factions (*Mieterverein*, *Senat*, *Investoren*, *Kreativ-Szene*), fight *Räumungsklagen* in a 3-choice *Amtsgericht* courtroom against squatted houses, and handle protests/strikes via PR whitewash, permit red tape, or satirical *Präsidium* donor-gala police dispatches.
- **3 Design Pillars:**
  1. **Satirical Systemic Irony (Tropico × Berlin):** You *need* the *Kreativ-Szene* (`Späti`, `Klangwerk-Club`) to raise Kiez hype before pricing them out; cutting maintenance boosts quarterly profit until a pipe burst triggers a squatter wave and Senate scandal.
  2. **Tactile Architectural Diorama:** Every action feels physical — cranes rise, super-blocks merge in a dust-and-gold burst, squatted Altbauten sprout colorful rooftop banners, windows glow amber at dusk, yellow trams glide over the Spree, protesters march with picket signs.
  3. **Zero-Bloat Progressive Disclosure:** Minute 0 shows only 4 clean tool groups and 4 compact readouts (`Cash`, `Avg €/m²`, `Referendum %`, `Date`). Deeper decrees, courtroom cases, police bribes, and the endgame *Kaltmiete-Spitze* unlock organically across Years 1–3.

## What This Game Is NOT

- **NOT** a spreadsheet simulator with 40 tabs on frame 1.
- **NOT** a photorealistic open-world FPS/action game.
- **NOT** depicting graphic violence, hate speech, or real living politicians/corporations/trademarks — all conflict is exaggerated, witty *Tropico*-style civic/bureaucratic satire.
- **NOT** using hand-authored JavaScript or Python asset cookers (100% Rust + strict TypeScript).

## Playable Archetypes (Pick Your Landlord)

1. **Der Miethai** (`Kaltmiete AG`): `+25%` rent hike yield, `-20%` `Luxussanierung` cost, `+20%` unrest buildup.
2. **Der Subventions-Baron** (`Fördermittel-Holding`): `+40%` Senate subsidy payouts, `-25%` lobby/decree cost, starts with high Senate trust.
3. **Der Kiez-Gentrifizierer** (`Loft & Hafer GmbH`): `+35%` adjacency hype from *Späti* / *Matcha-Bistro* / *Klangwerk-Club*, mold-to-*"Wabi-Sabi-Patina"* discount.
4. **Der ehrliche Genosse** (`Kiez-Genossenschaft`, Satirical Hard Mode): Capped fair rents, `-50%` unrest, crushing upkeep + taxes.

## Berlin "Disasters" & Satirical Events

1. **BVX-Generalstreik:** Trams stop, rent collection `-30%`, construction slowed.
2. **Hausbesetzung:** Neglected/over-hiked Altbau becomes squatted (banners, `€0` rent) until won in *Amtsgericht* (*Räumungsklage*) or converted into a temporary *"Kultur-Zwischennutzung"* grant.
3. **Enteignungs-Demo:** Protesters march toward the *Rotes Rathaus*, raising the *Volksentscheid* meter.
4. **Mietendeckel-Schock:** Temporary legal cap on base rents (dodge via `Möbliert-Trick` with a birch stool).
5. **Zauneidechsen-Baustopp:** Endangered sand-lizard freezes a block until you pay for a luxury terrarium or pull a Senate permit.
6. **Rohrbruch & Schimmel-Herbst:** Moody rain + steam plumes on low-maintenance blocks; drains mood and costs emergency repair.
7. **Kiez-Hype / Straßenfest:** Positive/chaotic surge in hype and foot traffic, spiking both rent potential and noise complaints.

## Win / Lose Conditions

- **Victory:** Reach `€500,000` Net Worth (with `>= €32/m²` avg rent) or construct the golden **Kaltmiete-Spitze** mega-tower -> *Berliner Miet-Echo* front page + **Continue Endless** or **New Run**.
- **Defeat (Enteignet!):** *Volksentscheid* referendum reaches `100%` -> satirical takeover headline + 1-click **Retry**.
- **Defeat (Bankrott!):** Cash stays below `-€30,000` for 2 consecutive quarters -> insolvency headline + 1-click **Retry**.

## 4-Ring Architecture

- **Ring 0 (`crates/bg_kernel`):** Zero-Bevy, `#![forbid(unsafe_code)]`, `60 Hz` `SimTick(u64)` deterministic simulation (`Xoshiro256PlusPlus`, `derive_sub_seed`, `SimTick`, `ActorId`, `FlatSpatialHash2d`, `LockstepHasher`).
- **Ring 1 (`crates/bg_forge`):** Pure-Rust `.glb` cooker (`glb_kit`) + procedural PBR texture synthesis.
- **Ring 1 (`crates/bg_audio`):** Pure-Rust `48 kHz` stereo DSP synthesizer using `tonband` (`=0.2.0`).
- **Ring 1/2 (`crates/bg_render`):** Bevy `0.20.1` renderer + `wgsl-tmpl` shaders (`berlin_facade`, `spree_water`, `berlin_ground`) validated with `naga`.
- **Ring 3 (`crates/bg_app`, `web/`, `scripts/`):** Thin WASM (`webgpu` + `webgl2`) + native Lavapipe capture binary (`betongold_capture`) + strict TypeScript HUD compiling to `web/dist/`.
