//! Core tactile building, economy, and UI one-shot sound effects.

use tonband::dsp::{
    filter::{BUTTERWORTH_Q, FilterType},
    oscillator::Waveform,
};

use crate::{
    StereoBuffer,
    dsp::{
        NoiseBurstSpec, OneshotMasterSpec, RoomReverb, SAMPLE_RATE_F32, StereoCanvas,
        ToneBurstSpec, attack_decay_env, finalize_oneshot, frames_to_secs, gate_env, hash_u32_unit,
        midi_hz, ms_to_frames, new_osc, new_svf, pan_gains, render_noise_burst, render_tone_burst,
    },
};

/// Parameters for a reusable bell/chime/marimba modal strike.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MalletStrikeSpec {
    /// Onset frame index.
    pub(crate) start_frame: usize,
    /// Duration in frames.
    pub(crate) duration_frames: usize,
    /// Fundamental frequency in Hz.
    pub(crate) freq_hz: f32,
    /// Second partial ratio (`4.0` for marimba, `2.756` for metallic bell).
    pub(crate) overtone_ratio: f32,
    /// Relative amplitude of the second partial.
    pub(crate) overtone_gain: f32,
    /// Fundamental exponential decay time in seconds.
    pub(crate) decay_s: f32,
    /// Overtone exponential decay time in seconds.
    pub(crate) overtone_decay_s: f32,
    /// Overall gain multiplier.
    pub(crate) gain: f32,
    /// Stereo pan in `[-1.0, 1.0]`.
    pub(crate) pan: f32,
    /// Soft mallet brightness low-pass cutoff in Hz.
    pub(crate) lowpass_hz: f32,
}

/// Renders a warm marimba, bell, or coin-like dual-partial modal strike.
pub(crate) fn render_mallet_strike(canvas: &mut StereoCanvas, spec: MalletStrikeSpec) {
    let mut osc_fund = new_osc();
    let mut osc_over = new_osc();
    let mut osc_third = new_osc();
    let mut lpf = new_svf(FilterType::Lowpass, spec.lowpass_hz, BUTTERWORTH_Q);
    let gains = pan_gains(spec.pan);
    let end = spec
        .start_frame
        .saturating_add(spec.duration_frames)
        .min(canvas.frames());
    let dur_s = frames_to_secs(spec.duration_frames);
    let tail_s = dur_s.min(0.014);
    let freq_over = (spec.freq_hz * spec.overtone_ratio).min(SAMPLE_RATE_F32 * 0.42);
    let freq_third = (spec.freq_hz * 2.002).min(SAMPLE_RATE_F32 * 0.42);
    for frame in spec.start_frame..end {
        let t_s = frames_to_secs(frame - spec.start_frame);
        let env_f = attack_decay_env(t_s, 0.002, spec.decay_s);
        let env_o = attack_decay_env(t_s, 0.001_5, spec.overtone_decay_s);
        let env_t = attack_decay_env(t_s, 0.002, spec.overtone_decay_s * 1.4);
        let gate = gate_env(t_s, dur_s, 0.0, tail_s);
        let s_f = osc_fund.process_sample_hz(spec.freq_hz, Waveform::Sine) * env_f;
        let s_o =
            osc_over.process_sample_hz(freq_over, Waveform::Sine) * env_o * spec.overtone_gain;
        let s_t = osc_third.process_sample_hz(freq_third, Waveform::Triangle) * env_t * 0.14;
        let shaped = lpf.process(s_f + s_o + s_t) * gate * spec.gain;
        canvas.add_panned(frame, shaped, gains);
    }
}

/// Renders a crisp shimmering coin clink pair at `start_frame`.
fn render_coin_clink(
    canvas: &mut StereoCanvas,
    start_frame: usize,
    base_hz: f32,
    gain: f32,
    pan: f32,
) {
    render_mallet_strike(
        canvas,
        MalletStrikeSpec {
            start_frame,
            duration_frames: ms_to_frames(210),
            freq_hz: base_hz,
            overtone_ratio: 1.498,
            overtone_gain: 0.62,
            decay_s: 0.058,
            overtone_decay_s: 0.032,
            gain,
            pan,
            lowpass_hz: 12_500.0,
        },
    );
    render_mallet_strike(
        canvas,
        MalletStrikeSpec {
            start_frame: start_frame + ms_to_frames(18),
            duration_frames: ms_to_frames(220),
            freq_hz: base_hz * 1.5,
            overtone_ratio: 2.38,
            overtone_gain: 0.42,
            decay_s: 0.068,
            overtone_decay_s: 0.025,
            gain: gain * 0.85,
            pan: (pan + 0.12).clamp(-0.9, 0.9),
            lowpass_hz: 13_500.0,
        },
    );
}

/// `build_place`: tactile warm wooden-block & limestone architectural thud + tiny bright pop (`0.28 s`).
pub(crate) fn build_place() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(280));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(190),
            freq_start_hz: 145.0,
            freq_end_hz: 52.0,
            pitch_tau_s: 0.032,
            attack_s: 0.004,
            decay_s: 0.058,
            waveform: Waveform::Sine,
            gain: 0.95,
            pan: 0.0,
        },
    );
    let wood_modes = [225.0_f32, 392.0, 684.0];
    let wood_gains = [0.46_f32, 0.30, 0.16];
    let wood_decays = [0.044_f32, 0.028, 0.018];
    for idx in 0..3 {
        render_tone_burst(
            &mut canvas,
            ToneBurstSpec {
                start_frame: ms_to_frames(5),
                duration_frames: ms_to_frames(140),
                freq_start_hz: wood_modes[idx],
                freq_end_hz: wood_modes[idx] * 0.94,
                pitch_tau_s: 0.020,
                attack_s: 0.003,
                decay_s: wood_decays[idx],
                waveform: Waveform::Triangle,
                gain: wood_gains[idx],
                pan: if idx == 1 { -0.14 } else { 0.10 },
            },
        );
    }
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(95),
            seed: 1_011,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 1_250.0,
            cutoff_end_hz: 420.0,
            q: 1.1,
            attack_s: 0.003,
            decay_s: 0.024,
            gain: 0.42,
            pan: -0.05,
            pink: true,
        },
    );
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(52),
            duration_frames: ms_to_frames(120),
            freq_start_hz: 580.0,
            freq_end_hz: 980.0,
            pitch_tau_s: 0.018,
            attack_s: 0.003,
            decay_s: 0.032,
            waveform: Waveform::Sine,
            gain: 0.34,
            pan: 0.16,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.84,
            width_mix: 0.24,
            fade_in_frames: 220,
            fade_out_frames: 480,
        },
    )
}

/// `road_place`: crisp filtered asphalt brush/tamp tap (`0.18 s`).
pub(crate) fn road_place() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(180));
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(3),
            duration_frames: ms_to_frames(120),
            seed: 2_029,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 1_750.0,
            cutoff_end_hz: 3_400.0,
            q: 1.35,
            attack_s: 0.004,
            decay_s: 0.034,
            gain: 0.65,
            pan: -0.08,
            pink: false,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(14),
            duration_frames: ms_to_frames(100),
            seed: 2_053,
            filter_type: FilterType::Lowpass,
            cutoff_start_hz: 920.0,
            cutoff_end_hz: 360.0,
            q: 0.85,
            attack_s: 0.003,
            decay_s: 0.028,
            gain: 0.58,
            pan: 0.10,
            pink: true,
        },
    );
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(18),
            duration_frames: ms_to_frames(110),
            freq_start_hz: 120.0,
            freq_end_hz: 48.0,
            pitch_tau_s: 0.022,
            attack_s: 0.003,
            decay_s: 0.032,
            waveform: Waveform::Sine,
            gain: 0.72,
            pan: 0.0,
        },
    );
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(18),
            duration_frames: ms_to_frames(75),
            freq_start_hz: 340.0,
            freq_end_hz: 240.0,
            pitch_tau_s: 0.015,
            attack_s: 0.002,
            decay_s: 0.018,
            waveform: Waveform::Triangle,
            gain: 0.28,
            pan: 0.12,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.76,
            width_mix: 0.22,
            fade_in_frames: 200,
            fade_out_frames: 420,
        },
    )
}

/// `merge_block`: hydraulic bass drop + rising major-9th chime + sparkling coin cascade (`1.15 s`).
pub(crate) fn merge_block() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(1_150));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(460),
            freq_start_hz: 155.0,
            freq_end_hz: 38.0,
            pitch_tau_s: 0.085,
            attack_s: 0.005,
            decay_s: 0.19,
            waveform: Waveform::Sine,
            gain: 1.05,
            pan: 0.0,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(12),
            duration_frames: ms_to_frames(340),
            seed: 3_037,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 700.0,
            cutoff_end_hz: 2_900.0,
            q: 1.6,
            attack_s: 0.035,
            decay_s: 0.12,
            gain: 0.38,
            pan: 0.0,
            pink: true,
        },
    );
    let chord_notes: [u8; 6] = [72, 76, 79, 83, 86, 91];
    let chord_pans = [-0.42_f32, -0.25, -0.08, 0.10, 0.28, 0.44];
    for idx in 0..6 {
        let onset_ms = 125_u16 + u16::try_from(idx * 58).unwrap_or(0);
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(onset_ms),
                duration_frames: ms_to_frames(640),
                freq_hz: midi_hz(chord_notes[idx]),
                overtone_ratio: 2.756,
                overtone_gain: 0.34,
                decay_s: 0.22,
                overtone_decay_s: 0.075,
                gain: 0.42,
                pan: chord_pans[idx],
                lowpass_hz: 9_800.0,
            },
        );
    }
    let coin_notes: [u8; 8] = [96, 100, 103, 98, 103, 107, 103, 108];
    for (idx, &note) in coin_notes.iter().enumerate() {
        let onset_ms = 410_u16 + u16::try_from(idx * 68).unwrap_or(0);
        let pan = hash_u32_unit(700 + u32::try_from(idx).unwrap_or(0)).mul_add(1.2, -0.6);
        let gain = 0.22 * (1.0 - f32::from(u8::try_from(idx).unwrap_or(0)) * 0.05);
        render_coin_clink(
            &mut canvas,
            ms_to_frames(onset_ms),
            midi_hz(note),
            gain,
            pan,
        );
    }
    let mut reverb = RoomReverb::new(0.66, 4_600.0, 0.34);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.88,
            width_mix: 0.38,
            fade_in_frames: 220,
            fade_out_frames: 1_440,
        },
    )
}

/// `rent_hike`: snappy brassy vintage cash-register *Kling-ching!* (`0.38 s`).
pub(crate) fn rent_hike() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(380));
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(55),
            seed: 4_001,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 2_600.0,
            cutoff_end_hz: 1_100.0,
            q: 2.2,
            attack_s: 0.002,
            decay_s: 0.012,
            gain: 0.45,
            pan: -0.18,
            pink: false,
        },
    );
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(22),
            duration_frames: ms_to_frames(180),
            freq_start_hz: midi_hz(76),
            freq_end_hz: midi_hz(76),
            pitch_tau_s: 0.01,
            attack_s: 0.004,
            decay_s: 0.065,
            waveform: Waveform::Triangle,
            gain: 0.24,
            pan: 0.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(26),
            duration_frames: ms_to_frames(310),
            freq_hz: 1_975.5,
            overtone_ratio: 2.756,
            overtone_gain: 0.52,
            decay_s: 0.11,
            overtone_decay_s: 0.048,
            gain: 0.72,
            pan: -0.12,
            lowpass_hz: 11_500.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(108),
            duration_frames: ms_to_frames(265),
            freq_hz: 2_637.0,
            overtone_ratio: 2.756,
            overtone_gain: 0.58,
            decay_s: 0.13,
            overtone_decay_s: 0.055,
            gain: 0.85,
            pan: 0.22,
            lowpass_hz: 12_800.0,
        },
    );
    let mut reverb = RoomReverb::new(0.46, 5_400.0, 0.20);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.82,
            width_mix: 0.28,
            fade_in_frames: 210,
            fade_out_frames: 720,
        },
    )
}

/// `rent_lower`: gentle soft descending marimba two-note sigh (`0.30 s`).
pub(crate) fn rent_lower() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(300));
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(8),
            duration_frames: ms_to_frames(190),
            freq_hz: midi_hz(79),
            overtone_ratio: 4.0,
            overtone_gain: 0.22,
            decay_s: 0.085,
            overtone_decay_s: 0.018,
            gain: 0.68,
            pan: -0.16,
            lowpass_hz: 4_200.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(112),
            duration_frames: ms_to_frames(185),
            freq_hz: midi_hz(76),
            overtone_ratio: 4.0,
            overtone_gain: 0.18,
            decay_s: 0.095,
            overtone_decay_s: 0.016,
            gain: 0.56,
            pan: 0.08,
            lowpass_hz: 3_600.0,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.68,
            width_mix: 0.22,
            fade_in_frames: 210,
            fade_out_frames: 680,
        },
    )
}

/// `upgrade_start`: energetic double-ratchet / hammer clink (`0.40 s`).
pub(crate) fn upgrade_start() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(400));
    for idx in 0..3_u16 {
        let onset = 6 + idx * 34;
        render_noise_burst(
            &mut canvas,
            NoiseBurstSpec {
                start_frame: ms_to_frames(onset),
                duration_frames: ms_to_frames(34),
                seed: 5_100 + u32::from(idx),
                filter_type: FilterType::Bandpass,
                cutoff_start_hz: 3_200.0 + f32::from(idx) * 280.0,
                cutoff_end_hz: 1_900.0,
                q: 2.8,
                attack_s: 0.001_5,
                decay_s: 0.008,
                gain: 0.52,
                pan: -0.20 + f32::from(idx) * 0.10,
                pink: false,
            },
        );
    }
    let hammer_ms = [132_u16, 248];
    let hammer_hz = [1_180.0_f32, 1_320.0];
    let hammer_pan = [-0.10_f32, 0.18];
    for idx in 0..2 {
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(hammer_ms[idx]),
                duration_frames: ms_to_frames(150),
                freq_hz: hammer_hz[idx],
                overtone_ratio: 2.21,
                overtone_gain: 0.64,
                decay_s: 0.052,
                overtone_decay_s: 0.022,
                gain: 0.68,
                pan: hammer_pan[idx],
                lowpass_hz: 9_600.0,
            },
        );
        render_tone_burst(
            &mut canvas,
            ToneBurstSpec {
                start_frame: ms_to_frames(hammer_ms[idx]),
                duration_frames: ms_to_frames(75),
                freq_start_hz: 280.0,
                freq_end_hz: 140.0,
                pitch_tau_s: 0.012,
                attack_s: 0.002,
                decay_s: 0.020,
                waveform: Waveform::Triangle,
                gain: 0.36,
                pan: hammer_pan[idx],
            },
        );
    }
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.80,
            width_mix: 0.28,
            fade_in_frames: 200,
            fade_out_frames: 680,
        },
    )
}

/// `upgrade_done`: bright champagne-glass / brass-bell celebratory triad (`0.75 s`).
pub(crate) fn upgrade_done() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(750));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(6),
            duration_frames: ms_to_frames(60),
            freq_start_hz: 290.0,
            freq_end_hz: 860.0,
            pitch_tau_s: 0.014,
            attack_s: 0.003,
            decay_s: 0.018,
            waveform: Waveform::Sine,
            gain: 0.42,
            pan: 0.0,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(18),
            duration_frames: ms_to_frames(220),
            seed: 6_007,
            filter_type: FilterType::Highpass,
            cutoff_start_hz: 4_800.0,
            cutoff_end_hz: 7_200.0,
            q: 0.9,
            attack_s: 0.008,
            decay_s: 0.055,
            gain: 0.24,
            pan: 0.14,
            pink: false,
        },
    );
    let triad: [u8; 4] = [72, 76, 79, 84];
    let pans = [-0.30_f32, -0.08, 0.14, 0.34];
    for idx in 0..4 {
        let onset = 45_u16 + u16::try_from(idx * 68).unwrap_or(0);
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(onset),
                duration_frames: ms_to_frames(500),
                freq_hz: midi_hz(triad[idx]),
                overtone_ratio: 2.32,
                overtone_gain: 0.42,
                decay_s: 0.20,
                overtone_decay_s: 0.085,
                gain: 0.56,
                pan: pans[idx],
                lowpass_hz: 11_000.0,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.62, 5_200.0, 0.32);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.84,
            width_mix: 0.35,
            fade_in_frames: 220,
            fade_out_frames: 1_200,
        },
    )
}

/// `demolish`: punchy low rumble + crisp cascading filtered rubble crackle (`0.65 s`).
pub(crate) fn demolish() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(650));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(420),
            freq_start_hz: 102.0,
            freq_end_hz: 29.0,
            pitch_tau_s: 0.095,
            attack_s: 0.005,
            decay_s: 0.16,
            waveform: Waveform::Sine,
            gain: 1.0,
            pan: 0.0,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(4),
            duration_frames: ms_to_frames(580),
            seed: 7_001,
            filter_type: FilterType::Lowpass,
            cutoff_start_hz: 380.0,
            cutoff_end_hz: 110.0,
            q: 0.85,
            attack_s: 0.008,
            decay_s: 0.19,
            gain: 0.88,
            pan: 0.0,
            pink: true,
        },
    );
    for idx in 0..16_u32 {
        let h_time = hash_u32_unit(7_100 + idx);
        let h_freq = hash_u32_unit(7_200 + idx);
        let h_pan = hash_u32_unit(7_300 + idx);
        let onset_step = u16::try_from(idx * 26).unwrap_or(0);
        let jitter = u16::from(f32_unit_to_u8(h_time) / 4);
        let onset_ms = (20 + onset_step + jitter).min(560);
        let cutoff = h_freq.mul_add(2_200.0, 520.0);
        let decay_scale = 1.0 - f32::from(u8::try_from(idx).unwrap_or(0)) * 0.035;
        render_noise_burst(
            &mut canvas,
            NoiseBurstSpec {
                start_frame: ms_to_frames(onset_ms),
                duration_frames: ms_to_frames(85),
                seed: 7_400 + idx,
                filter_type: FilterType::Bandpass,
                cutoff_start_hz: cutoff,
                cutoff_end_hz: cutoff * 0.45,
                q: 2.1,
                attack_s: 0.002,
                decay_s: 0.018 * decay_scale,
                gain: 0.88 * decay_scale,
                pan: h_pan.mul_add(1.3, -0.65),
                pink: false,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.42, 1_800.0, 0.22);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.86,
            width_mix: 0.30,
            fade_in_frames: 220,
            fade_out_frames: 1_200,
        },
    )
}

/// `coin_payout`: crisp warm triple coin clink (`0.42 s`).
pub(crate) fn coin_payout() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(420));
    render_coin_clink(&mut canvas, ms_to_frames(8), midi_hz(96), 0.72, -0.24);
    render_coin_clink(&mut canvas, ms_to_frames(92), midi_hz(98), 0.80, 0.02);
    render_coin_clink(&mut canvas, ms_to_frames(178), midi_hz(100), 0.88, 0.28);
    let mut reverb = RoomReverb::new(0.48, 5_600.0, 0.22);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.78,
            width_mix: 0.30,
            fade_in_frames: 210,
            fade_out_frames: 760,
        },
    )
}

/// `ui_click`: ultra-crisp, tactile, gentle 45 ms enamel-button tick.
pub(crate) fn ui_click() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(45));
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(3),
            duration_frames: ms_to_frames(32),
            freq_start_hz: 1_850.0,
            freq_end_hz: 980.0,
            pitch_tau_s: 0.005,
            attack_s: 0.002,
            decay_s: 0.006_5,
            waveform: Waveform::Sine,
            gain: 0.85,
            pan: 0.0,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(3),
            duration_frames: ms_to_frames(22),
            seed: 8_821,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 4_200.0,
            cutoff_end_hz: 2_600.0,
            q: 2.0,
            attack_s: 0.001_5,
            decay_s: 0.004_5,
            gain: 0.32,
            pan: 0.04,
            pink: false,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.62,
            width_mix: 0.08,
            fade_in_frames: 192,
            fade_out_frames: 320,
        },
    )
}

/// `ui_error`: soft muted double wooden-buzz thud (`0.22 s`, never harsh).
pub(crate) fn ui_error() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(220));
    let notes: [u8; 2] = [50, 46];
    let onsets: [u16; 2] = [6, 96];
    for idx in 0..2 {
        let freq = midi_hz(notes[idx]);
        let mut osc_a = new_osc();
        let mut osc_b = new_osc();
        let mut lpf = new_svf(FilterType::Lowpass, 460.0, 0.9);
        let start = ms_to_frames(onsets[idx]);
        let dur = ms_to_frames(110);
        let gains = pan_gains(if idx == 0 { -0.08 } else { 0.08 });
        let end = (start + dur).min(canvas.frames());
        for frame in start..end {
            let t_s = frames_to_secs(frame - start);
            let env = attack_decay_env(t_s, 0.004, 0.036);
            let raw = osc_a.process_sample_hz(freq, Waveform::Triangle).mul_add(
                0.75,
                osc_b.process_sample_hz(freq * 1.005, Waveform::Saw) * 0.25,
            );
            canvas.add_panned(frame, lpf.process(raw) * env * 0.80, gains);
        }
    }
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.66,
            width_mix: 0.14,
            fade_in_frames: 210,
            fade_out_frames: 520,
        },
    )
}

/// Maps a unit `[0.0, 1.0]` float deterministically into `0..=255` without truncation casts.
fn f32_unit_to_u8(unit: f32) -> u8 {
    let clamped = unit.clamp(0.0, 1.0);
    let mut best = 0_u8;
    for step in [128_u8, 64, 32, 16, 8, 4, 2, 1] {
        let cand = best.saturating_add(step);
        if f32::from(cand) / 255.0 <= clamped {
            best = cand;
        }
    }
    best
}
