use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image_core::{read_header, DecodeLimits, ErrorCode, ImageFormat};
use thumbnail_engine::{
    encode, fit_dimensions, render, write_thumbnail, ThumbnailCache, ThumbnailFormat,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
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
        "thumbnail-engine-test-{}-{}-{}",
        std::process::id(),
        id,
        name
    ));
    fs::create_dir_all(&path).expect("create temp dir");
    TempDir(path)
}

fn write_solid_png(path: &Path, width: u32, height: u32) {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([200u8, 30, 30]));
    image.save(path).expect("save fixture png");
}

fn png_header_only(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes
}

#[test]
fn fit_dimensions_keeps_aspect_ratio() {
    assert_eq!(fit_dimensions(400, 200, 100), (100, 50));
    assert_eq!(fit_dimensions(200, 400, 100), (50, 100));
    assert_eq!(fit_dimensions(300, 300, 64), (64, 64));
    assert_eq!(fit_dimensions(10, 4000, 256), (1, 256));
    assert_eq!(fit_dimensions(0, 10, 256), (0, 0));
}

#[test]
fn render_produces_expected_dimensions() {
    let dir = temp_dir("render");
    let input = dir.join("source.png");
    write_solid_png(&input, 400, 200);

    let image = render(&input, 100, &DecodeLimits::default()).expect("render");
    assert_eq!((image.width(), image.height()), (100, 50));
}

#[test]
fn rejects_invalid_size() {
    let dir = temp_dir("bad-size");
    let input = dir.join("source.png");
    write_solid_png(&input, 40, 40);
    let error = render(&input, 10, &DecodeLimits::default()).expect_err("size 10");
    assert_eq!(error.code, ErrorCode::InvalidArgument);
}

#[test]
fn oversized_header_is_rejected_before_decode() {
    let dir = temp_dir("oversize");
    let input = dir.join("huge.png");
    fs::write(&input, png_header_only(100_000, 100)).unwrap();

    let error = render(&input, 256, &DecodeLimits::default()).expect_err("oversize");
    assert_eq!(error.code, ErrorCode::ImageTooLarge);
}

#[test]
fn decode_failure_is_not_cached() {
    let dir = temp_dir("decode-failure");
    let input = dir.join("broken.png");
    fs::write(&input, png_header_only(10, 10)).unwrap();

    let cache_dir = dir.join("cache");
    let cache = ThumbnailCache::new(cache_dir.clone(), 1024 * 1024);
    let error = cache
        .get_or_generate(&input, 64, ThumbnailFormat::Png, &DecodeLimits::default())
        .expect_err("decode failure");
    assert_eq!(error.code, ErrorCode::DecodeFailed);

    let cached_files = fs::read_dir(&cache_dir)
        .map(|entries| entries.flatten().count())
        .unwrap_or(0);
    assert_eq!(cached_files, 0);
}

#[test]
fn generates_then_hits_cache() {
    let dir = temp_dir("cache-hit");
    let input = dir.join("source.png");
    write_solid_png(&input, 400, 200);

    let cache = ThumbnailCache::new(dir.join("cache"), 1024 * 1024);
    let limits = DecodeLimits::default();

    let first = cache
        .get_or_generate(&input, 100, ThumbnailFormat::WebP, &limits)
        .expect("first");
    assert!(!first.from_cache);
    assert_eq!((first.width, first.height), (100, 50));
    assert!(first.path.is_file());

    let second = cache
        .get_or_generate(&input, 100, ThumbnailFormat::WebP, &limits)
        .expect("second");
    assert!(second.from_cache);
    assert_eq!(second.path, first.path);
}

#[test]
fn cache_key_depends_on_size_and_format() {
    let dir = temp_dir("cache-keys");
    let input = dir.join("source.png");
    write_solid_png(&input, 400, 200);

    let cache = ThumbnailCache::new(dir.join("cache"), 1024 * 1024);
    let limits = DecodeLimits::default();

    let small = cache
        .get_or_generate(&input, 64, ThumbnailFormat::Png, &limits)
        .expect("small");
    let large = cache
        .get_or_generate(&input, 128, ThumbnailFormat::Png, &limits)
        .expect("large");
    let webp = cache
        .get_or_generate(&input, 64, ThumbnailFormat::WebP, &limits)
        .expect("webp");

    assert_ne!(small.path, large.path);
    assert_ne!(small.path, webp.path);
    assert_eq!((small.width, small.height), (64, 32));
    assert_eq!((large.width, large.height), (128, 64));
}

#[test]
fn write_thumbnail_respects_aspect_ratio_and_format() {
    let dir = temp_dir("write-thumbnail");
    let input = dir.join("source.png");
    write_solid_png(&input, 200, 400);

    let output = dir.join("thumbs").join("source.png");
    write_thumbnail(
        &input,
        &output,
        128,
        ThumbnailFormat::Png,
        &DecodeLimits::default(),
    )
    .expect("write thumbnail");

    let header = read_header(&output, &DecodeLimits::default()).expect("thumbnail header");
    assert_eq!(header.format, ImageFormat::Png);
    assert_eq!((header.width, header.height), (64, 128));
}

#[test]
fn write_thumbnail_refuses_to_overwrite_input() {
    let dir = temp_dir("overwrite");
    let input = dir.join("source.png");
    write_solid_png(&input, 40, 40);

    let error = write_thumbnail(
        &input,
        &input,
        64,
        ThumbnailFormat::Png,
        &DecodeLimits::default(),
    )
    .expect_err("overwrite input");
    assert_eq!(error.code, ErrorCode::OutputConflict);
}

#[test]
fn encode_webp_produces_webp_header() {
    let dir = temp_dir("encode-webp");
    let input = dir.join("source.png");
    write_solid_png(&input, 120, 60);

    let image = render(&input, 64, &DecodeLimits::default()).expect("render");
    let bytes = encode(&image, ThumbnailFormat::WebP).expect("encode webp");
    let output = dir.join("thumb.webp");
    fs::write(&output, bytes).unwrap();

    let header = read_header(&output, &DecodeLimits::default()).expect("webp header");
    assert_eq!(header.format, ImageFormat::WebP);
}

#[test]
fn clear_removes_cached_files() {
    let dir = temp_dir("clear");
    let input = dir.join("source.png");
    write_solid_png(&input, 100, 100);

    let cache = ThumbnailCache::new(dir.join("cache"), 1024 * 1024);
    let limits = DecodeLimits::default();
    cache
        .get_or_generate(&input, 64, ThumbnailFormat::Png, &limits)
        .expect("generate");

    let removed = cache.clear().expect("clear");
    assert_eq!(removed, 1);
    assert!(cache.get(&input, 64, ThumbnailFormat::Png, &limits).expect("get").is_none());
}

#[test]
fn eviction_removes_older_entries_when_capacity_is_exceeded() {
    let dir = temp_dir("eviction");
    let first_input = dir.join("first.png");
    let second_input = dir.join("second.png");
    write_solid_png(&first_input, 400, 200);
    write_solid_png(&second_input, 200, 400);

    let cache_dir = dir.join("cache");
    let limits = DecodeLimits::default();

    // Generate once to learn the size of a cache entry.
    let probe = ThumbnailCache::new(cache_dir.clone(), 1024 * 1024);
    let first = probe
        .get_or_generate(&first_input, 64, ThumbnailFormat::Png, &limits)
        .expect("first");
    let entry_size = fs::metadata(&first.path).expect("entry metadata").len();
    assert!(entry_size > 0);

    // Re-create the cache with a capacity that fits exactly one entry.
    let cache = ThumbnailCache::new(cache_dir.clone(), entry_size);
    let second = cache
        .get_or_generate(&second_input, 64, ThumbnailFormat::Png, &limits)
        .expect("second");

    assert!(second.path.is_file());
    assert!(!first.path.exists());
}
