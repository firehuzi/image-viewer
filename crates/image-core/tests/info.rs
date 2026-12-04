use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image_core::{read_info, DecodeLimits, ErrorCode, ImageFormat};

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
        "image-core-info-{}-{}-{}",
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

fn gif_bytes(frames: usize) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&[0x00, 0x00, 0x00]); // no global color table
    for _ in 0..frames {
        bytes.push(0x2C);
        bytes.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]); // left, top, 1x1
        bytes.push(0x00); // no local color table
        bytes.push(0x02); // LZW minimum code size
        bytes.extend_from_slice(&[0x02, 0x44, 0x01, 0x00]); // sub-block + terminator
    }
    bytes.push(0x3B);
    bytes
}

fn webp_vp8x(animated: bool) -> Vec<u8> {
    let width: u32 = 16;
    let height: u32 = 8;
    let mut data = vec![if animated { 0x02 } else { 0x00 }];
    data.extend_from_slice(&[0, 0, 0]);
    data.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
    data.extend_from_slice(&(height - 1).to_le_bytes()[..3]);

    let mut chunk = b"VP8X".to_vec();
    chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&data);

    let mut bytes = b"RIFF".to_vec();
    bytes.extend_from_slice(&((4 + chunk.len()) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WEBP");
    bytes.extend_from_slice(&chunk);
    bytes
}

#[test]
fn reports_png_information() {
    let file = temp_file("still.png", &png_bytes(1920, 1080));
    let info = read_info(file.path(), &DecodeLimits::default()).expect("png info");
    assert_eq!(info.format, ImageFormat::Png);
    assert_eq!(info.mime(), "image/png");
    assert_eq!((info.width, info.height), (1920, 1080));
    assert!(!info.animated);
}

#[test]
fn detects_animated_gif() {
    let animated = temp_file("animated.gif", &gif_bytes(2));
    let info = read_info(animated.path(), &DecodeLimits::default()).expect("gif info");
    assert_eq!(info.format, ImageFormat::Gif);
    assert!(info.animated);

    let still = temp_file("still.gif", &gif_bytes(1));
    let info = read_info(still.path(), &DecodeLimits::default()).expect("gif info");
    assert!(!info.animated);
}

#[test]
fn detects_animated_webp() {
    let animated = temp_file("animated.webp", &webp_vp8x(true));
    let info = read_info(animated.path(), &DecodeLimits::default()).expect("webp info");
    assert!(info.animated);

    let still = temp_file("still.webp", &webp_vp8x(false));
    let info = read_info(still.path(), &DecodeLimits::default()).expect("webp info");
    assert!(!info.animated);
}

#[test]
fn info_respects_byte_limit() {
    let limits = DecodeLimits {
        max_file_bytes: 10,
        ..DecodeLimits::default()
    };
    let file = temp_file("too-large.png", &png_bytes(4, 4));
    let error = read_info(file.path(), &limits).expect_err("byte limit");
    assert_eq!(error.code, ErrorCode::FileTooLarge);
}
