interface StatusBarProps {
  root: string | null;
  matched: number;
  total: number;
  selectedName: string | null;
  skippedLinks: number;
  errorCount: number;
  message: string | null;
}

/** Bottom bar: current directory, counts, selection and any scan notices. */
export function StatusBar({
  root,
  matched,
  total,
  selectedName,
  skippedLinks,
  errorCount,
  message,
}: StatusBarProps) {
  return (
    <footer className="statusbar">
      <span className="statusbar__path" title={root ?? ""}>
        {root ?? "未打开文件夹"}
      </span>
      <span className="statusbar__sep" />
      <span>
        {total === 0 ? "0 张" : `显示 ${matched} / ${total} 张`}
      </span>
      {selectedName ? (
        <>
          <span className="statusbar__sep" />
          <span className="statusbar__selected" title={selectedName}>
            选中：{selectedName}
          </span>
        </>
      ) : null}
      {skippedLinks > 0 ? (
        <>
          <span className="statusbar__sep" />
          <span className="statusbar__warn">已跳过 {skippedLinks} 个链接</span>
        </>
      ) : null}
      {errorCount > 0 ? (
        <>
          <span className="statusbar__sep" />
          <span className="statusbar__warn">{errorCount} 个文件无法读取</span>
        </>
      ) : null}
      <span className="statusbar__spacer" />
      {message ? <span className="statusbar__message">{message}</span> : null}
      <span className="statusbar__hint">← → 选择 · 双击预览 · I 信息</span>
    </footer>
  );
}
