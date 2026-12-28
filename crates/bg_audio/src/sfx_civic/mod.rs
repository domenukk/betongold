//! Satirical Berlin civic, courtroom, alert, and fanfare one-shot sound effects.

use tonband::dsp::{
    filter::{BUTTERWORTH_Q, FilterType},
    oscillator::Waveform,
};

use crate::{
    StereoBuffer,
    dsp::{
        NoiseBurstSpec, OneshotMasterSpec, PinkNoise, RoomReverb, SAMPLE_RATE_F32, StereoCanvas,
        ToneBurstSpec, attack_decay_env, finalize_oneshot, frame_ratio, frames_to_secs, gate_env,
        midi_hz, midi_hz_f32, ms_to_frames, new_osc, new_svf, pan_gains, render_noise_burst,
        render_tone_burst, sin_turns,
    },
    sfx_core::{MalletStrikeSpec, render_mallet_strike},
};

/// Parameters for a warm or Harmon-muted brass note.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BrassNoteSpec {
    /// Onset frame index.
    pub(crate) start_frame: usize,
    /// Note duration in frames.
    pub(crate) duration_frames: usize,
    /// Starting MIDI note (fractional allowed for pitch bend).
    pub(crate) midi_start: f32,
    /// Ending MIDI note for comedic scoop or slide.
    pub(crate) midi_end: f32,
    /// Attack time in seconds.
    pub(crate) attack_s: f32,
    /// Release time in seconds.
    pub(crate) release_s: f32,
    /// Peak filter cutoff in Hz.
    pub(crate) cutoff_peak_hz: f32,
    /// Resting filter cutoff in Hz.
    pub(crate) cutoff_base_hz: f32,
    /// Vibrato rate in Hz.
    pub(crate) vibrato_hz: f32,
    /// Vibrato depth in semitones.
    pub(crate) vibrato_semis: f32,
    /// Peak linear gain.
    pub(crate) gain: f32,
    /// Stereo pan in `[-1.0, 1.0]`.
    pub(crate) pan: f32,
    /// Enables nasal bandpass mute tone when `true`, warm lowpass when `false`.
    pub(crate) muted: bool,
}

/// Renders a punchy satirical cabaret/muted-brass note using dual `LiteOscillator`s and `LiteSvf`.
pub(crate) fn render_brass_note(canvas: &mut StereoCanvas, spec: BrassNoteSpec) {
    let mut osc_a = new_osc();
    let mut osc_b = new_osc();
    let filter_kind = if spec.muted {
        FilterType::Bandpass
    } else {
        FilterType::Lowpass
    };
    let q = if spec.muted { 2.4 } else { 1.15 };
    let mut svf = new_svf(filter_kind, spec.cutoff_base_hz, q);
    let gains = pan_gains(spec.pan);
    let dur_s = frames_to_secs(spec.duration_frames);
    let end = spec
        .start_frame
        .saturating_add(spec.duration_frames)
        .min(canvas.frames());
    for frame in spec.start_frame..end {
        let rel = frame - spec.start_frame;
        let t_s = frames_to_secs(rel);
        let u = frame_ratio(rel, spec.duration_frames);
        let env = gate_env(t_s, dur_s, spec.attack_s, spec.release_s);
        let wah = attack_decay_env(t_s, spec.attack_s.max(0.015), (dur_s * 0.45).max(0.08));
        if rel.trailing_zeros() >= 4 {
            let cut = (spec.cutoff_peak_hz - spec.cutoff_base_hz).mul_add(wah, spec.cutoff_base_hz);
            svf.set_svf_q(cut, q, filter_kind, SAMPLE_RATE_F32);
        }
        let vib = sin_turns(t_s * spec.vibrato_hz) * spec.vibrato_semis * (u * 1.4).min(1.0);
        let midi = (spec.midi_end - spec.midi_start).mul_add(u * u, spec.midi_start) + vib;
        let freq = midi_hz_f32(midi);
        let raw = osc_a.process_sample_hz(freq, Waveform::Saw).mul_add(
            0.58,
            osc_b.process_sample_hz(freq * 1.004, Waveform::Triangle) * 0.42,
        );
        let shaped = svf.process(raw) * env * spec.gain;
        canvas.add_panned(frame, shaped, gains);
    }
}

/// Renders a resonant courtroom wooden gavel strike.
fn render_gavel_bang(canvas: &mut StereoCanvas, start_ms: u16, gain: f32, pan: f32) {
    let start = ms_to_frames(start_ms);
    render_tone_burst(
        canvas,
        ToneBurstSpec {
            start_frame: start,
            duration_frames: ms_to_frames(180),
            freq_start_hz: 195.0,
            freq_end_hz: 82.0,
            pitch_tau_s: 0.018,
            attack_s: 0.002,
            decay_s: 0.048,
            waveform: Waveform::Sine,
            gain: 0.92 * gain,
            pan,
        },
    );
    let modes = [265.0_f32, 490.0, 910.0, 1_540.0];
    let amps = [0.46_f32, 0.38, 0.24, 0.14];
    let decays = [0.055_f32, 0.036, 0.022, 0.014];
    for idx in 0..4 {
        render_tone_burst(
            canvas,
            ToneBurstSpec {
                start_frame: start,
                duration_frames: ms_to_frames(150),
                freq_start_hz: modes[idx],
                freq_end_hz: modes[idx] * 0.96,
                pitch_tau_s: 0.014,
                attack_s: 0.001_5,
                decay_s: decays[idx],
                waveform: Waveform::Triangle,
                gain: amps[idx] * gain,
                pan,
            },
        );
    }
    render_noise_burst(
        canvas,
        NoiseBurstSpec {
            start_frame: start,
            duration_frames: ms_to_frames(55),
            seed: 9_000 + u32::from(start_ms),
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 2_200.0,
            cutoff_end_hz: 800.0,
            q: 1.5,
            attack_s: 0.001_5,
            decay_s: 0.012,
            gain: 0.56 * gain,
            pan,
            pink: false,
        },
    );
}

/// `stamp_decree`: heavy bureaucratic German rubber-stamp *THWUMP-CHAK* + tiny smug chord (`0.45 s`).
pub(crate) fn stamp_decree() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(450));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(5),
            duration_frames: ms_to_frames(140),
            freq_start_hz: 128.0,
            freq_end_hz: 42.0,
            pitch_tau_s: 0.024,
            attack_s: 0.003,
            decay_s: 0.042,
            waveform: Waveform::Sine,
            gain: 1.05,
            pan: -0.06,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(6),
            duration_frames: ms_to_frames(65),
            seed: 10_009,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 580.0,
            cutoff_end_hz: 240.0,
            q: 1.2,
            attack_s: 0.002,
            decay_s: 0.018,
            gain: 0.68,
            pan: -0.06,
            pink: true,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(88),
            duration_frames: ms_to_frames(60),
            seed: 10_037,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 3_100.0,
            cutoff_end_hz: 1_450.0,
            q: 2.0,
            attack_s: 0.001_5,
            decay_s: 0.014,
            gain: 0.58,
            pan: 0.14,
            pink: false,
        },
    );
    let chord: [u8; 3] = [60, 64, 67];
    let pans = [-0.22_f32, 0.0, 0.22];
    for idx in 0..3 {
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(158 + u16::try_from(idx * 14).unwrap_or(0)),
                duration_frames: ms_to_frames(240),
                midi_start: f32::from(chord[idx]) - 0.25,
                midi_end: f32::from(chord[idx]),
                attack_s: 0.012,
                release_s: 0.11,
                cutoff_peak_hz: 1_450.0,
                cutoff_base_hz: 720.0,
                vibrato_hz: 0.0,
                vibrato_semis: 0.0,
                gain: 0.34,
                pan: pans[idx],
                muted: true,
            },
        );
    }
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.85,
            width_mix: 0.26,
            fade_in_frames: 210,
            fade_out_frames: 720,
        },
    )
}

/// `gavel_win`: resonant dual courtroom gavel *BANG-BANG* + jaunty brass flourish (`0.90 s`).
pub(crate) fn gavel_win() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(900));
    render_gavel_bang(&mut canvas, 6, 0.92, -0.10);
    render_gavel_bang(&mut canvas, 190, 1.0, 0.08);
    let notes = [67.0_f32, 71.0, 74.0, 79.0];
    let starts: [u16; 4] = [360, 440, 520, 600];
    let durs: [u16; 4] = [95, 95, 95, 255];
    for idx in 0..4 {
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: notes[idx] - 0.15,
                midi_end: notes[idx],
                attack_s: 0.012,
                release_s: 0.045,
                cutoff_peak_hz: 2_600.0,
                cutoff_base_hz: 980.0,
                vibrato_hz: 5.5,
                vibrato_semis: if idx == 3 { 0.14 } else { 0.0 },
                gain: if idx == 3 { 0.62 } else { 0.48 },
                pan: -0.18 + f32::from(u8::try_from(idx).unwrap_or(0)) * 0.14,
                muted: false,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.56, 3_600.0, 0.30);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.86,
            width_mix: 0.34,
            fade_in_frames: 210,
            fade_out_frames: 1_100,
        },
    )
}

/// `gavel_lose`: resonant gavel *BANG* + dry comedic muted-brass minor dip (`0.85 s`).
pub(crate) fn gavel_lose() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(850));
    render_gavel_bang(&mut canvas, 6, 1.0, 0.0);
    let notes = [67.0_f32, 66.0, 65.0, 63.0];
    let starts: [u16; 4] = [225, 345, 465, 585];
    let durs: [u16; 4] = [130, 130, 130, 235];
    for idx in 0..4 {
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: notes[idx],
                midi_end: if idx == 3 {
                    notes[idx] - 0.55
                } else {
                    notes[idx] - 0.12
                },
                attack_s: 0.014,
                release_s: 0.06,
                cutoff_peak_hz: 1_450.0,
                cutoff_base_hz: 620.0,
                vibrato_hz: 5.0,
                vibrato_semis: if idx == 3 { 0.18 } else { 0.04 },
                gain: 0.72,
                pan: 0.12 - f32::from(u8::try_from(idx).unwrap_or(0)) * 0.08,
                muted: true,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.38, 2_400.0, 0.18);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.82,
            width_mix: 0.24,
            fade_in_frames: 210,
            fade_out_frames: 1_050,
        },
    )
}

/// `protest_whistle`: twin-trill whistle + distant muffled crowd cheer swell (`0.70 s`).
pub(crate) fn protest_whistle() -> StereoBuffer {
    let total = ms_to_frames(700);
    let mut canvas = StereoCanvas::new(total);
    let bursts: [u16; 2] = [18, 325];
    let lens: [u16; 2] = [255, 295];
    let mut osc = new_osc();
    let mut osc_hi = new_osc();
    let mut lpf = new_svf(FilterType::Lowpass, 5_600.0, BUTTERWORTH_Q);
    let w_gains = pan_gains(-0.18);
    for idx in 0..2 {
        let start = ms_to_frames(bursts[idx]);
        let dur = ms_to_frames(lens[idx]);
        let dur_s = frames_to_secs(dur);
        let end = (start + dur).min(total);
        for frame in start..end {
            let t_s = frames_to_secs(frame - start);
            let env = gate_env(t_s, dur_s, 0.018, 0.036);
            let trill = sin_turns(t_s * 36.0);
            let freq = trill.mul_add(115.0, 2_780.0);
            let am = trill.mul_add(0.28, 0.72);
            let sig = osc.process_sample_hz(freq, Waveform::Sine).mul_add(
                0.84,
                osc_hi.process_sample_hz(freq * 1.98, Waveform::Sine) * 0.16,
            );
            canvas.add_panned(frame, lpf.process(sig) * env * am * 0.56, w_gains);
        }
    }
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(40),
            duration_frames: ms_to_frames(620),
            seed: 12_007,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 520.0,
            cutoff_end_hz: 960.0,
            q: 1.6,
            attack_s: 0.18,
            decay_s: 0.28,
            gain: 0.42,
            pan: 0.28,
            pink: true,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(60),
            duration_frames: ms_to_frames(600),
            seed: 12_041,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 1_250.0,
            cutoff_end_hz: 1_850.0,
            q: 2.0,
            attack_s: 0.20,
            decay_s: 0.26,
            gain: 0.26,
            pan: -0.32,
            pink: true,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.76,
            width_mix: 0.36,
            fade_in_frames: 240,
            fade_out_frames: 1_200,
        },
    )
}

/// `police_siren`: classic German two-tone *Tatütata* (`A4–D5`) brief 2-cycle motif (`1.20 s`).
pub(crate) fn police_siren() -> StereoBuffer {
    let total = ms_to_frames(1_200);
    let mut canvas = StereoCanvas::new(total);
    let mut osc_a = new_osc();
    let mut osc_b = new_osc();
    let mut svf = new_svf(FilterType::Bandpass, 1_150.0, 1.35);
    let mut lpf = new_svf(FilterType::Lowpass, 2_800.0, BUTTERWORTH_Q);
    let step_frames = ms_to_frames(280);
    let total_s = frames_to_secs(total);
    let mut smooth_hz = 440.0_f32;
    for frame in 0..total {
        let t_s = frames_to_secs(frame);
        let cycle_idx = frame / step_frames;
        let target_hz = if cycle_idx.is_multiple_of(2) {
            440.0
        } else {
            587.33
        };
        smooth_hz += (target_hz - smooth_hz) * 0.008;
        let env = gate_env(t_s, total_s, 0.045, 0.14);
        let raw = osc_a.process_sample_hz(smooth_hz, Waveform::Saw).mul_add(
            0.55,
            osc_b.process_sample_hz(smooth_hz, Waveform::Square) * 0.45,
        );
        let horn = lpf.process(svf.process(raw).mul_add(0.65, raw * 0.35));
        let pan = frame_ratio(frame, total).mul_add(0.70, -0.35);
        canvas.add_panned(frame, horn * env * 0.58, pan_gains(pan));
    }
    let mut reverb = RoomReverb::new(0.54, 2_600.0, 0.28);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.74,
            width_mix: 0.36,
            fade_in_frames: 360,
            fade_out_frames: 1_800,
        },
    )
}

/// `disaster_alert`: dramatic witty news-bulletin teleprinter/vibraphone 4-note sting (`0.95 s`).
pub(crate) fn disaster_alert() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(950));
    for idx in 0..10_u16 {
        let onset = 10 + idx * 42;
        render_noise_burst(
            &mut canvas,
            NoiseBurstSpec {
                start_frame: ms_to_frames(onset),
                duration_frames: ms_to_frames(24),
                seed: 14_000 + u32::from(idx),
                filter_type: FilterType::Bandpass,
                cutoff_start_hz: 3_600.0,
                cutoff_end_hz: 2_400.0,
                q: 3.0,
                attack_s: 0.001,
                decay_s: 0.005,
                gain: 0.28,
                pan: if idx.is_multiple_of(2) { -0.24 } else { 0.24 },
                pink: false,
            },
        );
    }
    let motif: [u8; 4] = [69, 76, 77, 72];
    let starts: [u16; 4] = [40, 210, 380, 550];
    let pans = [-0.28_f32, 0.14, -0.10, 0.26];
    for idx in 0..4 {
        let start = ms_to_frames(starts[idx]);
        let dur = ms_to_frames(if idx == 3 { 380 } else { 290 });
        render_vibraphone_note(
            &mut canvas,
            start,
            dur,
            midi_hz(motif[idx]),
            0.62,
            pans[idx],
        );
    }
    let mut reverb = RoomReverb::new(0.58, 4_200.0, 0.30);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.80,
            width_mix: 0.34,
            fade_in_frames: 210,
            fade_out_frames: 1_200,
        },
    )
}

/// Renders a warm vibraphone tone with subtle `6 Hz` motor tremolo.
fn render_vibraphone_note(
    canvas: &mut StereoCanvas,
    start: usize,
    dur: usize,
    freq_hz: f32,
    gain: f32,
    pan: f32,
) {
    let mut osc_a = new_osc();
    let mut osc_b = new_osc();
    let gains = pan_gains(pan);
    let dur_s = frames_to_secs(dur);
    let end = (start + dur).min(canvas.frames());
    for frame in start..end {
        let t_s = frames_to_secs(frame - start);
        let env = attack_decay_env(t_s, 0.004, 0.20) * gate_env(t_s, dur_s, 0.0, 0.03);
        let trem = sin_turns(t_s * 6.0).mul_add(0.18, 0.82);
        let s1 = osc_a.process_sample_hz(freq_hz, Waveform::Sine);
        let s2 = osc_b.process_sample_hz(freq_hz * 4.0, Waveform::Sine)
            * attack_decay_env(t_s, 0.002, 0.035)
            * 0.22;
        canvas.add_panned(frame, (s1 + s2) * env * trem * gain, gains);
    }
}

/// `pipe_burst`: punchy metallic pop + pressurized hissing steam burst (`0.75 s`).
pub(crate) fn pipe_burst() -> StereoBuffer {
    let total = ms_to_frames(750);
    let mut canvas = StereoCanvas::new(total);
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(150),
            freq_start_hz: 165.0,
            freq_end_hz: 48.0,
            pitch_tau_s: 0.022,
            attack_s: 0.003,
            decay_s: 0.038,
            waveform: Waveform::Sine,
            gain: 0.90,
            pan: -0.05,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(5),
            duration_frames: ms_to_frames(220),
            freq_hz: 640.0,
            overtone_ratio: 2.31,
            overtone_gain: 0.65,
            decay_s: 0.048,
            overtone_decay_s: 0.020,
            gain: 0.72,
            pan: 0.05,
            lowpass_hz: 9_000.0,
        },
    );
    let mut pink_l = PinkNoise::new(15_013);
    let mut pink_r = PinkNoise::new(15_077);
    let mut bp_l = new_svf(FilterType::Bandpass, 2_800.0, 1.3);
    let mut bp_r = new_svf(FilterType::Bandpass, 3_400.0, 1.5);
    let start = ms_to_frames(16);
    let dur = total - start;
    let dur_s = frames_to_secs(dur);
    for frame in start..total {
        let rel = frame - start;
        let t_s = frames_to_secs(rel);
        let u = frame_ratio(rel, dur);
        if rel.trailing_zeros() >= 5 {
            let cut = if u < 0.25 {
                (u * 4.0).mul_add(2_600.0, 2_200.0)
            } else {
                ((u - 0.25) / 0.75).mul_add(-3_100.0, 4_800.0)
            };
            bp_l.set_svf_q(cut, 1.25, FilterType::Bandpass, SAMPLE_RATE_F32);
            bp_r.set_svf_q(cut * 1.16, 1.45, FilterType::Bandpass, SAMPLE_RATE_F32);
        }
        let bubble = sin_turns(t_s * 14.0).mul_add(0.12, 0.88);
        let env = attack_decay_env(t_s, 0.018, 0.26) * gate_env(t_s, dur_s, 0.0, 0.09);
        let idx = frame * 2;
        canvas.data[idx] =
            (bp_l.process(pink_l.next_sample()) * env * bubble).mul_add(2.15, canvas.data[idx]);
        canvas.data[idx + 1] =
            (bp_r.process(pink_r.next_sample()) * env * bubble).mul_add(2.15, canvas.data[idx + 1]);
    }
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.82,
            width_mix: 0.34,
            fade_in_frames: 210,
            fade_out_frames: 1_200,
        },
    )
}

/// `victory_fanfare`: cheeky triumphant Tropico-meets-Berlin-cabaret brass+synth fanfare (`2.40 s`).
pub(crate) fn victory_fanfare() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(2_400));
    let melody: [u8; 9] = [67, 72, 76, 79, 78, 79, 81, 83, 84];
    let harm: [u8; 9] = [64, 67, 72, 76, 74, 76, 76, 79, 79];
    let starts: [u16; 9] = [30, 175, 320, 480, 740, 880, 1_020, 1_160, 1_310];
    let durs: [u16; 9] = [130, 130, 145, 220, 125, 125, 125, 135, 960];
    for idx in 0..9 {
        let is_final = idx == 8;
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: f32::from(melody[idx]) - 0.14,
                midi_end: f32::from(melody[idx]),
                attack_s: 0.015,
                release_s: if is_final { 0.24 } else { 0.04 },
                cutoff_peak_hz: if is_final { 3_400.0 } else { 2_650.0 },
                cutoff_base_hz: 1_050.0,
                vibrato_hz: 5.8,
                vibrato_semis: if is_final || idx == 3 { 0.14 } else { 0.03 },
                gain: if is_final { 0.44 } else { 0.38 },
                pan: -0.22,
                muted: false,
            },
        );
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: f32::from(harm[idx]),
                midi_end: f32::from(harm[idx]),
                attack_s: 0.016,
                release_s: if is_final { 0.24 } else { 0.04 },
                cutoff_peak_hz: 2_300.0,
                cutoff_base_hz: 880.0,
                vibrato_hz: 5.4,
                vibrato_semis: if is_final { 0.10 } else { 0.0 },
                gain: 0.28,
                pan: 0.24,
                muted: false,
            },
        );
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(320),
                freq_hz: midi_hz(melody[idx]),
                overtone_ratio: 4.0,
                overtone_gain: 0.24,
                decay_s: 0.12,
                overtone_decay_s: 0.024,
                gain: 0.26,
                pan: 0.36 - f32::from(u8::try_from(idx).unwrap_or(0)) * 0.08,
                lowpass_hz: 6_200.0,
            },
        );
    }
    let bass_notes: [u8; 5] = [48, 43, 45, 43, 48];
    let bass_starts: [u16; 5] = [30, 480, 880, 1_160, 1_310];
    let bass_durs: [u16; 5] = [380, 340, 250, 140, 960];
    render_victory_tail(&mut canvas, bass_notes, &bass_starts, &bass_durs);
    let mut reverb = RoomReverb::new(0.66, 4_200.0, 0.34);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.88,
            width_mix: 0.42,
            fade_in_frames: 240,
            fade_out_frames: 2_400,
        },
    )
}

/// Renders the bouncy upright bass cadence and sparkling `Cmaj9` chime tail for `victory_fanfare`.
fn render_victory_tail(
    canvas: &mut StereoCanvas,
    bass_notes: [u8; 5],
    bass_starts: &[u16; 5],
    bass_durs: &[u16; 5],
) {
    for idx in 0..5 {
        render_tone_burst(
            canvas,
            ToneBurstSpec {
                start_frame: ms_to_frames(bass_starts[idx]),
                duration_frames: ms_to_frames(bass_durs[idx]),
                freq_start_hz: midi_hz(bass_notes[idx]),
                freq_end_hz: midi_hz(bass_notes[idx]),
                pitch_tau_s: 0.01,
                attack_s: 0.008,
                decay_s: if idx == 4 { 0.48 } else { 0.18 },
                waveform: Waveform::Triangle,
                gain: 0.56,
                pan: 0.0,
            },
        );
    }
    let sparkle: [u8; 4] = [76, 83, 86, 91];
    for (idx, &note) in sparkle.iter().enumerate() {
        render_mallet_strike(
            canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(1_340 + u16::try_from(idx * 55).unwrap_or(0)),
                duration_frames: ms_to_frames(880),
                freq_hz: midi_hz(note),
                overtone_ratio: 2.756,
                overtone_gain: 0.30,
                decay_s: 0.34,
                overtone_decay_s: 0.10,
                gain: 0.22,
                pan: f32::from(u8::try_from(idx).unwrap_or(0)).mul_add(0.30, -0.45),
                lowpass_hz: 10_500.0,
            },
        );
    }
}

/// `defeat_trombone`: classic playful descending muted-trombone `wah-wah-wah-waaah` (`1.80 s`).
pub(crate) fn defeat_trombone() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(1_800));
    let notes = [61.0_f32, 60.0, 59.0, 58.0];
    let ends = [60.65_f32, 59.65, 58.60, 56.60];
    let starts: [u16; 4] = [30, 390, 750, 1_100];
    let durs: [u16; 4] = [320, 320, 315, 640];
    for idx in 0..4 {
        let is_last = idx == 3;
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: notes[idx] + 0.18,
                midi_end: ends[idx],
                attack_s: 0.032,
                release_s: if is_last { 0.18 } else { 0.06 },
                cutoff_peak_hz: if is_last { 1_650.0 } else { 1_480.0 },
                cutoff_base_hz: 520.0,
                vibrato_hz: 5.4,
                vibrato_semis: if is_last { 0.24 } else { 0.08 },
                gain: 0.92,
                pan: -0.10 + f32::from(u8::try_from(idx).unwrap_or(0)) * 0.06,
                muted: true,
            },
        );
        render_tone_burst(
            &mut canvas,
            ToneBurstSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                freq_start_hz: midi_hz_f32(notes[idx] - 12.0),
                freq_end_hz: midi_hz_f32(ends[idx] - 12.0),
                pitch_tau_s: if is_last { 0.35 } else { 0.14 },
                attack_s: 0.020,
                decay_s: if is_last { 0.32 } else { 0.14 },
                waveform: Waveform::Triangle,
                gain: 0.24,
                pan: 0.0,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.46, 2_200.0, 0.22);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.80,
            width_mix: 0.24,
            fade_in_frames: 240,
            fade_out_frames: 1_800,
        },
    )
}
