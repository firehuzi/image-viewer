import { describe, expect, it } from "vitest";
import {
  centeredTransform,
  clampScale,
  fitScale,
  fitScaleForAngle,
  MAX_SCALE,
  MIN_SCALE,
  normalizeAngle,
  rotateBy,
  rotatedSize,
  rotationLabel,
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

describe("normalizeAngle", () => {
  it("wraps negative and overflowing angles", () => {
    expect(normalizeAngle(-90)).toBe(270);
    expect(normalizeAngle(450)).toBe(90);
    expect(normalizeAngle(360)).toBe(0);
  });

  it("falls back to 0 for non-finite input", () => {
    expect(normalizeAngle(Number.NaN)).toBe(0);
  });
});

describe("rotateBy", () => {
  it("returns to 0 after four clockwise steps", () => {
    let angle = rotateBy(0, 90);
    angle = rotateBy(angle, 90);
    angle = rotateBy(angle, 90);
    angle = rotateBy(angle, 90);
    expect(angle).toBe(0);
  });

  it("wraps counter-clockwise from 0 to 270", () => {
    expect(rotateBy(0, -90)).toBe(270);
  });
});

describe("rotatedSize", () => {
  it("swaps the axes at 90° and 270°", () => {
    expect(rotatedSize(1200, 800, 90)).toEqual({ width: 800, height: 1200 });
    expect(rotatedSize(1200, 800, 270)).toEqual({ width: 800, height: 1200 });
  });

  it("keeps the axes at 0° and 180°", () => {
    expect(rotatedSize(1200, 800, 0)).toEqual({ width: 1200, height: 800 });
    expect(rotatedSize(1200, 800, 180)).toEqual({ width: 1200, height: 800 });
  });
});

describe("fitScaleForAngle", () => {
  it("fits the rotated bounding box, not the original one", () => {
    // 600×800 rotated 90° becomes 800×600; the 300px height is the tighter axis.
    expect(fitScaleForAngle(800, 300, 600, 800, 90)).toBe(0.5);
    expect(fitScale(800, 300, 600, 800)).toBeCloseTo(0.375, 6);
  });

  it("matches fitScale when the rotation keeps the axes", () => {
    expect(fitScaleForAngle(800, 600, 1600, 1200, 180)).toBe(0.5);
  });
});

describe("centeredTransform", () => {
  it("keeps scale and resets pan offsets", () => {
    expect(centeredTransform({ scale: 1.5, tx: 120, ty: -80 })).toEqual({
      scale: 1.5,
      tx: 0,
      ty: 0,
    });
  });
});

describe("rotationLabel", () => {
  it("marks non-zero rotations and stays empty at 0°", () => {
    expect(rotationLabel(0)).toBe("");
    expect(rotationLabel(90)).toBe("↻ 90°");
    expect(rotationLabel(180)).toBe("↻ 180°");
    expect(rotationLabel(270)).toBe("↺ 90°");
  });
});
