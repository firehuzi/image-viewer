// Types mirror the camelCase JSON the Tauri commands emit. Every Rust payload
// struct is annotated `#[serde(rename_all = "camelCase")]`, so field names here
// match exactly. Keep this file in sync with src-tauri/src/lib.rs.

export type ImageFormatName = "jpeg" | "png" | "webp" | "gif";

/** A stable error/warning entry, matching the CLI envelope element shape. */
export interface Problem {
  code: string;
  message: string;
  path?: string | null;
}

/** One scanned image, matching image-scanner's ScannedImage. */
export interface ImageItem {
  path: string;
  relativePath: string;
  format: ImageFormatName;
  width: number;
  height: number;
  sizeBytes: number;
  mtime: string | null;
}

/** A single subdirectory of the current folder (one level only). */
export interface DirEntry {
  name: string;
  path: string;
}

/** Result of `browse`, the desktop equivalent of a non-recursive `scan`. */
export interface BrowseData {
  root: string;
  parent: string | null;
  directories: DirEntry[];
  images: ImageItem[];
  errors: Problem[];
  warnings: Problem[];
  skippedLinks: number;
  truncated: boolean;
}

/** Result of `image_info`, matching image-core's ImageInfo. */
export interface InfoData {
  path: string;
  format: ImageFormatName;
  mime: string;
  width: number;
  height: number;
  sizeBytes: number;
  mtime: string | null;
  animated: boolean;
}

/** Result of `thumbnail`: a browser-loadable data URL plus its true size. */
export interface ThumbnailData {
  dataUrl: string;
  width: number;
  height: number;
  fromCache: boolean;
}

/** Result of `preview`: the original file served read-only as a data URL. */
export interface PreviewData {
  dataUrl: string;
  mime: string;
  width: number;
  height: number;
}

/** Result of `open_clipboard_image`: the cached PNG and its pixel size. */
export interface ClipboardImageData {
  path: string;
  width: number;
  height: number;
  sizeBytes: number;
}

/** Error shape raised by a failed Tauri command. */
export interface CommandError {
  code: string;
  message: string;
  path?: string | null;
}
