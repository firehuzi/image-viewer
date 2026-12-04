//! Shared core for Image Viewer.
//!
//! This crate only reads file headers: it never decodes pixel data and never
//! opens a file for writing. Dimensions are parsed from JPEG SOF markers, the
//! PNG IHDR chunk, the GIF logical screen descriptor and the WebP image
//! chunks. Files whose headers declare dimensions beyond the configured
//! limits are rejected before any decoder sees them.

pub mod error;
pub mod format;
pub mod header;
pub mod info;
pub mod limits;
pub mod time;

pub use error::{ErrorCode, ImageError, ImageResult};
pub use format::{ImageFormat, SUPPORTED_EXTENSIONS};
pub use header::{read_header, ImageHeader};
pub use info::{read_info, ImageInfo};
pub use limits::DecodeLimits;
pub use time::rfc3339_utc;
