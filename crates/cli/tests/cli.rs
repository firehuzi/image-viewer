use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn path(&self) -> &Path {
        &self.0
    }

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
        "image-viewer-cli-test-{}-{}-{}",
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

fn gif_bytes(frames: usize) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&[0x00, 0x00, 0x00]);
    for _ in 0..frames {
        bytes.push(0x2C);
        bytes.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]);
        bytes.push(0x00);
        bytes.push(0x02);
        bytes.extend_from_slice(&[0x02, 0x44, 0x01, 0x00]);
    }
    bytes.push(0x3B);
    bytes
}

fn write_solid_png(path: &Path, width: u32, height: u32) {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([180u8, 40, 40]));
    image.save(path).expect("save png");
}

fn jpeg_bytes(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00]);
    bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    bytes
}

/// Keep thumbnail-cache writes out of the real user cache during tests.
fn shared_cache_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let path = std::env::temp_dir().join(format!(
            "image-viewer-cli-test-cache-{}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create shared cache dir");
        path
    })
    .clone()
}

fn cli_command(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_image-viewer"));
    command
        .args(args)
        .env("IMAGE_VIEWER_CACHE_DIR", shared_cache_dir());
    command
}

fn run_cli(args: &[&str]) -> Output {
    cli_command(args).output().expect("run image-viewer")
}

fn run_cli_env(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = cli_command(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().expect("run image-viewer")
}

fn exit_code(output: &Output) -> i32 {
    output.status.code().expect("exit code")
}

fn stdout_json(output: &Output) -> serde_json::Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(text.trim()).expect("stdout is one JSON document")
}

#[test]
fn scan_returns_success_envelope() {
    let dir = temp_dir("scan-ok");
    fs::write(dir.join("a.png"), png_bytes(10, 20)).unwrap();
    fs::write(dir.join("b.png"), png_bytes(30, 40)).unwrap();

    let output = run_cli(&["scan", dir.path().to_str().unwrap()]);
    assert_eq!(exit_code(&output), 0);
    assert!(output.stderr.is_empty(), "stderr must stay empty");

    let json = stdout_json(&output);
    assert_eq!(json["status"], "success");
    assert_eq!(json["command"], "scan");
    assert_eq!(json["data"]["count"], 2);
    assert_eq!(json["data"]["images"][0]["relative_path"], "a.png");
    assert_eq!(json["data"]["images"][0]["format"], "png");
    assert_eq!(json["data"]["images"][0]["width"], 10);
    assert!(json["errors"].as_array().unwrap().is_empty());
}

#[test]
fn scan_missing_root_is_error_exit_2() {
    let dir = temp_dir("scan-missing");
    let missing = dir.join("does-not-exist");

    let output = run_cli(&["scan", missing.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "error");
    assert_eq!(json["errors"][0]["code"], "FILE_NOT_FOUND");
    assert!(json["data"].is_null());
}

#[test]
fn scan_with_some_failures_is_partial_exit_3() {
    let dir = temp_dir("scan-partial");
    fs::write(dir.join("good.png"), png_bytes(10, 20)).unwrap();
    fs::write(dir.join("broken.png"), b"\x89PNG\r\n\x1a\n").unwrap();

    let output = run_cli(&["scan", dir.path().to_str().unwrap()]);
    assert_eq!(exit_code(&output), 3);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "partial");
    assert_eq!(json["data"]["count"], 1);
    assert_eq!(json["errors"][0]["code"], "DECODE_FAILED");
}

#[test]
fn scan_truncation_is_a_warning_not_an_error() {
    let dir = temp_dir("scan-truncated");
    fs::write(dir.join("a.png"), png_bytes(10, 20)).unwrap();
    fs::write(dir.join("b.png"), png_bytes(10, 20)).unwrap();

    let output = run_cli(&["scan", dir.path().to_str().unwrap(), "--max-files", "1"]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "success");
    assert_eq!(json["data"]["truncated"], true);
    assert_eq!(json["warnings"][0]["code"], "SCAN_TRUNCATED");
}

#[test]
fn info_reports_fields() {
    let dir = temp_dir("info");
    let path = dir.join("photo.png");
    fs::write(&path, png_bytes(640, 480)).unwrap();

    let output = run_cli(&["info", path.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "success");
    assert_eq!(json["data"]["format"], "png");
    assert_eq!(json["data"]["mime"], "image/png");
    assert_eq!(json["data"]["width"], 640);
    assert_eq!(json["data"]["height"], 480);
    assert_eq!(json["data"]["animated"], false);
    assert!(json["data"]["mtime"].as_str().unwrap().ends_with('Z'));
}

#[test]
fn info_detects_animated_gif() {
    let dir = temp_dir("info-gif");
    let path = dir.join("animated.gif");
    fs::write(&path, gif_bytes(2)).unwrap();

    let output = run_cli(&["info", path.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 0);
    let json = stdout_json(&output);
    assert_eq!(json["data"]["animated"], true);
}

#[test]
fn info_missing_file_is_error_exit_2() {
    let dir = temp_dir("info-missing");
    let missing = dir.join("nope.png");

    let output = run_cli(&["info", missing.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 2);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "FILE_NOT_FOUND");
}

#[test]
fn info_relative_path_is_reported_absolute() {
    let dir = temp_dir("info-relative");
    let image = dir.join("photo.png");
    fs::write(&image, png_bytes(640, 480)).unwrap();

    let output = cli_command(&["info", "photo.png"])
        .current_dir(dir.path())
        .output()
        .expect("run image-viewer");
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    let reported = json["data"]["path"].as_str().unwrap();
    let expected = std::path::absolute(&image)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    assert_eq!(reported, expected.as_str());
    assert_ne!(reported, "photo.png");
}

#[test]
fn info_missing_relative_path_reports_absolute_path() {
    let dir = temp_dir("info-relative-missing");

    let output = cli_command(&["info", "nope.png"])
        .current_dir(dir.path())
        .output()
        .expect("run image-viewer");
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "FILE_NOT_FOUND");
    let reported = json["errors"][0]["path"].as_str().unwrap();
    assert!(
        reported.ends_with("/nope.png") && reported != "nope.png",
        "error path must be absolute: {reported}"
    );
}

#[test]
fn usage_error_is_json_with_exit_1() {
    let output = run_cli(&["scan"]);
    assert_eq!(exit_code(&output), 1);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "error");
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn help_exits_zero_with_text() {
    let output = run_cli(&["--help"]);
    assert_eq!(exit_code(&output), 0);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Usage"));
}

#[test]
fn version_exits_zero_and_matches_workspace_version() {
    let output = run_cli(&["--version"]);
    assert_eq!(exit_code(&output), 0);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("image-viewer"));
    // Stay version-agnostic: the workspace version is the single source of truth.
    assert!(text.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn table_format_is_not_json() {
    let dir = temp_dir("table");
    fs::write(dir.join("a.png"), png_bytes(10, 20)).unwrap();

    let output = run_cli(&["scan", dir.path().to_str().unwrap(), "--format", "table"]);
    assert_eq!(exit_code(&output), 0);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.starts_with("PATH\tFORMAT"));
    assert!(!text.trim_start().starts_with('{'));
}

#[test]
fn find_filters_by_width() {
    let dir = temp_dir("find-width");
    write_solid_png(&dir.join("wide.png"), 1920, 1080);
    write_solid_png(&dir.join("small.png"), 640, 480);

    let output = run_cli(&["find", dir.path().to_str().unwrap(), "--min-width", "1000"]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["command"], "find");
    assert_eq!(json["data"]["count"], 1);
    assert_eq!(json["data"]["images"][0]["relative_path"], "wide.png");
}

#[test]
fn find_filters_by_format() {
    let dir = temp_dir("find-format");
    write_solid_png(&dir.join("photo.png"), 100, 100);
    fs::write(dir.join("photo.jpg"), jpeg_bytes(100, 100)).unwrap();

    let output = run_cli(&["find", dir.path().to_str().unwrap(), "--format", "jpeg"]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["data"]["count"], 1);
    assert!(json["data"]["images"][0]["path"]
        .as_str()
        .unwrap()
        .ends_with(".jpg"));
}

#[test]
fn find_rejects_unknown_format() {
    let dir = temp_dir("find-bad-format");
    let output = run_cli(&["find", dir.path().to_str().unwrap(), "--format", "bmp"]);
    assert_eq!(exit_code(&output), 1);

    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn find_rejects_inverted_range() {
    let dir = temp_dir("find-range");
    let output = run_cli(&[
        "find",
        dir.path().to_str().unwrap(),
        "--min-width",
        "100",
        "--max-width",
        "10",
    ]);
    assert_eq!(exit_code(&output), 1);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn thumbnails_generates_named_files() {
    let dir = temp_dir("thumbs");
    write_solid_png(&dir.join("a.png"), 400, 200);
    write_solid_png(&dir.join("b.png"), 200, 400);
    let out_dir = dir.join("out");

    let output = run_cli(&[
        "thumbnails",
        dir.path().to_str().unwrap(),
        "--output",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["data"]["generated"], 2);
    assert_eq!(json["data"]["failed"], 0);
    assert!(out_dir.join("a.256.webp").is_file());
    assert!(out_dir.join("b.256.webp").is_file());
}

#[test]
fn thumbnails_avoids_name_collisions() {
    let dir = temp_dir("thumbs-collide");
    write_solid_png(&dir.join("a.png"), 100, 100);
    fs::create_dir(dir.join("sub")).unwrap();
    write_solid_png(&dir.join("sub").join("a.png"), 100, 100);
    let out_dir = dir.join("out");

    let output = run_cli(&[
        "thumbnails",
        dir.path().to_str().unwrap(),
        "--output",
        out_dir.to_str().unwrap(),
        "--recursive",
        "--format",
        "png",
    ]);
    assert_eq!(exit_code(&output), 0);
    assert!(out_dir.join("a.256.png").is_file());
    assert!(out_dir.join("a-1.256.png").is_file());
}

#[test]
fn thumbnails_refuses_output_equal_to_input() {
    let dir = temp_dir("thumbs-conflict");
    write_solid_png(&dir.join("a.png"), 100, 100);

    let output = run_cli(&[
        "thumbnails",
        dir.path().to_str().unwrap(),
        "--output",
        dir.path().to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 2);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "OUTPUT_CONFLICT");
}

#[test]
fn thumbnails_partial_when_one_file_fails() {
    let dir = temp_dir("thumbs-partial");
    write_solid_png(&dir.join("good.png"), 100, 100);
    fs::write(dir.join("broken.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let out_dir = dir.join("out");

    let output = run_cli(&[
        "thumbnails",
        dir.path().to_str().unwrap(),
        "--output",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 3);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "partial");
    assert_eq!(json["data"]["generated"], 1);
    assert_eq!(json["data"]["failed"], 1);
}

#[test]
fn thumbnails_rejects_bad_size() {
    let dir = temp_dir("thumbs-size");
    let out_dir = dir.join("out");

    let output = run_cli(&[
        "thumbnails",
        dir.path().to_str().unwrap(),
        "--output",
        out_dir.to_str().unwrap(),
        "--size",
        "10",
    ]);
    assert_eq!(exit_code(&output), 1);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn contact_sheet_generates_file() {
    let dir = temp_dir("sheet");
    for index in 0..4 {
        write_solid_png(&dir.join(&format!("image{index}.png")), 100, 80);
    }
    let out = dir.join("sheet.png");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
        "--columns",
        "2",
        "--thumb-size",
        "64",
    ]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["data"]["images_included"], 4);
    assert!(out.is_file());

    let sheet = image::open(&out).expect("open sheet");
    assert_eq!((sheet.width(), sheet.height()), (176, 176));
}

#[test]
fn contact_sheet_rejects_too_many_images() {
    let dir = temp_dir("sheet-too-many");
    for index in 0..3 {
        write_solid_png(&dir.join(&format!("image{index}.png")), 100, 80);
    }
    let out = dir.join("sheet.png");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
        "--max-images",
        "2",
    ]);
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "error");
    assert_eq!(json["errors"][0]["code"], "CONTACT_SHEET_TOO_LARGE");
}

#[test]
fn contact_sheet_rejects_max_images_above_hard_cap() {
    let dir = temp_dir("sheet-hard-cap");
    let out = dir.join("sheet.png");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
        "--max-images",
        "401",
    ]);
    assert_eq!(exit_code(&output), 1);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn contact_sheet_rejects_unknown_output_extension() {
    let dir = temp_dir("sheet-extension");
    write_solid_png(&dir.join("a.png"), 100, 80);
    let out = dir.join("sheet.bmp");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 1);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "INVALID_ARGUMENT");
}

#[test]
fn contact_sheet_refuses_to_overwrite_an_input() {
    let dir = temp_dir("sheet-overwrite");
    let image = dir.join("a.png");
    write_solid_png(&image, 100, 80);

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        image.to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 2);
    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "OUTPUT_CONFLICT");
}

#[test]
fn contact_sheet_partial_when_a_file_is_broken() {
    let dir = temp_dir("sheet-partial");
    write_solid_png(&dir.join("good.png"), 100, 80);
    fs::write(dir.join("broken.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let out = dir.join("sheet.png");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 3);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "partial");
    assert_eq!(json["data"]["images_included"], 1);
    assert_eq!(json["errors"][0]["code"], "DECODE_FAILED");
}

#[test]
fn contact_sheet_label_run_succeeds() {
    let dir = temp_dir("sheet-label");
    write_solid_png(&dir.join("a.png"), 100, 80);
    let out = dir.join("sheet.png");

    let output = run_cli(&[
        "contact-sheet",
        dir.path().to_str().unwrap(),
        "--output",
        out.to_str().unwrap(),
        "--label",
        "--thumb-size",
        "64",
    ]);
    assert_eq!(exit_code(&output), 0);
    assert!(out.is_file());
}

#[test]
fn thumbnails_uses_cache_unless_no_cache_is_set() {
    let dir = temp_dir("thumbs-cache");
    write_solid_png(&dir.join("a.png"), 400, 200);
    let cache = temp_dir("thumbs-cache-store");
    let cache_path = cache.path().to_str().unwrap().to_string();
    let out1 = dir.join("out1");
    let out2 = dir.join("out2");

    let warm = run_cli_env(
        &[
            "thumbnails",
            dir.path().to_str().unwrap(),
            "--output",
            out1.to_str().unwrap(),
        ],
        &[("IMAGE_VIEWER_CACHE_DIR", cache_path.as_str())],
    );
    assert_eq!(exit_code(&warm), 0);
    let cached = fs::read_dir(cache.path()).expect("read cache dir").count();
    assert!(cached > 0, "a default run must populate the cache");
    assert!(out1.join("a.256.webp").is_file());

    let bypass = run_cli_env(
        &[
            "thumbnails",
            dir.path().to_str().unwrap(),
            "--output",
            out2.to_str().unwrap(),
            "--no-cache",
        ],
        &[("IMAGE_VIEWER_CACHE_DIR", cache_path.as_str())],
    );
    assert_eq!(exit_code(&bypass), 0);
    assert_eq!(
        fs::read_dir(cache.path()).expect("read cache dir").count(),
        cached,
        "--no-cache must not write cache entries"
    );
    assert!(out2.join("a.256.webp").is_file());
}

#[test]
fn open_missing_file_is_file_not_found_exit_2() {
    let dir = temp_dir("open-missing");
    let missing = dir.join("nope.png");

    let output = run_cli(&["open", missing.to_str().unwrap()]);
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["command"], "open");
    assert_eq!(json["status"], "error");
    assert_eq!(json["errors"][0]["code"], "FILE_NOT_FOUND");
}

#[test]
fn open_without_desktop_is_app_not_found_exit_2() {
    let dir = temp_dir("open-no-app");
    let image = dir.join("photo.png");
    write_solid_png(&image, 100, 80);
    let missing_exe = dir.join("missing-desktop.exe");

    let output = run_cli_env(
        &["open", image.to_str().unwrap()],
        &[("IMAGE_VIEWER_DESKTOP", missing_exe.to_str().unwrap())],
    );
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "APP_NOT_FOUND");
    assert!(json["data"].is_null());
}

#[test]
fn open_missing_relative_path_reports_absolute_path() {
    let dir = temp_dir("open-relative-missing");

    let output = cli_command(&["open", "nope.png"])
        .current_dir(dir.path())
        .output()
        .expect("run image-viewer");
    assert_eq!(exit_code(&output), 2);

    let json = stdout_json(&output);
    assert_eq!(json["errors"][0]["code"], "FILE_NOT_FOUND");
    let reported = json["errors"][0]["path"].as_str().unwrap();
    assert!(
        reported.ends_with("/nope.png") && reported != "nope.png",
        "error path must be absolute: {reported}"
    );
}

#[test]
fn verbose_writes_diagnostics_to_stderr() {
    let dir = temp_dir("verbose");
    fs::write(dir.join("a.png"), png_bytes(10, 20)).unwrap();

    let output = run_cli(&["--verbose", "scan", dir.path().to_str().unwrap()]);
    assert_eq!(exit_code(&output), 0);
    assert!(
        !output.stderr.is_empty(),
        "--verbose must emit diagnostics on stderr"
    );

    let json = stdout_json(&output);
    assert_eq!(json["status"], "success");
    assert_eq!(json["data"]["count"], 1);
}

#[test]
fn quiet_overrides_verbose() {
    let dir = temp_dir("quiet");
    fs::write(dir.join("a.png"), png_bytes(10, 20)).unwrap();

    let output = run_cli(&[
        "--verbose",
        "--quiet",
        "scan",
        dir.path().to_str().unwrap(),
    ]);
    assert_eq!(exit_code(&output), 0);
    assert!(
        output.stderr.is_empty(),
        "--quiet must suppress verbose diagnostics"
    );
}

#[test]
fn scan_handles_unicode_and_space_names() {
    let dir = temp_dir("unicode-names");
    let top = "中文 名称 (1).png";
    fs::write(dir.join(top), png_bytes(32, 16)).unwrap();

    let weird = "特殊 #&()[]~.png";
    fs::write(dir.join(weird), png_bytes(4, 4)).unwrap();

    let sub = "子目录 A";
    let nested = "嵌套 图.png";
    fs::create_dir_all(dir.join(sub)).unwrap();
    fs::write(dir.join(sub).join(nested), png_bytes(8, 8)).unwrap();

    let output = run_cli(&["scan", dir.path().to_str().unwrap(), "--recursive"]);
    assert_eq!(exit_code(&output), 0);

    let json = stdout_json(&output);
    assert_eq!(json["status"], "success");
    assert_eq!(json["data"]["count"], 3);

    let nested_relative = format!("{sub}/{nested}");
    let relative: Vec<&str> = json["data"]["images"]
        .as_array()
        .unwrap()
        .iter()
        .map(|image| image["relative_path"].as_str().unwrap())
        .collect();
    assert!(relative.contains(&top), "top-level name must survive UTF-8");
    assert!(
        relative.contains(&weird),
        "special characters must reach the output unchanged"
    );
    assert!(
        relative.contains(&nested_relative.as_str()),
        "nested name must use forward slashes and keep its characters"
    );
}
