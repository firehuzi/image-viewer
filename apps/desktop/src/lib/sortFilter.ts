import type { ImageItem } from "../types";

// Pure sorting/filtering used by the grid. Kept free of React and Tauri so it
// is directly unit-tested (SPEC §14.4).

export type SortKey = "name" | "mtime" | "size" | "width" | "height";
export type SortDirection = "asc" | "desc";

export interface FilterState {
  /** Allowed formats (lowercase names). Empty means "all formats". */
  formats: string[];
  minWidth: number | null;
  minHeight: number | null;
  minSize: number | null;
  maxSize: number | null;
}

/** A fresh empty filter. Use this when resetting state: handing React a new
 *  object every time removes any chance of a reference-equality bailout. */
export function emptyFilter(): FilterState {
  return {
    formats: [],
    minWidth: null,
    minHeight: null,
    minSize: null,
    maxSize: null,
  };
}

export const EMPTY_FILTER: FilterState = emptyFilter();

export function basename(path: string): string {
  const normalized = path.replace(/\\/g, "/");
  const index = normalized.lastIndexOf("/");
  return index >= 0 ? normalized.slice(index + 1) : normalized;
}

/** Parent directory with forward slashes; "." when the path has no separator.
 *  Used when `image-viewer open` hands over a file to show. */
export function dirname(path: string): string {
  const normalized = path.replace(/\\/g, "/");
  const index = normalized.lastIndexOf("/");
  if (index < 0) return ".";
  if (index === 0) return "/";
  return normalized.slice(0, index);
}

export function applyFilters(
  images: ImageItem[],
  filters: FilterState
): ImageItem[] {
  return images.filter((image) => {
    if (filters.formats.length > 0 && !filters.formats.includes(image.format)) {
      return false;
    }
    if (filters.minWidth != null && image.width < filters.minWidth) return false;
    if (filters.minHeight != null && image.height < filters.minHeight)
      return false;
    if (filters.minSize != null && image.sizeBytes < filters.minSize)
      return false;
    if (filters.maxSize != null && image.sizeBytes > filters.maxSize)
      return false;
    return true;
  });
}

function compare(a: ImageItem, b: ImageItem, key: SortKey): number {
  switch (key) {
    case "name": {
      return basename(a.path).localeCompare(basename(b.path), "zh-Hans-CN", {
        numeric: true,
        sensitivity: "base",
      });
    }
    case "mtime": {
      const left = a.mtime ?? "";
      const right = b.mtime ?? "";
      if (left === right) return 0;
      return left < right ? -1 : 1;
    }
    case "size":
      return a.sizeBytes - b.sizeBytes;
    case "width":
      return a.width - b.width;
    case "height":
      return a.height - b.height;
    default:
      return 0;
  }
}

export function sortImages(
  images: ImageItem[],
  key: SortKey,
  direction: SortDirection
): ImageItem[] {
  const sorted = images.slice();
  sorted.sort((left, right) => {
    const result = compare(left, right, key);
    return direction === "asc" ? result : -result;
  });
  return sorted;
}

export function filterAndSort(
  images: ImageItem[],
  filters: FilterState,
  key: SortKey,
  direction: SortDirection
): ImageItem[] {
  return sortImages(applyFilters(images, filters), key, direction);
}
