import { useMemo, useState, type KeyboardEvent } from "react";
import type { ImageItem } from "../types";
import { Thumbnail } from "./Thumbnail";
import { useElementSize } from "../hooks/useElementSize";
import {
  computeColumns,
  contentHeight,
  horizontalOffset,
  indexesForRows,
  rowCount,
  rowStride,
  visibleRowRange,
} from "../lib/virtualize";

const GAP = 12;
const PADDING = 16;
const LABEL_HEIGHT = 26;
const OVERSCAN_ROWS = 2;

interface ThumbnailGridProps {
  images: ImageItem[];
  selectedPath: string | null;
  cellSize: number;
  onSelect: (path: string) => void;
  /** Open the preview for the given index in `images`. */
  onOpen: (index: number) => void;
}

/** Virtualized square grid. Only cells intersecting the viewport (plus a small
 *  overscan) are mounted, so decoding stays bounded regardless of folder size. */
export function ThumbnailGrid({
  images,
  selectedPath,
  cellSize,
  onSelect,
  onOpen,
}: ThumbnailGridProps) {
  const { ref, size } = useElementSize<HTMLDivElement>();
  const [scrollTop, setScrollTop] = useState(0);

  const geometry = useMemo(
    () => ({ cellSize, labelHeight: LABEL_HEIGHT, gap: GAP, padding: PADDING }),
    [cellSize]
  );

  const columns = computeColumns(size.width, geometry);
  const offsetX = horizontalOffset(size.width, geometry, columns);
  const rows = rowCount(images.length, columns);
  const stride = rowStride(geometry);
  const total = contentHeight(rows, geometry);

  const range = visibleRowRange(
    scrollTop,
    size.height,
    stride,
    rows,
    OVERSCAN_ROWS
  );
  const { startIndex, endIndex } = indexesForRows(
    range,
    columns,
    images.length
  );
  const visible = images.slice(startIndex, endIndex);

  function ensureVisible(index: number) {
    const element = ref.current;
    if (!element) return;
    const row = Math.floor(index / columns);
    const top = PADDING + row * stride;
    const bottom = top + cellSize + LABEL_HEIGHT;
    if (top < element.scrollTop) {
      element.scrollTop = Math.max(0, top - PADDING);
    } else if (bottom > element.scrollTop + element.clientHeight) {
      element.scrollTop = bottom - element.clientHeight + PADDING;
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (images.length === 0) return;
    const current = selectedPath
      ? images.findIndex((image) => image.path === selectedPath)
      : -1;

    let next = current;
    switch (event.key) {
      case "ArrowRight":
        next = current < 0 ? 0 : Math.min(images.length - 1, current + 1);
        break;
      case "ArrowLeft":
        next = current < 0 ? 0 : Math.max(0, current - 1);
        break;
      case "ArrowDown":
        next = current < 0 ? 0 : Math.min(images.length - 1, current + columns);
        break;
      case "ArrowUp":
        next = current < 0 ? 0 : Math.max(0, current - columns);
        break;
      case "Enter":
        if (current >= 0) {
          event.preventDefault();
          onOpen(current);
        }
        return;
      default:
        return;
    }

    event.preventDefault();
    if (next >= 0) {
      onSelect(images[next].path);
      ensureVisible(next);
    }
  }

  return (
    <div
      ref={ref}
      className="grid"
      tabIndex={0}
      onKeyDown={handleKeyDown}
      onScroll={(event) => setScrollTop(event.currentTarget.scrollTop)}
      aria-label="缩略图网格"
    >
      {images.length === 0 ? (
        <div className="grid__empty">此文件夹没有可显示的图片</div>
      ) : (
        <div className="grid__spacer" style={{ height: total }}>
          {visible.map((item, offset) => {
            const index = startIndex + offset;
            const row = Math.floor(index / columns);
            const column = index % columns;
            return (
              <div
                key={item.path}
                className="grid__cell"
                style={{
                  left: offsetX + column * (cellSize + GAP),
                  top: PADDING + row * stride,
                  width: cellSize,
                  height: cellSize + LABEL_HEIGHT,
                }}
              >
                <Thumbnail
                  item={item}
                  size={cellSize}
                  selected={item.path === selectedPath}
                  onClick={() => onSelect(item.path)}
                  onDoubleClick={() => onOpen(index)}
                />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
