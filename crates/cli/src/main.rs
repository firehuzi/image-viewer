use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

use image_core::error::ImageError;
use image_core::{read_info, rfc3339_utc, DecodeLimits, ErrorCode, ImageFormat};
use image_scanner::{scan, to_slash, ScanOptions, ScanResult, ScanWarning, ScannedImage};
use sheet_engine::{generate as generate_sheet, SheetFormat, SheetOptions};
use thumbnail_engine::{write_thumbnail, ThumbnailCache, ThumbnailFormat};

#[derive(Serialize)]
struct Envelope<T> {
    status: &'static str,
    command: String,
    data: Option<T>,
    errors: Vec<Payload>,
    warnings: Vec<Payload>,
}

#[derive(Serialize, Clone)]
struct Payload {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

impl Payload {
    fn from_error(error: &ImageError) -> Self {
        Self {
            code: error.code.as_str().to_string(),
            message: error.message.clone(),
            path: error.path.as_deref().map(to_slash),
        }
    }
}

#[derive(Serialize)]
struct ScanData {
    root: String,
    recursive: bool,
    truncated: bool,
    count: usize,
    images: Vec<ImagePayload>,
}

#[derive(Serialize)]
struct ImagePayload {
    path: String,
    relative_path: String,
    format: String,
    width: u32,
    height: u32,
    size_bytes: u64,
    mtime: Option<String>,
}

#[derive(Serialize)]
struct InfoPayload {
    path: String,
    format: String,
    mime: String,
    width: u32,
    height: u32,
    size_bytes: u64,
    mtime: Option<String>,
    animated: bool,
}

#[derive(Serialize)]
struct ThumbnailsData {
    output_dir: String,
    generated: usize,
    failed: usize,
}

#[derive(Serialize)]
struct ContactSheetData {
    output: String,
    images_included: usize,
}

#[derive(Serialize)]
struct OpenData {
    path: String,
}

#[derive(Parser)]
#[command(
    name = "image-viewer",
    version,
    about = "Browse images. Understand files. Work with agents."
)]
struct Cli {
    #[arg(long, global = true)]
    quiet: bool,

    #[arg(long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan a directory and report image metadata
    Scan {
        path: PathBuf,

        #[arg(long)]
        recursive: bool,

        #[arg(long, value_enum, default_value = "json")]
        format: OutputFormat,

        #[arg(long, default_value_t = 10_000)]
        max_files: usize,

        #[arg(long, default_value_t = 8)]
        max_depth: usize,

        #[arg(long, value_delimiter = ',')]
        extensions: Option<Vec<String>>,
    },

    /// Report metadata for a single image
    Info { path: PathBuf },

    /// Scan a directory and keep images matching every condition (AND)
    Find {
        path: PathBuf,

        #[arg(long)]
        recursive: bool,

        /// Image format filter, e.g. png or jpeg (comma separated is accepted)
        #[arg(long = "format")]
        image_format: Option<String>,

        #[arg(long)]
        min_width: Option<u32>,

        #[arg(long)]
        max_width: Option<u32>,

        #[arg(long)]
        min_height: Option<u32>,

        #[arg(long)]
        max_height: Option<u32>,

        #[arg(long)]
        min_size: Option<u64>,

        #[arg(long)]
        max_size: Option<u64>,

        #[arg(long, default_value_t = 10_000)]
        max_files: usize,

        #[arg(long, default_value_t = 8)]
        max_depth: usize,

        #[arg(long, value_delimiter = ',')]
        extensions: Option<Vec<String>>,
    },

    /// Generate thumbnails into an output directory
    Thumbnails {
        path: PathBuf,

        #[arg(long)]
        output: PathBuf,

        #[arg(long, default_value_t = 256)]
        size: u32,

        #[arg(long, value_enum, default_value = "webp")]
        format: ThumbnailFormatArg,

        #[arg(long)]
        recursive: bool,

        /// Bypass the thumbnail cache: render every file and write no cache entries
        #[arg(long)]
        no_cache: bool,
    },

    /// Compose a single contact sheet image from a directory
    ContactSheet {
        path: PathBuf,

        #[arg(long)]
        output: PathBuf,

        #[arg(long)]
        columns: Option<u32>,

        #[arg(long, default_value_t = 256)]
        thumb_size: u32,

        #[arg(long)]
        label: bool,

        #[arg(long)]
        recursive: bool,

        #[arg(long, default_value_t = 100)]
        max_images: usize,
    },

    /// Show an image in the desktop app (starts it or reuses the running window)
    Open { path: PathBuf },
}

#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Json,
    Table,
}

#[derive(Clone, Copy, ValueEnum)]
enum ThumbnailFormatArg {
    Jpg,
    Png,
    Webp,
}

impl From<ThumbnailFormatArg> for ThumbnailFormat {
    fn from(value: ThumbnailFormatArg) -> Self {
        match value {
            ThumbnailFormatArg::Jpg => ThumbnailFormat::Jpeg,
            ThumbnailFormatArg::Png => ThumbnailFormat::Png,
            ThumbnailFormatArg::Webp => ThumbnailFormat::WebP,
        }
    }
}

/// `--verbose` turns this on; `--quiet` wins when both are given. Diagnostics
/// always go to stderr so stdout stays a pure JSON envelope.
static VERBOSE: AtomicBool = AtomicBool::new(false);

fn diag(args: std::fmt::Arguments<'_>) {
    if VERBOSE.load(Ordering::Relaxed) {
        eprintln!("{args}");
    }
}

fn main() -> ExitCode {
    ExitCode::from(run() as u8)
}

fn run() -> i32 {
    let args: Vec<OsString> = std::env::args_os().collect();
    match Cli::try_parse_from(args) {
        Ok(cli) => dispatch(cli),
        Err(err) => match err.kind() {
            clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                let _ = err.print();
                0
            }
            _ => usage_error(&err.to_string()),
        },
    }
}

fn dispatch(cli: Cli) -> i32 {
    VERBOSE.store(cli.verbose && !cli.quiet, Ordering::Relaxed);
    match cli.command {
        Command::Scan {
            path,
            recursive,
            format,
            max_files,
            max_depth,
            extensions,
        } => run_scan(
            &path,
            recursive,
            format,
            max_files,
            max_depth,
            extensions,
        ),
        Command::Info { path } => run_info(&path),
        Command::Find {
            path,
            recursive,
            image_format,
            min_width,
            max_width,
            min_height,
            max_height,
            min_size,
            max_size,
            max_files,
            max_depth,
            extensions,
        } => run_find(
            &path,
            recursive,
            image_format,
            min_width,
            max_width,
            min_height,
            max_height,
            min_size,
            max_size,
            max_files,
            max_depth,
            extensions,
        ),
        Command::Thumbnails {
            path,
            output,
            size,
            format,
            recursive,
            no_cache,
        } => run_thumbnails(&path, &output, size, format, recursive, no_cache),
        Command::ContactSheet {
            path,
            output,
            columns,
            thumb_size,
            label,
            recursive,
            max_images,
        } => run_contact_sheet(
            &path,
            &output,
            columns,
            thumb_size,
            label,
            recursive,
            max_images,
        ),
        Command::Open { path } => run_open(&path),
    }
}

fn run_scan(
    path: &Path,
    recursive: bool,
    format: OutputFormat,
    max_files: usize,
    max_depth: usize,
    extensions: Option<Vec<String>>,
) -> i32 {
    let mut options = ScanOptions {
        recursive,
        max_files,
        max_depth,
        limits: DecodeLimits::from_env(),
        ..ScanOptions::default()
    };

    if let Some(raw) = extensions {
        let cleaned = cleaned_extensions(raw);
        if cleaned.is_empty() {
            return usage_error("--extensions must contain at least one extension");
        }
        options.extensions = cleaned;
    }

    diag(format_args!(
        "scan: root={} recursive={recursive}",
        path.display()
    ));
    match scan(path, &options) {
        Err(err) => emit_error("scan", &err),
        Ok(result) => {
            diag(format_args!(
                "scan: {} images, {} errors, truncated={}",
                result.images.len(),
                result.errors.len(),
                result.truncated
            ));
            let warnings = scan_warnings(&result);
            let images: Vec<ImagePayload> =
                result.images.iter().map(payload_from_image).collect();
            let errors: Vec<Payload> = result.errors.iter().map(Payload::from_error).collect();
            let status = if errors.is_empty() {
                "success"
            } else if images.is_empty() {
                "error"
            } else {
                "partial"
            };

            let data = if status == "error" {
                None
            } else {
                Some(ScanData {
                    root: to_slash(&result.root),
                    recursive: result.recursive,
                    truncated: result.truncated,
                    count: images.len(),
                    images,
                })
            };

            match format {
                OutputFormat::Json => emit(&Envelope {
                    status,
                    command: "scan".to_string(),
                    data,
                    errors,
                    warnings,
                }),
                OutputFormat::Table => {
                    if let Some(data) = &data {
                        print_scan_table(data);
                    }
                }
            }

            status_exit(status)
        }
    }
}

fn run_info(path: &Path) -> i32 {
    // SPEC §6.1: arguments may be relative, but every emitted path is absolute.
    let path = match std::path::absolute(path) {
        Ok(path) => path,
        Err(err) => return emit_error("info", &ImageError::from_io("resolve input", err, path)),
    };
    diag(format_args!("info: {}", path.display()));
    match read_info(&path, &DecodeLimits::from_env()) {
        Err(err) => emit_error("info", &err),
        Ok(info) => {
            diag(format_args!(
                "info: {}x{} {} bytes",
                info.width, info.height, info.size_bytes
            ));
            let data = InfoPayload {
                path: to_slash(&info.path),
                format: info.format.name().to_string(),
                mime: info.mime().to_string(),
                width: info.width,
                height: info.height,
                size_bytes: info.size_bytes,
                mtime: info.mtime.map(rfc3339_utc),
                animated: info.animated,
            };
            emit(&Envelope {
                status: "success",
                command: "info".to_string(),
                data: Some(data),
                errors: Vec::new(),
                warnings: Vec::new(),
            });
            0
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_find(
    path: &Path,
    recursive: bool,
    image_format: Option<String>,
    min_width: Option<u32>,
    max_width: Option<u32>,
    min_height: Option<u32>,
    max_height: Option<u32>,
    min_size: Option<u64>,
    max_size: Option<u64>,
    max_files: usize,
    max_depth: usize,
    extensions: Option<Vec<String>>,
) -> i32 {
    if let (Some(low), Some(high)) = (min_width, max_width) {
        if low > high {
            return usage_error("--min-width must not exceed --max-width");
        }
    }
    if let (Some(low), Some(high)) = (min_height, max_height) {
        if low > high {
            return usage_error("--min-height must not exceed --max-height");
        }
    }
    if let (Some(low), Some(high)) = (min_size, max_size) {
        if low > high {
            return usage_error("--min-size must not exceed --max-size");
        }
    }

    let formats: Option<Vec<ImageFormat>> = match image_format {
        None => None,
        Some(raw) => {
            let mut parsed = Vec::new();
            for token in raw.split(',') {
                let token = token.trim();
                if token.is_empty() {
                    continue;
                }
                match ImageFormat::from_extension(token) {
                    Some(format) => parsed.push(format),
                    None => return usage_error(&format!("unsupported image format: {token}")),
                }
            }
            if parsed.is_empty() {
                return usage_error("--format must name at least one image format");
            }
            Some(parsed)
        }
    };

    let mut options = ScanOptions {
        recursive,
        max_files,
        max_depth,
        limits: DecodeLimits::from_env(),
        ..ScanOptions::default()
    };
    if let Some(raw) = extensions {
        let cleaned = cleaned_extensions(raw);
        if cleaned.is_empty() {
            return usage_error("--extensions must contain at least one extension");
        }
        options.extensions = cleaned;
    }

    diag(format_args!(
        "find: root={} recursive={recursive}",
        path.display()
    ));
    match scan(path, &options) {
        Err(err) => emit_error("find", &err),
        Ok(result) => {
            let matches = |image: &ScannedImage| -> bool {
                let format_ok = formats
                    .as_ref()
                    .map_or(true, |formats| formats.contains(&image.format));
                let width_ok = min_width.map_or(true, |value| image.width >= value)
                    && max_width.map_or(true, |value| image.width <= value);
                let height_ok = min_height.map_or(true, |value| image.height >= value)
                    && max_height.map_or(true, |value| image.height <= value);
                let size_ok = min_size.map_or(true, |value| image.size_bytes >= value)
                    && max_size.map_or(true, |value| image.size_bytes <= value);
                format_ok && width_ok && height_ok && size_ok
            };

            let images: Vec<ImagePayload> = result
                .images
                .iter()
                .filter(|image| matches(*image))
                .map(payload_from_image)
                .collect();
            let count = images.len();
            diag(format_args!(
                "find: {count} matches out of {} scanned",
                result.images.len()
            ));

            let warnings = scan_warnings(&result);
            let errors: Vec<Payload> = result.errors.iter().map(Payload::from_error).collect();
            let status = if errors.is_empty() {
                "success"
            } else if images.is_empty() {
                "error"
            } else {
                "partial"
            };

            let data = if status == "error" {
                None
            } else {
                Some(ScanData {
                    root: to_slash(&result.root),
                    recursive: result.recursive,
                    truncated: result.truncated,
                    count,
                    images,
                })
            };

            emit(&Envelope {
                status,
                command: "find".to_string(),
                data,
                errors,
                warnings,
            });
            status_exit(status)
        }
    }
}

fn run_thumbnails(
    path: &Path,
    output: &Path,
    size: u32,
    format: ThumbnailFormatArg,
    recursive: bool,
    no_cache: bool,
) -> i32 {
    if !(64..=1024).contains(&size) {
        return usage_error("--size must be between 64 and 1024");
    }
    diag(format_args!(
        "thumbnails: root={} size={size} no_cache={no_cache}",
        path.display()
    ));

    let limits = DecodeLimits::from_env();
    let options = ScanOptions {
        recursive,
        limits,
        ..ScanOptions::default()
    };

    let result = match scan(path, &options) {
        Ok(result) => result,
        Err(err) => return emit_error("thumbnails", &err),
    };

    let input_absolute = match std::path::absolute(path) {
        Ok(path) => path,
        Err(err) => {
            return emit_error("thumbnails", &ImageError::from_io("resolve input", err, path))
        }
    };
    let output_absolute = match std::path::absolute(output) {
        Ok(path) => path,
        Err(err) => {
            return emit_error("thumbnails", &ImageError::from_io("resolve output", err, output))
        }
    };
    if input_absolute == output_absolute {
        return emit_error(
            "thumbnails",
            &ImageError::new(
                ErrorCode::OutputConflict,
                "output directory is the input directory",
            )
            .with_path(output),
        );
    }
    if let Err(err) = fs::create_dir_all(&output_absolute) {
        return emit_error(
            "thumbnails",
            &ImageError::from_io("create output directory", err, &output_absolute),
        );
    }

    let target_format: ThumbnailFormat = format.into();
    let extension = target_format.extension();
    let mut used: HashSet<String> = HashSet::new();
    let mut generated = 0usize;
    let mut errors: Vec<Payload> = result.errors.iter().map(Payload::from_error).collect();
    // Without --no-cache, reuse the shared cache: a hit copies the cached
    // thumbnail instead of decoding again and also refreshes its LRU stamp.
    let cache = ThumbnailCache::with_defaults();

    for image in &result.images {
        let stem = image
            .path
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("image");
        let name = unique_name(&output_absolute, stem, size, extension, &mut used);
        let destination = output_absolute.join(name);
        diag(format_args!(
            "thumbnails: {} -> {}",
            image.path.display(),
            destination.display()
        ));
        let outcome = if no_cache {
            write_thumbnail(&image.path, &destination, size, target_format, &limits)
        } else {
            cache
                .get_or_generate(&image.path, size, target_format, &limits)
                .and_then(|cached| {
                    fs::copy(&cached.path, &destination)
                        .map(|_| ())
                        .map_err(|err| ImageError::from_io("copy thumbnail", err, &destination))
                })
        };
        match outcome {
            Ok(()) => generated += 1,
            Err(err) => errors.push(Payload::from_error(&err)),
        }
    }
    diag(format_args!(
        "thumbnails: generated={generated} failed={}",
        errors.len()
    ));

    let failed = errors.len();
    let status = if errors.is_empty() {
        "success"
    } else if generated == 0 {
        "error"
    } else {
        "partial"
    };
    let data = if status == "error" {
        None
    } else {
        Some(ThumbnailsData {
            output_dir: to_slash(&output_absolute),
            generated,
            failed,
        })
    };

    emit(&Envelope {
        status,
        command: "thumbnails".to_string(),
        data,
        errors,
        warnings: scan_warnings(&result),
    });
    status_exit(status)
}

#[allow(clippy::too_many_arguments)]
fn run_contact_sheet(
    path: &Path,
    output: &Path,
    columns: Option<u32>,
    thumb_size: u32,
    label: bool,
    recursive: bool,
    max_images: usize,
) -> i32 {
    if max_images == 0 || max_images > sheet_engine::MAX_IMAGES_HARD {
        return usage_error("--max-images must be between 1 and 400");
    }
    if let Some(columns) = columns {
        if !(sheet_engine::MIN_COLUMNS..=sheet_engine::MAX_COLUMNS).contains(&columns) {
            return usage_error("--columns must be between 2 and 8");
        }
    }
    if !(sheet_engine::MIN_THUMB_SIZE..=sheet_engine::MAX_THUMB_SIZE).contains(&thumb_size) {
        return usage_error("--thumb-size must be between 64 and 1024");
    }
    let Some(format) = SheetFormat::from_path(output) else {
        return usage_error("--output must end with .jpg, .png or .webp");
    };

    let limits = DecodeLimits::from_env();
    let options = ScanOptions {
        recursive,
        limits,
        ..ScanOptions::default()
    };
    let result = match scan(path, &options) {
        Ok(result) => result,
        Err(err) => return emit_error("contact-sheet", &err),
    };

    let input_absolute = match std::path::absolute(path) {
        Ok(path) => path,
        Err(err) => {
            return emit_error(
                "contact-sheet",
                &ImageError::from_io("resolve input", err, path),
            )
        }
    };
    let output_absolute = match std::path::absolute(output) {
        Ok(path) => path,
        Err(err) => {
            return emit_error(
                "contact-sheet",
                &ImageError::from_io("resolve output", err, output),
            )
        }
    };
    if input_absolute == output_absolute {
        return emit_error(
            "contact-sheet",
            &ImageError::new(
                ErrorCode::OutputConflict,
                "output path is the input directory",
            )
            .with_path(output),
        );
    }
    if result.images.iter().any(|image| image.path == output_absolute) {
        return emit_error(
            "contact-sheet",
            &ImageError::new(ErrorCode::OutputConflict, "output path is an original image")
                .with_path(output),
        );
    }

    let inputs: Vec<PathBuf> = result
        .images
        .iter()
        .map(|image| image.path.clone())
        .collect();
    if inputs.is_empty() {
        let mut errors: Vec<Payload> = result.errors.iter().map(Payload::from_error).collect();
        errors.push(Payload {
            code: "DECODE_FAILED".to_string(),
            message: "no readable images found for the contact sheet".to_string(),
            path: Some(to_slash(&input_absolute)),
        });
        emit(&Envelope::<()> {
            status: "error",
            command: "contact-sheet".to_string(),
            data: None,
            errors,
            warnings: scan_warnings(&result),
        });
        return 2;
    }

    let sheet_options = SheetOptions {
        columns,
        thumb_size,
        label,
        max_images,
    };

    diag(format_args!(
        "contact-sheet: composing {} images into {}",
        inputs.len(),
        output_absolute.display()
    ));
    match generate_sheet(&inputs, &output_absolute, format, &sheet_options, &limits) {
        Err(err) => emit_error("contact-sheet", &err),
        Ok(sheet) => {
            diag(format_args!(
                "contact-sheet: included={} skipped={}",
                sheet.images_included,
                sheet.failed.len()
            ));
            let mut errors: Vec<Payload> = result.errors.iter().map(Payload::from_error).collect();
            errors.extend(sheet.failed.iter().map(Payload::from_error));
            let mut warnings = scan_warnings(&result);
            if label && !sheet.labels_rendered {
                warnings.push(Payload {
                    code: "LABEL_FONT_MISSING".to_string(),
                    message: "no usable system font found; labels were skipped".to_string(),
                    path: None,
                });
            }

            let status = if errors.is_empty() {
                "success"
            } else {
                "partial"
            };
            let data = Some(ContactSheetData {
                output: to_slash(&output_absolute),
                images_included: sheet.images_included,
            });

            emit(&Envelope {
                status,
                command: "contact-sheet".to_string(),
                data,
                errors,
                warnings,
            });
            status_exit(status)
        }
    }
}

/// `open`: hand an image to the desktop app. The image path is resolved to an
/// absolute path before anything else, because a second launch forwards the
/// argument to the running window, which resolves relative paths against its
/// own CWD. The app enforces single-instance itself.
fn run_open(path: &Path) -> i32 {
    // SPEC §6.1: arguments may be relative, but every emitted path is absolute.
    let path = match std::path::absolute(path) {
        Ok(path) => path,
        Err(err) => return emit_error("open", &ImageError::from_io("resolve input", err, path)),
    };
    let info = match read_info(&path, &DecodeLimits::from_env()) {
        Ok(info) => info,
        Err(err) => return emit_error("open", &err),
    };
    let target = to_slash(&info.path);

    let exe = match resolve_desktop_exe() {
        Ok(exe) => exe,
        Err(err) => return emit_error("open", &err),
    };

    diag(format_args!(
        "open: launching {} with {}",
        exe.display(),
        target
    ));
    match ProcessCommand::new(&exe).arg(&info.path).spawn() {
        Ok(_) => {
            emit(&Envelope {
                status: "success",
                command: "open".to_string(),
                data: Some(OpenData { path: target }),
                errors: Vec::new(),
                warnings: Vec::new(),
            });
            0
        }
        Err(err) => emit_error(
            "open",
            &ImageError::from_io("launch desktop app", err, &exe),
        ),
    }
}

const APP_NOT_FOUND_MESSAGE: &str =
    "desktop app not found; install Image Viewer or point IMAGE_VIEWER_DESKTOP at its executable";

fn resolve_desktop_exe() -> Result<PathBuf, ImageError> {
    // An explicit override wins; if it points nowhere, fail instead of silently
    // falling through to a different build than the caller asked for.
    if let Some(value) = std::env::var_os("IMAGE_VIEWER_DESKTOP") {
        let candidate = PathBuf::from(value);
        if candidate.is_file() {
            return Ok(candidate);
        }
        return Err(
            ImageError::new(ErrorCode::AppNotFound, "IMAGE_VIEWER_DESKTOP points to a missing file")
                .with_path(&candidate),
        );
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("image-viewer-desktop.exe"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local);
        // The NSIS bundle installs the release binary as
        // `image-viewer-desktop.exe` under %LOCALAPPDATA%\Image Viewer. Keep the
        // capitalized `Image Viewer.exe` as a fallback for bundles that rename
        // the binary to the product name.
        for directory in [
            base.join("Image Viewer"),
            base.join("Programs").join("Image Viewer"),
        ] {
            candidates.push(directory.join("image-viewer-desktop.exe"));
            candidates.push(directory.join("Image Viewer.exe"));
        }
    }
    for key in ["PROGRAMFILES", "PROGRAMFILES(X86)"] {
        if let Some(program_files) = std::env::var_os(key) {
            let directory = PathBuf::from(program_files).join("Image Viewer");
            candidates.push(directory.join("image-viewer-desktop.exe"));
            candidates.push(directory.join("Image Viewer.exe"));
        }
    }

    candidates
        .into_iter()
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| ImageError::new(ErrorCode::AppNotFound, APP_NOT_FOUND_MESSAGE))
}

fn cleaned_extensions(raw: Vec<String>) -> Vec<String> {
    raw.into_iter()
        .map(|ext| ext.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .collect()
}

fn payload_from_warning(warning: &ScanWarning) -> Payload {
    Payload {
        code: warning.code.clone(),
        message: warning.message.clone(),
        path: warning.path.as_deref().map(to_slash),
    }
}

fn payload_from_image(image: &ScannedImage) -> ImagePayload {
    ImagePayload {
        path: to_slash(&image.path),
        relative_path: image.relative_path.clone(),
        format: image.format.name().to_string(),
        width: image.width,
        height: image.height,
        size_bytes: image.size_bytes,
        mtime: image.mtime.map(rfc3339_utc),
    }
}

fn scan_warnings(result: &ScanResult) -> Vec<Payload> {
    let mut warnings: Vec<Payload> = result.warnings.iter().map(payload_from_warning).collect();
    if result.skipped_links > 0 {
        warnings.push(Payload {
            code: "LINK_SKIPPED".to_string(),
            message: format!(
                "skipped {} symbolic link or reparse point entries",
                result.skipped_links
            ),
            path: None,
        });
    }
    warnings
}

fn unique_name(
    directory: &Path,
    stem: &str,
    size: u32,
    extension: &str,
    used: &mut HashSet<String>,
) -> String {
    let mut index: u32 = 0;
    loop {
        let name = if index == 0 {
            format!("{stem}.{size}.{extension}")
        } else {
            format!("{stem}-{index}.{size}.{extension}")
        };
        if !used.contains(&name) && !directory.join(&name).exists() {
            used.insert(name.clone());
            return name;
        }
        index += 1;
        if index > 1_000_000 {
            used.insert(name.clone());
            return name;
        }
    }
}

fn print_scan_table(data: &ScanData) {
    println!("PATH\tFORMAT\tWIDTH\tHEIGHT\tSIZE_BYTES");
    for image in &data.images {
        println!(
            "{}\t{}\t{}\t{}\t{}",
            image.path, image.format, image.width, image.height, image.size_bytes
        );
    }
}

fn emit<T: Serialize>(envelope: &Envelope<T>) {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    if serde_json::to_writer(&mut handle, envelope).is_ok() {
        let _ = writeln!(handle);
    }
}

fn emit_error(command: &str, error: &ImageError) -> i32 {
    emit(&Envelope::<()> {
        status: "error",
        command: command.to_string(),
        data: None,
        errors: vec![Payload::from_error(error)],
        warnings: Vec::new(),
    });
    2
}

fn usage_error(message: &str) -> i32 {
    let payload = Payload {
        code: "INVALID_ARGUMENT".to_string(),
        message: message.trim().to_string(),
        path: None,
    };
    emit(&Envelope::<()> {
        status: "error",
        command: String::new(),
        data: None,
        errors: vec![payload],
        warnings: Vec::new(),
    });
    1
}

fn status_exit(status: &str) -> i32 {
    match status {
        "success" => 0,
        "partial" => 3,
        _ => 2,
    }
}
