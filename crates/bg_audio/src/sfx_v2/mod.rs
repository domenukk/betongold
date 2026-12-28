//! Wave 5 reactive narrative, diplomacy, raid, offshore, and undo one-shot cues.

use core::f32::consts::PI;

use tonband::dsp::{
    filter::{BUTTERWORTH_Q, FilterType},
    oscillator::Waveform,
};

use crate::{
    StereoBuffer,
    dsp::{
        NoiseBurstSpec, OneshotMasterSpec, PinkNoise, RoomReverb, SAMPLE_RATE_F32, StereoCanvas,
        ToneBurstSpec, finalize_oneshot, frame_ratio, frames_to_secs, gate_env, midi_hz,
        ms_to_frames, new_osc, new_svf, pan_gains, render_noise_burst, render_tone_burst,
    },
    sfx_civic::{BrassNoteSpec, render_brass_note},
    sfx_core::{MalletStrikeSpec, render_mallet_strike},
};

/// `dilemma_pop`: playful crisp dramatic paper-flick + marimba 2-note curiosity chord (`0.35 s`).
pub(crate) fn dilemma_pop() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(350));
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(8),
            duration_frames: ms_to_frames(72),
            seed: 41_003,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 1_250.0,
            cutoff_end_hz: 3_900.0,
            q: 1.5,
            attack_s: 0.005,
            decay_s: 0.018,
            gain: 0.56,
            pan: -0.22,
            pink: false,
        },
    );
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(36),
            duration_frames: ms_to_frames(48),
            seed: 41_029,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 2_800.0,
            cutoff_end_hz: 1_400.0,
            q: 2.1,
            attack_s: 0.002,
            decay_s: 0.012,
            gain: 0.44,
            pan: 0.08,
            pink: true,
        },
    );
    // Warm marimba curiosity dyad (E5 -> A5 + B5 open suspended lift).
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(72),
            duration_frames: ms_to_frames(210),
            freq_hz: midi_hz(76),
            overtone_ratio: 4.0,
            overtone_gain: 0.24,
            decay_s: 0.082,
            overtone_decay_s: 0.018,
            gain: 0.66,
            pan: -0.14,
            lowpass_hz: 5_200.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(148),
            duration_frames: ms_to_frames(195),
            freq_hz: midi_hz(81),
            overtone_ratio: 4.0,
            overtone_gain: 0.22,
            decay_s: 0.095,
            overtone_decay_s: 0.018,
            gain: 0.62,
            pan: 0.12,
            lowpass_hz: 5_600.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(154),
            duration_frames: ms_to_frames(188),
            freq_hz: midi_hz(83),
            overtone_ratio: 4.0,
            overtone_gain: 0.16,
            decay_s: 0.088,
            overtone_decay_s: 0.015,
            gain: 0.34,
            pan: 0.28,
            lowpass_hz: 5_000.0,
        },
    );
    let mut reverb = RoomReverb::new(0.42, 4_200.0, 0.20);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.78,
            width_mix: 0.28,
            fade_in_frames: 210,
            fade_out_frames: 680,
        },
    )
}

/// `advisor_chime`: gentle warm vintage rotary-phone/intercom double-ding (`0.24 s`).
pub(crate) fn advisor_chime() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(240));
    render_noise_burst(
        &mut canvas,
        NoiseBurstSpec {
            start_frame: ms_to_frames(6),
            duration_frames: ms_to_frames(18),
            seed: 42_013,
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 2_900.0,
            cutoff_end_hz: 1_800.0,
            q: 2.6,
            attack_s: 0.001_5,
            decay_s: 0.004,
            gain: 0.26,
            pan: -0.18,
            pink: false,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(12),
            duration_frames: ms_to_frames(175),
            freq_hz: midi_hz(84),
            overtone_ratio: 2.756,
            overtone_gain: 0.28,
            decay_s: 0.068,
            overtone_decay_s: 0.022,
            gain: 0.62,
            pan: -0.16,
            lowpass_hz: 5_200.0,
        },
    );
    render_mallet_strike(
        &mut canvas,
        MalletStrikeSpec {
            start_frame: ms_to_frames(88),
            duration_frames: ms_to_frames(148),
            freq_hz: midi_hz(91),
            overtone_ratio: 2.756,
            overtone_gain: 0.24,
            decay_s: 0.072,
            overtone_decay_s: 0.022,
            gain: 0.54,
            pan: 0.18,
            lowpass_hz: 5_400.0,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.66,
            width_mix: 0.22,
            fade_in_frames: 200,
            fade_out_frames: 560,
        },
    )
}

/// `rival_taunt`: smug descending brass-stinger + monocle-tink chuckle motif (`0.55 s`).
pub(crate) fn rival_taunt() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(550));
    let notes = [64.0_f32, 63.0, 62.0];
    let starts: [u16; 3] = [18, 124, 232];
    let durs: [u16; 3] = [108, 108, 165];
    for idx in 0..3 {
        let is_last = idx == 2;
        render_brass_note(
            &mut canvas,
            BrassNoteSpec {
                start_frame: ms_to_frames(starts[idx]),
                duration_frames: ms_to_frames(durs[idx]),
                midi_start: notes[idx] + 0.12,
                midi_end: if is_last {
                    notes[idx] - 0.35
                } else {
                    notes[idx] - 0.08
                },
                attack_s: 0.014,
                release_s: if is_last { 0.068 } else { 0.032 },
                cutoff_peak_hz: 1_680.0,
                cutoff_base_hz: 620.0,
                vibrato_hz: 5.8,
                vibrato_semis: if is_last { 0.18 } else { 0.04 },
                gain: 0.80,
                pan: f32::from(u8::try_from(idx).unwrap_or(0)).mul_add(0.08, -0.18),
                muted: true,
            },
        );
    }
    // Delicate crystal monocle-tink chuckle pair.
    let tink_notes: [u8; 2] = [98, 102];
    let tink_starts: [u16; 2] = [362, 434];
    for idx in 0..2 {
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(tink_starts[idx]),
                duration_frames: ms_to_frames(112),
                freq_hz: midi_hz(tink_notes[idx]),
                overtone_ratio: 2.34,
                overtone_gain: 0.44,
                decay_s: 0.042,
                overtone_decay_s: 0.016,
                gain: 0.48,
                pan: 0.28 + f32::from(u8::try_from(idx).unwrap_or(0)) * 0.12,
                lowpass_hz: 11_800.0,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.42, 2_800.0, 0.20);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.80,
            width_mix: 0.28,
            fade_in_frames: 210,
            fade_out_frames: 840,
        },
    )
}

/// `offshore_skim`: silky Swiss vault-dial clicks + stealthy shimmering harp/coin arpeggio (`0.65 s`).
pub(crate) fn offshore_skim() -> StereoBuffer {
    let mut canvas = StereoCanvas::new(ms_to_frames(650));
    for idx in 0..5_u16 {
        let onset = 8 + idx * 34;
        render_noise_burst(
            &mut canvas,
            NoiseBurstSpec {
                start_frame: ms_to_frames(onset),
                duration_frames: ms_to_frames(22),
                seed: 44_000 + u32::from(idx),
                filter_type: FilterType::Bandpass,
                cutoff_start_hz: f32::from(idx).mul_add(240.0, 3_600.0),
                cutoff_end_hz: 2_200.0,
                q: 3.4,
                attack_s: 0.001_5,
                decay_s: 0.005,
                gain: 0.46,
                pan: f32::from(idx).mul_add(0.06, -0.18),
                pink: false,
            },
        );
    }
    // Mechanical Swiss bolt latch thock.
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(178),
            duration_frames: ms_to_frames(95),
            freq_start_hz: 165.0,
            freq_end_hz: 68.0,
            pitch_tau_s: 0.016,
            attack_s: 0.002_5,
            decay_s: 0.028,
            waveform: Waveform::Sine,
            gain: 0.62,
            pan: -0.06,
        },
    );
    // Stealthy shimmering Am9 harp/coin arpeggio.
    let arp_notes: [u8; 6] = [81, 84, 88, 91, 95, 100];
    for (idx, &note) in arp_notes.iter().enumerate() {
        let onset = 212_u16 + u16::try_from(idx * 50).unwrap_or(0);
        let idx_f = f32::from(u8::try_from(idx).unwrap_or(0));
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: ms_to_frames(onset),
                duration_frames: ms_to_frames(340),
                freq_hz: midi_hz(note),
                overtone_ratio: if idx >= 4 { 2.756 } else { 2.0 },
                overtone_gain: if idx >= 4 { 0.46 } else { 0.28 },
                decay_s: 0.125,
                overtone_decay_s: 0.042,
                gain: idx_f.mul_add(0.03, 0.42),
                pan: idx_f.mul_add(0.18, -0.40),
                lowpass_hz: 11_200.0,
            },
        );
    }
    let mut reverb = RoomReverb::new(0.60, 5_000.0, 0.30);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.80,
            width_mix: 0.36,
            fade_in_frames: 210,
            fade_out_frames: 1_100,
        },
    )
}

/// Renders one heavy hollow apartment-door enforcement knock.
fn render_door_knock(canvas: &mut StereoCanvas, start_ms: u16, pan: f32) {
    let start = ms_to_frames(start_ms);
    render_tone_burst(
        canvas,
        ToneBurstSpec {
            start_frame: start,
            duration_frames: ms_to_frames(95),
            freq_start_hz: 152.0,
            freq_end_hz: 62.0,
            pitch_tau_s: 0.014,
            attack_s: 0.002,
            decay_s: 0.032,
            waveform: Waveform::Sine,
            gain: 0.94,
            pan,
        },
    );
    let modes = [248.0_f32, 485.0, 860.0];
    let amps = [0.46_f32, 0.32, 0.18];
    for idx in 0..3 {
        render_tone_burst(
            canvas,
            ToneBurstSpec {
                start_frame: start,
                duration_frames: ms_to_frames(72),
                freq_start_hz: modes[idx],
                freq_end_hz: modes[idx] * 0.94,
                pitch_tau_s: 0.010,
                attack_s: 0.001_5,
                decay_s: 0.018,
                waveform: Waveform::Triangle,
                gain: amps[idx],
                pan,
            },
        );
    }
    render_noise_burst(
        canvas,
        NoiseBurstSpec {
            start_frame: start,
            duration_frames: ms_to_frames(34),
            seed: 45_100 + u32::from(start_ms),
            filter_type: FilterType::Bandpass,
            cutoff_start_hz: 1_850.0,
            cutoff_end_hz: 680.0,
            q: 1.5,
            attack_s: 0.001_5,
            decay_s: 0.009,
            gain: 0.52,
            pan,
            pink: false,
        },
    );
}

/// `raid_siren`: punchy brisk municipal-enforcement knock-knock-knock + short 2-tone pulse (`0.85 s`).
pub(crate) fn raid_siren() -> StereoBuffer {
    let total = ms_to_frames(850);
    let mut canvas = StereoCanvas::new(total);
    render_door_knock(&mut canvas, 10, -0.14);
    render_door_knock(&mut canvas, 114, -0.04);
    render_door_knock(&mut canvas, 218, 0.06);

    let siren_start = ms_to_frames(335);
    let siren_dur = total - siren_start - ms_to_frames(15);
    let step_frames = ms_to_frames(160);
    let siren_dur_s = frames_to_secs(siren_dur);
    let mut osc_a = new_osc();
    let mut osc_b = new_osc();
    let mut bp = new_svf(FilterType::Bandpass, 1_220.0, 1.4);
    let mut lp = new_svf(FilterType::Lowpass, 2_950.0, BUTTERWORTH_Q);
    let mut smooth_hz = 440.0_f32;
    for rel in 0..siren_dur {
        let t_s = frames_to_secs(rel);
        let phase_idx = rel / step_frames;
        let target_hz = if phase_idx.is_multiple_of(2) {
            440.0
        } else {
            587.33
        };
        smooth_hz += (target_hz - smooth_hz) * 0.012;
        let env = gate_env(t_s, siren_dur_s, 0.022, 0.085);
        let raw = osc_a.process_sample_hz(smooth_hz, Waveform::Saw).mul_add(
            0.55,
            osc_b.process_sample_hz(smooth_hz, Waveform::Square) * 0.45,
        );
        let horn = lp.process(bp.process(raw).mul_add(0.65, raw * 0.35));
        let pan = frame_ratio(rel, siren_dur).mul_add(0.56, -0.24);
        canvas.add_panned(siren_start + rel, horn * env * 0.62, pan_gains(pan));
    }

    let mut reverb = RoomReverb::new(0.46, 2_500.0, 0.22);
    reverb.apply_in_place(&mut canvas);
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.84,
            width_mix: 0.30,
            fade_in_frames: 210,
            fade_out_frames: 1_200,
        },
    )
}

/// `undo_pop`: crisp soft reverse-zip/whoosh tick (`0.16 s`).
pub(crate) fn undo_pop() -> StereoBuffer {
    let total = ms_to_frames(160);
    let mut canvas = StereoCanvas::new(total);
    let whoosh_start = ms_to_frames(8);
    let whoosh_dur = ms_to_frames(92);
    let mut pink = PinkNoise::new(46_021);
    let mut bp = new_svf(FilterType::Bandpass, 680.0, 1.8);
    let mut sweep_osc = new_osc();
    for rel in 0..whoosh_dur {
        let u = frame_ratio(rel, whoosh_dur);
        if rel.trailing_zeros() >= 4 {
            let cut = u.mul_add(2_900.0, 620.0);
            bp.set_svf_q(cut, 1.85, FilterType::Bandpass, SAMPLE_RATE_F32);
        }
        // Reverse-swell envelope rising smoothly then tucking neatly before the pop.
        let swell = u * u * (1.0 - (u - 0.88).max(0.0) / 0.12).clamp(0.0, 1.0);
        let smooth_end = (PI * (1.0 - u).min(0.12) / 0.12 * 0.5).sin();
        let env = swell * smooth_end;
        let zip_hz = (u * u).mul_add(520.0, 320.0);
        let zip = sweep_osc.process_sample_hz(zip_hz, Waveform::Sine) * 0.28;
        let air = bp.process(pink.next_sample()) * 0.82;
        let pan = u.mul_add(-0.28, 0.14);
        canvas.add_panned(whoosh_start + rel, (air + zip) * env, pan_gains(pan));
    }
    render_tone_burst(
        &mut canvas,
        ToneBurstSpec {
            start_frame: ms_to_frames(92),
            duration_frames: ms_to_frames(58),
            freq_start_hz: 960.0,
            freq_end_hz: 520.0,
            pitch_tau_s: 0.011,
            attack_s: 0.002,
            decay_s: 0.014,
            waveform: Waveform::Sine,
            gain: 0.72,
            pan: -0.06,
        },
    );
    finalize_oneshot(
        canvas,
        OneshotMasterSpec {
            target_peak: 0.72,
            width_mix: 0.20,
            fade_in_frames: 200,
            fade_out_frames: 480,
        },
    )
}
