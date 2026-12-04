import { describe, expect, it } from "vitest";
import type { ImageItem } from "../types";
import {
  applyFilters,
  basename,
  dirname,
  EMPTY_FILTER,
  filterAndSort,
  sortImages,
} from "./sortFilter";

function image(partial: Partial<ImageItem> & { path: string }): ImageItem {
  return {
    path: partial.path,
    relativePath: partial.relativePath ?? partial.path,
    format: partial.format ?? "png",
    width: partial.width ?? 100,
    height: partial.height ?? 100,
    sizeBytes: partial.sizeBytes ?? 1000,
    mtime:
      partial.mtime === undefined
        ? "2026-01-01T00:00:00Z"
        : partial.mtime,
  };
}

const A = image({ path: "D:/p/b.png", format: "png", width: 800, height: 600, sizeBytes: 5000, mtime: "2026-01-02T00:00:00Z" });
const B = image({ path: "D:/p/a.jpg", format: "jpeg", width: 400, height: 300, sizeBytes: 1000, mtime: "2026-01-03T00:00:00Z" });
const C = image({ path: "D:/p/c.webp", format: "webp", width: 1920, height: 1080, sizeBytes: 9000, mtime: null });

describe("basename", () => {
  it("handles both slash styles", () => {
    expect(basename("D:/p/a.jpg")).toBe("a.jpg");
    expect(basename("D:\\p\\a.jpg")).toBe("a.jpg");
  });
});

describe("dirname", () => {
  it("returns the parent folder with forward slashes", () => {
    expect(dirname("D:/p/a.jpg")).toBe("D:/p");
    expect(dirname("D:\\p\\nested\\a.jpg")).toBe("D:/p/nested");
  });

  it("keeps a drive root intact", () => {
    expect(dirname("D:/a.jpg")).toBe("D:");
  });

  it("falls back to the current directory for bare names", () => {
    expect(dirname("a.jpg")).toBe(".");
  });
});

describe("applyFilters", () => {
  it("returns everything for an empty filter", () => {
    expect(applyFilters([A, B, C], EMPTY_FILTER)).toHaveLength(3);
  });

  it("filters by format", () => {
    expect(
      applyFilters([A, B, C], { ...EMPTY_FILTER, formats: ["jpeg", "webp"] })
    ).toEqual([B, C]);
  });

  it("filters by minimum width and height", () => {
    expect(
      applyFilters([A, B, C], { ...EMPTY_FILTER, minWidth: 800, minHeight: 600 })
    ).toEqual([A, C]);
  });

  it("filters by a size range", () => {
    expect(
      applyFilters([A, B, C], { ...EMPTY_FILTER, minSize: 2000, maxSize: 8000 })
    ).toEqual([A]);
  });
});

describe("sortImages", () => {
  it("sorts by name ascending and descending", () => {
    expect(sortImages([A, B, C], "name", "asc").map((i) => basename(i.path))).toEqual([
      "a.jpg",
      "b.png",
      "c.webp",
    ]);
    expect(sortImages([A, B, C], "name", "desc").map((i) => basename(i.path))).toEqual([
      "c.webp",
      "b.png",
      "a.jpg",
    ]);
  });

  it("sorts numerically by size and width", () => {
    expect(sortImages([A, B, C], "size", "asc").map((i) => i.sizeBytes)).toEqual([
      1000, 5000, 9000,
    ]);
    expect(sortImages([A, B, C], "width", "desc").map((i) => i.width)).toEqual([
      1920, 800, 400,
    ]);
  });

  it("treats a missing mtime as the earliest value", () => {
    expect(sortImages([A, B, C], "mtime", "asc").map((i) => i.path)).toEqual([
      C.path,
      A.path,
      B.path,
    ]);
  });

  it("does not mutate the input array", () => {
    const input = [C, A, B];
    sortImages(input, "name", "asc");
    expect(input).toEqual([C, A, B]);
  });
});

describe("filterAndSort", () => {
  it("filters then sorts", () => {
    const result = filterAndSort(
      [A, B, C],
      { ...EMPTY_FILTER, minWidth: 500 },
      "size",
      "desc"
    );
    expect(result.map((i) => i.path)).toEqual([C.path, A.path]);
  });
});
