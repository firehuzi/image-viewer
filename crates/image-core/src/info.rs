use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::{ErrorCode, ImageError, ImageResult};
use crate::format::ImageFormat;
use crate::header::read_header;
use crate::limits::DecodeLimits;

/// Full information for `image-viewer info`.
#[derive(Debug, Clone)]
pub struct ImageInfo {
    pub path: PathBuf,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub mtime: Option<SystemTime>,
    pub animated: bool,
}

impl ImageInfo {
    pub fn mime(&self) -> &'static str {
        self.format.mime()
    }
}

/// Read format, dimensions and animation state. No pixel data is decoded.
pub fn read_info(path: &Path, limits: &DecodeLimits) -> ImageResult<ImageInfo> {
    let header = read_header(path, limits)?;

    let animated = match header.format {
        ImageFormat::Gif => gif_is_animated(path)?,
        ImageFormat::WebP => webp_is_animated(path)?,
        ImageFormat::Jpeg | ImageFormat::Png => false,
    };

    Ok(ImageInfo {
        path: header.path,
        format: header.format,
        width: header.width,
        height: header.height,
        size_bytes: header.size_bytes,
        mtime: header.mtime,
        animated,
    })
}

fn decode_failed(path: &Path, message: impl Into<String>) -> ImageError {
    ImageError::new(ErrorCode::DecodeFailed, message).with_path(path)
}

fn read_byte<R: Read>(reader: &mut R) -> io::Result<Option<u8>> {
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => return Ok(None),
            Ok(_) => return Ok(Some(byte[0])),
            Err(ref err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
}

/// Walk the GIF block stream and report whether more than one frame exists.
/// Frames are counted, not decoded.
fn gif_is_animated(path: &Path) -> ImageResult<bool> {
    let file = File::open(path).map_err(|e| ImageError::from_io("open GIF", e, path))?;
    let mut reader = BufReader::new(file);

    let mut header = [0u8; 13];
    reader
        .read_exact(&mut header)
        .map_err(|_| decode_failed(path, "truncated GIF header"))?;

    let packed = header[10];
    if packed & 0x80 != 0 {
        let table_bytes = 3u64 * (1u64 << ((packed & 0x07) + 1));
        reader
            .seek(SeekFrom::Current(table_bytes as i64))
            .map_err(|e| ImageError::from_io("seek GIF color table", e, path))?;
    }

    let mut frames = 0u32;
    for _ in 0..10_000 {
        let Some(block) = read_byte(&mut reader).map_err(|e| ImageError::from_io("read GIF block", e, path))?
        else {
            break;
        };

        match block {
            0x3B => return Ok(false),
            0x21 => {
                // Extension: label, then a chain of sub-blocks.
                let _label = read_byte(&mut reader)
                    .map_err(|e| ImageError::from_io("read GIF extension", e, path))?;
                skip_sub_blocks(&mut reader, path)?;
            }
            0x2C => {
                frames += 1;
                if frames >= 2 {
                    return Ok(true);
                }
                let mut descriptor = [0u8; 9];
                reader
                    .read_exact(&mut descriptor)
                    .map_err(|_| decode_failed(path, "truncated GIF image descriptor"))?;
                let descriptor_packed = descriptor[8];
                if descriptor_packed & 0x80 != 0 {
                    let table_bytes = 3u64 * (1u64 << ((descriptor_packed & 0x07) + 1));
                    reader
                        .seek(SeekFrom::Current(table_bytes as i64))
                        .map_err(|e| ImageError::from_io("seek GIF local color table", e, path))?;
                }
                // LZW minimum code size, then image data sub-blocks.
                let _code_size = read_byte(&mut reader)
                    .map_err(|e| ImageError::from_io("read GIF code size", e, path))?;
                skip_sub_blocks(&mut reader, path)?;
            }
            other => {
                return Err(decode_failed(
                    path,
                    format!("unexpected GIF block 0x{other:02x}"),
                ));
            }
        }
    }

    Ok(frames > 1)
}

fn skip_sub_blocks<R: Read + Seek>(reader: &mut R, path: &Path) -> ImageResult<()> {
    for _ in 0..100_000 {
        let mut size = [0u8; 1];
        reader
            .read_exact(&mut size)
            .map_err(|_| decode_failed(path, "truncated GIF sub-block"))?;
        if size[0] == 0 {
            return Ok(());
        }
        reader
            .seek(SeekFrom::Current(i64::from(size[0])))
            .map_err(|e| ImageError::from_io("seek GIF sub-block", e, path))?;
    }
    Err(decode_failed(path, "too many GIF sub-blocks"))
}

fn webp_is_animated(path: &Path) -> ImageResult<bool> {
    let file = File::open(path).map_err(|e| ImageError::from_io("open WebP", e, path))?;
    let mut reader = BufReader::new(file);

    let mut header = [0u8; 12];
    reader
        .read_exact(&mut header)
        .map_err(|_| decode_failed(path, "truncated WebP header"))?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WEBP" {
        return Err(decode_failed(path, "invalid WebP RIFF header"));
    }

    let riff_size = u64::from(u32::from_le_bytes([header[4], header[5], header[6], header[7]]));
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
                let mut flags = [0u8; 1];
                reader
                    .read_exact(&mut flags)
                    .map_err(|_| decode_failed(path, "truncated WebP VP8X chunk"))?;
                return Ok(flags[0] & 0x02 != 0);
            }
            b"VP8 " | b"VP8L" => return Ok(false),
            _ => {}
        }

        pos = pos + 8 + size + (size & 1);
        reader
            .seek(SeekFrom::Start(pos))
            .map_err(|e| ImageError::from_io("seek WebP chunk", e, path))?;
    }

    Ok(false)
}
