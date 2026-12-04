import type { InfoData } from "../types";
import { basename } from "./sortFilter";

// Field mapping for the information panel (SPEC §4.5). No EXIF: V1.0 never
// parses it, so nothing capture-related can leak here.

export interface InfoField {
  label: string;
  value: string;
}

const UNITS = ["B", "KB", "MB", "GB", "TB"];

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(value >= 10 ? 0 : 1)} ${UNITS[unit]}`;
}

export function formatDimensions(width: number, height: number): string {
  return `${width} × ${height}`;
}

export function infoFields(info: InfoData): InfoField[] {
  return [
    { label: "文件名", value: basename(info.path) },
    { label: "完整路径", value: info.path },
    { label: "格式", value: `${info.format.toUpperCase()} · ${info.mime}` },
    { label: "文件大小", value: formatBytes(info.sizeBytes) },
    { label: "尺寸", value: formatDimensions(info.width, info.height) },
    { label: "修改时间", value: info.mtime ?? "—" },
    { label: "动画", value: info.animated ? "是（仅显示首帧）" : "否" },
  ];
}
