use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Stable error codes defined by the CLI contract (SPEC §6.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    InvalidArgument,
    FileNotFound,
    PathNotDirectory,
    PermissionDenied,
    UnsupportedFormat,
    DecodeFailed,
    ImageTooLarge,
    DecodeTimeout,
    FileTooLarge,
    OutputConflict,
    ContactSheetTooLarge,
    AppNotFound,
    IoError,
    InternalError,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::InvalidArgument => "INVALID_ARGUMENT",
            ErrorCode::FileNotFound => "FILE_NOT_FOUND",
            ErrorCode::PathNotDirectory => "PATH_NOT_DIRECTORY",
            ErrorCode::PermissionDenied => "PERMISSION_DENIED",
            ErrorCode::UnsupportedFormat => "UNSUPPORTED_FORMAT",
            ErrorCode::DecodeFailed => "DECODE_FAILED",
            ErrorCode::ImageTooLarge => "IMAGE_TOO_LARGE",
            ErrorCode::DecodeTimeout => "DECODE_TIMEOUT",
            ErrorCode::FileTooLarge => "FILE_TOO_LARGE",
            ErrorCode::OutputConflict => "OUTPUT_CONFLICT",
            ErrorCode::ContactSheetTooLarge => "CONTACT_SHEET_TOO_LARGE",
            ErrorCode::AppNotFound => "APP_NOT_FOUND",
            ErrorCode::IoError => "IO_ERROR",
            ErrorCode::InternalError => "INTERNAL_ERROR",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An error carrying a stable code plus human-readable context.
#[derive(Debug, Clone)]
pub struct ImageError {
    pub code: ErrorCode,
    pub message: String,
    pub path: Option<PathBuf>,
}

impl ImageError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: None,
        }
    }

    pub fn with_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Attach a path only when one is not already present.
    pub fn at(mut self, path: &Path) -> Self {
        if self.path.is_none() {
            self.path = Some(path.to_path_buf());
        }
        self
    }

    /// Map an I/O error to the matching stable code.
    pub fn from_io(context: &str, err: io::Error, path: &Path) -> Self {
        let code = match err.kind() {
            io::ErrorKind::NotFound => ErrorCode::FileNotFound,
            io::ErrorKind::PermissionDenied => ErrorCode::PermissionDenied,
            _ => ErrorCode::IoError,
        };
        Self {
            code,
            message: format!("{context}: {err}"),
            path: Some(path.to_path_buf()),
        }
    }
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.path {
            Some(path) => write!(f, "{}: {} ({})", self.code, self.message, path.display()),
            None => write!(f, "{}: {}", self.code, self.message),
        }
    }
}

impl std::error::Error for ImageError {}

pub type ImageResult<T> = std::result::Result<T, ImageError>;
