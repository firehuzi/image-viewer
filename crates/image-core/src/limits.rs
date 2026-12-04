use std::path::Path;
use std::time::Duration;

use crate::error::{ErrorCode, ImageError, ImageResult};

pub const DEFAULT_MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
pub const HARD_MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;
pub const DEFAULT_MAX_PIXELS: u64 = 100_000_000;
pub const HARD_MAX_PIXELS: u64 = 400_000_000;
pub const DEFAULT_MAX_SIDE: u32 = 30_000;
pub const HARD_MAX_SIDE: u32 = 65_535;
pub const DEFAULT_DECODE_TIMEOUT: Duration = Duration::from_secs(5);
pub const HARD_DECODE_TIMEOUT: Duration = Duration::from_secs(30);

/// Resource limits applied before and during decoding.
///
/// Defaults and hard caps come from SPEC §8. Environment overrides are
/// clamped to the hard caps and can never raise them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeLimits {
    pub max_file_bytes: u64,
    pub max_pixels: u64,
    pub max_side: u32,
    pub decode_timeout: Duration,
}

impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            max_pixels: DEFAULT_MAX_PIXELS,
            max_side: DEFAULT_MAX_SIDE,
            decode_timeout: DEFAULT_DECODE_TIMEOUT,
        }
    }
}

impl DecodeLimits {
    /// Read overrides from `IMAGE_VIEWER_*` environment variables.
    ///
    /// `IMAGE_VIEWER_MAX_FILE_BYTES`, `IMAGE_VIEWER_MAX_PIXELS`,
    /// `IMAGE_VIEWER_MAX_SIDE`, `IMAGE_VIEWER_DECODE_TIMEOUT_MS`.
    pub fn from_env() -> Self {
        let timeout_ms = env_u64("IMAGE_VIEWER_DECODE_TIMEOUT_MS", 0);
        let limits = Self {
            max_file_bytes: env_u64("IMAGE_VIEWER_MAX_FILE_BYTES", DEFAULT_MAX_FILE_BYTES),
            max_pixels: env_u64("IMAGE_VIEWER_MAX_PIXELS", DEFAULT_MAX_PIXELS),
            max_side: env_u64("IMAGE_VIEWER_MAX_SIDE", u64::from(DEFAULT_MAX_SIDE)) as u32,
            decode_timeout: if timeout_ms == 0 {
                DEFAULT_DECODE_TIMEOUT
            } else {
                Duration::from_millis(timeout_ms)
            },
        };
        limits.clamped()
    }

    /// Clamp every value to its hard cap.
    pub fn clamped(self) -> Self {
        Self {
            max_file_bytes: self.max_file_bytes.min(HARD_MAX_FILE_BYTES),
            max_pixels: self.max_pixels.min(HARD_MAX_PIXELS),
            max_side: self.max_side.min(HARD_MAX_SIDE),
            decode_timeout: if self.decode_timeout > HARD_DECODE_TIMEOUT {
                HARD_DECODE_TIMEOUT
            } else {
                self.decode_timeout
            },
        }
    }

    /// Reject files larger than the configured byte limit.
    pub fn check_file_size(&self, size_bytes: u64, path: &Path) -> ImageResult<()> {
        if size_bytes > self.max_file_bytes {
            return Err(ImageError::new(
                ErrorCode::FileTooLarge,
                format!(
                    "file size {size_bytes} bytes exceeds limit {} bytes",
                    self.max_file_bytes
                ),
            )
            .with_path(path));
        }
        Ok(())
    }

    /// Reject zero-sized or over-limit dimensions reported by the header.
    pub fn check_dimensions(&self, width: u32, height: u32, path: &Path) -> ImageResult<()> {
        if width == 0 || height == 0 {
            return Err(ImageError::new(
                ErrorCode::DecodeFailed,
                format!("invalid dimensions {width}x{height}"),
            )
            .with_path(path));
        }
        if width > self.max_side || height > self.max_side {
            return Err(ImageError::new(
                ErrorCode::ImageTooLarge,
                format!(
                    "image side {width}x{height} exceeds limit {} px",
                    self.max_side
                ),
            )
            .with_path(path));
        }
        let pixels = u64::from(width) * u64::from(height);
        if pixels > self.max_pixels {
            return Err(ImageError::new(
                ErrorCode::ImageTooLarge,
                format!(
                    "image has {pixels} pixels, exceeds limit {}",
                    self.max_pixels
                ),
            )
            .with_path(path));
        }
        Ok(())
    }
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(default)
}
