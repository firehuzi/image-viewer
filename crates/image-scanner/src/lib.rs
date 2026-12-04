//! Directory scanning for Image Viewer.
//!
//! The scanner never follows symbolic links, junctions or other reparse
//! points, only reads headers (via `image_core::read_header`), and never opens
//! anything for writing.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use image_core::error::ImageError;
use image_core::format::{ImageFormat, SUPPORTED_EXTENSIONS};
use image_core::limits::DecodeLimits;
use image_core::{read_header, ErrorCode, ImageResult};

pub const DEFAULT_MAX_FILES: usize = 10_000;
pub const DEFAULT_MAX_DEPTH: usize = 8;
pub const SCAN_TRUNCATED: &str = "SCAN_TRUNCATED";

/// Options controlling a scan. Defaults match SPEC §6.1.
#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub recursive: bool,
    pub max_files: usize,
    pub max_depth: usize,
    /// Extensions (without dot) considered before content detection.
    pub extensions: Vec<String>,
    pub limits: DecodeLimits,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            recursive: false,
            max_files: DEFAULT_MAX_FILES,
            max_depth: DEFAULT_MAX_DEPTH,
            extensions: SUPPORTED_EXTENSIONS
                .iter()
                .map(|ext| (*ext).to_string())
                .collect(),
            limits: DecodeLimits::default(),
        }
    }
}

impl ScanOptions {
    fn accepts_extension(&self, extension: &OsStr) -> bool {
        let Some(extension) = extension.to_str() else {
            return false;
        };
        let extension = extension.to_ascii_lowercase();
        self.extensions
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(&extension))
    }
}

/// One successfully parsed image.
#[derive(Debug, Clone)]
pub struct ScannedImage {
    pub path: PathBuf,
    pub relative_path: String,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub mtime: Option<SystemTime>,
}

/// A non-fatal warning, mirroring the CLI envelope `warnings[]` shape.
#[derive(Debug, Clone)]
pub struct ScanWarning {
    pub code: String,
    pub message: String,
    pub path: Option<PathBuf>,
}

/// Result of a scan. Fatal problems (bad root) are returned as `Err`; every
/// per-entry problem lands in `errors`.
#[derive(Debug, Clone)]
pub struct ScanResult {
    pub root: PathBuf,
    pub recursive: bool,
    pub truncated: bool,
    pub images: Vec<ScannedImage>,
    pub errors: Vec<ImageError>,
    pub warnings: Vec<ScanWarning>,
    pub skipped_links: usize,
}

/// Scan a directory. File extensions select candidates; the actual format is
/// decided from file content.
pub fn scan(root: &Path, options: &ScanOptions) -> ImageResult<ScanResult> {
    let root = std::path::absolute(root).map_err(|e| ImageError::from_io("resolve root", e, root))?;

    let root_metadata = fs::symlink_metadata(&root)
        .map_err(|e| ImageError::from_io("read root metadata", e, &root))?;
    if root_metadata.file_type().is_symlink() {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            "symbolic links and reparse points are not followed",
        )
        .with_path(&root));
    }
    if !root_metadata.is_dir() {
        return Err(
            ImageError::new(ErrorCode::PathNotDirectory, "scan root is not a directory")
                .with_path(&root),
        );
    }

    let mut images: Vec<ScannedImage> = Vec::new();
    let mut errors: Vec<ImageError> = Vec::new();
    let mut warnings: Vec<ScanWarning> = Vec::new();
    let mut skipped_links: usize = 0;
    let mut truncated = false;

    let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];

    'outer: while let Some((directory, depth)) = stack.pop() {
        let read_dir = match fs::read_dir(&directory) {
            Ok(read_dir) => read_dir,
            Err(err) => {
                errors.push(ImageError::from_io("read directory", err, &directory));
                continue;
            }
        };

        let mut entries: Vec<fs::DirEntry> = Vec::new();
        for entry in read_dir {
            match entry {
                Ok(entry) => entries.push(entry),
                Err(err) => errors.push(ImageError::from_io(
                    "read directory entry",
                    err,
                    &directory,
                )),
            }
        }
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(err) => {
                    errors.push(ImageError::from_io("read file type", err, &path));
                    continue;
                }
            };

            if file_type.is_symlink() {
                skipped_links += 1;
                continue;
            }

            if file_type.is_dir() {
                if options.recursive {
                    if depth + 1 > options.max_depth {
                        truncated = true;
                    } else {
                        stack.push((path, depth + 1));
                    }
                }
                continue;
            }

            if !file_type.is_file() {
                continue;
            }

            let Some(extension) = path.extension() else {
                continue;
            };
            if !options.accepts_extension(extension) {
                continue;
            }

            if images.len() >= options.max_files {
                truncated = true;
                break 'outer;
            }

            match read_header(&path, &options.limits) {
                Ok(header) => {
                    let relative_path = relative_slash_path(&root, &path);
                    images.push(ScannedImage {
                        path,
                        relative_path,
                        format: header.format,
                        width: header.width,
                        height: header.height,
                        size_bytes: header.size_bytes,
                        mtime: header.mtime,
                    });
                }
                Err(err) => errors.push(err),
            }
        }
    }

    images.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    if truncated {
        warnings.push(ScanWarning {
            code: SCAN_TRUNCATED.to_string(),
            message: format!(
                "scan stopped at max-files={} / max-depth={}; results are incomplete",
                options.max_files, options.max_depth
            ),
            path: Some(root.clone()),
        });
    }

    Ok(ScanResult {
        root,
        recursive: options.recursive,
        truncated,
        images,
        errors,
        warnings,
        skipped_links,
    })
}

/// Convert a path to a forward-slash string, as required by the CLI contract.
pub fn to_slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn relative_slash_path(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(relative) => to_slash(relative),
        Err(_) => to_slash(path),
    }
}
