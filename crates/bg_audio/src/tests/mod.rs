//! Automated audio QA verification tests covering all 30 canonical `BETONGOLD` cues.

use crate::{
    AudioError, SAMPLE_RATE_HZ, SoundCue, StereoBuffer, encode_wav_pcm16, synthesize_cue,
    try_synthesize_by_name,
};

const EXPECTED_NAMES: [&str; 31] = [
    "build_place",
    "road_place",
    "merge_block",
    "rent_hike",
    "rent_lower",
    "upgrade_start",
    "upgrade_done",
    "demolish",
    "coin_payout",
    "stamp_decree",
    "gavel_win",
    "gavel_lose",
    "protest_whistle",
    "police_siren",
    "disaster_alert",
    "pipe_burst",
    "ui_click",
    "ui_error",
    "victory_fanfare",
    "defeat_trombone",
    "ambience_city",
    "ambience_rain",
    "music_loop",
    "dilemma_pop",
    "advisor_chime",
    "rival_taunt",
    "offshore_skim",
    "raid_siren",
    "undo_pop",
    "music_tense",
    "music_night",
];

#[test]
fn cue_catalog_matches_contract_names() {
    assert_eq!(SoundCue::ALL.len(), EXPECTED_NAMES.len());
    for (idx, expected) in EXPECTED_NAMES.iter().enumerate() {
        let cue = SoundCue::ALL[idx];
        assert_eq!(cue.as_str(), *expected);
        assert_eq!(SoundCue::from_name(expected), Some(cue));
    }
    assert_eq!(SoundCue::from_name("nonexistent_cue"), None);
    assert_eq!(
        try_synthesize_by_name("nonexistent_cue").unwrap_err(),
        AudioError::UnknownCue {
            name: String::from("nonexistent_cue"),
        }
    );
    let looping_count = SoundCue::ALL.iter().filter(|cue| cue.is_looping()).count();
    assert_eq!(looping_count, 5);
    assert!(SoundCue::AmbienceCity.is_looping());
    assert!(SoundCue::AmbienceRain.is_looping());
    assert!(SoundCue::MusicLoop.is_looping());
    assert!(SoundCue::MusicTense.is_looping());
    assert!(SoundCue::MusicNight.is_looping());
}

#[test]
fn all_cues_pass_audio_qa_gates() {
    for cue in SoundCue::ALL {
        let name = cue.as_str();
        let buf = synthesize_cue(cue);
        assert_eq!(buf.sample_rate, SAMPLE_RATE_HZ, "{name}: wrong sample rate");
        assert!(!buf.interleaved.is_empty(), "{name}: empty buffer");
        assert!(
            buf.interleaved.len().is_multiple_of(2),
            "{name}: odd interleaved sample count"
        );
        for &sample in &buf.interleaved {
            assert!(sample.is_finite(), "{name}: non-finite sample");
            assert!(
                (-0.95..=0.95).contains(&sample),
                "{name}: sample {sample} outside [-0.95, 0.95]"
            );
        }

        let metrics = buf.measure_metrics();
        assert!(metrics.peak <= 0.96, "{name}: peak {} > 0.96", metrics.peak);
        assert!(
            metrics.dc_offset < 0.01,
            "{name}: dc_offset {} >= 0.01",
            metrics.dc_offset
        );
        assert!(
            metrics.rms_dbfs > -42.0,
            "{name}: RMS {:.2} dBFS below silence floor",
            metrics.rms_dbfs
        );

        if cue.is_looping() {
            assert!(
                metrics.loop_seam_delta < 0.02,
                "{name}: loop_seam_delta {} >= 0.02",
                metrics.loop_seam_delta
            );
            let expected_frames = match cue {
                SoundCue::AmbienceCity | SoundCue::AmbienceRain => 192_000,
                SoundCue::MusicLoop | SoundCue::MusicTense | SoundCue::MusicNight => 768_000,
                _ => 0,
            };
            assert_eq!(
                metrics.frames, expected_frames,
                "{name}: unexpected loop length"
            );
        } else {
            assert!(
                metrics.head_48_peak < 0.01,
                "{name}: head_48_peak {} >= 0.01",
                metrics.head_48_peak
            );
            assert!(
                metrics.tail_48_peak < 0.01,
                "{name}: tail_48_peak {} >= 0.01",
                metrics.tail_48_peak
            );
        }
    }
}

#[test]
fn looping_cues_hit_loudness_and_stereo_width_targets() {
    let city = synthesize_cue(SoundCue::AmbienceCity);
    let rain = synthesize_cue(SoundCue::AmbienceRain);
    let music = synthesize_cue(SoundCue::MusicLoop);
    let tense = synthesize_cue(SoundCue::MusicTense);
    let night = synthesize_cue(SoundCue::MusicNight);

    let city_m = city.measure_metrics();
    let rain_m = rain.measure_metrics();
    let music_m = music.measure_metrics();
    let tense_m = tense.measure_metrics();
    let night_m = night.measure_metrics();

    assert!(
        (-28.5..=-23.5).contains(&city_m.rms_dbfs),
        "ambience_city rms {:.2} dBFS out of range",
        city_m.rms_dbfs
    );
    assert!(
        (-26.5..=-21.5).contains(&rain_m.rms_dbfs),
        "ambience_rain rms {:.2} dBFS out of range",
        rain_m.rms_dbfs
    );
    assert!(
        (-20.5..=-15.5).contains(&music_m.rms_dbfs),
        "music_loop rms {:.2} dBFS out of range",
        music_m.rms_dbfs
    );
    assert!(
        (-20.5..=-15.5).contains(&tense_m.rms_dbfs),
        "music_tense rms {:.2} dBFS out of range",
        tense_m.rms_dbfs
    );
    assert!(
        tense_m.loop_seam_delta < 1.0e-5,
        "music_tense loop_seam_delta {} not exact zero",
        tense_m.loop_seam_delta
    );
    assert_eq!(music.frame_count(), tense.frame_count());
    assert!(
        (-20.5..=-15.5).contains(&night_m.rms_dbfs),
        "music_night rms {:.2} dBFS out of range",
        night_m.rms_dbfs
    );
    assert!(
        night_m.loop_seam_delta < 1.0e-5,
        "music_night loop_seam_delta {} not exact zero",
        night_m.loop_seam_delta
    );
    assert_eq!(music.frame_count(), night.frame_count());
    assert!(
        night_m.stereo_diff_rms > 0.005,
        "music_night lacks stereo width: {}",
        night_m.stereo_diff_rms
    );

    assert!(
        rain_m.stereo_diff_rms > 0.005,
        "ambience_rain lacks stereo width: {}",
        rain_m.stereo_diff_rms
    );
    assert!(
        music_m.stereo_diff_rms > 0.005,
        "music_loop lacks stereo width: {}",
        music_m.stereo_diff_rms
    );
    assert!(
        tense_m.stereo_diff_rms > 0.005,
        "music_tense lacks stereo width: {}",
        tense_m.stereo_diff_rms
    );
    assert!(
        city_m.stereo_diff_rms > 0.002,
        "ambience_city lacks stereo width: {}",
        city_m.stereo_diff_rms
    );
}

#[test]
fn synthesis_is_deterministic_and_wav_encodes_cleanly() {
    let a = synthesize_cue(SoundCue::MergeBlock);
    let b = synthesize_cue(SoundCue::MergeBlock);
    assert_eq!(a.interleaved.len(), b.interleaved.len());
    for (sa, sb) in a.interleaved.iter().zip(b.interleaved.iter()) {
        assert_eq!(sa.to_bits(), sb.to_bits());
    }

    let click = synthesize_cue(SoundCue::UiClick);
    assert_eq!(click.frame_count(), 2_160);
    let wav = encode_wav_pcm16(&click).expect("WAV encode must succeed");
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[12..16], b"fmt ");
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(wav.len(), 44 + click.interleaved.len() * 2);

    let bad = StereoBuffer {
        sample_rate: SAMPLE_RATE_HZ,
        interleaved: vec![0.0, 0.1, 0.2],
    };
    assert_eq!(
        encode_wav_pcm16(&bad).unwrap_err(),
        AudioError::OddInterleavedLength { samples: 3 }
    );
}
