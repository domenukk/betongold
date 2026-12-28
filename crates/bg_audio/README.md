# `bg_audio`

Ring-1 pure-Rust (`#![forbid(unsafe_code)]`) procedural `48 kHz` interleaved stereo audio synthesizer for **BETONGOLD**, with zero external audio assets and zero codec dependencies.

## `tonband` (`=0.2.0`) Reuse

Every cue is synthesized deterministically on top of `tonband` DSP primitives:
- `tonband::dsp::oscillator::{LiteOscillator, Waveform}` (anti-aliased `PolyBLEP` / `PolyBLAMP` oscillators)
- `tonband::dsp::noise::LiteNoise` (seeded white noise & Paul Kellet 3-pole pink noise)
- `tonband::dsp::filter::{FilterType, LiteSvf}` (Cytomic TPT state-variable filters)
- `tonband::dsp::delay::{DelayLine, Interpolation}` (4-comb stereo Schroeder room reverb & dotted-eighth stereo echo)
- `tonband::dsp::drums::{KickSynth, HatSynth}` (minimal Berlin-lounge brush kick & closed hi-hat)
- `tonband::fast_math::{fast_exp, midi_note_to_freq, midi_note_to_freq_f32}`
- `tonband::game_audio::{StereoMasterStage, fast_tanh_pade76}` (DC block, `16.5 kHz` air rolloff, `LR4` sub-bass monoization, mono-safe stereo diffuser, and soft-knee limiting)

## Public API

- `SAMPLE_RATE_HZ: u32 = 48_000`
- `SoundCue` — all 30 canonical `snake_case` `AudioCue` variants from `docs/CONTRACTS.md` and `docs/CONTRACTS_V2.md` (`ALL`, `from_name(&str)`, `as_str(self)`, `is_looping(self)`)
- `StereoBuffer { pub sample_rate: u32, pub interleaved: Vec<f32> }` — strictly finite samples in `[-0.95, 0.95]`, with `frame_count()`, `duration_secs()`, and `measure_metrics()`
- `synthesize_cue(cue: SoundCue) -> StereoBuffer`
- `try_synthesize_by_name(name: &str) -> Result<StereoBuffer, AudioError>`
- `encode_wav_pcm16(buffer: &StereoBuffer) -> Result<Vec<u8>, AudioError>`

## Cue Catalog (30 Cues)

| Group | Cues | Notes |
| --- | --- | --- |
| Build & Economy (`sfx_core`) | `build_place`, `road_place`, `merge_block`, `rent_hike`, `rent_lower`, `upgrade_start`, `upgrade_done`, `demolish`, `coin_payout`, `ui_click`, `ui_error` | Smooth `sin^4` anti-click edge fades (`head_48_peak < 0.01`, `tail_48_peak < 0.01`) |
| Civic & Drama (`sfx_civic`) | `stamp_decree`, `gavel_win`, `gavel_lose`, `protest_whistle`, `police_siren`, `disaster_alert`, `pipe_burst`, `victory_fanfare`, `defeat_trombone` | Authentic `A4–D5` German *Tatütata*, Harmon-muted brass, rubber-stamp *THWUMP-CHAK* |
| Narrative & Diplomacy (`sfx_v2`) | `dilemma_pop`, `advisor_chime`, `rival_taunt`, `offshore_skim`, `raid_siren`, `undo_pop` | Paper-flick + marimba dyad, rotary double-ding, monocle-tink, Swiss vault dial, door knock + 2-tone pulse, reverse-zip undo |
| Ambience (`ambience`) | `ambience_city` (`4.0 s`, `-26 dBFS`), `ambience_rain` (`4.0 s`, `-24 dBFS`) | Equal-power crossfaded seamless stereo loops with preroll + master warmup |
| Music (`music`, `music_tense`) | `music_loop` (`16.0 s`, `-18 dBFS`), `music_tense` (`16.0 s`, `-18 dBFS`) | Phase-locked 8-bar (`32` beats = `120.0 BPM`) `A minor` stems (`Am -> Fmaj7 -> Dm9 -> E7 -> Am -> G6 -> Fmaj7 -> E7`) with additive tail-wrap reverb/echo and `seam == 0.000000` for seamless adaptive crossfade |

## Offline WAV Dump CLI

```bash
cargo run -p bg_audio --features cli --bin bg_audio_dump -- --out-dir /path/to/audio_qa
```

Writes all 30 `48 kHz` 16-bit PCM stereo `.wav` files and prints a JSON summary of `peak`, `rms_dbfs`, `dc_offset`, `loop_seam_delta`, and `stereo_diff_rms` to `stdout`.
