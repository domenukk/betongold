//! Ring-1 pure-Rust procedural `48 kHz` stereo audio synthesizer for `BETONGOLD`.
//!
//! All 30 canonical cues from `docs/CONTRACTS.md` and `docs/CONTRACTS_V2.md` are synthesized
//! deterministically at `48 kHz` stereo using `tonband` (`=0.2.0`) DSP primitives (`LiteOscillator`, `LiteNoise`, `LiteSvf`,
//! `DelayLine`, `KickSynth`, `HatSynth`, `StereoMasterStage`, `fast_tanh_pade76`) with zero
//! external audio assets and zero codec dependencies.

#![forbid(unsafe_code)]

mod ambience;
mod dsp;
mod music;
mod music_night;
mod music_tense;
mod sfx_civic;
mod sfx_core;
mod sfx_v2;
mod wav;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use crate::wav::encode_wav_pcm16;

/// Canonical output sample rate in Hz (`48 kHz`).
pub const SAMPLE_RATE_HZ: u32 = 48_000;

/// Errors returned when looking up cues by name or encoding WAV output.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AudioError {
    /// Requested cue identifier does not match any of the 30 canonical `AudioCue` names.
    #[error("unknown audio cue `{name}`")]
    UnknownCue {
        /// Unrecognized `snake_case` cue name.
        name: String,
    },
    /// Interleaved stereo buffer contained an odd number of samples.
    #[error("interleaved stereo buffer has odd sample count {samples}")]
    OddInterleavedLength {
        /// Observed interleaved sample count.
        samples: usize,
    },
    /// Encoded RIFF/WAVE payload exceeded the 32-bit chunk size limit.
    #[error("WAV payload exceeds 32-bit RIFF chunk limit")]
    WavTooLarge,
}

/// All 30 canonical `AudioCue` identifiers shared across `bg_kernel`, `bg_audio`, `bg_app`, and web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundCue {
    /// Tactile wooden-block and limestone placement thud plus tiny bright pop (`0.28 s`).
    BuildPlace,
    /// Crisp filtered asphalt brush and tamp tap (`0.18 s`).
    RoadPlace,
    /// Hydraulic bass drop, rising major-9th chime, and coin cascade (`1.15 s`).
    MergeBlock,
    /// Snappy vintage brass cash-register *Kling-ching!* (`0.38 s`).
    RentHike,
    /// Gentle soft descending marimba two-note sigh (`0.30 s`).
    RentLower,
    /// Energetic double-ratchet and hammer clink (`0.40 s`).
    UpgradeStart,
    /// Bright champagne-glass and brass-bell celebratory triad (`0.75 s`).
    UpgradeDone,
    /// Punchy low rumble and cascading filtered rubble crackle (`0.65 s`).
    Demolish,
    /// Crisp warm triple coin clink (`0.42 s`).
    CoinPayout,
    /// Heavy bureaucratic rubber-stamp *THWUMP-CHAK* plus smug chord (`0.45 s`).
    StampDecree,
    /// Dual courtroom wooden gavel *BANG-BANG* plus jaunty brass flourish (`0.90 s`).
    GavelWin,
    /// Courtroom gavel *BANG* plus dry comedic muted-brass minor dip (`0.85 s`).
    GavelLose,
    /// Twin-trill march whistle plus distant muffled crowd cheer swell (`0.70 s`).
    ProtestWhistle,
    /// Classic German two-tone *Tatütata* (`A4–D5`) 2-cycle motif (`1.20 s`).
    PoliceSiren,
    /// Dramatic witty teleprinter and vibraphone 4-note bulletin sting (`0.95 s`).
    DisasterAlert,
    /// Punchy metallic pop plus pressurized hissing steam burst (`0.75 s`).
    PipeBurst,
    /// Ultra-crisp tactile enamel-button tick (`0.045 s`).
    UiClick,
    /// Soft muted double wooden-buzz thud (`0.22 s`).
    UiError,
    /// Cheeky triumphant Tropico-meets-Berlin-cabaret brass fanfare (`2.40 s`).
    VictoryFanfare,
    /// Playful descending muted-trombone `wah-wah-wah-waaah` (`1.80 s`).
    DefeatTrombone,
    /// Warm gentle seamless Berlin city hum, linden rustle, and distant tram shimmer (`4.0 s`).
    AmbienceCity,
    /// Lush seamless stereo rain patter on terracotta roofs (`4.0 s`).
    AmbienceRain,
    /// Charming non-fatiguing seamless Berlin-minimal-meets-cabaret-marimba loop (`16.0 s`).
    MusicLoop,
    /// Playful crisp dramatic paper-flick and marimba 2-note curiosity chord (`0.35 s`).
    DilemmaPop,
    /// Gentle warm vintage rotary-phone/intercom double-ding (`0.24 s`).
    AdvisorChime,
    /// Smug descending brass-stinger plus monocle-tink chuckle motif (`0.55 s`).
    RivalTaunt,
    /// Silky Swiss vault-dial clicks plus stealthy shimmering harp/coin arpeggio (`0.65 s`).
    OffshoreSkim,
    /// Punchy brisk municipal-enforcement knock-knock-knock plus short 2-tone pulse (`0.85 s`).
    RaidSiren,
    /// Crisp soft reverse-zip/whoosh undo tick (`0.16 s`).
    UndoPop,
    /// Driving Berlin minimal techno-noir `16.0 s` seamless loop phase-locked to `MusicLoop`.
    MusicTense,
    /// Warm late-night Berlin Späti jazz-lounge `16.0 s` seamless loop phase-locked to `MusicLoop`.
    MusicNight,
}

impl SoundCue {
    /// Complete ordered list of all 31 canonical cues.
    pub const ALL: [Self; 31] = [
        Self::BuildPlace,
        Self::RoadPlace,
        Self::MergeBlock,
        Self::RentHike,
        Self::RentLower,
        Self::UpgradeStart,
        Self::UpgradeDone,
        Self::Demolish,
        Self::CoinPayout,
        Self::StampDecree,
        Self::GavelWin,
        Self::GavelLose,
        Self::ProtestWhistle,
        Self::PoliceSiren,
        Self::DisasterAlert,
        Self::PipeBurst,
        Self::UiClick,
        Self::UiError,
        Self::VictoryFanfare,
        Self::DefeatTrombone,
        Self::AmbienceCity,
        Self::AmbienceRain,
        Self::MusicLoop,
        Self::DilemmaPop,
        Self::AdvisorChime,
        Self::RivalTaunt,
        Self::OffshoreSkim,
        Self::RaidSiren,
        Self::UndoPop,
        Self::MusicTense,
        Self::MusicNight,
    ];

    /// Looks up a cue from its exact `snake_case` contract identifier.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "build_place" => Some(Self::BuildPlace),
            "road_place" => Some(Self::RoadPlace),
            "merge_block" => Some(Self::MergeBlock),
            "rent_hike" => Some(Self::RentHike),
            "rent_lower" => Some(Self::RentLower),
            "upgrade_start" => Some(Self::UpgradeStart),
            "upgrade_done" => Some(Self::UpgradeDone),
            "demolish" => Some(Self::Demolish),
            "coin_payout" => Some(Self::CoinPayout),
            "stamp_decree" => Some(Self::StampDecree),
            "gavel_win" => Some(Self::GavelWin),
            "gavel_lose" => Some(Self::GavelLose),
            "protest_whistle" => Some(Self::ProtestWhistle),
            "police_siren" => Some(Self::PoliceSiren),
            "disaster_alert" => Some(Self::DisasterAlert),
            "pipe_burst" => Some(Self::PipeBurst),
            "ui_click" => Some(Self::UiClick),
            "ui_error" => Some(Self::UiError),
            "victory_fanfare" => Some(Self::VictoryFanfare),
            "defeat_trombone" => Some(Self::DefeatTrombone),
            "ambience_city" => Some(Self::AmbienceCity),
            "ambience_rain" => Some(Self::AmbienceRain),
            "music_loop" => Some(Self::MusicLoop),
            "dilemma_pop" => Some(Self::DilemmaPop),
            "advisor_chime" => Some(Self::AdvisorChime),
            "rival_taunt" => Some(Self::RivalTaunt),
            "offshore_skim" => Some(Self::OffshoreSkim),
            "raid_siren" => Some(Self::RaidSiren),
            "undo_pop" => Some(Self::UndoPop),
            "music_tense" => Some(Self::MusicTense),
            "music_night" => Some(Self::MusicNight),
            _ => None,
        }
    }

    /// Returns the exact `snake_case` contract identifier for this cue.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BuildPlace => "build_place",
            Self::RoadPlace => "road_place",
            Self::MergeBlock => "merge_block",
            Self::RentHike => "rent_hike",
            Self::RentLower => "rent_lower",
            Self::UpgradeStart => "upgrade_start",
            Self::UpgradeDone => "upgrade_done",
            Self::Demolish => "demolish",
            Self::CoinPayout => "coin_payout",
            Self::StampDecree => "stamp_decree",
            Self::GavelWin => "gavel_win",
            Self::GavelLose => "gavel_lose",
            Self::ProtestWhistle => "protest_whistle",
            Self::PoliceSiren => "police_siren",
            Self::DisasterAlert => "disaster_alert",
            Self::PipeBurst => "pipe_burst",
            Self::UiClick => "ui_click",
            Self::UiError => "ui_error",
            Self::VictoryFanfare => "victory_fanfare",
            Self::DefeatTrombone => "defeat_trombone",
            Self::AmbienceCity => "ambience_city",
            Self::AmbienceRain => "ambience_rain",
            Self::MusicLoop => "music_loop",
            Self::DilemmaPop => "dilemma_pop",
            Self::AdvisorChime => "advisor_chime",
            Self::RivalTaunt => "rival_taunt",
            Self::OffshoreSkim => "offshore_skim",
            Self::RaidSiren => "raid_siren",
            Self::UndoPop => "undo_pop",
            Self::MusicTense => "music_tense",
            Self::MusicNight => "music_night",
        }
    }

    /// Returns `true` for the 5 seamless looping cues (`ambience_city`, `ambience_rain`,
    /// `music_loop`, `music_tense`, `music_night`).
    #[must_use]
    pub const fn is_looping(self) -> bool {
        matches!(
            self,
            Self::AmbienceCity
                | Self::AmbienceRain
                | Self::MusicLoop
                | Self::MusicTense
                | Self::MusicNight
        )
    }
}

/// Objective QA metrics measured on a synthesized [`StereoBuffer`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AudioMetrics {
    /// Total stereo frame count.
    pub frames: usize,
    /// Duration in seconds.
    pub duration_secs: f32,
    /// Peak absolute linear sample amplitude.
    pub peak: f32,
    /// Integrated RMS loudness in `dBFS`.
    pub rms_dbfs: f64,
    /// Maximum absolute per-channel DC offset.
    pub dc_offset: f64,
    /// Maximum channel discontinuity between first and last stereo frame.
    pub loop_seam_delta: f32,
    /// RMS of the side signal `0.5 * (L - R)` measuring stereo width.
    pub stereo_diff_rms: f64,
    /// Maximum absolute sample across the first 48 stereo frames.
    pub head_48_peak: f32,
    /// Maximum absolute sample across the last 48 stereo frames.
    pub tail_48_peak: f32,
}

/// Synthesized `48 kHz` interleaved stereo PCM buffer strictly bounded within `[-0.95, 0.95]`.
#[derive(Debug, Clone)]
pub struct StereoBuffer {
    /// Sample rate in Hz (always [`SAMPLE_RATE_HZ`]).
    pub sample_rate: u32,
    /// Interleaved `[L0, R0, L1, R1, ...]` stereo samples, all finite in `[-0.95, 0.95]`.
    pub interleaved: Vec<f32>,
}

impl StereoBuffer {
    /// Returns the number of stereo frames.
    #[must_use]
    pub const fn frame_count(&self) -> usize {
        self.interleaved.len() / 2
    }

    /// Returns the duration in seconds at [`SAMPLE_RATE_HZ`].
    #[must_use]
    pub fn duration_secs(&self) -> f32 {
        dsp::frames_to_secs(self.frame_count())
    }

    /// Computes peak, RMS dBFS, DC offset, loop-seam delta, stereo width, and edge peaks.
    #[must_use]
    pub fn measure_metrics(&self) -> AudioMetrics {
        let frames = self.frame_count();
        let peak = dsp::peak_abs(&self.interleaved);
        let rms = dsp::rms_linear_f64(&self.interleaved);
        let rms_dbfs = if rms > 1.0e-12 {
            20.0 * rms.log10()
        } else {
            -120.0
        };
        let mut sum_l = 0.0_f64;
        let mut sum_r = 0.0_f64;
        let mut side_sq = 0.0_f64;
        for chunk in self.interleaved.as_chunks::<2>().0 {
            let left = f64::from(chunk[0]);
            let right = f64::from(chunk[1]);
            sum_l += left;
            sum_r += right;
            let side = 0.5 * (left - right);
            side_sq = side.mul_add(side, side_sq);
        }
        let inv_frames = if frames > 0 {
            1.0 / dsp::usize_to_f64(frames)
        } else {
            0.0
        };
        let dc_offset = (sum_l * inv_frames).abs().max((sum_r * inv_frames).abs());
        let stereo_diff_rms = (side_sq * inv_frames).sqrt();
        let loop_seam_delta = if frames >= 2 {
            let last = (frames - 1) * 2;
            let dl = (self.interleaved[0] - self.interleaved[last]).abs();
            let dr = (self.interleaved[1] - self.interleaved[last + 1]).abs();
            dl.max(dr)
        } else {
            0.0
        };
        let edge_frames = frames.min(48);
        let head_48_peak = dsp::peak_abs(&self.interleaved[..edge_frames * 2]);
        let tail_start = frames.saturating_sub(edge_frames) * 2;
        let tail_48_peak = dsp::peak_abs(&self.interleaved[tail_start..]);
        AudioMetrics {
            frames,
            duration_secs: self.duration_secs(),
            peak,
            rms_dbfs,
            dc_offset,
            loop_seam_delta,
            stereo_diff_rms,
            head_48_peak,
            tail_48_peak,
        }
    }
}

/// Synthesizes a single canonical `48 kHz` stereo [`StereoBuffer`] deterministically.
#[must_use]
pub fn synthesize_cue(cue: SoundCue) -> StereoBuffer {
    match cue {
        SoundCue::BuildPlace => sfx_core::build_place(),
        SoundCue::RoadPlace => sfx_core::road_place(),
        SoundCue::MergeBlock => sfx_core::merge_block(),
        SoundCue::RentHike => sfx_core::rent_hike(),
        SoundCue::RentLower => sfx_core::rent_lower(),
        SoundCue::UpgradeStart => sfx_core::upgrade_start(),
        SoundCue::UpgradeDone => sfx_core::upgrade_done(),
        SoundCue::Demolish => sfx_core::demolish(),
        SoundCue::CoinPayout => sfx_core::coin_payout(),
        SoundCue::UiClick => sfx_core::ui_click(),
        SoundCue::UiError => sfx_core::ui_error(),
        SoundCue::StampDecree => sfx_civic::stamp_decree(),
        SoundCue::GavelWin => sfx_civic::gavel_win(),
        SoundCue::GavelLose => sfx_civic::gavel_lose(),
        SoundCue::ProtestWhistle => sfx_civic::protest_whistle(),
        SoundCue::PoliceSiren => sfx_civic::police_siren(),
        SoundCue::DisasterAlert => sfx_civic::disaster_alert(),
        SoundCue::PipeBurst => sfx_civic::pipe_burst(),
        SoundCue::VictoryFanfare => sfx_civic::victory_fanfare(),
        SoundCue::DefeatTrombone => sfx_civic::defeat_trombone(),
        SoundCue::AmbienceCity => ambience::ambience_city(),
        SoundCue::AmbienceRain => ambience::ambience_rain(),
        SoundCue::MusicLoop => music::music_loop(),
        SoundCue::DilemmaPop => sfx_v2::dilemma_pop(),
        SoundCue::AdvisorChime => sfx_v2::advisor_chime(),
        SoundCue::RivalTaunt => sfx_v2::rival_taunt(),
        SoundCue::OffshoreSkim => sfx_v2::offshore_skim(),
        SoundCue::RaidSiren => sfx_v2::raid_siren(),
        SoundCue::UndoPop => sfx_v2::undo_pop(),
        SoundCue::MusicTense => music_tense::music_tense(),
        SoundCue::MusicNight => music_night::music_night(),
    }
}

/// Looks up a cue by `snake_case` name and synthesizes it.
///
/// # Errors
///
/// Returns [`AudioError::UnknownCue`] if `name` is not one of the 30 contract cue identifiers.
pub fn try_synthesize_by_name(name: &str) -> Result<StereoBuffer, AudioError> {
    SoundCue::from_name(name)
        .map(synthesize_cue)
        .ok_or_else(|| AudioError::UnknownCue {
            name: name.to_owned(),
        })
}
