use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image_core::{read_header, DecodeLimits, ErrorCode, ImageFormat};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempFile(PathBuf);

impl TempFile {
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn temp_file(name: &str, bytes: &[u8]) -> TempFile {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "image-core-test-{}-{}-{}",
        std::process::id(),
        id,
        name
    ));
    std::fs::write(&path, bytes).expect("write fixture");
    TempFile(path)
}

fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes
}

fn gif_bytes(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend_from_slice(&width.to_le_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(&[0x80, 0x00, 0x00]);
    bytes
}

fn jpeg_bytes(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    // APP0 segment with two payload bytes (length includes itself).
    bytes.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00]);
    // Baseline SOF0.
    bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    bytes
}

fn riff(chunks: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((4 + chunks.len()) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WEBP");
    bytes.extend_from_slice(chunks);
    bytes
}

fn webp_vp8x(width: u32, height: u32) -> Vec<u8> {
    let mut data = vec![0x02]; // animation flag
    data.extend_from_slice(&[0, 0, 0]);
    data.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
    data.extend_from_slice(&(height - 1).to_le_bytes()[..3]);

    let mut chunk = b"VP8X".to_vec();
    chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&data);
    riff(&chunk)
}

fn webp_vp8l(width: u32, height: u32) -> Vec<u8> {
    let bits = ((width - 1) & 0x3FFF) | (((height - 1) & 0x3FFF) << 14);
    let mut data = vec![0x2F];
    data.extend_from_slice(&bits.to_le_bytes());

    let mut chunk = b"VP8L".to_vec();
    chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&data);
    chunk.push(0); // chunks are padded to an even size
    riff(&chunk)
}

fn webp_vp8(width: u16, height: u16) -> Vec<u8> {
    let mut data = vec![0x00, 0x00, 0x00];
    data.extend_from_slice(&[0x9D, 0x01, 0x2A]);
    data.extend_from_slice(&width.to_le_bytes());
    data.extend_from_slice(&height.to_le_bytes());

    let mut chunk = b"VP8 ".to_vec();
    chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&data);
    riff(&chunk)
}

#[test]
fn reads_png_dimensions() {
    let bytes = png_bytes(1920, 1080);
    let file = temp_file("sample.png", &bytes);
    let header = read_header(file.path(), &DecodeLimits::default()).expect("png header");
    assert_eq!(header.format, ImageFormat::Png);
    assert_eq!((header.width, header.height), (1920, 1080));
    assert_eq!(header.size_bytes, bytes.len() as u64);
    assert!(header.mtime.is_some());
}

#[test]
fn reads_gif_dimensions() {
    let file = temp_file("sample.gif", &gif_bytes(800, 600));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("gif header");
    assert_eq!(header.format, ImageFormat::Gif);
    assert_eq!((header.width, header.height), (800, 600));
}

#[test]
fn reads_jpeg_dimensions_through_app0() {
    let file = temp_file("sample.jpg", &jpeg_bytes(1920, 1080));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("jpeg header");
    assert_eq!(header.format, ImageFormat::Jpeg);
    assert_eq!((header.width, header.height), (1920, 1080));
}

#[test]
fn reads_webp_vp8x_dimensions() {
    let file = temp_file("sample-vp8x.webp", &webp_vp8x(1920, 1080));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("webp vp8x");
    assert_eq!(header.format, ImageFormat::WebP);
    assert_eq!((header.width, header.height), (1920, 1080));
}

#[test]
fn reads_webp_vp8l_dimensions() {
    let file = temp_file("sample-vp8l.webp", &webp_vp8l(800, 600));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("webp vp8l");
    assert_eq!((header.width, header.height), (800, 600));
}

#[test]
fn reads_webp_vp8_dimensions() {
    let file = temp_file("sample-vp8.webp", &webp_vp8(640, 480));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("webp vp8");
    assert_eq!((header.width, header.height), (640, 480));
}

#[test]
fn content_wins_over_extension() {
    let file = temp_file("actually-a-png.jpg", &png_bytes(64, 32));
    let header = read_header(file.path(), &DecodeLimits::default()).expect("png content");
    assert_eq!(header.format, ImageFormat::Png);
}

#[test]
fn rejects_oversized_file_before_reading() {
    let limits = DecodeLimits {
        max_file_bytes: 10,
        ..DecodeLimits::default()
    };
    let file = temp_file("too-large.png", &png_bytes(4, 4));
    let error = read_header(file.path(), &limits).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::FileTooLarge);
}

#[test]
fn rejects_oversized_declared_side_without_decoding() {
    let file = temp_file("huge-side.png", &png_bytes(100_000, 100));
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::ImageTooLarge);
}

#[test]
fn rejects_oversized_declared_pixel_count() {
    // 20000 x 6000 = 120 MP: sides are legal, pixel count is not.
    let file = temp_file("huge-pixels.png", &png_bytes(20_000, 6_000));
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::ImageTooLarge);
}

#[test]
fn rejects_zero_dimensions() {
    let file = temp_file("zero.png", &png_bytes(0, 0));
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::DecodeFailed);
}

#[test]
fn rejects_unknown_magic() {
    let file = temp_file("bitmap.bmp", b"BM\x00\x00\x00\x00");
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::UnsupportedFormat);
}

#[test]
fn rejects_truncated_png() {
    let file = temp_file("truncated.png", b"\x89PNG\r\n\x1a\n");
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::DecodeFailed);
}

#[test]
fn rejects_jpeg_without_sof() {
    let file = temp_file("no-sof.jpg", &[0xFF, 0xD8, 0xFF, 0xD9]);
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::DecodeFailed);
}

#[test]
fn rejects_webp_without_image_chunk() {
    let chunk = b"ICCP\x00\x00\x00\x00";
    let file = temp_file("no-image.webp", &riff(chunk));
    let error = read_header(file.path(), &DecodeLimits::default()).expect_err("should reject");
    assert_eq!(error.code, ErrorCode::DecodeFailed);
}

#[test]
fn header_read_does_not_modify_file() {
    let bytes = png_bytes(320, 240);
    let file = temp_file("readonly.png", &bytes);
    read_header(file.path(), &DecodeLimits::default()).expect("png header");
    let after = std::fs::read(file.path()).expect("read back");
    assert_eq!(after, bytes);
}

#[test]
fn default_limits_match_spec() {
    let limits = DecodeLimits::default();
    assert_eq!(limits.max_file_bytes, 256 * 1024 * 1024);
    assert_eq!(limits.max_pixels, 100_000_000);
    assert_eq!(limits.max_side, 30_000);
    assert_eq!(limits.decode_timeout.as_secs(), 5);
}

#[test]
fn clamping_never_raises_hard_caps() {
    let limits = DecodeLimits {
        max_file_bytes: u64::MAX,
        max_pixels: u64::MAX,
        max_side: u32::MAX,
        decode_timeout: std::time::Duration::from_secs(600),
    }
    .clamped();
    assert_eq!(limits.max_file_bytes, 1024 * 1024 * 1024);
    assert_eq!(limits.max_pixels, 400_000_000);
    assert_eq!(limits.max_side, 65_535);
    assert_eq!(limits.decode_timeout.as_secs(), 30);
}
