import { describe, expect, it } from "vitest";
import type { InfoData } from "../types";
import { formatBytes, formatDimensions, infoFields } from "./infoFields";

describe("formatBytes", () => {
  it("keeps small sizes in bytes", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1023)).toBe("1023 B");
  });

  it("switches to KB and MB", () => {
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(10 * 1024)).toBe("10 KB");
    expect(formatBytes(1024 * 1024)).toBe("1.0 MB");
  });

  it("is defensive about bad input", () => {
    expect(formatBytes(-1)).toBe("—");
    expect(formatBytes(Number.NaN)).toBe("—");
  });
});

describe("formatDimensions", () => {
  it("joins width and height", () => {
    expect(formatDimensions(1920, 1080)).toBe("1920 × 1080");
  });
});

describe("infoFields", () => {
  const info: InfoData = {
    path: "D:/photos/桥.jpg",
    format: "jpeg",
    mime: "image/jpeg",
    width: 1920,
    height: 1080,
    sizeBytes: 2048,
    mtime: "2026-12-02T10:00:00Z",
    animated: false,
  };

  it("maps every required field in order", () => {
    const labels = infoFields(info).map((field) => field.label);
    expect(labels).toEqual([
      "文件名",
      "完整路径",
      "格式",
      "文件大小",
      "尺寸",
      "修改时间",
      "动画",
    ]);
  });

  it("derives the filename from the path", () => {
    const byLabel = Object.fromEntries(
      infoFields(info).map((field) => [field.label, field.value])
    );
    expect(byLabel["文件名"]).toBe("桥.jpg");
    expect(byLabel["格式"]).toBe("JPEG · image/jpeg");
    expect(byLabel["文件大小"]).toBe("2.0 KB");
    expect(byLabel["尺寸"]).toBe("1920 × 1080");
    expect(byLabel["修改时间"]).toBe("2026-12-02T10:00:00Z");
    expect(byLabel["动画"]).toBe("否");
  });

  it("reports missing mtime and animated state", () => {
    const fields = infoFields({ ...info, mtime: null, animated: true });
    const byLabel = Object.fromEntries(
      fields.map((field) => [field.label, field.value])
    );
    expect(byLabel["修改时间"]).toBe("—");
    expect(byLabel["动画"]).toBe("是（仅显示首帧）");
  });
});
