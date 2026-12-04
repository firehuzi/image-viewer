import { describe, expect, it } from "vitest";
import {
  clampScale,
  fitScale,
  MAX_SCALE,
  MIN_SCALE,
  steppedScale,
  zoomAtPoint,
} from "./zoom";

describe("clampScale", () => {
  it("clamps to the 10%–800% range", () => {
    expect(clampScale(0.01)).toBe(MIN_SCALE);
    expect(clampScale(100)).toBe(MAX_SCALE);
    expect(clampScale(2)).toBe(2);
  });

  it("falls back to 1 for non-finite input", () => {
    expect(clampScale(Number.NaN)).toBe(1);
  });
});

describe("fitScale", () => {
  it("fits a larger image inside the container", () => {
    expect(fitScale(800, 600, 1600, 1200)).toBe(0.5);
  });

  it("is limited by the tighter axis", () => {
    // width ratio 1, height ratio 0.5 -> 0.5
    expect(fitScale(800, 300, 800, 600)).toBe(0.5);
  });

  it("guards against zero dimensions", () => {
    expect(fitScale(0, 0, 100, 100)).toBe(1);
  });
});

describe("zoomAtPoint", () => {
  it("keeps the image point under the pointer fixed", () => {
    const previous = { scale: 1, tx: 0, ty: 0 };
    const pointer = { x: 100, y: 50 };
    const next = zoomAtPoint(previous, 2, pointer);

    // Local point before: (p - t) / s = (100, 50)
    const localBefore = {
      x: (pointer.x - previous.tx) / previous.scale,
      y: (pointer.y - previous.ty) / previous.scale,
    };
    // Local point after must match.
    const localAfter = {
      x: (pointer.x - next.tx) / next.scale,
      y: (pointer.y - next.ty) / next.scale,
    };

    expect(next.scale).toBe(2);
    expect(localAfter.x).toBeCloseTo(localBefore.x, 6);
    expect(localAfter.y).toBeCloseTo(localBefore.y, 6);
  });

  it("respects the clamp at the maximum", () => {
    const next = zoomAtPoint({ scale: 4, tx: 0, ty: 0 }, 100, { x: 0, y: 0 });
    expect(next.scale).toBe(MAX_SCALE);
  });
});

describe("steppedScale", () => {
  it("zooms in and out by one step", () => {
    expect(steppedScale(1, true)).toBeCloseTo(1.2, 6);
    expect(steppedScale(1, false)).toBeCloseTo(0.8333, 3);
  });

  it("cannot escape the clamp range", () => {
    expect(steppedScale(MAX_SCALE, true)).toBe(MAX_SCALE);
    expect(steppedScale(MIN_SCALE, false)).toBe(MIN_SCALE);
  });
});
