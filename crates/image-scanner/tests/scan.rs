use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image_scanner::{scan, ScanOptions, SCAN_TRUNCATED};
use image_core::ErrorCode;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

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
        "image-scanner-test-{}-{}-{}",
        std::process::id(),
        id,
        name
    ));
    fs::create_dir_all(&path).expect("create temp dir");
    TempDir(path)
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

fn write_png(path: &Path, width: u32, height: u32) {
    fs::write(path, png_bytes(width, height)).expect("write png");
}

#[cfg(windows)]
fn try_symlink_dir(target: &Path, link: &Path) -> bool {
    std::os::windows::fs::symlink_dir(target, link).is_ok()
}

#[cfg(unix)]
fn try_symlink_dir(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).is_ok()
}

#[test]
fn non_recursive_scans_only_root_files() {
    let dir = temp_dir("flat");
    write_png(&dir.path().join("a.png"), 10, 20);
    fs::create_dir(dir.path().join("sub")).unwrap();
    write_png(&dir.path().join("sub").join("b.png"), 30, 40);

    let result = scan(dir.path(), &ScanOptions::default()).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert_eq!(result.images[0].relative_path, "a.png");
    assert!(!result.truncated);
}

#[test]
fn recursive_finds_nested_images() {
    let dir = temp_dir("nested");
    write_png(&dir.path().join("a.png"), 10, 20);
    fs::create_dir_all(dir.path().join("sub").join("deep")).unwrap();
    write_png(&dir.path().join("sub").join("b.png"), 30, 40);
    write_png(&dir.path().join("sub").join("deep").join("c.png"), 50, 60);

    let options = ScanOptions {
        recursive: true,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images.len(), 3);
    let relative: Vec<&str> = result.images.iter().map(|i| i.relative_path.as_str()).collect();
    assert_eq!(relative, vec!["a.png", "sub/b.png", "sub/deep/c.png"]);
}

#[test]
fn extension_filter_excludes_other_files() {
    let dir = temp_dir("extensions");
    write_png(&dir.path().join("image.png"), 10, 20);
    fs::write(dir.path().join("notes.txt"), png_bytes(10, 20)).unwrap();

    let result = scan(dir.path(), &ScanOptions::default()).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert_eq!(result.images[0].relative_path, "image.png");
}

#[test]
fn custom_extension_list_is_honored() {
    let dir = temp_dir("custom-ext");
    write_png(&dir.path().join("image.png"), 10, 20);
    fs::write(dir.path().join("raw.data"), png_bytes(10, 20)).unwrap();

    let options = ScanOptions {
        extensions: vec!["data".to_string()],
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert_eq!(result.images[0].relative_path, "raw.data");
    assert_eq!(result.images[0].format, image_core::ImageFormat::Png);
}

#[test]
fn corrupt_image_goes_to_errors_not_images() {
    let dir = temp_dir("corrupt");
    write_png(&dir.path().join("good.png"), 10, 20);
    fs::write(dir.path().join("broken.png"), b"\x89PNG\r\n\x1a\n").unwrap();

    let result = scan(dir.path(), &ScanOptions::default()).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].code, ErrorCode::DecodeFailed);
}

#[test]
fn max_files_truncates_with_warning() {
    let dir = temp_dir("max-files");
    write_png(&dir.path().join("a.png"), 10, 20);
    write_png(&dir.path().join("b.png"), 10, 20);

    let options = ScanOptions {
        max_files: 1,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert!(result.truncated);
    assert_eq!(result.warnings.len(), 1);
    assert_eq!(result.warnings[0].code, SCAN_TRUNCATED);
}

#[test]
fn max_depth_stops_descent() {
    let dir = temp_dir("max-depth");
    write_png(&dir.path().join("top.png"), 10, 20);
    fs::create_dir_all(dir.path().join("one").join("two")).unwrap();
    write_png(&dir.path().join("one").join("b.png"), 10, 20);
    write_png(&dir.path().join("one").join("two").join("c.png"), 10, 20);

    let options = ScanOptions {
        recursive: true,
        max_depth: 1,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    let relative: Vec<&str> = result.images.iter().map(|i| i.relative_path.as_str()).collect();
    assert_eq!(relative, vec!["one/b.png", "top.png"]);
    assert!(result.truncated);
}

#[test]
fn skips_symlinked_directories() {
    let dir = temp_dir("symlink");
    fs::create_dir(dir.path().join("real")).unwrap();
    write_png(&dir.path().join("real").join("inside.png"), 10, 20);

    let link = dir.path().join("link");
    if !try_symlink_dir(&dir.path().join("real"), &link) {
        // Creating symlinks on Windows needs Developer Mode or elevation.
        return;
    }

    let options = ScanOptions {
        recursive: true,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images.len(), 1);
    assert_eq!(result.images[0].relative_path, "real/inside.png");
    assert_eq!(result.skipped_links, 1);
}

/// Junctions are the Windows reparse point that does not need elevation to
/// create (`mklink /J`), so they can be exercised on a normal account. The
/// symlink test above silently skips when Developer Mode is off; this one
/// covers SPEC §3.3/§4.2 on the platform the product targets.
#[cfg(windows)]
#[test]
fn skips_junction_directories() {
    let dir = temp_dir("junction");
    fs::create_dir(dir.path().join("real")).unwrap();
    write_png(&dir.path().join("real").join("inside.png"), 10, 20);

    let link = dir.path().join("link");
    let created = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(&link)
        .arg(dir.path().join("real"))
        .output();
    let Ok(output) = created else { return };
    if !output.status.success() {
        return;
    }

    let options = ScanOptions {
        recursive: true,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images.len(), 1, "junction must not be traversed");
    assert_eq!(result.images[0].relative_path, "real/inside.png");
    assert_eq!(result.skipped_links, 1, "junction must be counted as skipped");

    // Remove the junction itself, never its target.
    let _ = fs::remove_dir(&link);
}

#[test]
fn relative_paths_use_forward_slashes() {
    let dir = temp_dir("slashes");
    fs::create_dir_all(dir.path().join("sub").join("deep")).unwrap();
    write_png(&dir.path().join("sub").join("deep").join("x.png"), 10, 20);

    let options = ScanOptions {
        recursive: true,
        ..ScanOptions::default()
    };
    let result = scan(dir.path(), &options).expect("scan");
    assert_eq!(result.images[0].relative_path, "sub/deep/x.png");
}

#[test]
fn missing_root_is_file_not_found() {
    let dir = temp_dir("missing-root");
    let missing = dir.path().join("does-not-exist");
    let error = scan(&missing, &ScanOptions::default()).expect_err("missing root");
    assert_eq!(error.code, ErrorCode::FileNotFound);
}

#[test]
fn file_root_is_not_a_directory() {
    let dir = temp_dir("file-root");
    let file = dir.path().join("image.png");
    write_png(&file, 10, 20);
    let error = scan(&file, &ScanOptions::default()).expect_err("file root");
    assert_eq!(error.code, ErrorCode::PathNotDirectory);
}

#[test]
fn empty_directory_scans_to_nothing() {
    let dir = temp_dir("empty");
    let result = scan(dir.path(), &ScanOptions::default()).expect("scan");
    assert!(result.images.is_empty());
    assert!(result.errors.is_empty());
    assert!(!result.truncated);
}
