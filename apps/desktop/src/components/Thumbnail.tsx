import { useEffect, useState } from "react";
import type { ImageItem } from "../types";
import { basename } from "../lib/sortFilter";
import {
  loadThumbnail,
  peekThumbnail,
  thumbnailKey,
} from "../lib/thumbnailStore";

interface ThumbnailProps {
  item: ImageItem;
  /** Displayed cell size in CSS pixels. */
  size: number;
  selected: boolean;
  onClick: () => void;
  onDoubleClick: () => void;
}

/** One grid cell. Requests its thumbnail only when mounted (i.e. near the
 *  viewport), which is how virtualization keeps decoding bounded. */
export function Thumbnail({
  item,
  size,
  selected,
  onClick,
  onDoubleClick,
}: ThumbnailProps) {
  const dpr =
    typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1;
  const requestSize = Math.max(64, Math.min(1024, Math.round(size * dpr)));
  const key = thumbnailKey(item.path, requestSize, "webp");

  const [data, setData] = useState(peekThumbnail(key));
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let active = true;
    const cached = peekThumbnail(key);
    if (cached) {
      setData(cached);
      setFailed(false);
      return () => {
        active = false;
      };
    }

    setData(undefined);
    setFailed(false);
    loadThumbnail(item.path, requestSize, "webp")
      .then((result) => {
        if (active) setData(result);
      })
      .catch(() => {
        if (active) setFailed(true);
      });

    return () => {
      active = false;
    };
  }, [key, item.path, requestSize]);

  return (
    <button
      type="button"
      className={`thumb${selected ? " thumb--selected" : ""}`}
      onClick={onClick}
      onDoubleClick={onDoubleClick}
      title={`${basename(item.path)} — ${item.width}×${item.height}`}
    >
      <span className="thumb__frame">
        {data ? (
          <img src={data.dataUrl} alt="" draggable={false} />
        ) : failed ? (
          <span className="thumb__placeholder">无法解码</span>
        ) : (
          <span className="thumb__loading" aria-hidden="true" />
        )}
      </span>
      <span className="thumb__label">{basename(item.path)}</span>
    </button>
  );
}
