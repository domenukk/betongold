//! Native headless RGBA8 GPU readback unpacking and atomic PNG writing.

use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
};

use image::{ColorType, ImageEncoder, codecs::png::PngEncoder};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Bytes per pixel for `TextureFormat::Rgba8UnormSrgb`.
pub const RGBA8_BYTES_PER_PIXEL: usize = 4;

/// `wgpu` required alignment in bytes for texture-to-buffer copy rows (`COPY_BYTES_PER_ROW_ALIGNMENT`).
pub const COPY_BYTES_PER_ROW_ALIGNMENT: usize = 256;

/// Summary pixel statistics recorded for each captured `PNG` frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameStats {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Encoded `PNG` file size in bytes.
    pub file_bytes: u64,
    /// Mean Rec.709-like luma in `[0.0, 255.0]`.
    pub mean_luma: f32,
    /// Minimum pixel luma in `[0, 255]`.
    pub min_luma: u8,
    /// Maximum pixel luma in `[0, 255]`.
    pub max_luma: u8,
    /// Whether the frame contains non-black RGB pixels (`max_luma > 0`).
    pub non_black: bool,
}

/// Errors produced when unpacking or encoding a GPU readback frame.
#[derive(Debug, Error)]
pub enum ReadbackError {
    /// Frame dimensions are zero or overflow `usize` byte arithmetic.
    #[error("invalid readback frame dimensions {width}x{height}")]
    InvalidDimensions {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
    },
    /// Raw buffer from `wgpu` is shorter than the expected aligned/tight size.
    #[error(
        "readback buffer too short for {width}x{height}: got {actual_bytes} bytes, expected at least {expected_bytes} bytes (aligned_row={aligned_row})"
    )]
    BufferTooShort {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
        /// Actual buffer length in bytes.
        actual_bytes: usize,
        /// Minimum required buffer length in bytes.
        expected_bytes: usize,
        /// 256-byte-aligned row stride in bytes.
        aligned_row: usize,
    },
    /// Filesystem I/O failure while writing or renaming the `PNG`.
    #[error("I/O error writing `{path}`: {source}")]
    Io {
        /// Target file path.
        path: String,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// `PNG` encoder error.
    #[error("failed to encode PNG `{path}`: {source}")]
    Encode {
        /// Target file path.
        path: String,
        /// Underlying `image` crate error.
        #[source]
        source: image::ImageError,
    },
}

/// Rounds `unaligned` up to the nearest multiple of [`COPY_BYTES_PER_ROW_ALIGNMENT`].
#[must_use]
pub const fn align_copy_bytes_per_row(unaligned: usize) -> usize {
    let rem = unaligned % COPY_BYTES_PER_ROW_ALIGNMENT;
    if rem == 0 {
        unaligned
    } else {
        unaligned.saturating_add(COPY_BYTES_PER_ROW_ALIGNMENT - rem)
    }
}

/// Unpacks a raw GPU readback `RGBA8` buffer into tightly packed `width * height * 4` bytes,
/// returning a zero-copy slice when `width * 4` is already 256-byte aligned (such as `1280x720`).
///
/// # Errors
/// Returns [`ReadbackError::InvalidDimensions`] or [`ReadbackError::BufferTooShort`] if the
/// dimensions are invalid or `raw` is smaller than required.
pub fn unpack_rgba_frame<'a>(
    raw: &'a [u8],
    width: u32,
    height: u32,
    scratch: &'a mut Vec<u8>,
) -> Result<&'a [u8], ReadbackError> {
    if width == 0 || height == 0 {
        return Err(ReadbackError::InvalidDimensions { width, height });
    }
    let width_usize =
        usize::try_from(width).map_err(|_| ReadbackError::InvalidDimensions { width, height })?;
    let height_usize =
        usize::try_from(height).map_err(|_| ReadbackError::InvalidDimensions { width, height })?;
    let row_bytes = width_usize
        .checked_mul(RGBA8_BYTES_PER_PIXEL)
        .ok_or(ReadbackError::InvalidDimensions { width, height })?;
    let tight_len = row_bytes
        .checked_mul(height_usize)
        .ok_or(ReadbackError::InvalidDimensions { width, height })?;
    let aligned_row = align_copy_bytes_per_row(row_bytes);
    let aligned_len = aligned_row
        .checked_mul(height_usize)
        .ok_or(ReadbackError::InvalidDimensions { width, height })?;

    if raw.len() == tight_len {
        return Ok(raw);
    }
    let Some(padded) = raw.get(..aligned_len) else {
        return Err(ReadbackError::BufferTooShort {
            width,
            height,
            actual_bytes: raw.len(),
            expected_bytes: aligned_len,
            aligned_row,
        });
    };

    if scratch.len() != tight_len {
        scratch.resize(tight_len, 0);
    }
    for row in 0..height_usize {
        let src_start = row * aligned_row;
        let dst_start = row * row_bytes;
        if let (Some(src), Some(dst)) = (
            padded.get(src_start..src_start + row_bytes),
            scratch.get_mut(dst_start..dst_start + row_bytes),
        ) {
            dst.copy_from_slice(src);
        }
    }
    Ok(scratch.as_slice())
}

/// Computes luma summary statistics over tightly packed `RGBA8` pixels.
#[must_use]
pub fn compute_frame_stats(
    tight_rgba: &[u8],
    width: u32,
    height: u32,
    file_bytes: u64,
) -> FrameStats {
    let mut sum_luma = 0_f64;
    let mut min_luma = u8::MAX;
    let mut max_luma = 0_u8;
    let mut pixel_count = 0_u32;

    let pixels = tight_rgba.as_chunks::<RGBA8_BYTES_PER_PIXEL>().0;
    for chunk in pixels {
        let r = u32::from(chunk[0]);
        let g = u32::from(chunk[1]);
        let b = u32::from(chunk[2]);
        // Integer approximation of 0.2126*R + 0.7152*G + 0.0722*B scaled by 1024.
        let luma_u32 = (r * 218 + g * 732 + b * 74) >> 10;
        let luma_u8 = u8::try_from(luma_u32.min(255)).unwrap_or(u8::MAX);
        min_luma = min_luma.min(luma_u8);
        max_luma = max_luma.max(luma_u8);
        sum_luma += f64::from(luma_u8);
        pixel_count = pixel_count.saturating_add(1);
    }

    if pixel_count == 0 {
        min_luma = 0;
    }
    let mean_f64 = if pixel_count == 0 {
        0.0
    } else {
        sum_luma / f64::from(pixel_count)
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "mean_f64 is bounded in [0.0, 255.0], fitting cleanly in f32"
    )]
    let mean_luma = mean_f64 as f32;

    FrameStats {
        width,
        height,
        file_bytes,
        mean_luma,
        min_luma,
        max_luma,
        non_black: max_luma > 0,
    }
}

/// Unpacks `raw` GPU readback bytes and atomically writes an `RGBA8` `PNG` to `path`.
///
/// # Errors
/// Returns [`ReadbackError`] if unpacking, directory creation, `PNG` encoding, or atomic rename
/// fails.
pub fn save_rgba_png(
    path: &Path,
    raw: &[u8],
    width: u32,
    height: u32,
    scratch: &mut Vec<u8>,
) -> Result<FrameStats, ReadbackError> {
    let display = path.display().to_string();
    let tight = unpack_rgba_frame(raw, width, height, scratch)?;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| ReadbackError::Io {
            path: parent.display().to_string(),
            source,
        })?;
    }

    let tmp_path = temp_sibling_path(path);
    let file = fs::File::create(&tmp_path).map_err(|source| ReadbackError::Io {
        path: tmp_path.display().to_string(),
        source,
    })?;
    let writer = BufWriter::new(file);
    let encoder = PngEncoder::new(writer);
    encoder
        .write_image(tight, width, height, ColorType::Rgba8.into())
        .map_err(|source| ReadbackError::Encode {
            path: display.clone(),
            source,
        })?;
    fs::rename(&tmp_path, path).map_err(|source| ReadbackError::Io {
        path: display.clone(),
        source,
    })?;
    let file_bytes = fs::metadata(path)
        .map_err(|source| ReadbackError::Io {
            path: display,
            source,
        })?
        .len();
    Ok(compute_frame_stats(tight, width, height, file_bytes))
}

fn temp_sibling_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().map_or_else(
        || String::from("frame.png"),
        |os| os.to_string_lossy().into_owned(),
    );
    name.push_str(".tmp");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_copy_bytes_per_row_matches_wgpu_256() {
        assert_eq!(align_copy_bytes_per_row(0), 0);
        assert_eq!(align_copy_bytes_per_row(12), 256);
        assert_eq!(align_copy_bytes_per_row(256), 256);
        assert_eq!(align_copy_bytes_per_row(1_280 * 4), 1_280 * 4);
    }

    #[test]
    fn unpack_handles_aligned_zero_copy_and_padded_rows() {
        let aligned = vec![0x5Au8; 1_280 * 720 * 4];
        let mut scratch = Vec::new();
        let out = unpack_rgba_frame(&aligned, 1_280, 720, &mut scratch).expect("aligned ok");
        assert_eq!(out.len(), aligned.len());
        assert_eq!(scratch, Vec::<u8>::new());

        let mut padded = vec![0_u8; 256 * 2];
        padded[0..4].copy_from_slice(&[10, 20, 30, 255]);
        padded[256..260].copy_from_slice(&[40, 50, 60, 255]);
        let out_odd = unpack_rgba_frame(&padded, 3, 2, &mut scratch).expect("padded ok");
        assert_eq!(out_odd.len(), 3 * 2 * 4);
        assert_eq!(&out_odd[0..4], &[10, 20, 30, 255]);
        assert_eq!(&out_odd[12..16], &[40, 50, 60, 255]);
    }

    #[test]
    fn unpack_rejects_short_and_zero_dimensions() {
        let mut scratch = Vec::new();
        assert!(unpack_rgba_frame(&[], 0, 10, &mut scratch).is_err());
        assert!(unpack_rgba_frame(&[0_u8; 16], 1_280, 720, &mut scratch).is_err());
    }
}
