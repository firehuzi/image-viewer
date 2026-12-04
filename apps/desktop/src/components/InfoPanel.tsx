import type { InfoData } from "../types";
import { infoFields } from "../lib/infoFields";

interface InfoPanelProps {
  info: InfoData | null;
  loading: boolean;
  error: string | null;
  onClose: () => void;
}

/** Right column: metadata for the selected image (no EXIF, per SPEC §4.5). */
export function InfoPanel({ info, loading, error, onClose }: InfoPanelProps) {
  return (
    <aside className="info" aria-label="图片信息">
      <div className="info__title">
        <span>图片信息</span>
        <button
          type="button"
          className="btn btn--icon"
          onClick={onClose}
          title="隐藏信息面板（I）"
          aria-label="隐藏信息面板"
        >
          ×
        </button>
      </div>

      <div className="info__body">
        {loading ? <div className="info__hint">读取中…</div> : null}
        {error ? <div className="info__error">{error}</div> : null}
        {!loading && !error && !info ? (
          <div className="info__hint">未选择图片</div>
        ) : null}
        {info ? (
          <dl className="info__fields">
            {infoFields(info).map((field) => (
              <div className="info__field" key={field.label}>
                <dt>{field.label}</dt>
                <dd title={field.value}>{field.value}</dd>
              </div>
            ))}
          </dl>
        ) : null}
      </div>
    </aside>
  );
}
