use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::{ErrorCode, ImageError, ImageResult};
use crate::format::ImageFormat;
use crate::limits::DecodeLimits;

/// Metadata read from a file header. No pixel data is decoded.
#[derive(Debug, Clone)]
pub struct ImageHeader {
    pub path: PathBuf,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub mtime: Option<SystemTime>,
}

/// Read format and dimensions from a file header, enforcing the limits.
///
/// Order of checks follows SPEC §8: symlink/reparse rejection, regular-file
/// check, byte-size limit, magic detection, header dimensions, pixel and side
/// limits. A file whose header declares oversized dimensions never reaches a
/// decoder.
pub fn read_header(path: &Path, limits: &DecodeLimits) -> ImageResult<ImageHeader> {
    let metadata =
        std::fs::symlink_metadata(path).map_err(|e| ImageError::from_io("read metadata", e, path))?;

    if metadata.file_type().is_symlink() {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            "symbolic links and reparse points are not followed",
        )
        .with_path(path));
    }
    if !metadata.is_file() {
        return Err(
            ImageError::new(ErrorCode::InvalidArgument, "path is not a regular file")
                .with_path(path),
        );
    }

    let size_bytes = metadata.len();
    limits.check_file_size(size_bytes, path)?;
    let mtime = metadata.modified().ok();

    let mut file = File::open(path).map_err(|e| ImageError::from_io("open image", e, path))?;

    let mut prefix = [0u8; 16];
    let prefix_len =
        read_prefix(&mut file, &mut prefix).map_err(|e| ImageError::from_io("read header", e, path))?;

    let format = ImageFormat::from_magic(&prefix[..prefix_len]).ok_or_else(|| {
        ImageError::new(
            ErrorCode::UnsupportedFormat,
            "unrecognized image signature",
        )
        .with_path(path)
    })?;

    let mut reader = BufReader::new(file);
    let (width, height) = read_dimensions(&mut reader, format, path)?;
    limits.check_dimensions(width, height, path)?;

    Ok(ImageHeader {
        path: path.to_path_buf(),
        format,
        width,
        height,
        size_bytes,
        mtime,
    })
}

fn read_prefix(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(ref err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(filled)
}

fn read_dimensions(
    reader: &mut BufReader<File>,
    format: ImageFormat,
    path: &Path,
) -> ImageResult<(u32, u32)> {
    match format {
        ImageFormat::Png => png_dimensions(reader, path),
        ImageFormat::Gif => gif_dimensions(reader, path),
        ImageFormat::Jpeg => jpeg_dimensions(reader, path),
        ImageFormat::WebP => webp_dimensions(reader, path),
    }
}

fn seek_start(reader: &mut BufReader<File>, path: &Path) -> ImageResult<()> {
    reader
        .seek(SeekFrom::Start(0))
        .map_err(|e| ImageError::from_io("seek", e, path))?;
    Ok(())
}

fn decode_failed(path: &Path, message: impl Into<String>) -> ImageError {
    ImageError::new(ErrorCode::DecodeFailed, message).with_path(path)
}

fn png_dimensions(reader: &mut BufReader<File>, path: &Path) -> ImageResult<(u32, u32)> {
    seek_start(reader, path)?;
    let mut buf = [0u8; 24];
    reader
        .read_exact(&mut buf)
        .map_err(|_| decode_failed(path, "truncated PNG header"))?;
    if &buf[12..16] != b"IHDR" {
        return Err(decode_failed(path, "PNG missing IHDR chunk"));
    }
    let width = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]);
    let height = u32::from_be_bytes([buf[20], buf[21], buf[22], buf[23]]);
    Ok((width, height))
}

fn gif_dimensions(reader: &mut BufReader<File>, path: &Path) -> ImageResult<(u32, u32)> {
    seek_start(reader, path)?;
    let mut buf = [0u8; 10];
    reader
        .read_exact(&mut buf)
        .map_err(|_| decode_failed(path, "truncated GIF header"))?;
    let width = u16::from_le_bytes([buf[6], buf[7]]) as u32;
    let height = u16::from_le_bytes([buf[8], buf[9]]) as u32;
    Ok((width, height))
}

fn jpeg_dimensions(reader: &mut BufReader<File>, path: &Path) -> ImageResult<(u32, u32)> {
    seek_start(reader, path)?;
    let mut soi = [0u8; 2];
    reader
        .read_exact(&mut soi)
        .map_err(|_| decode_failed(path, "truncated JPEG header"))?;
    if soi != [0xFF, 0xD8] {
        return Err(decode_failed(path, "missing JPEG SOI marker"));
    }

    for _ in 0..4096 {
        let mut byte = [0u8; 1];
        loop {
            reader
                .read_exact(&mut byte)
                .map_err(|_| decode_failed(path, "truncated JPEG while scanning markers"))?;
            if byte[0] == 0xFF {
                break;
            }
        }

        let mut marker = [0u8; 1];
        loop {
            reader
                .read_exact(&mut marker)
                .map_err(|_| decode_failed(path, "truncated JPEG marker"))?;
            if marker[0] == 0xFF || marker[0] == 0x00 {
                continue;
            }
            break;
        }
        let marker = marker[0];

        if marker == 0xD9 || marker == 0xDA {
            return Err(decode_failed(path, "JPEG ended before SOF marker"));
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }

        let mut len_bytes = [0u8; 2];
        reader
            .read_exact(&mut len_bytes)
            .map_err(|_| decode_failed(path, "truncated JPEG segment length"))?;
        let len = u64::from(u16::from_be_bytes(len_bytes));
        if len < 2 {
            return Err(decode_failed(path, "invalid JPEG segment length"));
        }

        let is_sof =
            (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC;
        if is_sof {
            let mut sof = [0u8; 5];
            reader
                .read_exact(&mut sof)
                .map_err(|_| decode_failed(path, "truncated JPEG SOF segment"))?;
            let height = u32::from(u16::from_be_bytes([sof[1], sof[2]]));
            let width = u32::from(u16::from_be_bytes([sof[3], sof[4]]));
            if width == 0 || height == 0 {
                return Err(decode_failed(path, "JPEG reports zero dimensions"));
            }
            return Ok((width, height));
        }

        reader
            .seek(SeekFrom::Current((len - 2) as i64))
            .map_err(|e| ImageError::from_io("seek JPEG segment", e, path))?;
    }

    Err(decode_failed(path, "too many JPEG segments before SOF"))
}

fn webp_dimensions(reader: &mut BufReader<File>, path: &Path) -> ImageResult<(u32, u32)> {
    seek_start(reader, path)?;
    let mut header = [0u8; 12];
    reader
        .read_exact(&mut header)
        .map_err(|_| decode_failed(path, "truncated WebP header"))?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WEBP" {
        return Err(decode_failed(path, "invalid WebP RIFF header"));
    }

    let riff_size =
        u64::from(u32::from_le_bytes([header[4], header[5], header[6], header[7]]));
    let end = 8 + riff_size;
    let mut pos: u64 = 12;

    for _ in 0..64 {
        if pos + 8 > end {
            break;
        }

        let mut chunk = [0u8; 8];
        reader
            .read_exact(&mut chunk)
            .map_err(|_| decode_failed(path, "truncated WebP chunk header"))?;
        let size = u64::from(u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]));

        match &chunk[0..4] {
            b"VP8X" => {
                let mut data = [0u8; 10];
                reader
                    .read_exact(&mut data)
                    .map_err(|_| decode_failed(path, "truncated WebP VP8X chunk"))?;
                let width = 1 + u32::from_le_bytes([data[4], data[5], data[6], 0]);
                let height = 1 + u32::from_le_bytes([data[7], data[8], data[9], 0]);
                return Ok((width, height));
            }
            b"VP8 " => {
                let mut data = [0u8; 10];
                reader
                    .read_exact(&mut data)
                    .map_err(|_| decode_failed(path, "truncated WebP VP8 chunk"))?;
                if data[3..6] != [0x9D, 0x01, 0x2A] {
                    return Err(decode_failed(path, "invalid WebP VP8 start code"));
                }
                let width = u32::from(u16::from_le_bytes([data[6], data[7]]) & 0x3FFF);
                let height = u32::from(u16::from_le_bytes([data[8], data[9]]) & 0x3FFF);
                if width == 0 || height == 0 {
                    return Err(decode_failed(path, "WebP reports zero dimensions"));
                }
                return Ok((width, height));
            }
            b"VP8L" => {
                let mut data = [0u8; 5];
                reader
                    .read_exact(&mut data)
                    .map_err(|_| decode_failed(path, "truncated WebP VP8L chunk"))?;
                if data[0] != 0x2F {
                    return Err(decode_failed(path, "invalid WebP VP8L signature"));
                }
                let bits = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
                let width = (bits & 0x3FFF) + 1;
                let height = ((bits >> 14) & 0x3FFF) + 1;
                return Ok((width, height));
            }
            _ => {}
        }

        pos = pos + 8 + size + (size & 1);
        reader
            .seek(SeekFrom::Start(pos))
            .map_err(|e| ImageError::from_io("seek WebP chunk", e, path))?;
    }

    Err(decode_failed(path, "WebP has no image chunk"))
}
