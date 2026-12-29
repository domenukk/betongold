//! Warm `16.0 s` seamless Berlin dusk/night Späti Jazz-Lounge loop (`120.0 BPM`).
//!
//! Phase-locked to the exact 8-bar (`768,000` frames) `A minor` harmonic cycle of
//! [`crate::SoundCue::MusicLoop`] and [`crate::SoundCue::MusicTense`]
//! (`Am9 -> Fmaj7 -> Dm9 -> E7 -> Am9 -> G6 -> Fmaj7 -> E7`) so `web/src/audio.ts` can crossfade
//! effortlessly between daytime cabaret, late-night Späti lounge, and crisis techno-noir.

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
};

const STEP_FRAMES: usize = ms_to_frames(125);
const LOOP_FRAMES: usize = ms_to_frames(16_000);
const TAIL_FRAMES: usize = ms_to_frames(1_600);

/// Lush 4-note electric-piano Rhodes voicings matching `music_loop`'s 8-bar progression.
const RHODES_CHORDS: [[u8; 4]; 8] = [
    [57, 60, 64, 71], // Am9
    [53, 57, 60, 64], // Fmaj7
    [50, 53, 57, 64], // Dm9
    [52, 56, 59, 62], // E7
    [57, 60, 64, 71], // Am9
    [55, 59, 62, 64], // G6
    [53, 57, 60, 64], // Fmaj7
    [52, 56, 62, 64], // E7sus/b9 feel
];

/// Deep warm sub-upright bass roots per bar.
const BAR_ROOTS: [u8; 8] = [45, 41, 38, 40, 45, 43, 41, 40];

/// Soulful late-night muted-trumpet/flugelhorn melody phrases `(step, midi, dur_ms, pan)`.
const NIGHT_MELODY: [(u8, u8, u16, f32); 14] = [
    (6, 76, 520, -0.22),
    (12, 72, 420, -0.18),
    (20, 69, 640, -0.14),
    (36, 74, 480, 0.20),
    (42, 72, 360, 0.16),
    (48, 71, 700, 0.10),
    (68, 76, 460, -0.24),
    (74, 79, 520, -0.18),
    (82, 76, 440, -0.12),
    (88, 74, 580, 0.14),
    (100, 72, 500, 0.22),
    (106, 69, 420, 0.18),
    (114, 71, 460, 0.08),
    (120, 68, 620, -0.08),
];

/// Renders warm stereo-tremolo electric piano chords across all 8 bars.
fn render_rhodes_chords(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    for (bar, chord) in RHODES_CHORDS.iter().enumerate() {
        // Two gentle comping hits per bar (beat 1 and syncopated "and" of beat 3).
        for &(sub_step, dur_ms, vel) in &[(0_usize, 1_150_u16, 0.92_f32), (10, 780, 0.68)] {
            let start = (bar * 16 + sub_step) * STEP_FRAMES;
            let dur = ms_to_frames(dur_ms);
            let end = (start + dur).min(total);
            let dur_s = frames_to_secs(dur);
            for (v_idx, &midi) in chord.iter().enumerate() {
                let freq = midi_hz(midi);
                let mut fund = new_osc();
                let mut overtone = new_osc();
                let mut tine = new_osc();
                let mut lp = new_svf(FilterType::Lowpass, 1_950.0, BUTTERWORTH_Q);
                let base_pan = f32::from(u8::try_from(v_idx).unwrap_or(0)).mul_add(0.22, -0.33);
                for frame in start..end {
                    let rel = frame - start;
                    let t_s = frames_to_secs(rel);
                    let body_env =
                        attack_decay_env(t_s, 0.012, 0.72) * gate_env(t_s, dur_s, 0.0, 0.11);
                    let tine_env = attack_decay_env(t_s, 0.004, 0.075);
                    let raw =
                        fund.process_sample_hz(freq, Waveform::Sine).mul_add(
                            0.74,
                            overtone.process_sample_hz(freq * 2.0, Waveform::Sine) * 0.14,
                        ) + tine.process_sample_hz(freq * 7.0, Waveform::Sine) * tine_env * 0.12;
                    let trem_phase = frame_ratio(frame, LOOP_FRAMES) * 24.0;
                    let pan = (base_pan + sin_turns(trem_phase) * 0.18).clamp(-0.75, 0.75);
                    let sample = lp.process(raw) * body_env * vel * 0.19;
                    canvas.add_panned(frame, sample, pan_gains(pan));
                }
            }
        }
    }
}

/// Renders a deep, velvet nocturnal upright-bass pulse with gentle fifth walks.
fn render_night_bass(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    for (bar, &root) in BAR_ROOTS.iter().enumerate() {
        let fifth = root.saturating_add(7);
        for &(sub_step, midi, dur_ms, gain) in &[
            (0_usize, root, 620_u16, 0.92_f32),
            (6, root, 340, 0.68),
            (10, fifth, 440, 0.78),
            (14, root.saturating_sub(2).max(34), 240, 0.64),
        ] {
            let start = (bar * 16 + sub_step) * STEP_FRAMES;
            let dur = ms_to_frames(dur_ms);
            let end = (start + dur).min(total);
            let dur_s = frames_to_secs(dur);
            let freq = midi_hz(midi);
            let mut osc_a = new_osc();
            let mut osc_b = new_osc();
            let mut lp = new_svf(FilterType::Lowpass, 340.0, 0.85);
            for frame in start..end {
                let rel = frame - start;
                let t_s = frames_to_secs(rel);
                let env = attack_decay_env(t_s, 0.008, 0.34) * gate_env(t_s, dur_s, 0.0, 0.045);
                let raw = osc_a.process_sample_hz(freq, Waveform::Sine).mul_add(
                    0.68,
                    osc_b.process_sample_hz(freq, Waveform::Triangle) * 0.32,
                );
                let s = lp.process(raw) * env * gain * 0.44;
                canvas.add_frame(frame, StereoSample { left: s, right: s });
            }
        }
    }
}

/// Renders velvet jazz brushes, soft heartbeat kick, and woody rim-clicks.
fn render_night_groove(canvas: &mut StereoCanvas) {
    let mut kick = KickSynth::new(SAMPLE_RATE_F32);
    let mut kick_lp = new_svf(FilterType::Lowpass, 210.0, 0.78);
    let mut hat = HatSynth::new(SAMPLE_RATE_F32, true);
    let mut hat_lp = new_svf(FilterType::Lowpass, 6_200.0, BUTTERWORTH_Q);
    let mut brush_noise = new_noise(92_411);
    let mut brush_bp = new_svf(FilterType::Bandpass, 4_600.0, 1.25);
    let hat_pan = pan_gains(0.32);
    let brush_pan = pan_gains(-0.30);
    let mut kick_gain = 0.0_f32;
    let mut hat_gain = 0.0_f32;
    let mut brush_env = 0.0_f32;

    for frame in 0..canvas.frames() {
        if frame < LOOP_FRAMES && frame.is_multiple_of(STEP_FRAMES) {
            let sub = (frame / STEP_FRAMES) % 16;
            if sub == 0 || sub == 10 {
                kick.trigger();
                kick_gain = if sub == 0 { 0.24 } else { 0.16 };
            }
            if sub == 4 || sub == 12 {
                hat.trigger();
                hat_gain = 0.24;
            }
            if sub.is_multiple_of(2) {
                brush_env = if sub % 4 == 2 { 0.34 } else { 0.20 };
            }
        }
        brush_env *= 0.998_8;
        let k =
            kick_lp.process(kick.process_with_tone(0.36, 0.10, 0.9, 0.9, 0.14, 0.30)) * kick_gain;
        let h = hat_lp.process(hat.process_with_tone(0.62, 0.05, 0.18, 0.56)) * hat_gain;
        let b = brush_bp.process(brush_noise.process_sample()) * brush_env;
        canvas.add_frame(
            frame,
            StereoSample {
                left: b.mul_add(brush_pan.left, h.mul_add(hat_pan.left, k)),
                right: b.mul_add(brush_pan.right, h.mul_add(hat_pan.right, k)),
            },
        );
    }
}

/// Renders soulful muted late-night Berlin horn phrases through a warm stereo dub echo.
fn render_night_horn(canvas: &mut StereoCanvas) {
    let total = canvas.frames();
    let mut bus = StereoCanvas::new(total);
    for &(step, midi, dur_ms, pan) in &NIGHT_MELODY {
        let note = f32::from(midi);
        render_brass_note(
            &mut bus,
            BrassNoteSpec {
                start_frame: usize::from(step) * STEP_FRAMES,
                duration_frames: ms_to_frames(dur_ms),
                midi_start: note,
                midi_end: note - 0.12,
                attack_s: 0.032,
                release_s: 0.110,
                cutoff_peak_hz: 1_280.0,
                cutoff_base_hz: 520.0,
                vibrato_hz: 4.8,
                vibrato_semis: 0.08,
                gain: 0.24,
                pan,
                muted: true,
            },
        );
    }
    let mut echo = StereoEcho::new(375, 250, 0.30, 0.26);
    for frame in 0..total {
        canvas.add_frame(frame, echo.process(bus.get_frame(frame)));
    }
}

/// `music_night`: synthesizes the complete `16.0 s` phase-locked Berlin Späti jazz-lounge loop.
pub(crate) fn music_night() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(LOOP_FRAMES + TAIL_FRAMES);
    render_rhodes_chords(&mut canvas);
    render_night_bass(&mut canvas);
    render_night_groove(&mut canvas);
    render_night_horn(&mut canvas);

    let mut reverb = RoomReverb::new(0.62, 2_400.0, 0.24);
    reverb.apply_in_place(&mut canvas);

    finalize_loop(
        &canvas,
        LoopMasterSpec {
            loop_frames: LOOP_FRAMES,
            overlap_frames: TAIL_FRAMES,
            preroll_frames: 0,
            target_rms_dbfs: -18.0,
            max_peak: 0.84,
            width_mix: 0.44,
            equal_power_crossfade: false,
        },
    )
}
