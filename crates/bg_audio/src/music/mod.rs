//! Charming, witty, non-fatiguing `16.0 s` seamless Berlin-minimal-meets-cabaret-marimba loop.
//!
//! Quantized to 8 exact bars of 4/4 (`32` beats = `16.0 s` at `120.0 BPM`, matching the feel of
//! `118 BPM` while guaranteeing an exact sample-aligned downbeat seam with zero rhythmic drift).
//! Reuses `tonband::dsp::drums::{KickSynth, HatSynth}`, `LiteOscillator`, `LiteSvf`, `DelayLine`
//! (via [`StereoEcho`] and [`RoomReverb`]), and `StereoMasterStage`.

use tonband::dsp::{
    drums::{HatSynth, KickSynth},
    filter::{BUTTERWORTH_Q, FilterType},
    oscillator::Waveform,
};

use crate::{
    StereoBuffer,
    dsp::{
        LoopMasterSpec, RoomReverb, SAMPLE_RATE_F32, StereoCanvas, StereoEcho, StereoSample,
        attack_decay_env, finalize_loop, frame_ratio, frames_to_secs, gate_env, midi_hz,
        ms_to_frames, new_osc, new_svf, pan_gains, sin_turns,
    },
    sfx_civic::{BrassNoteSpec, render_brass_note},
    sfx_core::{MalletStrikeSpec, render_mallet_strike},
};

/// Duration of one 16th-note step in milliseconds (`125 ms` -> `500 ms`/beat -> `2000 ms`/bar).
const STEP_MS: u16 = 125;
/// Exact 16th-note step duration in stereo frames (`6,000` frames at `48 kHz`).
const STEP_FRAMES: usize = ms_to_frames(STEP_MS);
/// Total 8-bar loop length (`16.0 s` = `768,000` frames).
const LOOP_FRAMES: usize = ms_to_frames(16_000);
/// Ring-out tail wrapped additively onto the loop head (`1.6 s`).
const TAIL_FRAMES: usize = ms_to_frames(1_600);

/// Single marimba melody event quantized to a 16th-note step inside `0..128`.
#[derive(Debug, Clone, Copy)]
struct MarimbaEvent {
    step: u8,
    midi: u8,
    accent: f32,
    pan: f32,
}

/// Single walking upright-bass event quantized to a 16th-note step inside `0..128`.
#[derive(Debug, Clone, Copy)]
struct BassEvent {
    step: u8,
    midi: u8,
    length_steps: u8,
    gain: f32,
}

/// 8-bar pad chord voicing (`Am9 -> Fmaj7 -> Dm9 -> E7 -> Am9 -> G6 -> Fmaj7 -> E7`).
const PAD_CHORDS: [[u8; 3]; 8] = [
    [60, 64, 71],
    [60, 64, 69],
    [60, 64, 69],
    [59, 64, 68],
    [60, 64, 71],
    [59, 64, 67],
    [57, 60, 64],
    [59, 62, 68],
];

/// Walking cabaret upright-bass line (with playful chromatic turnarounds into each bar).
const BASS_LINE: [BassEvent; 36] = [
    // Bar 1: Am9
    BassEvent {
        step: 0,
        midi: 45,
        length_steps: 4,
        gain: 0.92,
    },
    BassEvent {
        step: 4,
        midi: 48,
        length_steps: 4,
        gain: 0.78,
    },
    BassEvent {
        step: 8,
        midi: 52,
        length_steps: 4,
        gain: 0.84,
    },
    BassEvent {
        step: 12,
        midi: 47,
        length_steps: 2,
        gain: 0.76,
    },
    BassEvent {
        step: 14,
        midi: 42,
        length_steps: 2,
        gain: 0.70,
    },
    // Bar 2: Fmaj7
    BassEvent {
        step: 16,
        midi: 41,
        length_steps: 4,
        gain: 0.90,
    },
    BassEvent {
        step: 20,
        midi: 45,
        length_steps: 4,
        gain: 0.78,
    },
    BassEvent {
        step: 24,
        midi: 48,
        length_steps: 4,
        gain: 0.82,
    },
    BassEvent {
        step: 28,
        midi: 45,
        length_steps: 4,
        gain: 0.76,
    },
    // Bar 3: Dm9
    BassEvent {
        step: 32,
        midi: 38,
        length_steps: 4,
        gain: 0.90,
    },
    BassEvent {
        step: 36,
        midi: 41,
        length_steps: 4,
        gain: 0.78,
    },
    BassEvent {
        step: 40,
        midi: 45,
        length_steps: 4,
        gain: 0.82,
    },
    BassEvent {
        step: 44,
        midi: 41,
        length_steps: 2,
        gain: 0.74,
    },
    BassEvent {
        step: 46,
        midi: 39,
        length_steps: 2,
        gain: 0.70,
    },
    // Bar 4: E7
    BassEvent {
        step: 48,
        midi: 40,
        length_steps: 4,
        gain: 0.92,
    },
    BassEvent {
        step: 52,
        midi: 44,
        length_steps: 4,
        gain: 0.80,
    },
    BassEvent {
        step: 56,
        midi: 47,
        length_steps: 4,
        gain: 0.84,
    },
    BassEvent {
        step: 60,
        midi: 44,
        length_steps: 4,
        gain: 0.78,
    },
    // Bar 5: Am9
    BassEvent {
        step: 64,
        midi: 45,
        length_steps: 4,
        gain: 0.92,
    },
    BassEvent {
        step: 68,
        midi: 52,
        length_steps: 4,
        gain: 0.80,
    },
    BassEvent {
        step: 72,
        midi: 48,
        length_steps: 4,
        gain: 0.82,
    },
    BassEvent {
        step: 76,
        midi: 45,
        length_steps: 2,
        gain: 0.76,
    },
    BassEvent {
        step: 78,
        midi: 44,
        length_steps: 2,
        gain: 0.70,
    },
    // Bar 6: G6
    BassEvent {
        step: 80,
        midi: 43,
        length_steps: 4,
        gain: 0.90,
    },
    BassEvent {
        step: 84,
        midi: 47,
        length_steps: 4,
        gain: 0.78,
    },
    BassEvent {
        step: 88,
        midi: 50,
        length_steps: 4,
        gain: 0.82,
    },
    BassEvent {
        step: 92,
        midi: 47,
        length_steps: 4,
        gain: 0.76,
    },
    // Bar 7: Fmaj7
    BassEvent {
        step: 96,
        midi: 41,
        length_steps: 4,
        gain: 0.90,
    },
    BassEvent {
        step: 100,
        midi: 45,
        length_steps: 4,
        gain: 0.78,
    },
    BassEvent {
        step: 104,
        midi: 48,
        length_steps: 4,
        gain: 0.82,
    },
    BassEvent {
        step: 108,
        midi: 45,
        length_steps: 4,
        gain: 0.76,
    },
    // Bar 8: E7 turnaround
    BassEvent {
        step: 112,
        midi: 40,
        length_steps: 4,
        gain: 0.92,
    },
    BassEvent {
        step: 116,
        midi: 44,
        length_steps: 4,
        gain: 0.80,
    },
    BassEvent {
        step: 120,
        midi: 47,
        length_steps: 4,
        gain: 0.84,
    },
    BassEvent {
        step: 124,
        midi: 43,
        length_steps: 2,
        gain: 0.76,
    },
    BassEvent {
        step: 126,
        midi: 44,
        length_steps: 2,
        gain: 0.74,
    },
];

/// Playful, witty Berlin-cabaret marimba hook (call-and-response across 8 bars).
const MARIMBA_HOOK: [MarimbaEvent; 30] = [
    // Bar 1
    MarimbaEvent {
        step: 2,
        midi: 76,
        accent: 0.85,
        pan: -0.26,
    },
    MarimbaEvent {
        step: 6,
        midi: 72,
        accent: 0.74,
        pan: -0.18,
    },
    MarimbaEvent {
        step: 10,
        midi: 79,
        accent: 0.92,
        pan: -0.32,
    },
    MarimbaEvent {
        step: 14,
        midi: 76,
        accent: 0.78,
        pan: -0.20,
    },
    // Bar 2
    MarimbaEvent {
        step: 18,
        midi: 77,
        accent: 0.84,
        pan: -0.24,
    },
    MarimbaEvent {
        step: 22,
        midi: 76,
        accent: 0.72,
        pan: -0.14,
    },
    MarimbaEvent {
        step: 26,
        midi: 72,
        accent: 0.86,
        pan: -0.28,
    },
    // Bar 3
    MarimbaEvent {
        step: 34,
        midi: 74,
        accent: 0.86,
        pan: -0.22,
    },
    MarimbaEvent {
        step: 38,
        midi: 77,
        accent: 0.78,
        pan: -0.30,
    },
    MarimbaEvent {
        step: 42,
        midi: 81,
        accent: 0.94,
        pan: -0.16,
    },
    MarimbaEvent {
        step: 46,
        midi: 79,
        accent: 0.76,
        pan: -0.26,
    },
    // Bar 4
    MarimbaEvent {
        step: 50,
        midi: 76,
        accent: 0.82,
        pan: -0.20,
    },
    MarimbaEvent {
        step: 54,
        midi: 75,
        accent: 0.78,
        pan: -0.28,
    },
    MarimbaEvent {
        step: 58,
        midi: 76,
        accent: 0.88,
        pan: -0.18,
    },
    // Bar 5
    MarimbaEvent {
        step: 66,
        midi: 81,
        accent: 0.90,
        pan: -0.28,
    },
    MarimbaEvent {
        step: 70,
        midi: 79,
        accent: 0.76,
        pan: -0.18,
    },
    MarimbaEvent {
        step: 74,
        midi: 76,
        accent: 0.86,
        pan: -0.32,
    },
    MarimbaEvent {
        step: 78,
        midi: 72,
        accent: 0.72,
        pan: -0.22,
    },
    // Bar 6
    MarimbaEvent {
        step: 82,
        midi: 79,
        accent: 0.88,
        pan: -0.24,
    },
    MarimbaEvent {
        step: 86,
        midi: 76,
        accent: 0.74,
        pan: -0.14,
    },
    MarimbaEvent {
        step: 90,
        midi: 74,
        accent: 0.84,
        pan: -0.28,
    },
    MarimbaEvent {
        step: 94,
        midi: 76,
        accent: 0.76,
        pan: -0.20,
    },
    // Bar 7
    MarimbaEvent {
        step: 98,
        midi: 77,
        accent: 0.88,
        pan: -0.26,
    },
    MarimbaEvent {
        step: 102,
        midi: 76,
        accent: 0.76,
        pan: -0.16,
    },
    MarimbaEvent {
        step: 106,
        midi: 72,
        accent: 0.86,
        pan: -0.30,
    },
    MarimbaEvent {
        step: 110,
        midi: 71,
        accent: 0.72,
        pan: -0.22,
    },
    // Bar 8
    MarimbaEvent {
        step: 114,
        midi: 76,
        accent: 0.86,
        pan: -0.24,
    },
    MarimbaEvent {
        step: 118,
        midi: 74,
        accent: 0.78,
        pan: -0.18,
    },
    MarimbaEvent {
        step: 122,
        midi: 72,
        accent: 0.82,
        pan: -0.28,
    },
    MarimbaEvent {
        step: 126,
        midi: 71,
        accent: 0.74,
        pan: -0.20,
    },
];

/// Renders minimal Berlin-lounge brush kick and closed hi-hat using `tonband::dsp::drums`.
fn render_drums(canvas: &mut StereoCanvas) {
    let mut kick = KickSynth::new(SAMPLE_RATE_F32);
    let mut kick_lp = new_svf(FilterType::Lowpass, 240.0, 0.78);
    let mut hat = HatSynth::new(SAMPLE_RATE_F32, true);
    let mut hat_lp = new_svf(FilterType::Lowpass, 6_800.0, BUTTERWORTH_Q);
    let mut hat_gain = 0.0_f32;
    let mut kick_gain = 0.0_f32;
    let hat_pan = pan_gains(0.24);
    let total = canvas.frames();

    for frame in 0..total {
        if frame < LOOP_FRAMES && frame.is_multiple_of(STEP_FRAMES) {
            let step = frame / STEP_FRAMES;
            let bar_step = step % 16;
            if bar_step.is_multiple_of(4) {
                kick.trigger();
                kick_gain = if bar_step.is_multiple_of(8) {
                    0.32
                } else {
                    0.24
                };
            }
            if bar_step % 4 == 2 {
                hat.trigger();
                hat_gain = 0.28;
            } else if bar_step == 7 || bar_step == 15 {
                hat.trigger();
                hat_gain = 0.14;
            }
        }
        let k_raw = kick.process_with_tone(0.38, 0.14, 1.0, 1.0, 0.12, 0.28);
        let k_warm = kick_lp.process(k_raw) * kick_gain;
        let h_raw = hat.process_with_tone(0.62, 0.05, 0.18, 0.56);
        let h_soft = hat_lp.process(h_raw) * hat_gain;
        canvas.add_frame(
            frame,
            StereoSample {
                left: h_soft.mul_add(hat_pan.left, k_warm),
                right: h_soft.mul_add(hat_pan.right, k_warm),
            },
        );
    }
}

/// Renders warm plucked upright-bass notes into `canvas`.
fn render_upright_bass(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    for ev in &BASS_LINE {
        let start = usize::from(ev.step) * STEP_FRAMES;
        let dur = usize::from(ev.length_steps) * STEP_FRAMES;
        let end = (start + dur).min(total);
        let freq = midi_hz(ev.midi);
        let dur_s = frames_to_secs(dur);
        let mut osc_a = new_osc();
        let mut osc_b = new_osc();
        let mut lpf = new_svf(FilterType::Lowpass, 520.0, 0.88);
        for frame in start..end {
            let rel = frame - start;
            let t_s = frames_to_secs(rel);
            if rel.trailing_zeros() >= 5 {
                let pluck = attack_decay_env(t_s, 0.004, 0.075);
                lpf.set_svf_q(
                    pluck.mul_add(440.0, 180.0),
                    0.88,
                    FilterType::Lowpass,
                    SAMPLE_RATE_F32,
                );
            }
            let env = attack_decay_env(t_s, 0.007, 0.28) * gate_env(t_s, dur_s, 0.0, 0.032);
            let raw = osc_a
                .process_sample_hz(freq, Waveform::Triangle)
                .mul_add(0.72, osc_b.process_sample_hz(freq, Waveform::Sine) * 0.28);
            let sample = lpf.process(raw) * env * ev.gain * 0.40;
            canvas.add_frame(
                frame,
                StereoSample {
                    left: sample,
                    right: sample,
                },
            );
        }
    }
}

/// Renders the jaunty rosewood marimba melody with a subtle dotted-eighth stereo echo.
fn render_marimba(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    let mut bus = StereoCanvas::new(total);
    for ev in &MARIMBA_HOOK {
        render_mallet_strike(
            &mut bus,
            MalletStrikeSpec {
                start_frame: usize::from(ev.step) * STEP_FRAMES,
                duration_frames: ms_to_frames(380),
                freq_hz: midi_hz(ev.midi),
                overtone_ratio: 4.0,
                overtone_gain: 0.28,
                decay_s: 0.125,
                overtone_decay_s: 0.022,
                gain: 0.58 * ev.accent,
                pan: ev.pan * 1.35,
                lowpass_hz: 6_400.0,
            },
        );
    }
    let mut echo = StereoEcho::new(375, 250, 0.28, 0.24);
    for frame in 0..total {
        let wet = echo.process(bus.get_frame(frame));
        canvas.add_frame(frame, wet);
    }
}

/// Renders sparse cheeky muted-brass offbeat stabs on the right side of the stereo image.
fn render_brass_stabs(canvas: &mut StereoCanvas) {
    let stab_steps: [u8; 8] = [6, 14, 38, 54, 70, 86, 102, 118];
    for (idx, &step) in stab_steps.iter().enumerate() {
        let bar = usize::from(step) / 16;
        let chord = PAD_CHORDS[bar];
        let start = usize::from(step) * STEP_FRAMES;
        for (voice, &note) in chord.iter().enumerate() {
            let pan = 0.22 + f32::from(u8::try_from(voice).unwrap_or(0)) * 0.12;
            let accent = if idx.is_multiple_of(2) { 0.20 } else { 0.16 };
            render_brass_note(
                canvas,
                BrassNoteSpec {
                    start_frame: start,
                    duration_frames: ms_to_frames(175),
                    midi_start: f32::from(note) - 0.10,
                    midi_end: f32::from(note),
                    attack_s: 0.014,
                    release_s: 0.055,
                    cutoff_peak_hz: 1_520.0,
                    cutoff_base_hz: 640.0,
                    vibrato_hz: 0.0,
                    vibrato_semis: 0.0,
                    gain: accent,
                    pan,
                    muted: true,
                },
            );
        }
    }
}

/// Renders a warm, airy, gently breathing low-passed pad with zero harsh buzz or stuck drone.
fn render_warm_pad(canvas: &mut StereoCanvas) {
    let bar_frames = ms_to_frames(2_000);
    let chord_dur = ms_to_frames(2_250);
    let chord_dur_s = frames_to_secs(chord_dur);
    let total = canvas.frames();
    for (bar, chord) in PAD_CHORDS.iter().enumerate() {
        let start = bar * bar_frames;
        let end = (start + chord_dur).min(total);
        for (voice, &note) in chord.iter().enumerate() {
            let freq = midi_hz(note);
            let pan = -0.38 + f32::from(u8::try_from(voice).unwrap_or(0)) * 0.38;
            let gains = pan_gains(pan);
            let mut osc_a = new_osc();
            let mut osc_b = new_osc();
            let mut lpf = new_svf(FilterType::Lowpass, 860.0, 0.72);
            for frame in start..end {
                let rel = frame - start;
                let t_s = frames_to_secs(rel);
                if rel.trailing_zeros() >= 6 {
                    let u = frame_ratio(rel, chord_dur);
                    let cut = sin_turns(u * 0.5).mul_add(240.0, 740.0);
                    lpf.set_svf_q(cut, 0.72, FilterType::Lowpass, SAMPLE_RATE_F32);
                }
                let env = gate_env(t_s, chord_dur_s, 0.34, 0.42);
                let raw = osc_a
                    .process_sample_hz(freq * 0.998_5, Waveform::Triangle)
                    .mul_add(
                        0.55,
                        osc_b.process_sample_hz(freq * 1.001_5, Waveform::Sine) * 0.45,
                    );
                canvas.add_panned(frame, lpf.process(raw) * env * 0.12, gains);
            }
        }
    }
}

/// `music_loop`: synthesizes the complete `16.0 s` seamless stereo loop at `-18 dBFS` RMS.
pub(crate) fn music_loop() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(LOOP_FRAMES + TAIL_FRAMES);
    render_warm_pad(&mut canvas);
    render_upright_bass(&mut canvas);
    render_drums(&mut canvas);
    render_marimba(&mut canvas);
    render_brass_stabs(&mut canvas);

    let mut reverb = RoomReverb::new(0.58, 3_200.0, 0.22);
    reverb.apply_in_place(&mut canvas);

    finalize_loop(
        &canvas,
        LoopMasterSpec {
            loop_frames: LOOP_FRAMES,
            overlap_frames: TAIL_FRAMES,
            preroll_frames: 0,
            target_rms_dbfs: -18.0,
            max_peak: 0.78,
            width_mix: 0.36,
            equal_power_crossfade: false,
        },
    )
}
