import type { SortDirection, SortKey } from "../lib/sortFilter";

export type ThumbPreset = "small" | "medium" | "large";

interface ToolbarProps {
  hasFolder: boolean;
  sortKey: SortKey;
  sortDirection: SortDirection;
  thumbPreset: ThumbPreset;
  filtersOpen: boolean;
  infoOpen: boolean;
  matchCount: number;
  totalCount: number;
  version: string;
  onOpenFolder: () => void;
  onOpenClipboard: () => void;
  onRefresh: () => void;
  onSortKey: (key: SortKey) => void;
  onSortDirection: () => void;
  onPreset: (preset: ThumbPreset) => void;
  onToggleFilters: () => void;
  onToggleInfo: () => void;
  onClearCache: () => void;
}

const SORT_OPTIONS: { value: SortKey; label: string }[] = [
  { value: "name", label: "文件名" },
  { value: "mtime", label: "修改时间" },
  { value: "size", label: "文件大小" },
  { value: "width", label: "宽度" },
  { value: "height", label: "高度" },
];

const PRESETS: { value: ThumbPreset; label: string }[] = [
  { value: "small", label: "小" },
  { value: "medium", label: "中" },
  { value: "large", label: "大" },
];

export function Toolbar({
  hasFolder,
  sortKey,
  sortDirection,
  thumbPreset,
  filtersOpen,
  infoOpen,
  matchCount,
  totalCount,
  version,
  onOpenFolder,
  onOpenClipboard,
  onRefresh,
  onSortKey,
  onSortDirection,
  onPreset,
  onToggleFilters,
  onToggleInfo,
  onClearCache,
}: ToolbarProps) {
  return (
    <header className="toolbar">
      <div className="toolbar__group">
        <button type="button" className="btn btn--primary" onClick={onOpenFolder}>
          打开文件夹
        </button>
        <button
          type="button"
          className="btn"
          onClick={onOpenClipboard}
          title="从剪贴板打开图片（Ctrl+V）"
        >
          从剪贴板打开
        </button>
        <button
          type="button"
          className="btn"
          onClick={onRefresh}
          disabled={!hasFolder}
        >
          刷新
        </button>
      </div>

      <div className="toolbar__group">
        <label className="toolbar__label" htmlFor="sort-key">
          排序
        </label>
        <select
          id="sort-key"
          className="select"
          value={sortKey}
          onChange={(event) => onSortKey(event.target.value as SortKey)}
          disabled={!hasFolder}
        >
          {SORT_OPTIONS.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
        <button
          type="button"
          className="btn btn--icon"
          onClick={onSortDirection}
          disabled={!hasFolder}
          title={sortDirection === "asc" ? "升序（点击切换）" : "降序（点击切换）"}
          aria-label="切换排序方向"
        >
          {sortDirection === "asc" ? "↑" : "↓"}
        </button>
      </div>

      <div className="toolbar__group" role="group" aria-label="缩略图尺寸">
        <span className="toolbar__label">尺寸</span>
        {PRESETS.map((preset) => (
          <button
            type="button"
            key={preset.value}
            className={`btn btn--seg${
              thumbPreset === preset.value ? " btn--seg-active" : ""
            }`}
            onClick={() => onPreset(preset.value)}
          >
            {preset.label}
          </button>
        ))}
      </div>

      <div className="toolbar__group">
        <button
          type="button"
          className={`btn${filtersOpen ? " btn--active" : ""}`}
          onClick={onToggleFilters}
          disabled={!hasFolder}
        >
          筛选
        </button>
        <button
          type="button"
          className={`btn${infoOpen ? " btn--active" : ""}`}
          onClick={onToggleInfo}
          title="显示 / 隐藏信息面板（I）"
        >
          信息
        </button>
      </div>

      <div className="toolbar__spacer" />

      <div className="toolbar__count">
        {hasFolder ? `命中 ${matchCount} / 共 ${totalCount}` : ""}
      </div>

      <div className="toolbar__group">
        <button type="button" className="btn" onClick={onClearCache}>
          清理缓存
        </button>
        <span className="toolbar__version">v{version}</span>
      </div>
    </header>
  );
}
