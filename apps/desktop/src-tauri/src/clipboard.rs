//! Clipboard image import for the desktop shell (SPEC_V1.2 §3).
//!
//! The clipboard is read in the order the SPEC fixes — `CF_PNG`, then
//! `CF_DIBV5`, then `CF_DIB` — and every accepted image is re-encoded to PNG
//! and stored under `cache/clipboard`. Nothing is written back to the
//! clipboard, and no user file is touched.
//!
//! Win32 is called directly through `windows-sys` instead of a wrapper crate:
//! the format order and the "check the header before decoding" rule stay
//! explicit, and the crate is already in the dependency tree via Tauri.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use image::{DynamicImage, ImageFormat};
use image_core::{DecodeLimits, ErrorCode, ImageError, ImageResult};
use sha2::{Digest, Sha256};

use crate::CommandError;

/// Keep at most 20 clipboard files (SPEC_V1.2 §4, decision 5).
pub const MAX_CLIPBOARD_ENTRIES: usize = 20;
/// …and at most 512 MiB in total.
pub const MAX_CLIPBOARD_BYTES: u64 = 512 * 1024 * 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct ClipboardImage {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
}

/// Where a clipboard payload came from. Only affects decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClipKind {
    Png,
    DibV5,
    Dib,
}

fn no_image() -> CommandError {
    CommandError::coded("CLIPBOARD_NO_IMAGE", "clipboard has no image")
}

fn read_failed(message: impl Into<String>) -> CommandError {
    CommandError::coded("CLIPBOARD_READ_FAILED", message)
}

fn too_large(message: impl Into<String>) -> CommandError {
    CommandError::coded("CLIPBOARD_TOO_LARGE", message)
}

fn cache_failed(error: ImageError) -> CommandError {
    CommandError::coded(
        "CACHE_WRITE_FAILED",
        format!("write clipboard cache: {}", error.message),
    )
}

fn decode_too_large(error: &ImageError) -> bool {
    matches!(
        error.code,
        ErrorCode::ImageTooLarge | ErrorCode::FileTooLarge
    )
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

/// Read the first usable image from the clipboard, encode it as PNG, store it
/// in the clipboard cache and return its path and pixel size.
pub fn open_clipboard_image(limits: &DecodeLimits) -> Result<ClipboardImage, CommandError> {
    let candidates = clipboard_candidates()?;
    let mut had_format = false;
    let mut last_read_error: Option<CommandError> = None;
    let mut last_error: Option<ImageError> = None;
    let mut too_large_error: Option<ImageError> = None;

    for (kind, format) in candidates {
        let bytes = match read_clipboard_format(format, kind, limits) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) => {
                // A higher-priority format can be advertised but unreadable.
                // Keep trying lower-priority representations before failing.
                last_read_error = Some(error);
                continue;
            }
        };
        had_format = true;

        match decode_and_encode(kind, &bytes, limits) {
            Ok((width, height, png)) => {
                let dir = clipboard_cache_dir();
                let path =
                    store_clipboard_png(&dir, &png, SystemTime::now()).map_err(cache_failed)?;
                return Ok(ClipboardImage {
                    path,
                    width,
                    height,
                    size_bytes: png.len() as u64,
                });
            }
            Err(error) if decode_too_large(&error) => {
                too_large_error = Some(error);
            }
            Err(error) => {
                last_error = Some(error);
            }
        }
    }

    if let Some(error) = too_large_error {
        return Err(too_large(error.message));
    }
    if !had_format {
        if let Some(error) = last_read_error {
            return Err(error);
        }
        return Err(no_image());
    }
    let detail = last_error
        .map(|error| error.message)
        .unwrap_or_else(|| "no decodable clipboard image".to_string());
    Err(read_failed(format!("decode clipboard image: {detail}")))
}

// ---------------------------------------------------------------------------
// Windows clipboard access
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn clipboard_candidates() -> Result<Vec<(ClipKind, u32)>, CommandError> {
    // Numeric formats are fixed by Win32; CF_DIBV5 is not exported as a
    // constant by windows-sys, so both are declared here.
    const CF_DIB: u32 = 8;
    const CF_DIBV5: u32 = 17;

    let png = png_clipboard_format();
    let mut candidates = Vec::with_capacity(3);
    if png != 0 {
        candidates.push((ClipKind::Png, png));
    }
    candidates.push((ClipKind::DibV5, CF_DIBV5));
    candidates.push((ClipKind::Dib, CF_DIB));
    Ok(candidates)
}

#[cfg(windows)]
fn png_clipboard_format() -> u32 {
    use windows_sys::Win32::System::DataExchange::RegisterClipboardFormatW;

    let name: Vec<u16> = "PNG\0".encode_utf16().collect();
    unsafe { RegisterClipboardFormatW(name.as_ptr()) }
}

#[cfg(windows)]
fn open_clipboard_with_retry() -> bool {
    use windows_sys::Win32::System::DataExchange::OpenClipboard;

    for _ in 0..10 {
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[cfg(windows)]
struct ClipboardGuard;

#[cfg(windows)]
impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        use windows_sys::Win32::System::DataExchange::CloseClipboard;
        unsafe {
            CloseClipboard();
        }
    }
}

#[cfg(windows)]
fn read_clipboard_format(
    format: u32,
    _kind: ClipKind,
    limits: &DecodeLimits,
) -> Result<Option<Vec<u8>>, CommandError> {
    use windows_sys::Win32::System::DataExchange::GetClipboardData;
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    if !open_clipboard_with_retry() {
        return Err(read_failed("clipboard is busy"));
    }
    let _guard = ClipboardGuard;

    let handle = unsafe { GetClipboardData(format) };
    if handle.is_null() {
        return Ok(None);
    }
    let size = unsafe { GlobalSize(handle) };
    if size == 0 {
        return Ok(None);
    }
    // Size gate before copying, so an absurd payload never lands in a Vec.
    if size as u64 > limits.max_file_bytes {
        return Err(too_large(format!(
            "clipboard image is {size} bytes, exceeds limit {}",
            limits.max_file_bytes
        )));
    }
    let pointer = unsafe { GlobalLock(handle) };
    if pointer.is_null() {
        return Err(read_failed("could not lock clipboard data"));
    }
    let bytes = unsafe { std::slice::from_raw_parts(pointer as *const u8, size) }.to_vec();
    unsafe {
        GlobalUnlock(handle);
    }
    Ok(Some(bytes))
}

#[cfg(not(windows))]
fn clipboard_candidates() -> Result<Vec<(ClipKind, u32)>, CommandError> {
    Err(CommandError::coded(
        "CLIPBOARD_UNAVAILABLE",
        "clipboard import is only implemented on Windows",
    ))
}

#[cfg(not(windows))]
fn read_clipboard_format(
    _format: u32,
    _kind: ClipKind,
    _limits: &DecodeLimits,
) -> Result<Option<Vec<u8>>, CommandError> {
    Ok(None)
}

// ---------------------------------------------------------------------------
// Header parsing and decoding
// ---------------------------------------------------------------------------

struct DibHeader {
    header_size: u32,
    width: u32,
    height: u32,
    bit_count: u16,
    compression: u32,
    clr_used: u32,
}

fn header_error() -> ImageError {
    ImageError::new(
        ErrorCode::DecodeFailed,
        "clipboard image has no readable header",
    )
}

/// PNG IHDR width/height, without decoding pixels.
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[0..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    if width == 0 || height == 0 {
        return None;
    }
    Some((width, height))
}

/// Parse a clipboard DIB header (BITMAPCOREHEADER or BITMAPINFOHEADER or newer).
fn dib_header(bytes: &[u8]) -> Option<DibHeader> {
    if bytes.len() < 12 {
        return None;
    }
    let header_size = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    if header_size == 12 {
        let width = u32::from(u16::from_le_bytes(bytes[4..6].try_into().ok()?));
        let height = u32::from(u16::from_le_bytes(bytes[6..8].try_into().ok()?));
        let bit_count = u16::from_le_bytes(bytes[10..12].try_into().ok()?);
        if width == 0 || height == 0 {
            return None;
        }
        return Some(DibHeader {
            header_size,
            width,
            height,
            bit_count,
            compression: 0,
            clr_used: 0,
        });
    }
    if header_size < 40 || bytes.len() < 40 {
        return None;
    }
    let raw_width = i32::from_le_bytes(bytes[4..8].try_into().ok()?);
    let raw_height = i32::from_le_bytes(bytes[8..12].try_into().ok()?);
    if raw_width <= 0 || raw_height == 0 {
        return None;
    }
    let compression = u32::from_le_bytes(bytes[16..20].try_into().ok()?);
    let clr_used = u32::from_le_bytes(bytes[32..36].try_into().ok()?);
    Some(DibHeader {
        header_size,
        width: raw_width as u32,
        height: raw_height.unsigned_abs(),
        bit_count: u16::from_le_bytes(bytes[14..16].try_into().ok()?),
        compression,
        clr_used,
    })
}

/// Prefix a clipboard DIB with a BITMAPFILEHEADER so the `image` BMP decoder
/// can read it. The DIB bytes themselves are copied untouched.
fn dib_to_bmp(dib: &[u8]) -> Option<Vec<u8>> {
    let header = dib_header(dib)?;
    let header_size = header.header_size as usize;
    if dib.len() < header_size {
        return None;
    }

    let entry_size = if header.header_size == 12 { 3 } else { 4 };
    let palette_bytes = if header.bit_count <= 8 {
        let entries = if header.clr_used != 0 {
            header.clr_used
        } else {
            1u32.checked_shl(u32::from(header.bit_count))?
        };
        (entries as usize).checked_mul(entry_size)?
    } else if header.header_size == 40 && header.compression == 3 {
        // BI_BITFIELDS with a 40-byte header stores three masks after it.
        12
    } else {
        0
    };

    let offset = 14usize
        .checked_add(header_size)?
        .checked_add(palette_bytes)?;
    let file_size = 14usize.checked_add(dib.len())?;
    if file_size > u32::MAX as usize || offset > u32::MAX as usize {
        return None;
    }

    let mut bmp = Vec::with_capacity(file_size);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(file_size as u32).to_le_bytes());
    bmp.extend_from_slice(&[0, 0, 0, 0]);
    bmp.extend_from_slice(&(offset as u32).to_le_bytes());
    bmp.extend_from_slice(dib);
    Some(bmp)
}

fn map_decode_error(error: image::ImageError) -> ImageError {
    use image::ImageError as DecodeError;

    let code = match &error {
        DecodeError::Limits(_) => ErrorCode::ImageTooLarge,
        DecodeError::Unsupported(_) => ErrorCode::UnsupportedFormat,
        DecodeError::IoError(io_error) if io_error.kind() == std::io::ErrorKind::UnexpectedEof => {
            ErrorCode::DecodeFailed
        }
        DecodeError::IoError(_) => ErrorCode::IoError,
        _ => ErrorCode::DecodeFailed,
    };
    ImageError::new(code, format!("decode clipboard image: {error}"))
}

fn decode_with_limits(bytes: &[u8], limits: &DecodeLimits) -> ImageResult<DynamicImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| {
            ImageError::new(
                ErrorCode::DecodeFailed,
                format!("read clipboard image format: {error}"),
            )
        })?;

    let mut image_limits = image::Limits::default();
    image_limits.max_image_width = Some(limits.max_side);
    image_limits.max_image_height = Some(limits.max_side);
    image_limits.max_alloc = Some(limits.max_pixels.saturating_mul(4));
    reader.limits(image_limits);

    reader.decode().map_err(map_decode_error)
}

fn encode_png(image: &DynamicImage) -> ImageResult<Vec<u8>> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .map_err(|error| {
            ImageError::new(
                ErrorCode::InternalError,
                format!("encode clipboard PNG: {error}"),
            )
        })?;
    Ok(bytes)
}

/// Header check first, then decode, then canonical PNG encode.
fn decode_and_encode(
    kind: ClipKind,
    bytes: &[u8],
    limits: &DecodeLimits,
) -> ImageResult<(u32, u32, Vec<u8>)> {
    let clip_path = Path::new("clipboard");
    let (bit_count, compression) = match kind {
        ClipKind::Png => {
            let (width, height) = png_dimensions(bytes).ok_or_else(header_error)?;
            limits.check_dimensions(width, height, clip_path)?;
            (0, 0)
        }
        ClipKind::DibV5 | ClipKind::Dib => {
            let header = dib_header(bytes).ok_or_else(header_error)?;
            limits.check_dimensions(header.width, header.height, clip_path)?;
            (header.bit_count, header.compression)
        }
    };

    let decoded = match kind {
        ClipKind::Png => decode_with_limits(bytes, limits)?,
        ClipKind::DibV5 | ClipKind::Dib => {
            let bmp = dib_to_bmp(bytes).ok_or_else(header_error)?;
            decode_with_limits(&bmp, limits)?
        }
    };

    let mut rgba = decoded.to_rgba8();
    // A 32-bit BI_RGB DIB carries no alpha semantics; some producers leave the
    // fourth byte at zero, which would render a screenshot fully transparent.
    if kind != ClipKind::Png && bit_count == 32 && compression == 0 {
        for pixel in rgba.pixels_mut() {
            pixel.0[3] = 255;
        }
    }

    let png = encode_png(&DynamicImage::ImageRgba8(rgba))?;
    Ok((decoded.width(), decoded.height(), png))
}

// ---------------------------------------------------------------------------
// Clipboard cache
// ---------------------------------------------------------------------------

/// `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\clipboard`, or the
/// `IMAGE_VIEWER_CACHE_DIR` override, mirroring the thumbnail cache.
pub fn clipboard_cache_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("IMAGE_VIEWER_CACHE_DIR") {
        return PathBuf::from(dir).join("clipboard");
    }
    match std::env::var_os("LOCALAPPDATA") {
        Some(base) => PathBuf::from(base)
            .join("Micro Tools Lab")
            .join("Image Viewer")
            .join("cache")
            .join("clipboard"),
        None => std::env::temp_dir()
            .join("image-viewer-cache")
            .join("clipboard"),
    }
}

pub fn store_clipboard_png(dir: &Path, bytes: &[u8], now: SystemTime) -> ImageResult<PathBuf> {
    store_with_limits(dir, bytes, now, MAX_CLIPBOARD_ENTRIES, MAX_CLIPBOARD_BYTES)
}

fn store_with_limits(
    dir: &Path,
    bytes: &[u8],
    now: SystemTime,
    max_entries: usize,
    max_bytes: u64,
) -> ImageResult<PathBuf> {
    fs::create_dir_all(dir)
        .map_err(|error| ImageError::from_io("create clipboard cache", error, dir))?;

    let digest = sha256_hex(bytes);
    if let Some(existing) = find_duplicate(dir, bytes, &digest) {
        return Ok(existing);
    }

    let target = unique_path(dir, now)?;
    let temp = dir.join(format!(
        ".clip-{}.{}.tmp",
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&temp, bytes)
        .map_err(|error| ImageError::from_io("write clipboard cache", error, &temp))?;

    match fs::rename(&temp, &target) {
        Ok(()) => {}
        Err(error) => {
            let _ = fs::remove_file(&temp);
            if !target.is_file() {
                return Err(ImageError::from_io(
                    "commit clipboard cache",
                    error,
                    &target,
                ));
            }
        }
    }

    // LRU order comes from the mtime; stamp it with the caller's clock so a
    // burst of pastes keeps a deterministic order.
    touch(&target, now);
    enforce_retention(dir, &target, max_entries, max_bytes);
    Ok(target)
}

fn touch(path: &Path, when: SystemTime) {
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(when);
    }
}

/// Same bytes already on disk: reuse it and refresh its LRU position.
fn find_duplicate(dir: &Path, bytes: &[u8], digest: &str) -> Option<PathBuf> {
    let read_dir = fs::read_dir(dir).ok()?;
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("png") {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() || metadata.len() != bytes.len() as u64 {
            continue;
        }
        let Ok(candidate) = fs::read(&path) else {
            continue;
        };
        if sha256_hex(&candidate) == digest {
            touch(&path, SystemTime::now());
            return Some(path);
        }
    }
    None
}

fn unique_path(dir: &Path, now: SystemTime) -> ImageResult<PathBuf> {
    let stamp = format_stamp(now);
    for suffix in 0..1000u32 {
        let name = if suffix == 0 {
            format!("clip-{stamp}.png")
        } else {
            format!("clip-{stamp}-{suffix}.png")
        };
        let path = dir.join(name);
        if !path.exists() {
            return Ok(path);
        }
    }
    Err(ImageError::new(
        ErrorCode::IoError,
        "could not allocate a clipboard cache file name",
    ))
}

/// Evict by last-modified time until both the entry count and the byte budget
/// fit. The entry just written is never evicted.
fn enforce_retention(dir: &Path, keep: &Path, max_entries: usize, max_bytes: u64) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };

    let mut total = 0u64;
    let mut entries: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("tmp") {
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

    if entries.len() <= max_entries && total <= max_bytes {
        return;
    }

    entries.sort_by_key(|(modified, _, _)| *modified);
    let mut count = entries.len();
    for (_, size, path) in entries {
        if count <= max_entries && total <= max_bytes {
            break;
        }
        if path == keep {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            count -= 1;
            total = total.saturating_sub(size);
        }
    }
}

pub fn clear_clipboard_cache() -> ImageResult<u64> {
    clear_dir_files(&clipboard_cache_dir())
}

fn clear_dir_files(dir: &Path) -> ImageResult<u64> {
    let read_dir = match fs::read_dir(dir) {
        Ok(read_dir) => read_dir,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(ImageError::from_io("read clipboard cache", error, dir)),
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

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `yyyyMMdd-HHmmss-SSS` in UTC, used only for the cache file name.
fn format_stamp(time: SystemTime) -> String {
    let millis = time
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let seconds = (millis / 1000) as u64;
    let sub_millis = millis % 1000;
    let days = (seconds / 86_400) as i64;
    let remaining = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}-{sub_millis:03}",
        remaining / 3600,
        (remaining % 3600) / 60,
        remaining % 60
    )
}

/// Howard Hinnant's `civil_from_days`, same as image-core's time helper.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (year + i64::from(month <= 2), month as u32, day as u32)
}

// ---------------------------------------------------------------------------
// Tests (pure helpers; no clipboard or Tauri runtime required)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn temp_dir(name: &str) -> TempDir {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "image-viewer-clipboard-{}-{}-{}",
            std::process::id(),
            id,
            name
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }

    fn png_files(dir: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .expect("read temp dir")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("png"))
            .collect();
        files.sort();
        files
    }

    #[test]
    fn png_roundtrip_keeps_alpha() {
        let rgba: Vec<u8> = vec![
            255, 0, 0, 0, // transparent red
            0, 255, 0, 64, // half-transparent green
            0, 0, 255, 128, // blue
            255, 255, 255, 255,
        ];
        let image =
            DynamicImage::ImageRgba8(image::RgbaImage::from_raw(2, 2, rgba.clone()).unwrap());
        assert_eq!(png_dimensions(&encode_png(&image).unwrap()), Some((2, 2)));

        let png = encode_png(&image).unwrap();
        let decoded = decode_with_limits(&png, &DecodeLimits::default())
            .expect("decode encoded png")
            .to_rgba8();
        assert_eq!(decoded.into_raw(), rgba);
    }

    #[test]
    fn limits_reject_before_decode() {
        let limits = DecodeLimits::default();
        let path = Path::new("clipboard");

        // 30000 × 3333 = 99,990,000 px: inside both caps.
        limits
            .check_dimensions(30_000, 3_333, path)
            .expect("100 MP boundary passes");
        // 10,100 × 10,000 = 101 MP: over the pixel cap.
        assert!(limits.check_dimensions(10_100, 10_000, path).is_err());
        // One side over 30000 px.
        assert!(limits.check_dimensions(30_001, 1, path).is_err());
    }

    #[test]
    fn dib_32bpp_rgb_decodes_with_opaque_alpha() {
        // Two rows, bottom-up: bottom blue, top red. Alpha bytes are zero on
        // purpose, as many screenshots produce.
        let pixels: Vec<u8> = vec![
            255, 0, 0, 0, // bottom-left blue (B,G,R,A)
            255, 0, 0, 0, // bottom-right blue
            0, 0, 255, 0, // top-left red
            0, 0, 255, 0, // top-right red
        ];
        let dib = dib_32bpp(2, 2, &pixels, 40);

        let (width, height, png) =
            decode_and_encode(ClipKind::Dib, &dib, &DecodeLimits::default()).expect("decode dib");
        assert_eq!((width, height), (2, 2));

        let rgba = decode_with_limits(&png, &DecodeLimits::default())
            .unwrap()
            .to_rgba8();
        assert_eq!(
            rgba.get_pixel(0, 0).0,
            [255, 0, 0, 255],
            "top-left red, opaque"
        );
        assert_eq!(
            rgba.get_pixel(0, 1).0,
            [0, 0, 255, 255],
            "bottom-left blue, opaque"
        );
    }

    #[test]
    fn dib_v5_header_is_understood() {
        let pixels: Vec<u8> = [0u8, 255, 0, 0].repeat(4); // green, alpha zero
        let dib = dib_32bpp(2, 2, &pixels, 124);
        let header = dib_header(&dib).expect("parse v5 header");
        assert_eq!(header.header_size, 124);
        assert_eq!((header.width, header.height), (2, 2));
        assert!(dib_to_bmp(&dib).is_some());
    }

    #[test]
    fn duplicate_bytes_reuse_the_same_file() {
        let dir = temp_dir("dedupe");
        let first = store_with_limits(
            dir.path(),
            b"same bytes",
            UNIX_EPOCH,
            MAX_CLIPBOARD_ENTRIES,
            MAX_CLIPBOARD_BYTES,
        )
        .unwrap();
        let second = store_with_limits(
            dir.path(),
            b"same bytes",
            UNIX_EPOCH + Duration::from_secs(1),
            MAX_CLIPBOARD_ENTRIES,
            MAX_CLIPBOARD_BYTES,
        )
        .unwrap();
        assert_eq!(first, second);
        assert_eq!(png_files(dir.path()).len(), 1);
    }

    #[test]
    fn retention_keeps_newest_20() {
        let dir = temp_dir("retention");
        for index in 0..21u64 {
            let bytes = format!("entry-{index}");
            store_with_limits(
                dir.path(),
                bytes.as_bytes(),
                UNIX_EPOCH + Duration::from_secs(index),
                MAX_CLIPBOARD_ENTRIES,
                u64::MAX,
            )
            .unwrap();
        }
        let files = png_files(dir.path());
        assert_eq!(files.len(), MAX_CLIPBOARD_ENTRIES);

        let oldest = dir
            .path()
            .join(format!("clip-{}.png", format_stamp(UNIX_EPOCH)));
        let newest = dir.path().join(format!(
            "clip-{}.png",
            format_stamp(UNIX_EPOCH + Duration::from_secs(20))
        ));
        assert!(!oldest.exists(), "oldest entry must be evicted");
        assert!(newest.exists(), "newest entry must survive");
    }

    #[test]
    fn retention_enforces_byte_budget() {
        let dir = temp_dir("budget");
        for index in 0..3u64 {
            let bytes = [index as u8; 10];
            store_with_limits(
                dir.path(),
                &bytes,
                UNIX_EPOCH + Duration::from_secs(index),
                100,
                25,
            )
            .unwrap();
        }
        let files = png_files(dir.path());
        assert_eq!(files.len(), 2);
        let total: u64 = files
            .iter()
            .map(|path| fs::metadata(path).unwrap().len())
            .sum();
        assert!(total <= 25);
    }

    #[test]
    fn clear_removes_every_file() {
        let dir = temp_dir("clear");
        store_with_limits(dir.path(), b"a", UNIX_EPOCH, 20, u64::MAX).unwrap();
        store_with_limits(dir.path(), b"b", UNIX_EPOCH, 20, u64::MAX).unwrap();
        assert_eq!(clear_dir_files(dir.path()).unwrap(), 2);
        assert!(png_files(dir.path()).is_empty());
    }

    #[test]
    fn stamps_are_compact_utc() {
        assert_eq!(format_stamp(UNIX_EPOCH), "19700101-000000-000");
        assert_eq!(
            format_stamp(
                UNIX_EPOCH
                    + Duration::from_secs(1_704_067_200 + 3_661)
                    + Duration::from_millis(123)
            ),
            "20240101-010101-123"
        );
    }

    /// Build a clipboard DIB with a 32-bit BI_RGB payload.
    fn dib_32bpp(width: u32, height: u32, pixels_bgra: &[u8], header_size: u32) -> Vec<u8> {
        assert!(header_size == 40 || header_size == 124);
        let mut dib = Vec::new();
        dib.extend_from_slice(&header_size.to_le_bytes());
        dib.extend_from_slice(&(width as i32).to_le_bytes());
        dib.extend_from_slice(&(height as i32).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&32u16.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
        dib.extend_from_slice(&(width * height * 4).to_le_bytes());
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0i32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        dib.extend_from_slice(&0u32.to_le_bytes());
        if header_size > 40 {
            dib.resize(header_size as usize, 0);
        }
        dib.extend_from_slice(pixels_bgra);
        dib
    }
}
