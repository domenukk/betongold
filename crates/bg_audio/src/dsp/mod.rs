//! Shared `tonband`-backed DSP helpers, mastering stages, and stereo accumulation buffers.

use core::f32::consts::{FRAC_PI_2, PI, TAU};

use tonband::{
    dsp::{
        delay::{DelayLine, Interpolation},
        filter::{BUTTERWORTH_Q, FilterType, LiteSvf},
        noise::LiteNoise,
        oscillator::{LiteOscillator, Waveform},
    },
    fast_math::{fast_exp, midi_note_to_freq, midi_note_to_freq_f32},
    game_audio::{StereoMasterStage, fast_tanh_pade76},
};

use crate::{SAMPLE_RATE_HZ, StereoBuffer};

/// Canonical sample rate as `f32`.
pub(crate) const SAMPLE_RATE_F32: f32 = 48_000.0;
/// Reciprocal of the canonical sample rate.
pub(crate) const INV_SAMPLE_RATE: f32 = 1.0 / SAMPLE_RATE_F32;
/// Exact sample frames per millisecond at `48 kHz`.
pub(crate) const FRAMES_PER_MS: usize = 48;
/// Exact sample frames per second at `48 kHz`.
pub(crate) const FRAMES_PER_SEC: usize = SAMPLE_RATE_HZ as usize;
/// Strict hard output ceiling after soft limiting.
pub(crate) const HARD_CEILING: f32 = 0.95;
/// Soft-limiter knee threshold before smooth `tanh` rounding.
const LIMIT_KNEE: f32 = 0.78;
/// Soft-limiter headroom between knee and ceiling.
const LIMIT_HEADROOM: f32 = HARD_CEILING - LIMIT_KNEE;

/// Single stereo PCM sample pair without anonymous tuples.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct StereoSample {
    /// Left channel amplitude.
    pub(crate) left: f32,
    /// Right channel amplitude.
    pub(crate) right: f32,
}

/// Constant-power stereo pan gain pair.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PanGains {
    /// Left channel multiplier.
    pub(crate) left: f32,
    /// Right channel multiplier.
    pub(crate) right: f32,
}

/// Parameters controlling one-shot mastering and anti-click edge shaping.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OneshotMasterSpec {
    /// Target peak linear amplitude prior to soft limiting (`<= 0.92`).
    pub(crate) target_peak: f32,
    /// Stereo dimension width passed to [`StereoMasterStage`] (`0.0..=0.75`).
    pub(crate) width_mix: f32,
    /// Anti-click fade-in duration in frames.
    pub(crate) fade_in_frames: usize,
    /// Anti-click fade-out duration in frames.
    pub(crate) fade_out_frames: usize,
}

/// Parameters controlling seamless loop mastering and overlap blending.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LoopMasterSpec {
    /// Target output length in stereo frames.
    pub(crate) loop_frames: usize,
    /// Crossfade or overlap tail length in stereo frames.
    pub(crate) overlap_frames: usize,
    /// Leading warmup frames discarded before looping.
    pub(crate) preroll_frames: usize,
    /// Target integrated RMS loudness in `dBFS`.
    pub(crate) target_rms_dbfs: f32,
    /// Maximum peak linear amplitude prior to soft limiting.
    pub(crate) max_peak: f32,
    /// Stereo dimension width passed to [`StereoMasterStage`].
    pub(crate) width_mix: f32,
    /// Whether to use equal-power crossfade (`true`) or additive tail wrap (`false`).
    pub(crate) equal_power_crossfade: bool,
}

/// Configuration for a single-voice pitched tone burst added to a [`StereoCanvas`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct ToneBurstSpec {
    /// Onset frame index.
    pub(crate) start_frame: usize,
    /// Total rendered duration in frames.
    pub(crate) duration_frames: usize,
    /// Starting frequency in Hz.
    pub(crate) freq_start_hz: f32,
    /// Ending frequency in Hz reached via exponential glide.
    pub(crate) freq_end_hz: f32,
    /// Exponential pitch-glide time constant in seconds.
    pub(crate) pitch_tau_s: f32,
    /// Amplitude attack time in seconds.
    pub(crate) attack_s: f32,
    /// Amplitude decay time in seconds (to `e^-1`).
    pub(crate) decay_s: f32,
    /// Waveform synthesized by [`LiteOscillator`].
    pub(crate) waveform: Waveform,
    /// Peak gain multiplier.
    pub(crate) gain: f32,
    /// Stereo pan in `[-1.0, 1.0]`.
    pub(crate) pan: f32,
}

/// Configuration for a filtered noise burst added to a [`StereoCanvas`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct NoiseBurstSpec {
    /// Onset frame index.
    pub(crate) start_frame: usize,
    /// Total rendered duration in frames.
    pub(crate) duration_frames: usize,
    /// Deterministic PRNG seed for [`LiteNoise`].
    pub(crate) seed: u32,
    /// Filter topology applied via [`LiteSvf`].
    pub(crate) filter_type: FilterType,
    /// Starting cutoff frequency in Hz.
    pub(crate) cutoff_start_hz: f32,
    /// Ending cutoff frequency in Hz.
    pub(crate) cutoff_end_hz: f32,
    /// Explicit SVF quality factor `Q`.
    pub(crate) q: f32,
    /// Amplitude attack time in seconds.
    pub(crate) attack_s: f32,
    /// Amplitude decay time in seconds.
    pub(crate) decay_s: f32,
    /// Peak gain multiplier.
    pub(crate) gain: f32,
    /// Stereo pan in `[-1.0, 1.0]`.
    pub(crate) pan: f32,
    /// Uses pink-shaped noise when `true`, white noise when `false`.
    pub(crate) pink: bool,
}

/// Interleaved stereo accumulation canvas for procedural cue assembly.
#[derive(Debug, Clone)]
pub(crate) struct StereoCanvas {
    /// Interleaved `[L0, R0, L1, R1, ...]` sample buffer.
    pub(crate) data: Vec<f32>,
    /// Number of stereo frames.
    frames: usize,
}

impl StereoCanvas {
    /// Allocates a zero-initialized stereo canvas of `frames` frames.
    pub(crate) fn new(frames: usize) -> Self {
        Self {
            data: vec![0.0; frames.saturating_mul(2)],
            frames,
        }
    }

    /// Returns the frame count.
    pub(crate) const fn frames(&self) -> usize {
        self.frames
    }

    /// Adds a stereo sample into `frame` if in bounds.
    #[inline]
    pub(crate) fn add_frame(&mut self, frame: usize, sample: StereoSample) {
        if frame < self.frames {
            let idx = frame * 2;
            self.data[idx] += sample.left;
            self.data[idx + 1] += sample.right;
        }
    }

    /// Adds a mono sample panned with `gains` into `frame` if in bounds.
    #[inline]
    pub(crate) fn add_panned(&mut self, frame: usize, mono: f32, gains: PanGains) {
        if frame < self.frames {
            let idx = frame * 2;
            self.data[idx] = mono.mul_add(gains.left, self.data[idx]);
            self.data[idx + 1] = mono.mul_add(gains.right, self.data[idx + 1]);
        }
    }

    /// Reads stereo sample at `frame`, returning silence if out of bounds.
    #[inline]
    pub(crate) fn get_frame(&self, frame: usize) -> StereoSample {
        if frame < self.frames {
            let idx = frame * 2;
            StereoSample {
                left: self.data[idx],
                right: self.data[idx + 1],
            }
        } else {
            StereoSample::default()
        }
    }

    /// Writes stereo sample at `frame` if in bounds.
    #[inline]
    pub(crate) fn set_frame(&mut self, frame: usize, sample: StereoSample) {
        if frame < self.frames {
            let idx = frame * 2;
            self.data[idx] = sample.left;
            self.data[idx + 1] = sample.right;
        }
    }

    /// Scales every sample in the canvas by `gain`.
    pub(crate) fn scale(&mut self, gain: f32) {
        for sample in &mut self.data {
            *sample *= gain;
        }
    }
}

/// Converts milliseconds to exact stereo frames at `48 kHz`.
#[inline]
pub(crate) const fn ms_to_frames(ms: u16) -> usize {
    (ms as usize) * FRAMES_PER_MS
}

/// Converts a frame count to seconds in `f32` without precision-loss casts.
#[inline]
pub(crate) fn frames_to_secs(frames: usize) -> f32 {
    let whole_secs = u16::try_from(frames / FRAMES_PER_SEC).unwrap_or(u16::MAX);
    let rem = u16::try_from(frames % FRAMES_PER_SEC).unwrap_or(u16::MAX);
    f32::from(rem).mul_add(INV_SAMPLE_RATE, f32::from(whole_secs))
}

/// Converts a frame index inside `[0, total)` into a normalized `f32` in `[0.0, 1.0]`.
#[inline]
pub(crate) fn frame_ratio(frame: usize, total: usize) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let num = frames_to_secs(frame);
    let den = frames_to_secs(total);
    if den <= 0.0 {
        0.0
    } else {
        (num / den).clamp(0.0, 1.0)
    }
}

/// Converts a `usize` to `f64` losslessly via `u32` (sufficient for all cue lengths).
#[inline]
pub(crate) fn usize_to_f64(value: usize) -> f64 {
    f64::from(u32::try_from(value).unwrap_or(u32::MAX))
}

/// Converts a `usize` to `f32` safely for values under `2^24` by decomposing into `u16` halves.
#[inline]
pub(crate) fn usize_to_f32(value: usize) -> f32 {
    let clamped = value.min(16_777_215);
    let hi = u16::try_from(clamped >> 12).unwrap_or(u16::MAX);
    let lo = u16::try_from(clamped & 0x0FFF).unwrap_or(u16::MAX);
    f32::from(hi).mul_add(4_096.0, f32::from(lo))
}

/// Converts a MIDI note number to frequency in Hz via `tonband`.
#[inline]
pub(crate) fn midi_hz(note: u8) -> f32 {
    midi_note_to_freq(note)
}

/// Converts a fractional MIDI note number to frequency in Hz via `tonband`.
#[inline]
pub(crate) fn midi_hz_f32(note: f32) -> f32 {
    midi_note_to_freq_f32(note)
}

/// Computes constant-power stereo pan gains for `pan` in `[-1.0, 1.0]`.
#[inline]
pub(crate) fn pan_gains(pan: f32) -> PanGains {
    let clamped = pan.clamp(-1.0, 1.0);
    let angle = (clamped + 1.0) * 0.25 * PI;
    PanGains {
        left: angle.cos(),
        right: angle.sin(),
    }
}

/// Creates a `tonband` [`LiteOscillator`] configured for `48 kHz`.
#[inline]
pub(crate) fn new_osc() -> LiteOscillator {
    let mut osc = LiteOscillator::new();
    osc.set_sample_rate(SAMPLE_RATE_F32);
    osc
}

/// Creates a `tonband` [`LiteSvf`] configured for `48 kHz`.
#[inline]
pub(crate) fn new_svf(kind: FilterType, cutoff_hz: f32, q: f32) -> LiteSvf {
    let mut svf = LiteSvf::default();
    svf.set_svf_q(cutoff_hz, q, kind, SAMPLE_RATE_F32);
    svf
}

/// Creates a seeded `tonband` [`LiteNoise`] generator.
#[inline]
pub(crate) fn new_noise(seed: u32) -> LiteNoise {
    let mut noise = LiteNoise::default();
    noise.set_seed(seed);
    noise
}

/// Evaluates a smooth attack + exponential decay envelope at time `t_s`.
#[inline]
pub(crate) fn attack_decay_env(t_s: f32, attack_s: f32, decay_s: f32) -> f32 {
    if t_s < 0.0 {
        return 0.0;
    }
    let attack = if attack_s <= 1.0e-5 {
        1.0
    } else if t_s < attack_s {
        let u = t_s / attack_s;
        0.5 * (1.0 - (PI * u).cos())
    } else {
        1.0
    };
    let safe_decay = decay_s.max(1.0e-4);
    let decay = fast_exp(-t_s / safe_decay);
    (attack * decay).clamp(0.0, 1.0)
}

/// Evaluates an exponential approach from `start` to `end` with time constant `tau_s`.
#[inline]
pub(crate) fn exp_glide(start: f32, end: f32, t_s: f32, tau_s: f32) -> f32 {
    if tau_s <= 1.0e-5 {
        return end;
    }
    let blend = 1.0 - fast_exp(-t_s.max(0.0) / tau_s);
    (end - start).mul_add(blend, start)
}

/// Evaluates a smooth raised-cosine gate envelope across `[0, duration_s]`.
#[inline]
pub(crate) fn gate_env(t_s: f32, duration_s: f32, attack_s: f32, release_s: f32) -> f32 {
    if t_s <= 0.0 || t_s >= duration_s || duration_s <= 0.0 {
        return 0.0;
    }
    let fade_in = if attack_s <= 1.0e-5 || t_s >= attack_s {
        1.0
    } else {
        0.5 * (1.0 - (PI * (t_s / attack_s)).cos())
    };
    let rem = duration_s - t_s;
    let fade_out = if release_s <= 1.0e-5 || rem >= release_s {
        1.0
    } else {
        0.5 * (1.0 - (PI * (rem / release_s)).cos())
    };
    (fade_in * fade_out).clamp(0.0, 1.0)
}

/// Paul Kellet 3-pole pink noise filter wrapping [`LiteNoise`].
#[derive(Debug, Clone)]
pub(crate) struct PinkNoise {
    white: LiteNoise,
    b0: f32,
    b1: f32,
    b2: f32,
}

impl PinkNoise {
    /// Creates a new seeded pink noise generator.
    pub(crate) fn new(seed: u32) -> Self {
        Self {
            white: new_noise(seed),
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
        }
    }

    /// Generates the next pink-shaped noise sample scaled roughly within `[-1.0, 1.0]`.
    #[inline]
    pub(crate) fn next_sample(&mut self) -> f32 {
        let w = self.white.process_sample();
        self.b0 = 0.997_65_f32.mul_add(self.b0, w * 0.099_046);
        self.b1 = 0.963_00_f32.mul_add(self.b1, w * 0.296_516_4);
        self.b2 = 0.570_00_f32.mul_add(self.b2, w * 1.052_691_3);
        (self.b0 + self.b1 + self.b2 + w * 0.184_8) * 0.20
    }
}

/// Damped comb filter built directly from `tonband::dsp::DelayLine` and `LiteSvf`.
#[derive(Debug, Clone)]
struct DampedComb {
    delay: DelayLine,
    damp: LiteSvf,
    feedback: f32,
    last_out: f32,
}

impl DampedComb {
    fn new(delay_frames: u16, feedback: f32, damp_hz: f32) -> Self {
        let mut delay = DelayLine::new(usize::from(delay_frames) + 8);
        delay.interpolation = Interpolation::Linear;
        delay.set_delay(f32::from(delay_frames));
        Self {
            delay,
            damp: new_svf(FilterType::Lowpass, damp_hz, BUTTERWORTH_Q),
            feedback: feedback.clamp(0.0, 0.94),
            last_out: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let fed = self.last_out.mul_add(self.feedback, input);
        let delayed = self.delay.process(fed);
        let filtered = self.damp.process(delayed);
        self.last_out = if filtered.is_finite() { filtered } else { 0.0 };
        self.last_out
    }
}

/// Compact 4-comb stereo Schroeder room reverb backed by `tonband` delay lines and filters.
#[derive(Debug, Clone)]
pub(crate) struct RoomReverb {
    left_combs: [DampedComb; 4],
    right_combs: [DampedComb; 4],
    wet_mix: f32,
    dry_mix: f32,
}

impl RoomReverb {
    /// Creates a warm stereo room reverb with `feedback` in `[0.3, 0.88]` and `wet_mix` in `[0.0, 0.8]`.
    pub(crate) fn new(feedback: f32, damp_hz: f32, wet_mix: f32) -> Self {
        let fb = feedback.clamp(0.25, 0.88);
        let wet = wet_mix.clamp(0.0, 0.8);
        Self {
            left_combs: [
                DampedComb::new(1_181, fb, damp_hz),
                DampedComb::new(1_429, fb * 0.98, damp_hz * 0.92),
                DampedComb::new(1_699, fb * 0.96, damp_hz * 0.86),
                DampedComb::new(1_997, fb * 0.94, damp_hz * 0.80),
            ],
            right_combs: [
                DampedComb::new(1_223, fb, damp_hz * 0.97),
                DampedComb::new(1_481, fb * 0.98, damp_hz * 0.90),
                DampedComb::new(1_747, fb * 0.96, damp_hz * 0.84),
                DampedComb::new(2_053, fb * 0.94, damp_hz * 0.78),
            ],
            wet_mix: wet,
            dry_mix: (1.0 - wet * 0.45).clamp(0.4, 1.0),
        }
    }

    /// Processes a stereo canvas in place through the reverb.
    pub(crate) fn apply_in_place(&mut self, canvas: &mut StereoCanvas) {
        let count = canvas.frames();
        for frame in 0..count {
            let input = canvas.get_frame(frame);
            let mono_in = f32::midpoint(input.left, input.right);
            let mut sum_l = 0.0_f32;
            let mut sum_r = 0.0_f32;
            for comb in &mut self.left_combs {
                sum_l += comb.process(mono_in);
            }
            for comb in &mut self.right_combs {
                sum_r += comb.process(mono_in);
            }
            let out = StereoSample {
                left: (sum_l * 0.25).mul_add(self.wet_mix, input.left * self.dry_mix),
                right: (sum_r * 0.25).mul_add(self.wet_mix, input.right * self.dry_mix),
            };
            canvas.set_frame(frame, out);
        }
    }
}

/// Ping-pong style filtered stereo delay backed by `tonband::dsp::DelayLine`.
#[derive(Debug, Clone)]
pub(crate) struct StereoEcho {
    delay_l: DelayLine,
    delay_r: DelayLine,
    filter_l: LiteSvf,
    filter_r: LiteSvf,
    feedback: f32,
    wet: f32,
    state_l: f32,
    state_r: f32,
}

impl StereoEcho {
    /// Creates a damped stereo echo with distinct left/right delay times in milliseconds.
    pub(crate) fn new(left_ms: u16, right_ms: u16, feedback: f32, wet: f32) -> Self {
        let frames_l = ms_to_frames(left_ms).max(16);
        let frames_r = ms_to_frames(right_ms).max(16);
        let mut delay_l = DelayLine::new(frames_l + 8);
        let mut delay_r = DelayLine::new(frames_r + 8);
        delay_l.interpolation = Interpolation::Linear;
        delay_r.interpolation = Interpolation::Linear;
        delay_l.set_delay(usize_to_f32(frames_l));
        delay_r.set_delay(usize_to_f32(frames_r));
        Self {
            delay_l,
            delay_r,
            filter_l: new_svf(FilterType::Lowpass, 2_800.0, BUTTERWORTH_Q),
            filter_r: new_svf(FilterType::Lowpass, 2_500.0, BUTTERWORTH_Q),
            feedback: feedback.clamp(0.0, 0.72),
            wet: wet.clamp(0.0, 0.65),
            state_l: 0.0,
            state_r: 0.0,
        }
    }

    /// Processes one stereo sample and returns the blended wet+dry output.
    #[inline]
    pub(crate) fn process(&mut self, input: StereoSample) -> StereoSample {
        let tap_l = self
            .delay_l
            .process(self.state_r.mul_add(self.feedback, input.left));
        let tap_r = self
            .delay_r
            .process(self.state_l.mul_add(self.feedback, input.right));
        let filt_l = self.filter_l.process(tap_l);
        let filt_r = self.filter_r.process(tap_r);
        self.state_l = if filt_l.is_finite() { filt_l } else { 0.0 };
        self.state_r = if filt_r.is_finite() { filt_r } else { 0.0 };
        StereoSample {
            left: self.state_l.mul_add(self.wet, input.left),
            right: self.state_r.mul_add(self.wet, input.right),
        }
    }
}

/// Renders a single pitched tone burst using [`LiteOscillator`] into `canvas`.
pub(crate) fn render_tone_burst(canvas: &mut StereoCanvas, spec: ToneBurstSpec) {
    let mut osc = new_osc();
    let gains = pan_gains(spec.pan);
    let end = spec
        .start_frame
        .saturating_add(spec.duration_frames)
        .min(canvas.frames());
    let dur_s = frames_to_secs(spec.duration_frames);
    let tail_s = dur_s.min(0.008);
    for frame in spec.start_frame..end {
        let t_s = frames_to_secs(frame - spec.start_frame);
        let freq = exp_glide(spec.freq_start_hz, spec.freq_end_hz, t_s, spec.pitch_tau_s);
        let env =
            attack_decay_env(t_s, spec.attack_s, spec.decay_s) * gate_env(t_s, dur_s, 0.0, tail_s);
        let raw = osc.process_sample_hz(freq, spec.waveform);
        canvas.add_panned(frame, raw * env * spec.gain, gains);
    }
}

/// Renders a filtered noise burst using [`LiteNoise`] / [`PinkNoise`] and [`LiteSvf`].
pub(crate) fn render_noise_burst(canvas: &mut StereoCanvas, spec: NoiseBurstSpec) {
    let mut white = new_noise(spec.seed);
    let mut pink = PinkNoise::new(spec.seed.wrapping_add(17));
    let mut svf = new_svf(spec.filter_type, spec.cutoff_start_hz, spec.q);
    let gains = pan_gains(spec.pan);
    let end = spec
        .start_frame
        .saturating_add(spec.duration_frames)
        .min(canvas.frames());
    let dur_s = frames_to_secs(spec.duration_frames);
    let tail_s = dur_s.min(0.010);
    for frame in spec.start_frame..end {
        let rel = frame - spec.start_frame;
        if rel.trailing_zeros() >= 4 {
            let ratio = frame_ratio(rel, spec.duration_frames);
            let cutoff =
                (spec.cutoff_end_hz - spec.cutoff_start_hz).mul_add(ratio, spec.cutoff_start_hz);
            svf.set_svf_q(cutoff, spec.q, spec.filter_type, SAMPLE_RATE_F32);
        }
        let t_s = frames_to_secs(rel);
        let src = if spec.pink {
            pink.next_sample()
        } else {
            white.process_sample()
        };
        let env =
            attack_decay_env(t_s, spec.attack_s, spec.decay_s) * gate_env(t_s, dur_s, 0.0, tail_s);
        let filtered = svf.process(src);
        canvas.add_panned(frame, filtered * env * spec.gain, gains);
    }
}

/// Soft-limits a single sample cleanly into `[-HARD_CEILING, HARD_CEILING]` using `tonband`.
#[inline]
pub(crate) fn soft_limit_sample(sample: f32) -> f32 {
    if !sample.is_finite() {
        return 0.0;
    }
    let mag = sample.abs();
    if mag <= LIMIT_KNEE {
        return sample;
    }
    let excess = (mag - LIMIT_KNEE) / LIMIT_HEADROOM;
    let shaped = LIMIT_HEADROOM.mul_add(fast_tanh_pade76(excess), LIMIT_KNEE);
    shaped.copysign(sample).clamp(-HARD_CEILING, HARD_CEILING)
}

/// Computes the peak absolute amplitude of an interleaved stereo buffer.
pub(crate) fn peak_abs(interleaved: &[f32]) -> f32 {
    let mut peak = 0.0_f32;
    for &sample in interleaved {
        if sample.is_finite() {
            let mag = sample.abs();
            if mag > peak {
                peak = mag;
            }
        }
    }
    peak
}

/// Computes linear RMS of an interleaved stereo buffer in `f64`.
pub(crate) fn rms_linear_f64(interleaved: &[f32]) -> f64 {
    if interleaved.is_empty() {
        return 0.0;
    }
    let mut sum_sq = 0.0_f64;
    for &sample in interleaved {
        let clean = if sample.is_finite() {
            f64::from(sample)
        } else {
            0.0
        };
        sum_sq = clean.mul_add(clean, sum_sq);
    }
    (sum_sq / usize_to_f64(interleaved.len())).sqrt()
}

/// Removes residual DC bias independently from left and right interleaved channels.
fn remove_dc_interleaved(interleaved: &mut [f32]) {
    let frames = interleaved.len() / 2;
    if frames == 0 {
        return;
    }
    let mut sum_l = 0.0_f64;
    let mut sum_r = 0.0_f64;
    for chunk in interleaved.as_chunks::<2>().0 {
        sum_l += f64::from(if chunk[0].is_finite() { chunk[0] } else { 0.0 });
        sum_r += f64::from(if chunk[1].is_finite() { chunk[1] } else { 0.0 });
    }
    let inv = 1.0 / usize_to_f64(frames);
    let mean_l = f64_to_f32_lossy_safe(sum_l * inv);
    let mean_r = f64_to_f32_lossy_safe(sum_r * inv);
    for chunk in interleaved.as_chunks_mut::<2>().0 {
        chunk[0] -= mean_l;
        chunk[1] -= mean_r;
    }
}

/// Safely converts a finite `f64` scalar into `f32` via IEEE-754 bit extraction without
/// truncation casts.
#[must_use]
pub(crate) fn f64_to_f32_lossy_safe(value: f64) -> f32 {
    if !value.is_finite() || value == 0.0 {
        return 0.0;
    }
    let bits = value.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp64 = u32::try_from((bits >> 52) & 0x7FF).unwrap_or(0);
    let frac64 = bits & 0x000F_FFFF_FFFF_FFFF;
    if exp64 <= 896 {
        return 0.0;
    }
    let exp32 = exp64 - 896;
    if exp32 >= 255 {
        return if sign == 0 { f32::MAX } else { -f32::MAX };
    }
    let frac32 = u32::try_from(frac64 >> 29).unwrap_or(0);
    f32::from_bits(sign | (exp32 << 23) | frac32)
}

/// Converts a `f32` in `[-1.0, 1.0]` to signed 16-bit PCM using pure-safe IEEE-754 bit extraction.
#[must_use]
pub(crate) fn f32_to_i16_pcm(sample: f32) -> i16 {
    let clamped = if sample.is_finite() {
        sample.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let scaled = clamped * 32_767.0;
    let mag = scaled.abs() + 0.5;
    let bits = mag.to_bits();
    let exp = (bits >> 23) & 0xFF;
    let int_mag: u16 = if exp < 127 {
        0
    } else {
        let shift_up = exp - 127;
        if shift_up >= 15 {
            32_767
        } else {
            let mantissa = (bits & 0x007F_FFFF) | 0x0080_0000;
            let raw = mantissa >> (23 - shift_up);
            u16::try_from(raw.min(32_767)).unwrap_or(32_767)
        }
    };
    let signed = i16::try_from(int_mag).unwrap_or(i16::MAX);
    if clamped < 0.0 {
        signed.saturating_neg()
    } else {
        signed
    }
}

/// Applies smooth `sin^4` fade-in and fade-out ramps so edge samples hit exact zero with
/// zero clicks and `max(|first_48|) < 0.01`, `max(|last_48|) < 0.01`.
fn apply_oneshot_edge_fades(
    interleaved: &mut [f32],
    fade_in_frames: usize,
    fade_out_frames: usize,
) {
    let frames = interleaved.len() / 2;
    let fi = fade_in_frames.min(frames / 2);
    for frame in 0..fi {
        let u = frame_ratio(frame, fi);
        let s = (u * FRAC_PI_2).sin();
        let gain = s * s * s * s;
        let idx = frame * 2;
        interleaved[idx] *= gain;
        interleaved[idx + 1] *= gain;
    }
    let fo = fade_out_frames.min(frames / 2);
    for offset in 0..fo {
        let frame = frames - 1 - offset;
        let u = frame_ratio(offset, fo);
        let s = (u * FRAC_PI_2).sin();
        let gain = s * s * s * s;
        let idx = frame * 2;
        interleaved[idx] *= gain;
        interleaved[idx + 1] *= gain;
    }
}

/// Masters a one-shot [`StereoCanvas`] using `tonband::game_audio::StereoMasterStage`.
pub(crate) fn finalize_oneshot(mut canvas: StereoCanvas, spec: OneshotMasterSpec) -> StereoBuffer {
    let mut master = StereoMasterStage::new(SAMPLE_RATE_F32, spec.width_mix.clamp(0.0, 0.75));
    master.process_stereo_interleaved(&mut canvas.data);
    remove_dc_interleaved(&mut canvas.data);
    let peak = peak_abs(&canvas.data);
    if peak > 1.0e-6 {
        let target = spec.target_peak.clamp(0.05, 0.92);
        canvas.scale(target / peak);
    }
    for sample in &mut canvas.data {
        *sample = soft_limit_sample(*sample);
    }
    apply_oneshot_edge_fades(&mut canvas.data, spec.fade_in_frames, spec.fade_out_frames);
    StereoBuffer {
        sample_rate: SAMPLE_RATE_HZ,
        interleaved: canvas.data,
    }
}

/// Masters a seamless looping [`StereoCanvas`] rendered with preroll and overlap tail.
pub(crate) fn finalize_loop(raw: &StereoCanvas, spec: LoopMasterSpec) -> StereoBuffer {
    let mut looped = StereoCanvas::new(spec.loop_frames);
    let overlap = spec.overlap_frames.min(spec.loop_frames / 2);
    for frame in 0..spec.loop_frames {
        let src_frame = spec.preroll_frames + frame;
        let sample = raw.get_frame(src_frame);
        looped.set_frame(frame, sample);
    }
    for frame in 0..overlap {
        let head = looped.get_frame(frame);
        let tail = raw.get_frame(spec.preroll_frames + spec.loop_frames + frame);
        let u = frame_ratio(frame, overlap);
        let blended = if spec.equal_power_crossfade {
            let w_head = (u * FRAC_PI_2).sin();
            let w_tail = (u * FRAC_PI_2).cos();
            StereoSample {
                left: head.left.mul_add(w_head, tail.left * w_tail),
                right: head.right.mul_add(w_head, tail.right * w_tail),
            }
        } else {
            let fade_tail = 1.0 - u * u * u;
            StereoSample {
                left: tail.left.mul_add(fade_tail, head.left),
                right: tail.right.mul_add(fade_tail, head.right),
            }
        };
        looped.set_frame(frame, blended);
    }

    // Warm up the master stage using the final 0.5 s of the loop so filter state matches the seam.
    let warmup_frames = ms_to_frames(500).min(spec.loop_frames);
    let warmup_start = (spec.loop_frames - warmup_frames) * 2;
    let mut staged = Vec::with_capacity((warmup_frames + spec.loop_frames) * 2);
    staged.extend_from_slice(&looped.data[warmup_start..]);
    staged.extend_from_slice(&looped.data);
    let mut master = StereoMasterStage::new(SAMPLE_RATE_F32, spec.width_mix.clamp(0.0, 0.75));
    master.process_stereo_interleaved(&mut staged);
    let mut body = staged.split_off(warmup_frames * 2);

    remove_dc_interleaved(&mut body);
    let current_rms = rms_linear_f64(&body);
    if current_rms > 1.0e-7 {
        let target_rms = 10.0_f64.powf(f64::from(spec.target_rms_dbfs) / 20.0);
        let peak = f64::from(peak_abs(&body).max(1.0e-6));
        let rms_gain = target_rms / current_rms;
        let peak_cap_gain = f64::from(spec.max_peak.clamp(0.1, 0.92)) / peak;
        let gain = f64_to_f32_lossy_safe(rms_gain.min(peak_cap_gain));
        for sample in &mut body {
            *sample = soft_limit_sample(*sample * gain);
        }
    }

    // Smooth micro-seam stitch over 192 frames (4 ms) so |first - last| is strictly tiny.
    polish_loop_seam(&mut body, 192);
    StereoBuffer {
        sample_rate: SAMPLE_RATE_HZ,
        interleaved: body,
    }
}

/// Applies a tiny symmetric raised-cosine endpoint reconciliation so loop wrap is click-free.
fn polish_loop_seam(interleaved: &mut [f32], span_frames: usize) {
    let frames = interleaved.len() / 2;
    let span = span_frames.min(frames / 4);
    if span == 0 {
        return;
    }
    let last_idx = (frames - 1) * 2;
    let mid_l = f32::midpoint(interleaved[0], interleaved[last_idx]);
    let mid_r = f32::midpoint(interleaved[1], interleaved[last_idx + 1]);
    for i in 0..span {
        let u = frame_ratio(i, span);
        let w = f32::midpoint(1.0, (PI * u).cos());
        let head = i * 2;
        interleaved[head] = (mid_l - interleaved[head]).mul_add(w, interleaved[head]);
        interleaved[head + 1] = (mid_r - interleaved[head + 1]).mul_add(w, interleaved[head + 1]);
        let tail = (frames - 1 - i) * 2;
        interleaved[tail] = (mid_l - interleaved[tail]).mul_add(w, interleaved[tail]);
        interleaved[tail + 1] = (mid_r - interleaved[tail + 1]).mul_add(w, interleaved[tail + 1]);
    }
}

/// Returns a deterministic unit-interval pseudo-random float in `[0.0, 1.0]` from a `u32` seed.
#[inline]
pub(crate) fn hash_u32_unit(seed: u32) -> f32 {
    let mut x = seed ^ 0x9E37_79B9;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    let top16 = u16::try_from(x >> 16).unwrap_or(0);
    f32::from(top16) / f32::from(u16::MAX)
}

/// Computes `sin(TAU * phase)` for normalized `phase`.
#[inline]
pub(crate) fn sin_turns(phase: f32) -> f32 {
    (TAU * phase).sin()
}
