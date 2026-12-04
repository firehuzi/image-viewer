import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import type {
  BrowseData,
  CommandError,
  InfoData,
  PreviewData,
  ThumbnailData,
} from "./types";

/** True when running inside the Tauri webview (commands are available). */
export function isTauri(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof (window as unknown as { __TAURI_INTERNALS__?: unknown })
      .__TAURI_INTERNALS__ !== "undefined"
  );
}

/** Normalize a thrown command rejection into a readable message. */
export function describeError(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object") {
    const candidate = error as Partial<CommandError>;
    if (candidate.code && candidate.message) {
      return `${candidate.code}: ${candidate.message}`;
    }
    if (candidate.message) return candidate.message;
  }
  return String(error);
}

function requireTauri(): void {
  if (!isTauri()) {
    throw new Error("Tauri 运行时不可用：请通过桌面应用运行");
  }
}

/** Browse one folder level: subdirectories plus the images directly inside. */
export async function browse(path: string): Promise<BrowseData> {
  requireTauri();
  return invoke<BrowseData>("browse", { path });
}

/** Authoritative metadata for one file (same core call as CLI `info`). */
export async function imageInfo(path: string): Promise<InfoData> {
  requireTauri();
  return invoke<InfoData>("image_info", { path });
}

/** Cached thumbnail rendered by the shared thumbnail-engine. */
export async function getThumbnail(
  path: string,
  size: number,
  format: "webp" | "jpg" | "png" = "webp"
): Promise<ThumbnailData> {
  requireTauri();
  return invoke<ThumbnailData>("thumbnail", { path, size, format });
}

/** Original image bytes as a read-only data URL (never modified). */
export async function getPreview(path: string): Promise<PreviewData> {
  requireTauri();
  return invoke<PreviewData>("preview", { path });
}

/** Delete cached thumbnails; returns how many files were removed. */
export async function clearCache(): Promise<number> {
  requireTauri();
  return invoke<number>("clear_cache");
}

/** Version string shared with `image-viewer --version` (workspace version). */
export async function appVersion(): Promise<string> {
  requireTauri();
  return invoke<string>("app_version");
}

/** Path handed over by `image-viewer open`; consumed once (null when none). */
export async function takePendingOpen(): Promise<string | null> {
  requireTauri();
  return invoke<string | null>("take_pending_open");
}

/** Native folder picker. Returns an absolute path, or null if cancelled. */
export async function pickDirectory(): Promise<string | null> {
  requireTauri();
  const selection = (await openDialog({
    directory: true,
    multiple: false,
    title: "选择图片文件夹",
  })) as string | string[] | null;
  if (typeof selection === "string") return selection;
  if (Array.isArray(selection) && selection.length > 0) return selection[0];
  return null;
}
