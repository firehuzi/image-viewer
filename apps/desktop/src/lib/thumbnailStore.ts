import { getThumbnail } from "../api";
import type { ThumbnailData } from "../types";

// In-memory store for decoded thumbnail data URLs. The Rust side already owns
// the on-disk cache; this just avoids re-requesting the same data URL while the
// user scrolls back and forth. Bounded so a huge folder cannot grow it without
// limit.

const MAX_ENTRIES = 400;
const cache = new Map<string, ThumbnailData>();
const inflight = new Map<string, Promise<ThumbnailData>>();

export type ThumbFormat = "webp" | "jpg" | "png";

export function thumbnailKey(
  path: string,
  size: number,
  format: ThumbFormat
): string {
  return `${format}@${size}:${path}`;
}

function remember(key: string, value: ThumbnailData): void {
  cache.set(key, value);
  if (cache.size > MAX_ENTRIES) {
    const oldest = cache.keys().next();
    if (!oldest.done) cache.delete(oldest.value);
  }
}

export function peekThumbnail(key: string): ThumbnailData | undefined {
  return cache.get(key);
}

export async function loadThumbnail(
  path: string,
  size: number,
  format: ThumbFormat = "webp"
): Promise<ThumbnailData> {
  const key = thumbnailKey(path, size, format);
  const cached = cache.get(key);
  if (cached) return cached;

  const pending = inflight.get(key);
  if (pending) return pending;

  const request = getThumbnail(path, size, format)
    .then((data) => {
      remember(key, data);
      inflight.delete(key);
      return data;
    })
    .catch((error) => {
      inflight.delete(key);
      throw error;
    });

  inflight.set(key, request);
  return request;
}

export function clearThumbnailMemory(): void {
  cache.clear();
  inflight.clear();
}
