import type { DirEntry } from "../types";
import { basename } from "../lib/sortFilter";

interface FolderPanelProps {
  root: string | null;
  parent: string | null;
  directories: DirEntry[];
  onNavigate: (path: string) => void;
}

/** Left column: subfolders of the current directory, one level only. */
export function FolderPanel({
  root,
  parent,
  directories,
  onNavigate,
}: FolderPanelProps) {
  return (
    <aside className="folders" aria-label="子文件夹">
      <div className="folders__title">文件夹</div>
      {root ? (
        <>
          <button
            type="button"
            className="folders__up"
            disabled={!parent}
            onClick={() => parent && onNavigate(parent)}
            title={parent ?? "已在顶层"}
          >
            ↑ 上一级
          </button>
          <div className="folders__current" title={root}>
            {basename(root)}
          </div>
          <div className="folders__list">
            {directories.length === 0 ? (
              <div className="folders__empty">无子文件夹</div>
            ) : (
              directories.map((entry) => (
                <button
                  type="button"
                  key={entry.path}
                  className="folders__item"
                  onClick={() => onNavigate(entry.path)}
                  title={entry.path}
                >
                  <span className="folders__glyph" aria-hidden="true" />
                  {entry.name}
                </button>
              ))
            )}
          </div>
        </>
      ) : (
        <div className="folders__empty">尚未打开文件夹</div>
      )}
    </aside>
  );
}
