//! Seamless `4.0 s` stereo ambient soundscape loops (Berlin city and terracotta-roof rain).

use tonband::dsp::{
    filter::{BUTTERWORTH_Q, FilterType},
    oscillator::Waveform,
};

use crate::{
    StereoBuffer,
    dsp::{
        LoopMasterSpec, PinkNoise, RoomReverb, SAMPLE_RATE_F32, StereoCanvas, StereoSample,
        ToneBurstSpec, finalize_loop, frames_to_secs, hash_u32_unit, ms_to_frames, new_noise,
        new_svf, render_tone_burst, sin_turns,
    },
    sfx_core::{MalletStrikeSpec, render_mallet_strike},
};

/// `ambience_city`: warm gentle `4.0 s` seamless stereo loop (`-26 dBFS` avg).
///
/// Layers soft distant Berlin city hum, breezy linden-leaf rustle, and two tiny distant
/// muffled tram bell shimmers across the stereo field.
pub(crate) fn ambience_city() -> StereoBuffer {
    let preroll = ms_to_frames(1_000);
    let loop_frames = ms_to_frames(4_000);
    let overlap = ms_to_frames(800);
    let total = preroll + loop_frames + overlap;
    let mut canvas = StereoCanvas::new(total);

    let mut hum_l = PinkNoise::new(20_011);
    let mut hum_r = PinkNoise::new(20_023);
    let mut leaf_l = PinkNoise::new(20_047);
    let mut leaf_r = PinkNoise::new(20_063);

    let mut hum_lp_l = new_svf(FilterType::Lowpass, 230.0, 0.72);
    let mut hum_lp_r = new_svf(FilterType::Lowpass, 248.0, 0.72);
    let mut hum_stage_b_l = new_svf(FilterType::Lowpass, 175.0, BUTTERWORTH_Q);
    let mut hum_stage_b_r = new_svf(FilterType::Lowpass, 185.0, BUTTERWORTH_Q);
    let mut leaf_bp_l = new_svf(FilterType::Bandpass, 1_350.0, 0.95);
    let mut leaf_bp_r = new_svf(FilterType::Bandpass, 1_620.0, 0.95);

    for frame in 0..total {
        let t_s = frames_to_secs(frame);
        if frame.trailing_zeros() >= 6 {
            let breeze_l = sin_turns(t_s * 0.25).mul_add(420.0, 1_400.0);
            let breeze_r = sin_turns(t_s * 0.25 + 0.37).mul_add(460.0, 1_650.0);
            leaf_bp_l.set_svf_q(breeze_l, 0.95, FilterType::Bandpass, SAMPLE_RATE_F32);
            leaf_bp_r.set_svf_q(breeze_r, 0.95, FilterType::Bandpass, SAMPLE_RATE_F32);
        }
        let swell_l = sin_turns(t_s * 0.25 + 0.12).mul_add(0.18, 0.82);
        let swell_r = sin_turns(t_s * 0.25 + 0.58).mul_add(0.18, 0.82);
        let base_l = hum_stage_b_l.process(hum_lp_l.process(hum_l.next_sample())) * 0.68 * swell_l;
        let base_r = hum_stage_b_r.process(hum_lp_r.process(hum_r.next_sample())) * 0.68 * swell_r;
        let rustle_l = leaf_bp_l.process(leaf_l.next_sample()) * 0.48 * swell_l;
        let rustle_r = leaf_bp_r.process(leaf_r.next_sample()) * 0.48 * swell_r;
        canvas.set_frame(
            frame,
            StereoSample {
                left: base_l + rustle_l,
                right: base_r + rustle_r,
            },
        );
    }

    // Two subtle distant Berlin tram bell double-shimmers placed cleanly away from the seam.
    let tram_onsets_ms: [u16; 2] = [1_450, 3_050];
    let tram_pans = [-0.52_f32, 0.48];
    let tram_hz = [1_046.5_f32, 1_174.66];
    for idx in 0..2 {
        let base = preroll + ms_to_frames(tram_onsets_ms[idx]);
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: base,
                duration_frames: ms_to_frames(420),
                freq_hz: tram_hz[idx],
                overtone_ratio: 1.502,
                overtone_gain: 0.35,
                decay_s: 0.16,
                overtone_decay_s: 0.06,
                gain: 0.072,
                pan: tram_pans[idx],
                lowpass_hz: 3_100.0,
            },
        );
        render_mallet_strike(
            &mut canvas,
            MalletStrikeSpec {
                start_frame: base + ms_to_frames(135),
                duration_frames: ms_to_frames(440),
                freq_hz: tram_hz[idx] * 1.004,
                overtone_ratio: 1.502,
                overtone_gain: 0.32,
                decay_s: 0.18,
                overtone_decay_s: 0.06,
                gain: 0.058,
                pan: tram_pans[idx],
                lowpass_hz: 2_850.0,
            },
        );
    }

    let mut reverb = RoomReverb::new(0.62, 2_200.0, 0.24);
    reverb.apply_in_place(&mut canvas);

    finalize_loop(
        &canvas,
        LoopMasterSpec {
            loop_frames,
            overlap_frames: overlap,
            preroll_frames: preroll,
            target_rms_dbfs: -26.0,
            max_peak: 0.38,
            width_mix: 0.34,
            equal_power_crossfade: true,
        },
    )
}

/// `ambience_rain`: lush `4.0 s` seamless stereo loop (`-24 dBFS` avg).
///
/// Layers wide stereo rain curtains, soft terracotta-roof droplet patter, and gentle muted rumble.
pub(crate) fn ambience_rain() -> StereoBuffer {
    let preroll = ms_to_frames(1_000);
    let loop_frames = ms_to_frames(4_000);
    let overlap = ms_to_frames(800);
    let total = preroll + loop_frames + overlap;
    let mut canvas = StereoCanvas::new(total);

    let mut pink_l = PinkNoise::new(30_011);
    let mut pink_r = PinkNoise::new(30_029);
    let mut white_l = new_noise(30_047);
    let mut white_r = new_noise(30_071);

    let mut low_l = new_svf(FilterType::Lowpass, 115.0, 0.72);
    let mut low_r = new_svf(FilterType::Lowpass, 128.0, 0.72);
    let mut mid_l = new_svf(FilterType::Bandpass, 1_150.0, 0.65);
    let mut mid_r = new_svf(FilterType::Bandpass, 1_380.0, 0.65);
    let mut air_l = new_svf(FilterType::Bandpass, 4_200.0, 0.75);
    let mut air_r = new_svf(FilterType::Bandpass, 4_850.0, 0.75);

    for frame in 0..total {
        let t_s = frames_to_secs(frame);
        let gust_l = sin_turns(t_s * 0.50).mul_add(0.10, 0.90);
        let gust_r = sin_turns(t_s * 0.50 + 0.41).mul_add(0.10, 0.90);
        let p_l = pink_l.next_sample();
        let p_r = pink_r.next_sample();
        let w_l = white_l.process_sample() * 0.28;
        let w_r = white_r.process_sample() * 0.28;
        let rumble_l = low_l.process(p_l) * 0.52 * gust_l;
        let rumble_r = low_r.process(p_r) * 0.52 * gust_r;
        let body_l = mid_l.process(p_l) * 0.78 * gust_l;
        let body_r = mid_r.process(p_r) * 0.78 * gust_r;
        let hiss_l = air_l.process(w_l) * 0.44 * gust_r;
        let hiss_r = air_r.process(w_r) * 0.44 * gust_l;
        canvas.set_frame(
            frame,
            StereoSample {
                left: rumble_l + body_l + hiss_l,
                right: rumble_r + body_r + hiss_r,
            },
        );
    }

    // Soft terracotta-roof raindrop patter scattered across the entire rendered span.
    let span_ms = 5_600_u32;
    for idx in 0..96_u32 {
        let h_t = hash_u32_unit(31_000 + idx);
        let h_f = hash_u32_unit(32_000 + idx);
        let h_p = hash_u32_unit(33_000 + idx);
        let h_g = hash_u32_unit(34_000 + idx);
        let slot_ms = (idx * 56) % span_ms;
        let jitter = u32::from(unit_to_u16(h_t, 50));
        let onset_ms = u16::try_from((slot_ms + jitter).min(5_720)).unwrap_or(0);
        let freq = h_f.mul_add(1_850.0, 920.0);
        render_tone_burst(
            &mut canvas,
            ToneBurstSpec {
                start_frame: ms_to_frames(onset_ms),
                duration_frames: ms_to_frames(22),
                freq_start_hz: freq,
                freq_end_hz: freq * 1.18,
                pitch_tau_s: 0.004,
                attack_s: 0.001_5,
                decay_s: 0.005,
                waveform: Waveform::Sine,
                gain: h_g.mul_add(0.042, 0.018),
                pan: h_p.mul_add(1.8, -0.9),
            },
        );
    }

    finalize_loop(
        &canvas,
        LoopMasterSpec {
            loop_frames,
            overlap_frames: overlap,
            preroll_frames: preroll,
            target_rms_dbfs: -24.0,
            max_peak: 0.42,
            width_mix: 0.42,
            equal_power_crossfade: true,
        },
    )
}

/// Maps a unit `[0.0, 1.0]` float deterministically into `0..=max_val` without truncation casts.
fn unit_to_u16(unit: f32, max_val: u16) -> u16 {
    let clamped = unit.clamp(0.0, 1.0);
    if max_val == 0 {
        return 0;
    }
    let mut best = 0_u16;
    let mut bit = 32_768_u16;
    while bit > 0 {
        let cand = best.saturating_add(bit);
        if cand <= max_val && f32::from(cand) <= clamped * f32::from(max_val) {
            best = cand;
        }
        bit >>= 1;
    }
    best
}
