//! Tense `16.0 s` seamless Berlin minimal techno-noir adaptive loop (`120.0 BPM`).
//!
//! Phase-locked to the exact 8-bar (`768,000` frames) structure and `A minor` harmonic progression
//! of [`crate::SoundCue::MusicLoop`] (`Am -> Fmaj7 -> Dm9 -> E7 -> Am -> G6 -> Fmaj7 -> E7`) so
//! `web/src/audio.ts` can crossfade smoothly between calm and crisis stems at any instant.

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
        ms_to_frames, new_noise, new_osc, new_svf, pan_gains, sin_turns,
    },
    sfx_civic::{BrassNoteSpec, render_brass_note},
    sfx_core::{MalletStrikeSpec, render_mallet_strike},
};

/// Exact 16th-note duration (`125 ms` = `6,000` frames at `48 kHz`).
const STEP_FRAMES: usize = ms_to_frames(125);
/// Exact 8-bar loop length (`16.0 s` = `768,000` frames).
const LOOP_FRAMES: usize = ms_to_frames(16_000);
/// Additive ring-out tail wrapped seamlessly onto the loop head (`1.6 s`).
const TAIL_FRAMES: usize = ms_to_frames(1_600);

/// Bass root MIDI note per bar matching `music_loop`'s exact progression.
const BAR_ROOTS: [u8; 8] = [45, 41, 38, 40, 45, 43, 41, 40];

/// Brooding minor-cabaret chord voicings per bar (consonant with `music_loop`).
const TENSE_CHORDS: [[u8; 3]; 8] = [
    [57, 60, 64],
    [57, 60, 64],
    [57, 60, 64],
    [56, 59, 64],
    [57, 60, 64],
    [55, 59, 62],
    [57, 60, 64],
    [56, 62, 64],
];

/// Driving 16th-note Berlin minimal bassline octave offsets (`0` = rest, `1` = low, `2` = +oct).
const BASS_PATTERN: [u8; 16] = [1, 0, 1, 2, 1, 0, 1, 0, 1, 0, 2, 1, 0, 1, 2, 0];

/// 16th-note brush shaker velocity accents (`0.0..=1.0`).
const SHAKER_ACCENTS: [f32; 16] = [
    0.72, 0.36, 0.88, 0.44, 0.68, 0.34, 0.92, 0.50, 0.72, 0.38, 0.86, 0.46, 0.70, 0.40, 0.94, 0.54,
];

/// Renders the tight 4-on-the-floor minimal kick, closed offbeat hat, and 16th-note brush shaker.
fn render_tense_drums(canvas: &mut StereoCanvas) {
    let mut kick = KickSynth::new(SAMPLE_RATE_F32);
    let mut kick_lp = new_svf(FilterType::Lowpass, 295.0, 0.82);
    let mut hat = HatSynth::new(SAMPLE_RATE_F32, true);
    let mut hat_lp = new_svf(FilterType::Lowpass, 7_600.0, BUTTERWORTH_Q);
    let mut shaker_noise = new_noise(51_007);
    let mut shaker_bp = new_svf(FilterType::Bandpass, 5_800.0, 1.45);
    let hat_pan = pan_gains(0.28);
    let shaker_pan = pan_gains(-0.26);
    let mut kick_gain = 0.0_f32;
    let mut hat_gain = 0.0_f32;
    let mut shaker_env = 0.0_f32;
    let shaker_decay = 0.998_6_f32;

    for frame in 0..canvas.frames() {
        if frame < LOOP_FRAMES && frame.is_multiple_of(STEP_FRAMES) {
            let bar_step = (frame / STEP_FRAMES) % 16;
            if bar_step.is_multiple_of(4) {
                kick.trigger();
                kick_gain = if bar_step.is_multiple_of(8) {
                    0.30
                } else {
                    0.25
                };
            }
            if bar_step % 4 == 2 {
                hat.trigger();
                hat_gain = 0.34;
            }
            shaker_env = SHAKER_ACCENTS[bar_step] * 0.42;
        }
        shaker_env *= shaker_decay;
        let k_sig =
            kick_lp.process(kick.process_with_tone(0.42, 0.12, 1.0, 1.0, 0.18, 0.34)) * kick_gain;
        let h_sig = hat_lp.process(hat.process_with_tone(0.68, 0.04, 0.22, 0.62)) * hat_gain;
        let s_sig = shaker_bp.process(shaker_noise.process_sample()) * shaker_env;
        canvas.add_frame(
            frame,
            StereoSample {
                left: s_sig.mul_add(shaker_pan.left, h_sig.mul_add(hat_pan.left, k_sig)),
                right: s_sig.mul_add(shaker_pan.right, h_sig.mul_add(hat_pan.right, k_sig)),
            },
        );
    }
}

/// Renders the driving pulsing Berlin minimal techno-noir bassline.
fn render_tense_bass(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    for (bar, &root) in BAR_ROOTS.iter().enumerate() {
        let tension_lift = if bar == 3 || bar == 7 { 160.0_f32 } else { 0.0 };
        for (sub, &kind) in BASS_PATTERN.iter().enumerate() {
            if kind == 0 {
                continue;
            }
            let step = bar * 16 + sub;
            let start = step * STEP_FRAMES;
            let dur = ms_to_frames(if sub.is_multiple_of(4) { 128 } else { 98 });
            let end = (start + dur).min(total);
            let midi = if kind == 2 { root } else { root - 12 };
            let freq = midi_hz(midi.max(28));
            let accent = if sub.is_multiple_of(4) { 1.0 } else { 0.78 };
            let dur_s = frames_to_secs(dur);
            let mut osc_a = new_osc();
            let mut osc_b = new_osc();
            let mut lpf = new_svf(FilterType::Lowpass, 540.0 + tension_lift, 1.35);
            for frame in start..end {
                let rel = frame - start;
                let t_s = frames_to_secs(rel);
                if rel.trailing_zeros() >= 5 {
                    let pluck = attack_decay_env(t_s, 0.003, 0.052);
                    let cut = pluck.mul_add(460.0 + tension_lift, 195.0);
                    lpf.set_svf_q(cut, 1.35, FilterType::Lowpass, SAMPLE_RATE_F32);
                }
                let env = attack_decay_env(t_s, 0.004, 0.095) * gate_env(t_s, dur_s, 0.0, 0.018);
                let raw = osc_a.process_sample_hz(freq, Waveform::Saw).mul_add(
                    0.46,
                    osc_b.process_sample_hz(freq, Waveform::Triangle) * 0.54,
                );
                let sample = lpf.process(raw) * env * accent * 0.44;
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
}

/// Renders brooding muted minor cabaret brass stabs through a subtle stereo echo.
fn render_tense_brass(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    let mut bus = StereoCanvas::new(total);
    let stab_steps: [u8; 10] = [0, 10, 22, 32, 46, 54, 64, 78, 96, 118];
    for (idx, &step) in stab_steps.iter().enumerate() {
        let bar = usize::from(step) / 16;
        let chord = TENSE_CHORDS[bar];
        let is_turnaround = bar == 3 || bar == 7;
        let start = usize::from(step) * STEP_FRAMES;
        let base_pan = if idx.is_multiple_of(2) { -0.34 } else { 0.30 };
        for (voice, &note) in chord.iter().enumerate() {
            let v_offset = f32::from(u8::try_from(voice).unwrap_or(0)).mul_add(0.10, -0.10);
            render_brass_note(
                &mut bus,
                BrassNoteSpec {
                    start_frame: start,
                    duration_frames: ms_to_frames(if is_turnaround { 260 } else { 195 }),
                    midi_start: f32::from(note),
                    midi_end: if is_turnaround {
                        f32::from(note) - 0.22
                    } else {
                        f32::from(note)
                    },
                    attack_s: 0.016,
                    release_s: 0.068,
                    cutoff_peak_hz: if is_turnaround { 1_620.0 } else { 1_360.0 },
                    cutoff_base_hz: 560.0,
                    vibrato_hz: 5.2,
                    vibrato_semis: if is_turnaround { 0.10 } else { 0.03 },
                    gain: if is_turnaround { 0.38 } else { 0.32 },
                    pan: (base_pan + v_offset).clamp(-0.8, 0.8),
                    muted: true,
                },
            );
        }
    }
    let mut echo = StereoEcho::new(375, 250, 0.32, 0.26);
    for frame in 0..total {
        canvas.add_frame(frame, echo.process(bus.get_frame(frame)));
    }
}

/// Renders a dark breathing pad and a subtle ticking marimba ostinato (rising in bars 5–8).
fn render_tense_pad_and_pulse(canvas: &mut StereoCanvas) {
    let bar_frames = ms_to_frames(2_000);
    let chord_dur = ms_to_frames(2_200);
    let chord_dur_s = frames_to_secs(chord_dur);
    let total = canvas.frames();
    for (bar, chord) in TENSE_CHORDS.iter().enumerate() {
        let start = bar * bar_frames;
        let end = (start + chord_dur).min(total);
        for (voice, &note) in chord.iter().enumerate() {
            let freq = midi_hz(note);
            let pan = f32::from(u8::try_from(voice).unwrap_or(0)).mul_add(0.42, -0.42);
            let gains = pan_gains(pan);
            let mut osc_a = new_osc();
            let mut osc_b = new_osc();
            let mut lpf = new_svf(FilterType::Lowpass, 620.0, 0.82);
            for frame in start..end {
                let rel = frame - start;
                let t_s = frames_to_secs(rel);
                if rel.trailing_zeros() >= 6 {
                    let u = frame_ratio(rel, chord_dur);
                    let cut = sin_turns(u * 0.5).mul_add(340.0, 520.0);
                    lpf.set_svf_q(cut, 0.82, FilterType::Lowpass, SAMPLE_RATE_F32);
                }
                let env = gate_env(t_s, chord_dur_s, 0.32, 0.38);
                let raw = osc_a
                    .process_sample_hz(freq * 0.997_5, Waveform::Triangle)
                    .mul_add(
                        0.62,
                        osc_b.process_sample_hz(freq * 1.002_5, Waveform::Saw) * 0.38,
                    );
                canvas.add_panned(frame, lpf.process(raw) * env * 0.145, gains);
            }
        }
    }
    // Crisp ticking muted-marimba pulse for bars 1..8 (fuller in bars 5..8).
    let pedal: [u8; 4] = [76, 72, 76, 71];
    for step in (0_usize..128).step_by(2) {
        let bar = step / 16;
        if bar < 4 && !(step % 8 == 2 || step % 8 == 6) {
            continue;
        }
        let note = if bar == 3 || bar == 7 {
            pedal[(step / 2) % 4]
        } else if (step / 2).is_multiple_of(2) {
            76
        } else {
            69
        };
        let gain = if bar >= 4 { 0.34 } else { 0.22 };
        let pan = if (step / 2).is_multiple_of(2) {
            -0.30
        } else {
            0.28
        };
        render_mallet_strike(
            canvas,
            MalletStrikeSpec {
                start_frame: step * STEP_FRAMES,
                duration_frames: ms_to_frames(185),
                freq_hz: midi_hz(note),
                overtone_ratio: 4.0,
                overtone_gain: 0.24,
                decay_s: 0.068,
                overtone_decay_s: 0.014,
                gain,
                pan,
                lowpass_hz: 5_200.0,
            },
        );
    }
}

/// `music_tense`: synthesizes the complete `16.0 s` phase-locked crisis loop at `-18 dBFS` RMS.
pub(crate) fn music_tense() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(LOOP_FRAMES + TAIL_FRAMES);
    render_tense_pad_and_pulse(&mut canvas);
    render_tense_bass(&mut canvas);
    render_tense_drums(&mut canvas);
    render_tense_brass(&mut canvas);

    let mut reverb = RoomReverb::new(0.54, 2_800.0, 0.20);
    reverb.apply_in_place(&mut canvas);

    finalize_loop(
        &canvas,
        LoopMasterSpec {
            loop_frames: LOOP_FRAMES,
            overlap_frames: TAIL_FRAMES,
            preroll_frames: 0,
            target_rms_dbfs: -18.0,
            max_peak: 0.84,
            width_mix: 0.38,
            equal_power_crossfade: false,
        },
    )
}
