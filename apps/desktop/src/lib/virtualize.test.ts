import { describe, expect, it } from "vitest";
import {
  computeColumns,
  contentHeight,
  horizontalOffset,
  indexesForRows,
  rowCount,
  rowStride,
  visibleRowRange,
  type GridGeometry,
} from "./virtualize";

const geometry: GridGeometry = {
  cellSize: 180,
  labelHeight: 26,
  gap: 12,
  padding: 16,
};

describe("computeColumns", () => {
  it("fits as many cells as the inner width allows", () => {
    // inner = 1000 - 32 = 968; stride = 192; floor((968 + 12) / 192) = 5
    expect(computeColumns(1000, geometry)).toBe(5);
  });

  it("never returns fewer than one column", () => {
    expect(computeColumns(0, geometry)).toBe(1);
    expect(computeColumns(50, geometry)).toBe(1);
  });

  it("grows as the window widens", () => {
    expect(computeColumns(2000, geometry)).toBeGreaterThan(
      computeColumns(1000, geometry)
    );
  });
});

describe("horizontalOffset", () => {
  it("centres the column block in the leftover space", () => {
    // inner = 1000 - 32 = 968; content = 5*180 + 4*12 = 948; slack 20 -> 16 + 10
    expect(horizontalOffset(1000, geometry, 5)).toBe(26);
  });

  it("splits a larger slack evenly", () => {
    // inner = 500 - 32 = 468; content = 2*180 + 12 = 372; slack 96 -> 16 + 48
    expect(horizontalOffset(500, geometry, 2)).toBe(64);
  });

  it("falls back to the padding when the block overflows", () => {
    expect(horizontalOffset(50, geometry, 1)).toBe(16);
    expect(horizontalOffset(0, geometry, 1)).toBe(16);
  });
});

describe("rowCount / rowStride / contentHeight", () => {
  it("rounds partial rows up", () => {
    expect(rowCount(10, 3)).toBe(4);
    expect(rowCount(0, 3)).toBe(0);
  });

  it("computes the vertical stride", () => {
    expect(rowStride(geometry)).toBe(180 + 26 + 12);
  });

  it("computes total scroll height without a trailing gap", () => {
    // 2 * 218 + 32 - 12 = 456
    expect(contentHeight(2, geometry)).toBe(456);
  });

  it("still reserves the padding when empty", () => {
    expect(contentHeight(0, geometry)).toBe(32);
  });
});

describe("visibleRowRange", () => {
  it("renders from the top with overscan", () => {
    expect(visibleRowRange(0, 400, 100, 20, 2)).toEqual({ start: 0, end: 7 });
  });

  it("shifts with the scroll position", () => {
    expect(visibleRowRange(500, 400, 100, 20, 2)).toEqual({
      start: 3,
      end: 12,
    });
  });

  it("clamps the end to the row count", () => {
    expect(visibleRowRange(5000, 400, 100, 20, 2)).toEqual({
      start: 20,
      end: 20,
    });
  });
});

describe("indexesForRows", () => {
  it("maps rows to a sliced item range", () => {
    expect(indexesForRows({ start: 2, end: 4 }, 3, 10)).toEqual({
      startIndex: 6,
      endIndex: 10,
    });
  });

  it("clips to the item count", () => {
    expect(indexesForRows({ start: 0, end: 5 }, 3, 7)).toEqual({
      startIndex: 0,
      endIndex: 7,
    });
  });
});
