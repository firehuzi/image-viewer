// Pure geometry for the virtualized thumbnail grid. Nothing here touches the
// DOM, so the arithmetic is unit-tested directly (SPEC §14.4).

export interface GridGeometry {
  /** Side length of the square thumbnail cell, in CSS pixels. */
  cellSize: number;
  /** Vertical space reserved for the filename label under each thumbnail. */
  labelHeight: number;
  /** Space between cells, both axes. */
  gap: number;
  /** Padding around the whole grid. */
  padding: number;
}

/** Height of one grid row, including its label area and the trailing gap. */
export function rowStride(geometry: GridGeometry): number {
  return geometry.cellSize + geometry.labelHeight + geometry.gap;
}

/** How many columns fit in the container width. Always at least 1. */
export function computeColumns(
  containerWidth: number,
  geometry: GridGeometry
): number {
  const inner = containerWidth - geometry.padding * 2;
  if (inner <= 0) return 1;
  const stride = geometry.cellSize + geometry.gap;
  const columns = Math.floor((inner + geometry.gap) / stride);
  return Math.max(1, columns);
}

export function rowCount(itemCount: number, columns: number): number {
  if (itemCount <= 0 || columns <= 0) return 0;
  return Math.ceil(itemCount / columns);
}

/**
 * Left inset of the first column. `computeColumns` floors, so the column
 * block almost never fills the container; without this the leftover gap sits
 * entirely on the right, which reads as a dead strip next to the info panel.
 * Centring splits it evenly. Falls back to the padding when there is no slack.
 */
export function horizontalOffset(
  containerWidth: number,
  geometry: GridGeometry,
  columns: number
): number {
  const inner = containerWidth - geometry.padding * 2;
  if (inner <= 0 || columns <= 0) return geometry.padding;
  const contentWidth =
    columns * geometry.cellSize + (columns - 1) * geometry.gap;
  const slack = inner - contentWidth;
  return geometry.padding + Math.max(0, slack / 2);
}

/** Full scrollable height of the grid content. */
export function contentHeight(
  rows: number,
  geometry: GridGeometry
): number {
  if (rows <= 0) return geometry.padding * 2;
  return geometry.padding * 2 + rows * rowStride(geometry) - geometry.gap;
}

export interface RowRange {
  /** First rendered row (inclusive). */
  start: number;
  /** Last rendered row (exclusive). */
  end: number;
}

/**
 * Which rows to actually render for the current scroll position, with an
 * `overscan` margin above and below the viewport.
 */
export function visibleRowRange(
  scrollTop: number,
  viewportHeight: number,
  stride: number,
  rows: number,
  overscan: number
): RowRange {
  if (rows <= 0 || stride <= 0) return { start: 0, end: 0 };
  const firstVisible = Math.floor(Math.max(0, scrollTop) / stride);
  const visibleCount = Math.ceil(Math.max(0, viewportHeight) / stride) + 1;
  const start = Math.min(rows, Math.max(0, firstVisible - overscan));
  const end = Math.min(rows, firstVisible + visibleCount + overscan);
  return { start, end };
}

export interface IndexRange {
  /** First rendered item index (inclusive). */
  startIndex: number;
  /** Last rendered item index (exclusive). */
  endIndex: number;
}

/** Map a row range to the slice of items it covers. */
export function indexesForRows(
  range: RowRange,
  columns: number,
  itemCount: number
): IndexRange {
  const startIndex = Math.min(itemCount, Math.max(0, range.start * columns));
  const endIndex = Math.min(itemCount, Math.max(0, range.end * columns));
  return { startIndex, endIndex };
}
