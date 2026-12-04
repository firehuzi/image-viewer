import type { FilterState } from "../lib/sortFilter";

interface FilterBarProps {
  filter: FilterState;
  matchCount: number;
  totalCount: number;
  onChange: (filter: FilterState) => void;
  onReset: () => void;
}

const FORMATS: { value: string; label: string }[] = [
  { value: "jpeg", label: "JPG" },
  { value: "png", label: "PNG" },
  { value: "webp", label: "WebP" },
  { value: "gif", label: "GIF" },
];

function toNumber(value: string): number | null {
  if (value.trim() === "") return null;
  const parsed = Number(value);
  return Number.isFinite(parsed) && parsed >= 0 ? parsed : null;
}

export function FilterBar({
  filter,
  matchCount,
  totalCount,
  onChange,
  onReset,
}: FilterBarProps) {
  const toggleFormat = (value: string) => {
    const next = filter.formats.includes(value)
      ? filter.formats.filter((format) => format !== value)
      : [...filter.formats, value];
    onChange({ ...filter, formats: next });
  };

  return (
    <div className="filters">
      <div className="filters__group">
        <span className="filters__label">格式</span>
        {FORMATS.map((format) => (
          <label key={format.value} className="filters__check">
            <input
              type="checkbox"
              checked={filter.formats.includes(format.value)}
              onChange={() => toggleFormat(format.value)}
            />
            {format.label}
          </label>
        ))}
      </div>

      <div className="filters__group">
        <label className="filters__field">
          最小宽度
          <input
            type="number"
            min={0}
            placeholder="px"
            value={filter.minWidth ?? ""}
            onChange={(event) =>
              onChange({ ...filter, minWidth: toNumber(event.target.value) })
            }
          />
        </label>
        <label className="filters__field">
          最小高度
          <input
            type="number"
            min={0}
            placeholder="px"
            value={filter.minHeight ?? ""}
            onChange={(event) =>
              onChange({ ...filter, minHeight: toNumber(event.target.value) })
            }
          />
        </label>
      </div>

      <div className="filters__group">
        <label className="filters__field">
          大小下限
          <input
            type="number"
            min={0}
            placeholder="KB"
            value={filter.minSize == null ? "" : filter.minSize / 1024}
            onChange={(event) => {
              const kb = toNumber(event.target.value);
              onChange({ ...filter, minSize: kb == null ? null : kb * 1024 });
            }}
          />
        </label>
        <label className="filters__field">
          大小上限
          <input
            type="number"
            min={0}
            placeholder="KB"
            value={filter.maxSize == null ? "" : filter.maxSize / 1024}
            onChange={(event) => {
              const kb = toNumber(event.target.value);
              onChange({ ...filter, maxSize: kb == null ? null : kb * 1024 });
            }}
          />
        </label>
      </div>

      <div className="filters__spacer" />
      <span className="filters__count">
        命中 {matchCount} / 共 {totalCount}
      </span>
      <button type="button" className="btn" onClick={onReset}>
        重置筛选
      </button>
    </div>
  );
}
