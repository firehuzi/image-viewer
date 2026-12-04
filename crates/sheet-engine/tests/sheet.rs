use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image_core::{read_header, DecodeLimits, ErrorCode};
use sheet_engine::{generate, label_font_available, SheetFormat, SheetOptions};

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
        "sheet-engine-test-{}-{}-{}",
        std::process::id(),
        id,
        name
    ));
    fs::create_dir_all(&path).expect("create temp dir");
    TempDir(path)
}

fn write_solid_png(path: &Path, width: u32, height: u32) {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([200u8, 60, 60]));
    image.save(path).expect("save fixture png");
}

fn fixture_inputs(dir: &TempDir, count: usize) -> Vec<PathBuf> {
    let mut inputs = Vec::new();
    for index in 0..count {
        let path = dir.join(&format!("image{index}.png"));
        write_solid_png(&path, 100, 80);
        inputs.push(path);
    }
    inputs
}

#[test]
fn builds_grid_without_labels() {
    let dir = temp_dir("grid");
    let inputs = fixture_inputs(&dir, 4);
    let output = dir.join("sheet.png");
    let options = SheetOptions {
        columns: Some(2),
        thumb_size: 64,
        label: false,
        max_images: 100,
    };

    let result = generate(
        &inputs,
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect("generate sheet");

    assert_eq!(result.images_included, 4);
    assert!(result.failed.is_empty());
    assert!(!result.labels_rendered);

    // 2 columns at 64px, 16px outer padding, 16px gap:
    // width = 16*2 + 2*64 + 16 = 176; same for two rows.
    let header = read_header(&output, &DecodeLimits::default()).expect("sheet header");
    assert_eq!((header.width, header.height), (176, 176));
}

#[test]
fn rejects_columns_outside_range() {
    let dir = temp_dir("bad-columns");
    let inputs = fixture_inputs(&dir, 1);
    let output = dir.join("sheet.png");
    let options = SheetOptions {
        columns: Some(9),
        thumb_size: 64,
        label: false,
        max_images: 100,
    };

    let error = generate(
        &inputs,
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect_err("bad columns");
    assert_eq!(error.code, ErrorCode::InvalidArgument);
}

#[test]
fn rejects_more_images_than_allowed() {
    let dir = temp_dir("too-many");
    let inputs = fixture_inputs(&dir, 3);
    let output = dir.join("sheet.png");
    let options = SheetOptions {
        columns: Some(2),
        thumb_size: 64,
        label: false,
        max_images: 2,
    };

    let error = generate(
        &inputs,
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect_err("too many");
    assert_eq!(error.code, ErrorCode::ContactSheetTooLarge);
}

#[test]
fn skips_undecodable_inputs() {
    let dir = temp_dir("skip-broken");
    let mut inputs = fixture_inputs(&dir, 2);
    let broken = dir.join("broken.png");
    fs::write(&broken, b"\x89PNG\r\n\x1a\n").unwrap();
    inputs.push(broken);

    let output = dir.join("sheet.png");
    let options = SheetOptions {
        columns: Some(2),
        thumb_size: 64,
        label: false,
        max_images: 100,
    };

    let result = generate(
        &inputs,
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect("generate sheet");

    assert_eq!(result.images_included, 2);
    assert_eq!(result.failed.len(), 1);
    assert_eq!(result.failed[0].code, ErrorCode::DecodeFailed);
}

#[test]
fn labels_add_height_when_a_font_is_available() {
    if !label_font_available() {
        return;
    }

    let dir = temp_dir("labels");
    let inputs = fixture_inputs(&dir, 1);
    let output = dir.join("sheet.png");
    let options = SheetOptions {
        columns: Some(2),
        thumb_size: 64,
        label: true,
        max_images: 100,
    };

    let result = generate(
        &inputs,
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect("generate sheet");

    assert!(result.labels_rendered);
    let header = read_header(&output, &DecodeLimits::default()).expect("sheet header");
    // One row: 16*2 + (64 + 22) = 118.
    assert_eq!(header.width, 176);
    assert_eq!(header.height, 118);
}

#[test]
fn refuses_to_produce_an_empty_sheet() {
    let dir = temp_dir("all-broken");
    let broken = dir.join("broken.png");
    fs::write(&broken, b"\x89PNG\r\n\x1a\n").unwrap();
    let output = dir.join("sheet.png");
    let options = SheetOptions::default();

    let error = generate(
        &[broken],
        &output,
        SheetFormat::Png,
        &options,
        &DecodeLimits::default(),
    )
    .expect_err("empty sheet");
    assert_eq!(error.code, ErrorCode::DecodeFailed);
}
