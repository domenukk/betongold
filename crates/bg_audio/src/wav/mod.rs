//! Minimal pure-Rust RIFF/WAVE 16-bit PCM stereo encoder.

use crate::{AudioError, StereoBuffer, dsp::f32_to_i16_pcm};

/// WAV format code for uncompressed linear PCM.
const PCM_FORMAT_CODE: u16 = 1;
/// Stereo channel count.
const STEREO_CHANNELS: u16 = 2;
/// Bits per PCM sample.
const BITS_PER_SAMPLE: u16 = 16;
/// Bytes per stereo frame (`2 channels * 2 bytes`).
const BLOCK_ALIGN: u16 = STEREO_CHANNELS * (BITS_PER_SAMPLE / 8);

/// Encodes an interleaved stereo [`StereoBuffer`] as a 16-bit signed PCM RIFF/WAVE file.
///
/// # Errors
///
/// Returns [`AudioError::OddInterleavedLength`] if `buffer.interleaved.len()` is odd, or
/// [`AudioError::WavTooLarge`] if the encoded payload exceeds the 32-bit RIFF chunk limit.
pub fn encode_wav_pcm16(buffer: &StereoBuffer) -> Result<Vec<u8>, AudioError> {
    if !buffer.interleaved.len().is_multiple_of(2) {
        return Err(AudioError::OddInterleavedLength {
            samples: buffer.interleaved.len(),
        });
    }
    let data_bytes = u32::try_from(buffer.interleaved.len().saturating_mul(2))
        .map_err(|_| AudioError::WavTooLarge)?;
    let riff_size = data_bytes.checked_add(36).ok_or(AudioError::WavTooLarge)?;
    let byte_rate = buffer
        .sample_rate
        .checked_mul(u32::from(BLOCK_ALIGN))
        .ok_or(AudioError::WavTooLarge)?;

    let mut out = Vec::with_capacity(buffer.interleaved.len().saturating_mul(2) + 44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&PCM_FORMAT_CODE.to_le_bytes());
    out.extend_from_slice(&STEREO_CHANNELS.to_le_bytes());
    out.extend_from_slice(&buffer.sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&BLOCK_ALIGN.to_le_bytes());
    out.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &sample in &buffer.interleaved {
        out.extend_from_slice(&f32_to_i16_pcm(sample).to_le_bytes());
    }
    Ok(out)
}
