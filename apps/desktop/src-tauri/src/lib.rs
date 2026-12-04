//! Tauri command layer for Image Viewer.
//!
//! Every command is a thin adapter over the shared crates (`image-core`,
//! `image-scanner`, `thumbnail-engine`) — the same functions the CLI calls.
//! There is no second implementation of scanning, metadata or thumbnailing here
//! (SPEC §3, §13 Phase 5). Original files are only ever opened for reading.
//!
//! Tauri runs synchronous commands on the main thread, so each command is
//! `async` and hands the real work to the blocking thread pool. That keeps the
//! webview responsive while thumbnails decode or a directory is scanned.

use std::path::Path;
use std::sync::Mutex;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Serialize;
use tauri::{Emitter, Manager};

use image_core::{read_info, rfc3339_utc, DecodeLimits, ErrorCode, ImageError};
use image_scanner::{scan, to_slash, ScanOptions, ScanWarning};
use thumbnail_engine::{ThumbnailCache, ThumbnailFormat};

mod clipboard;

// ---------------------------------------------------------------------------
// Error shape
// ---------------------------------------------------------------------------

/// A failed command. Carries the same stable code/message/path as the CLI so
/// the two surfaces speak one language.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl CommandError {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code: code.as_str().to_string(),
            message: message.into(),
            path: None,
        }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InternalError, message)
    }

    /// Desktop-only codes that are not part of the CLI contract
    /// (clipboard/cache states, SPEC_V1.2 §3.3).
    pub(crate) fn coded(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
            path: None,
        }
    }
}

impl From<ImageError> for CommandError {
    fn from(error: ImageError) -> Self {
        Self {
            code: error.code.as_str().to_string(),
            message: error.message,
            path: error.path.map(|path| to_slash(&path)),
        }
    }
}

/// Run a blocking closure on Tauri's blocking pool and flatten a join error
/// into a stable `INTERNAL_ERROR`.
async fn blocking<T, F>(work: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CommandError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::internal(format!("worker task failed: {error}")))?
}

// ---------------------------------------------------------------------------
// Payloads
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Problem {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DirEntryData {
    name: String,
    path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageData {
    path: String,
    relative_path: String,
    format: String,
    width: u32,
    height: u32,
    size_bytes: u64,
    mtime: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowseData {
    root: String,
    parent: Option<String>,
    directories: Vec<DirEntryData>,
    images: Vec<ImageData>,
    errors: Vec<Problem>,
    warnings: Vec<Problem>,
    skipped_links: usize,
    truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InfoData {
    path: String,
    format: String,
    mime: String,
    width: u32,
    height: u32,
    size_bytes: u64,
    mtime: Option<String>,
    animated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ThumbnailData {
    data_url: String,
    width: u32,
    height: u32,
    from_cache: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewData {
    data_url: String,
    mime: String,
    width: u32,
    height: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClipboardData {
    path: String,
    width: u32,
    height: u32,
    size_bytes: u64,
}

fn problem_from_error(error: &ImageError) -> Problem {
    Problem {
        code: error.code.as_str().to_string(),
        message: error.message.clone(),
        path: error.path.as_deref().map(to_slash),
    }
}

fn problem_from_warning(warning: &ScanWarning) -> Problem {
    Problem {
        code: warning.code.clone(),
        message: warning.message.clone(),
        path: warning.path.as_deref().map(to_slash),
    }
}

// ---------------------------------------------------------------------------
// Blocking command bodies
// ---------------------------------------------------------------------------

fn browse_blocking(path: String) -> Result<BrowseData, CommandError> {
    let options = ScanOptions {
        recursive: false,
        limits: DecodeLimits::from_env(),
        ..ScanOptions::default()
    };
    let result = scan(Path::new(&path), &options)?;
    let root = result.root.clone();

    let mut directories: Vec<DirEntryData> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(&root) {
        for entry in read_dir.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() || !file_type.is_dir() {
                continue;
            }
            directories.push(DirEntryData {
                name: entry.file_name().to_string_lossy().to_string(),
                path: to_slash(&entry.path()),
            });
        }
    }
    directories.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));

    let images: Vec<ImageData> = result
        .images
        .iter()
        .map(|image| ImageData {
            path: to_slash(&image.path),
            relative_path: image.relative_path.clone(),
            format: image.format.name().to_string(),
            width: image.width,
            height: image.height,
            size_bytes: image.size_bytes,
            mtime: image.mtime.map(rfc3339_utc),
        })
        .collect();

    let mut warnings: Vec<Problem> = result.warnings.iter().map(problem_from_warning).collect();
    if result.skipped_links > 0 {
        warnings.push(Problem {
            code: "LINK_SKIPPED".to_string(),
            message: format!(
                "skipped {} symbolic link or reparse point entries",
                result.skipped_links
            ),
            path: None,
        });
    }

    Ok(BrowseData {
        root: to_slash(&root),
        parent: root
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map(to_slash),
        directories,
        images,
        errors: result.errors.iter().map(problem_from_error).collect(),
        warnings,
        skipped_links: result.skipped_links,
        truncated: result.truncated,
    })
}

fn image_info_blocking(path: String) -> Result<InfoData, CommandError> {
    let info = read_info(Path::new(&path), &DecodeLimits::from_env())?;
    Ok(InfoData {
        path: to_slash(&info.path),
        format: info.format.name().to_string(),
        mime: info.mime().to_string(),
        width: info.width,
        height: info.height,
        size_bytes: info.size_bytes,
        mtime: info.mtime.map(rfc3339_utc),
        animated: info.animated,
    })
}

fn thumbnail_blocking(
    path: String,
    size: u32,
    format: String,
) -> Result<ThumbnailData, CommandError> {
    let format = ThumbnailFormat::parse(&format).ok_or_else(|| {
        CommandError::new(
            ErrorCode::InvalidArgument,
            "thumbnail format must be jpg, png or webp",
        )
    })?;

    let limits = DecodeLimits::from_env();
    let cache = ThumbnailCache::with_defaults();
    let cached = cache.get_or_generate(Path::new(&path), size, format, &limits)?;
    let bytes = std::fs::read(&cached.path).map_err(|error| {
        CommandError::from(ImageError::from_io("read thumbnail", error, &cached.path))
    })?;

    Ok(ThumbnailData {
        data_url: format!("data:{};base64,{}", format.mime(), STANDARD.encode(&bytes)),
        width: cached.width,
        height: cached.height,
        from_cache: cached.from_cache,
    })
}

fn preview_blocking(path: String) -> Result<PreviewData, CommandError> {
    let limits = DecodeLimits::from_env();
    let info = read_info(Path::new(&path), &limits)?;
    let bytes = std::fs::read(&info.path).map_err(|error| {
        CommandError::from(ImageError::from_io("read image", error, &info.path))
    })?;
    let mime = info.mime();

    Ok(PreviewData {
        data_url: format!("data:{mime};base64,{}", STANDARD.encode(&bytes)),
        mime: mime.to_string(),
        width: info.width,
        height: info.height,
    })
}

// ---------------------------------------------------------------------------
// Single-instance hand-off
// ---------------------------------------------------------------------------

/// A path that arrived from the command line (initial launch) or from a second
/// instance. The frontend takes it once and opens that image (SPEC §6.7).
#[derive(Default)]
pub struct PendingOpen(Mutex<Option<String>>);

/// First existing file among the arguments. `argv[0]` is the executable, and
/// flags are ignored so `--flag path` style invocations still work.
fn file_arg_from(argv: &[String]) -> Option<String> {
    argv.iter()
        .skip(1)
        .find(|arg| !arg.starts_with('-') && Path::new(arg).is_file())
        .map(|arg| to_slash(Path::new(arg)))
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Browse one folder level: the images directly inside it plus its immediate
/// subdirectories. Never recursive (SPEC §4.2). Links/reparse points are skipped
/// by the scanner and reported through `skippedLinks`.
#[tauri::command]
async fn browse(path: String) -> Result<BrowseData, CommandError> {
    blocking(move || browse_blocking(path)).await
}

/// Metadata for one file — the same `read_info` the CLI `info` command uses.
#[tauri::command]
async fn image_info(path: String) -> Result<InfoData, CommandError> {
    blocking(move || image_info_blocking(path)).await
}

/// Cached thumbnail from the shared thumbnail-engine, returned as a data URL.
#[tauri::command]
async fn thumbnail(path: String, size: u32, format: String) -> Result<ThumbnailData, CommandError> {
    blocking(move || thumbnail_blocking(path, size, format)).await
}

/// Original image bytes served read-only for the preview. Validated through
/// `read_info` first, so oversized files are rejected before any read.
#[tauri::command]
async fn preview(path: String) -> Result<PreviewData, CommandError> {
    blocking(move || preview_blocking(path)).await
}

/// Import the image currently on the clipboard, write it to the clipboard
/// cache and return its path and pixel size (SPEC_V1.2 §3).
#[tauri::command]
async fn open_clipboard_image() -> Result<ClipboardData, CommandError> {
    blocking(|| {
        let image = clipboard::open_clipboard_image(&DecodeLimits::from_env())?;
        Ok(ClipboardData {
            path: to_slash(&image.path),
            width: image.width,
            height: image.height,
            size_bytes: image.size_bytes,
        })
    })
    .await
}

/// Remove cached thumbnails and clipboard images. Returns the count deleted.
#[tauri::command]
async fn clear_cache() -> Result<u64, CommandError> {
    blocking(|| {
        let thumbnails = ThumbnailCache::with_defaults().clear()?;
        let clipboard = clipboard::clear_clipboard_cache()?;
        Ok(thumbnails + clipboard)
    })
    .await
}

/// Version shared with `image-viewer --version` and the UI footer.
#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Take (and clear) a path handed over by `image-viewer open`, if any.
#[tauri::command]
fn take_pending_open(state: tauri::State<'_, PendingOpen>) -> Option<String> {
    state.0.lock().ok().and_then(|mut slot| slot.take())
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn run() {
    let initial = file_arg_from(
        &std::env::args_os()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>(),
    );

    tauri::Builder::default()
        // Must be the first plugin: it owns the second-instance hand-off and
        // tells the running window which file to show (SPEC §6.7).
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(path) = file_arg_from(&argv) {
                if let Ok(mut slot) = app.state::<PendingOpen>().0.lock() {
                    *slot = Some(path.clone());
                }
                let _ = app.emit("open-path", path);
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(PendingOpen(Mutex::new(initial)))
        .invoke_handler(tauri::generate_handler![
            browse,
            image_info,
            thumbnail,
            preview,
            open_clipboard_image,
            clear_cache,
            app_version,
            take_pending_open
        ])
        .run(tauri::generate_context!())
        .expect("error while running image-viewer desktop");
}

// ---------------------------------------------------------------------------
// Phase 5: the desktop adapters must return the same fields as the shared core
//
// These tests call the blocking command bodies directly (no Tauri runtime and
// no window), then re-run the same fixture through `image_scanner::scan` /
// `image_core::read_info` — the exact functions the CLI calls. The CLI's own
// tests already assert its JSON carries these same fixture values, so matching
// the core here is the desktop half of "same file, same fields, both surfaces".
//
// Run with: cargo test --lib  (inside apps/desktop/src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod parity_tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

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
            "image-viewer-desktop-parity-{}-{}-{}",
            std::process::id(),
            id,
            name
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }

    /// Header-only PNG: enough for `read_header`/`read_info`, which never decode.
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

    fn jpeg_bytes(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xD8];
        bytes.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00]);
        bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
        bytes
    }

    #[test]
    fn browse_matches_shared_scanner() {
        let dir = temp_dir("browse");
        fs::write(dir.join("a.png"), png_bytes(320, 240)).unwrap();
        fs::write(dir.join("b.jpg"), jpeg_bytes(800, 600)).unwrap();
        // Signature only: the header parse fails, so this belongs in errors.
        fs::write(dir.join("broken.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        fs::write(dir.join("notes.txt"), b"not an image").unwrap();
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub").join("inner.png"), png_bytes(16, 16)).unwrap();

        let path = dir.path().to_string_lossy().into_owned();
        let browse = browse_blocking(path).expect("browse one level");

        let options = ScanOptions {
            recursive: false,
            limits: DecodeLimits::from_env(),
            ..ScanOptions::default()
        };
        let core = scan(dir.path(), &options).expect("shared scan");

        assert_eq!(browse.root, to_slash(&core.root));
        assert_eq!(browse.truncated, core.truncated);
        assert_eq!(browse.skipped_links, core.skipped_links);
        assert_eq!(browse.images.len(), core.images.len());

        for (desktop, shared) in browse.images.iter().zip(core.images.iter()) {
            assert_eq!(desktop.path, to_slash(&shared.path));
            assert_eq!(desktop.relative_path, shared.relative_path);
            assert_eq!(desktop.format, shared.format.name());
            assert_eq!(desktop.width, shared.width);
            assert_eq!(desktop.height, shared.height);
            assert_eq!(desktop.size_bytes, shared.size_bytes);
            assert_eq!(desktop.mtime, shared.mtime.map(rfc3339_utc));
        }

        // The exact numbers the CLI reports for these same bytes.
        assert_eq!(browse.images.len(), 2, "sub/inner.png must not leak in");
        assert_eq!(browse.images[0].relative_path, "a.png");
        assert_eq!(browse.images[0].format, "png");
        assert_eq!(
            (browse.images[0].width, browse.images[0].height),
            (320, 240)
        );
        assert_eq!(browse.images[1].relative_path, "b.jpg");
        assert_eq!(browse.images[1].format, "jpeg");
        assert_eq!(
            (browse.images[1].width, browse.images[1].height),
            (800, 600)
        );

        let names: Vec<&str> = browse
            .directories
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(names, vec!["sub"]);

        assert_eq!(browse.errors.len(), core.errors.len());
        assert_eq!(browse.errors.len(), 1);
        assert_eq!(browse.errors[0].code, "DECODE_FAILED");
        assert_eq!(browse.errors[0].code, core.errors[0].code.as_str());
    }

    #[test]
    fn image_info_matches_shared_read_info() {
        let dir = temp_dir("info");
        let path = dir.join("photo.png");
        fs::write(&path, png_bytes(640, 480)).unwrap();

        let desktop = image_info_blocking(path.to_string_lossy().into_owned()).expect("image_info");
        let shared = read_info(&path, &DecodeLimits::from_env()).expect("shared read_info");

        assert_eq!(desktop.path, to_slash(&shared.path));
        assert_eq!(desktop.format, shared.format.name());
        assert_eq!(desktop.mime, shared.mime());
        assert_eq!(desktop.width, shared.width);
        assert_eq!(desktop.height, shared.height);
        assert_eq!(desktop.size_bytes, shared.size_bytes);
        assert_eq!(desktop.mtime, shared.mtime.map(rfc3339_utc));
        assert_eq!(desktop.animated, shared.animated);

        // The same values the CLI `info` test asserts for this fixture.
        assert_eq!(desktop.format, "png");
        assert_eq!(desktop.mime, "image/png");
        assert_eq!((desktop.width, desktop.height), (640, 480));
        assert!(!desktop.animated);
    }

    #[test]
    fn error_codes_match_cli_contract() {
        let dir = temp_dir("errors");

        let missing = dir.join("missing.png");
        let err = image_info_blocking(missing.to_string_lossy().into_owned())
            .expect_err("missing file must fail");
        assert_eq!(err.code, "FILE_NOT_FOUND");

        let file = dir.join("a.png");
        fs::write(&file, png_bytes(10, 10)).unwrap();
        let err = browse_blocking(file.to_string_lossy().into_owned())
            .expect_err("a file is not a directory");
        assert_eq!(err.code, "PATH_NOT_DIRECTORY");
    }
}
