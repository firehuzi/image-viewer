//! Thumbnail decoding, resizing, encoding and caching for Image Viewer.
//!
//! Safety properties from SPEC §8:
//! - file size and header dimensions are checked before decoding;
//! - the decoder runs on a worker thread and a timeout discards its result;
//! - only successful encodings are written to the cache;
//! - the original file is never opened for writing.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{SystemTime, UNIX_EPOCH};

use image::DynamicImage;
use image_core::error::ImageError;
use image_core::header::{read_header, ImageHeader};
use image_core::{DecodeLimits, ErrorCode, ImageResult};
use sha2::{Digest, Sha256};

pub const DEFAULT_CACHE_CAPACITY_BYTES: u64 = 1024 * 1024 * 1024;
pub const MIN_THUMBNAIL_SIZE: u32 = 64;
pub const MAX_THUMBNAIL_SIZE: u32 = 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumbnailFormat {
    Jpeg,
    Png,
    WebP,
}

impl ThumbnailFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Some(ThumbnailFormat::Jpeg),
            "png" => Some(ThumbnailFormat::Png),
            "webp" => Some(ThumbnailFormat::WebP),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ThumbnailFormat::Jpeg => "jpg",
            ThumbnailFormat::Png => "png",
            ThumbnailFormat::WebP => "webp",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            ThumbnailFormat::Jpeg => "image/jpeg",
            ThumbnailFormat::Png => "image/png",
            ThumbnailFormat::WebP => "image/webp",
        }
    }

    fn image_format(self) -> image::ImageFormat {
        match self {
            ThumbnailFormat::Jpeg => image::ImageFormat::Jpeg,
            ThumbnailFormat::Png => image::ImageFormat::Png,
            ThumbnailFormat::WebP => image::ImageFormat::WebP,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CachedThumbnail {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub from_cache: bool,
}

/// Default cache directory, per SPEC §9. `IMAGE_VIEWER_CACHE_DIR` overrides it
/// (used by tests and by anyone who wants the cache off the system drive).
pub fn default_cache_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("IMAGE_VIEWER_CACHE_DIR") {
        return PathBuf::from(dir);
    }
    match std::env::var_os("LOCALAPPDATA") {
        Some(base) => PathBuf::from(base)
            .join("Micro Tools Lab")
            .join("Image Viewer")
            .join("cache")
            .join("thumbs"),
        None => std::env::temp_dir()
            .join("image-viewer-cache")
            .join("thumbs"),
    }
}

/// Scale dimensions so the longest side equals `longest`, preserving aspect
/// ratio. Never returns zero for non-empty input.
pub fn fit_dimensions(width: u32, height: u32, longest: u32) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (0, 0);
    }
    if width >= height {
        let scaled = (u64::from(height) * u64::from(longest) / u64::from(width)).max(1) as u32;
        (longest, scaled)
    } else {
        let scaled = (u64::from(width) * u64::from(longest) / u64::from(height)).max(1) as u32;
        (scaled, longest)
    }
}

/// Decode and resize on a worker thread, discarding results that exceed the
/// per-file decode budget.
pub fn render(input: &Path, size: u32, limits: &DecodeLimits) -> ImageResult<DynamicImage> {
    validate_size(size)?;
    // Header-level checks happen before any decoder is started.
    read_header(input, limits)?;

    let (sender, receiver) = std::sync::mpsc::channel();
    let path = input.to_path_buf();
    let limits = *limits;
    std::thread::spawn(move || {
        let _ = sender.send(decode_image(&path, &limits));
    });

    let image = match receiver.recv_timeout(limits.decode_timeout) {
        Ok(result) => result?,
        Err(RecvTimeoutError::Timeout) => {
            return Err(ImageError::new(
                ErrorCode::DecodeTimeout,
                format!(
                    "decoding exceeded {} ms",
                    limits.decode_timeout.as_millis()
                ),
            )
            .with_path(input));
        }
        Err(RecvTimeoutError::Disconnected) => {
            return Err(ImageError::new(
                ErrorCode::InternalError,
                "decoder thread ended without a result",
            )
            .with_path(input));
        }
    };

    let (width, height) = fit_dimensions(image.width(), image.height(), size);
    if width == 0 || height == 0 {
        return Err(ImageError::new(
            ErrorCode::DecodeFailed,
            "decoded image has zero dimensions",
        )
        .with_path(input));
    }
    Ok(image.thumbnail(width, height))
}

/// Encode a thumbnail to memory. Nothing is written to disk here.
pub fn encode(image: &DynamicImage, format: ThumbnailFormat) -> ImageResult<Vec<u8>> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut bytes), format.image_format())
        .map_err(|err| {
            ImageError::new(
                ErrorCode::InternalError,
                format!("encode thumbnail: {err}"),
            )
        })?;
    Ok(bytes)
}

/// Render and write a thumbnail to an explicit output path (CLI `thumbnails`).
pub fn write_thumbnail(
    input: &Path,
    output: &Path,
    size: u32,
    format: ThumbnailFormat,
    limits: &DecodeLimits,
) -> ImageResult<()> {
    let input_absolute =
        std::path::absolute(input).map_err(|e| ImageError::from_io("resolve input", e, input))?;
    let output_absolute =
        std::path::absolute(output).map_err(|e| ImageError::from_io("resolve output", e, output))?;
    if input_absolute == output_absolute {
        return Err(ImageError::new(
            ErrorCode::OutputConflict,
            "output path is the original image",
        )
        .with_path(output));
    }

    let image = render(input, size, limits)?;
    let bytes = encode(&image, format)?;

    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| ImageError::from_io("create output directory", e, parent))?;
        }
    }
    fs::write(output, bytes).map_err(|e| ImageError::from_io("write thumbnail", e, output))?;
    Ok(())
}

fn validate_size(size: u32) -> ImageResult<()> {
    if !(MIN_THUMBNAIL_SIZE..=MAX_THUMBNAIL_SIZE).contains(&size) {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            format!(
                "thumbnail size {size} is outside {MIN_THUMBNAIL_SIZE}..={MAX_THUMBNAIL_SIZE}"
            ),
        ));
    }
    Ok(())
}

fn decode_image(path: &Path, limits: &DecodeLimits) -> ImageResult<DynamicImage> {
    let reader =
        image::ImageReader::open(path).map_err(|e| ImageError::from_io("open image", e, path))?;
    let mut reader = reader
        .with_guessed_format()
        .map_err(|e| ImageError::from_io("read image format", e, path))?;

    let mut image_limits = image::Limits::default();
    image_limits.max_image_width = Some(limits.max_side);
    image_limits.max_image_height = Some(limits.max_side);
    image_limits.max_alloc = Some(limits.max_pixels.saturating_mul(4));
    reader.limits(image_limits);

    reader
        .decode()
        .map_err(|err| map_decode_error(path, err))
}

fn map_decode_error(path: &Path, err: image::error::ImageError) -> ImageError {
    use image::error::ImageError as DecodeError;
    let code = match &err {
        DecodeError::Limits(_) => ErrorCode::ImageTooLarge,
        DecodeError::Unsupported(_) => ErrorCode::UnsupportedFormat,
        DecodeError::IoError(io_err)
            if io_err.kind() == std::io::ErrorKind::UnexpectedEof =>
        {
            // Truncated files are a decode problem, not a filesystem problem.
            ErrorCode::DecodeFailed
        }
        DecodeError::IoError(_) => ErrorCode::IoError,
        _ => ErrorCode::DecodeFailed,
    };
    ImageError::new(code, format!("decode failed: {err}")).with_path(path)
}

/// On-disk thumbnail cache keyed by
/// `sha256(absolute path + mtime + size + target size + output format)`.
#[derive(Debug, Clone)]
pub struct ThumbnailCache {
    dir: PathBuf,
    capacity_bytes: u64,
}

impl ThumbnailCache {
    pub fn new(dir: impl Into<PathBuf>, capacity_bytes: u64) -> Self {
        Self {
            dir: dir.into(),
            capacity_bytes,
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(default_cache_dir(), DEFAULT_CACHE_CAPACITY_BYTES)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn capacity_bytes(&self) -> u64 {
        self.capacity_bytes
    }

    /// Look up a cached thumbnail. The original header is still validated, so
    /// an oversized or missing original can never be served from cache.
    pub fn get(
        &self,
        input: &Path,
        size: u32,
        format: ThumbnailFormat,
        limits: &DecodeLimits,
    ) -> ImageResult<Option<PathBuf>> {
        validate_size(size)?;
        let header = read_header(input, limits)?;
        let key = cache_key(input, &header, size, format)?;
        let path = self.dir.join(format!("{key}.{}", format.extension()));

        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_file() && metadata.len() > 0 => {
                if let Ok(file) = fs::File::open(&path) {
                    // Touch for LRU; failures only affect eviction order.
                    let _ = file.set_modified(SystemTime::now());
                }
                Ok(Some(path))
            }
            _ => Ok(None),
        }
    }

    /// Get a cached thumbnail or render, encode and store a new one. Corrupt
    /// cache entries are removed and regenerated.
    pub fn get_or_generate(
        &self,
        input: &Path,
        size: u32,
        format: ThumbnailFormat,
        limits: &DecodeLimits,
    ) -> ImageResult<CachedThumbnail> {
        if let Some(cached) = self.get(input, size, format, limits)? {
            match read_header(&cached, limits) {
                Ok(header) => {
                    return Ok(CachedThumbnail {
                        path: cached,
                        width: header.width,
                        height: header.height,
                        from_cache: true,
                    });
                }
                Err(_) => {
                    let _ = fs::remove_file(&cached);
                }
            }
        }

        let image = render(input, size, limits)?;
        let bytes = encode(&image, format)?;
        let path = self.store(input, size, format, &bytes, limits)?;

        Ok(CachedThumbnail {
            path,
            width: image.width(),
            height: image.height(),
            from_cache: false,
        })
    }

    /// Write encoded bytes to the cache and enforce the capacity limit.
    pub fn store(
        &self,
        input: &Path,
        size: u32,
        format: ThumbnailFormat,
        bytes: &[u8],
        limits: &DecodeLimits,
    ) -> ImageResult<PathBuf> {
        validate_size(size)?;
        let header = read_header(input, limits)?;
        let key = cache_key(input, &header, size, format)?;

        fs::create_dir_all(&self.dir)
            .map_err(|e| ImageError::from_io("create cache directory", e, &self.dir))?;

        let path = self.dir.join(format!("{key}.{}", format.extension()));
        let temp = self.dir.join(format!(
            "{key}.{}.{}.tmp",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&temp, bytes).map_err(|e| ImageError::from_io("write cache entry", e, &temp))?;

        match fs::rename(&temp, &path) {
            Ok(()) => {}
            Err(err) => {
                let _ = fs::remove_file(&temp);
                if !path.is_file() {
                    return Err(ImageError::from_io("commit cache entry", err, &path));
                }
            }
        }

        self.enforce_capacity(Some(&path));
        Ok(path)
    }

    /// Remove every file in the cache directory. Returns the count removed.
    pub fn clear(&self) -> ImageResult<u64> {
        let read_dir = match fs::read_dir(&self.dir) {
            Ok(read_dir) => read_dir,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(err) => return Err(ImageError::from_io("read cache directory", err, &self.dir)),
        };

        let mut removed = 0u64;
        for entry in read_dir.flatten() {
            let is_file = entry.metadata().map(|meta| meta.is_file()).unwrap_or(false);
            if is_file && fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Evict least-recently-used entries until the cache fits the capacity.
    /// `keep` (the entry just written) is never evicted.
    fn enforce_capacity(&self, keep: Option<&Path>) {
        let Ok(read_dir) = fs::read_dir(&self.dir) else {
            return;
        };

        let mut total = 0u64;
        let mut entries: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(OsStr::to_str) == Some("tmp") {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            total += metadata.len();
            entries.push((
                metadata.modified().unwrap_or(UNIX_EPOCH),
                metadata.len(),
                path,
            ));
        }

        if total <= self.capacity_bytes {
            return;
        }

        entries.sort_by_key(|(modified, _, _)| *modified);
        for (_, size, path) in entries {
            if total <= self.capacity_bytes {
                break;
            }
            if keep.is_some_and(|keep| keep == path.as_path()) {
                continue;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(size);
            }
        }
    }
}

fn cache_key(
    input: &Path,
    header: &ImageHeader,
    size: u32,
    format: ThumbnailFormat,
) -> ImageResult<String> {
    let absolute =
        std::path::absolute(input).map_err(|e| ImageError::from_io("resolve input", e, input))?;
    let mtime_nanos = header
        .mtime
        .and_then(|mtime| mtime.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);

    let mut hasher = Sha256::new();
    hasher.update(absolute.to_string_lossy().as_bytes());
    hasher.update([0u8]);
    hasher.update(mtime_nanos.to_le_bytes());
    hasher.update(header.size_bytes.to_le_bytes());
    hasher.update(size.to_le_bytes());
    hasher.update(format.extension().as_bytes());

    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
