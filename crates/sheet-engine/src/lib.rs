//! Contact sheet composition for Image Viewer.
//!
//! One white canvas, equal-width grid, thumbnails scaled to fit, optional
//! filename labels rendered with a system font. Labels never introduce a hard
//! dependency on a specific font: if no usable font is found, labels are
//! skipped and the caller is told via `labels_rendered = false`.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::{DynamicImage, Rgb, RgbImage};
use image_core::error::ImageError;
use image_core::{DecodeLimits, ErrorCode, ImageResult};
use thumbnail_engine::render;

pub const MIN_COLUMNS: u32 = 2;
pub const MAX_COLUMNS: u32 = 8;
pub const MIN_THUMB_SIZE: u32 = 64;
pub const MAX_THUMB_SIZE: u32 = 1024;
pub const MAX_IMAGES_HARD: usize = 400;

const PADDING: u32 = 16;
const GAP: u32 = 16;
const LABEL_HEIGHT: u32 = 22;
const LABEL_FONT_PX: f32 = 14.0;
const LABEL_MAX_CHARS: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetFormat {
    Jpeg,
    Png,
    WebP,
}

impl SheetFormat {
    pub fn from_path(path: &Path) -> Option<Self> {
        match path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| extension.to_ascii_lowercase())
            .as_deref()
        {
            Some("jpg") | Some("jpeg") => Some(SheetFormat::Jpeg),
            Some("png") => Some(SheetFormat::Png),
            Some("webp") => Some(SheetFormat::WebP),
            _ => None,
        }
    }

    fn image_format(self) -> image::ImageFormat {
        match self {
            SheetFormat::Jpeg => image::ImageFormat::Jpeg,
            SheetFormat::Png => image::ImageFormat::Png,
            SheetFormat::WebP => image::ImageFormat::WebP,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SheetOptions {
    /// `None` selects an automatic column count between 2 and 8.
    pub columns: Option<u32>,
    pub thumb_size: u32,
    pub label: bool,
    pub max_images: usize,
}

impl Default for SheetOptions {
    fn default() -> Self {
        Self {
            columns: None,
            thumb_size: 256,
            label: false,
            max_images: 100,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SheetResult {
    pub images_included: usize,
    pub failed: Vec<ImageError>,
    pub labels_rendered: bool,
}

/// Render a contact sheet and write it to `output`. Inputs that fail to
/// decode are reported in `SheetResult::failed` and skipped; the sheet is
/// still produced as long as at least one image succeeds.
pub fn generate(
    inputs: &[PathBuf],
    output: &Path,
    format: SheetFormat,
    options: &SheetOptions,
    limits: &DecodeLimits,
) -> ImageResult<SheetResult> {
    validate_options(options)?;
    if inputs.is_empty() {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            "contact sheet requires at least one image",
        ));
    }
    if inputs.len() > options.max_images {
        return Err(ImageError::new(
            ErrorCode::ContactSheetTooLarge,
            format!(
                "{} images exceed --max-images {}; filter first or raise the limit (max {MAX_IMAGES_HARD})",
                inputs.len(),
                options.max_images
            ),
        ));
    }

    let font = if options.label { load_font() } else { None };
    let labels_rendered = options.label && font.is_some();
    let label_height = if labels_rendered { LABEL_HEIGHT } else { 0 };

    let columns = options
        .columns
        .unwrap_or_else(|| auto_columns(inputs.len()));
    let rows = inputs.len().div_ceil(columns as usize) as u32;
    let cell_width = options.thumb_size;
    let cell_height = options.thumb_size + label_height;
    let width = PADDING * 2 + columns * cell_width + (columns - 1) * GAP;
    let height = PADDING * 2 + rows * cell_height + (rows - 1) * GAP;

    let mut canvas = RgbImage::from_pixel(width, height, Rgb([255, 255, 255]));
    let mut included = 0usize;
    let mut failed: Vec<ImageError> = Vec::new();

    for input in inputs {
        match render(input, options.thumb_size, limits) {
            Ok(decoded) => {
                let thumbnail = decoded.to_rgb8();
                let slot = included as u32;
                let column = slot % columns;
                let row = slot / columns;
                let cell_x = PADDING + column * (cell_width + GAP);
                let cell_y = PADDING + row * (cell_height + GAP);

                let x = cell_x + cell_width.saturating_sub(thumbnail.width()) / 2;
                let y = cell_y + options.thumb_size.saturating_sub(thumbnail.height()) / 2;
                image::imageops::overlay(
                    &mut canvas,
                    &thumbnail,
                    i64::from(x),
                    i64::from(y),
                );

                if let Some(font) = &font {
                    let label = label_text(input);
                    draw_centered_label(
                        &mut canvas,
                        font,
                        &label,
                        cell_x,
                        cell_y + options.thumb_size + 3,
                        cell_width,
                    );
                }

                included += 1;
            }
            Err(err) => failed.push(err),
        }
    }

    if included == 0 {
        return Err(ImageError::new(
            ErrorCode::DecodeFailed,
            "no image could be decoded for the contact sheet",
        ));
    }

    let bytes = encode_canvas(canvas, format)?;
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| ImageError::from_io("create output directory", e, parent))?;
        }
    }
    std::fs::write(output, bytes)
        .map_err(|e| ImageError::from_io("write contact sheet", e, output))?;

    Ok(SheetResult {
        images_included: included,
        failed,
        labels_rendered,
    })
}

/// Whether a system font can be loaded for labels on this machine.
pub fn label_font_available() -> bool {
    load_font().is_some()
}

fn validate_options(options: &SheetOptions) -> ImageResult<()> {
    if let Some(columns) = options.columns {
        if !(MIN_COLUMNS..=MAX_COLUMNS).contains(&columns) {
            return Err(ImageError::new(
                ErrorCode::InvalidArgument,
                format!("--columns must be between {MIN_COLUMNS} and {MAX_COLUMNS}"),
            ));
        }
    }
    if !(MIN_THUMB_SIZE..=MAX_THUMB_SIZE).contains(&options.thumb_size) {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            format!("--thumb-size must be between {MIN_THUMB_SIZE} and {MAX_THUMB_SIZE}"),
        ));
    }
    if options.max_images == 0 || options.max_images > MAX_IMAGES_HARD {
        return Err(ImageError::new(
            ErrorCode::InvalidArgument,
            format!("--max-images must be between 1 and {MAX_IMAGES_HARD}"),
        ));
    }
    Ok(())
}

fn auto_columns(count: usize) -> u32 {
    let columns = (count as f64).sqrt().ceil() as u32;
    columns.clamp(MIN_COLUMNS, MAX_COLUMNS)
}

fn label_text(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .chars()
        .take(LABEL_MAX_CHARS)
        .collect()
}

fn encode_canvas(canvas: RgbImage, format: SheetFormat) -> ImageResult<Vec<u8>> {
    let image = DynamicImage::ImageRgb8(canvas);
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), format.image_format())
        .map_err(|err| {
            ImageError::new(
                ErrorCode::InternalError,
                format!("encode contact sheet: {err}"),
            )
        })?;
    Ok(bytes)
}

fn load_font() -> Option<FontVec> {
    // Windows-first for V1.0. If none of these exist, labels are skipped
    // rather than failing the whole sheet.
    let candidates: [(&str, Option<u32>); 4] = [
        (r"C:\Windows\Fonts\msyh.ttc", Some(0)),
        (r"C:\Windows\Fonts\msyhbd.ttc", Some(0)),
        (r"C:\Windows\Fonts\segoeui.ttf", None),
        (r"C:\Windows\Fonts\arial.ttf", None),
    ];

    for (path, index) in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let font = match index {
            Some(index) => FontVec::try_from_vec_and_index(bytes, index).ok(),
            None => FontVec::try_from_vec(bytes).ok(),
        };
        if font.is_some() {
            return font;
        }
    }
    None
}

fn draw_centered_label(
    canvas: &mut RgbImage,
    font: &FontVec,
    text: &str,
    cell_x: u32,
    label_top: u32,
    cell_width: u32,
) {
    let scale = PxScale::from(LABEL_FONT_PX);
    let text_width = measure_text(font, text, scale);
    let x = f64::from(cell_x) + (f64::from(cell_width) - f64::from(text_width)) / 2.0;
    let baseline = f64::from(label_top) + f64::from(font.as_scaled(scale).ascent());
    draw_text(canvas, font, text, x as f32, baseline as f32, scale);
}

fn measure_text(font: &FontVec, text: &str, scale: PxScale) -> f32 {
    let scaled = font.as_scaled(scale);
    text.chars()
        .map(|character| scaled.h_advance(scaled.glyph_id(character)))
        .sum()
}

fn draw_text(canvas: &mut RgbImage, font: &FontVec, text: &str, mut x: f32, baseline: f32, scale: PxScale) {
    let scaled = font.as_scaled(scale);
    for character in text.chars() {
        let glyph_id = scaled.glyph_id(character);
        if glyph_id.0 != 0 {
            let glyph = glyph_id.with_scale_and_position(scale, ab_glyph::point(x, baseline));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                let offset_x = bounds.min.x;
                let offset_y = bounds.min.y;
                outlined.draw(|glyph_x, glyph_y, coverage| {
                    blend_black(
                        canvas,
                        offset_x + glyph_x as f32,
                        offset_y + glyph_y as f32,
                        coverage,
                    );
                });
            }
        }
        x += scaled.h_advance(glyph_id);
    }
}

fn blend_black(canvas: &mut RgbImage, x: f32, y: f32, coverage: f32) {
    if coverage <= 0.0 {
        return;
    }
    let x = x.floor() as i64;
    let y = y.floor() as i64;
    if x < 0 || y < 0 {
        return;
    }
    let (width, height) = canvas.dimensions();
    if x as u32 >= width || y as u32 >= height {
        return;
    }
    let pixel = canvas.get_pixel_mut(x as u32, y as u32);
    let alpha = coverage.clamp(0.0, 1.0);
    for channel in 0..3 {
        pixel[channel] = (f32::from(pixel[channel]) * (1.0 - alpha)) as u8;
    }
}
