// Preview zoom model (SPEC §4.4): 10%–800%, anchored at the pointer. All pure
// functions so the arithmetic is unit-tested without a DOM.

export const MIN_SCALE = 0.1;
export const MAX_SCALE = 8;
export const ZOOM_STEP = 1.2;

export interface ViewTransform {
  scale: number;
  tx: number;
  ty: number;
}

export const IDENTITY: ViewTransform = { scale: 1, tx: 0, ty: 0 };

export function clampScale(scale: number): number {
  if (!Number.isFinite(scale)) return 1;
  return Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale));
}

/** Largest scale that fits the image inside the container. */
export function fitScale(
  containerWidth: number,
  containerHeight: number,
  imageWidth: number,
  imageHeight: number
): number {
  if (
    imageWidth <= 0 ||
    imageHeight <= 0 ||
    containerWidth <= 0 ||
    containerHeight <= 0
  ) {
    return 1;
  }
  return clampScale(
    Math.min(containerWidth / imageWidth, containerHeight / imageHeight)
  );
}

/**
 * Zoom toward (or away from) a pointer. `pointer` is measured from the
 * container centre; the image point under the pointer stays fixed.
 */
export function zoomAtPoint(
  previous: ViewTransform,
  nextScale: number,
  pointer: { x: number; y: number }
): ViewTransform {
  const scale = clampScale(nextScale);
  const ratio = scale / previous.scale;
  return {
    scale,
    tx: pointer.x - ratio * (pointer.x - previous.tx),
    ty: pointer.y - ratio * (pointer.y - previous.ty),
  };
}

/** Multiply the current scale by one zoom step in the given direction. */
export function steppedScale(scale: number, zoomIn: boolean): number {
  return clampScale(zoomIn ? scale * ZOOM_STEP : scale / ZOOM_STEP);
}

// --- View rotation (SPEC_V1.2 §2): 90° steps, display only ---

export type Rotation = 0 | 90 | 180 | 270;

/** Snap any angle to the nearest 90° step inside [0, 360). */
export function normalizeAngle(angle: number): Rotation {
  if (!Number.isFinite(angle)) return 0;
  const snapped = Math.round(angle / 90) * 90;
  return (((snapped % 360) + 360) % 360) as Rotation;
}

export function rotateBy(current: number, delta: number): Rotation {
  return normalizeAngle(current + delta);
}

/** Pixel size of the image as displayed after rotation (90°/270° swap axes). */
export function rotatedSize(
  width: number,
  height: number,
  angle: number
): { width: number; height: number } {
  const rotation = normalizeAngle(angle);
  return rotation === 90 || rotation === 270
    ? { width: height, height: width }
    : { width, height };
}

/** `fitScale` that accounts for the rotated bounding box. */
export function fitScaleForAngle(
  containerWidth: number,
  containerHeight: number,
  imageWidth: number,
  imageHeight: number,
  angle: number
): number {
  const size = rotatedSize(imageWidth, imageHeight, angle);
  return fitScale(containerWidth, containerHeight, size.width, size.height);
}

/** Rotation keeps the current zoom but recentres the image. */
export function centeredTransform(transform: ViewTransform): ViewTransform {
  return { ...transform, tx: 0, ty: 0 };
}

/** Title marker for a non-zero view rotation. */
export function rotationLabel(angle: number): string {
  const rotation = normalizeAngle(angle);
  if (rotation === 90) return "↻ 90°";
  if (rotation === 180) return "↻ 180°";
  if (rotation === 270) return "↺ 90°";
  return "";
}
