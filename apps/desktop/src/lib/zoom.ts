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
