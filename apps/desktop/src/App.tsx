import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  appVersion,
  browse,
  clearCache,
  describeClipboardError,
  describeError,
  imageInfo,
  isTauri,
  openClipboardImage,
  pickDirectory,
  takePendingOpen,
} from "./api";
import {
  basename,
  dirname,
  emptyFilter,
  filterAndSort,
  type FilterState,
  type SortDirection,
  type SortKey,
} from "./lib/sortFilter";
import { clearThumbnailMemory } from "./lib/thumbnailStore";
import { formatBytes } from "./lib/infoFields";
import type { BrowseData, ImageItem, InfoData } from "./types";
import { Toolbar, type ThumbPreset } from "./components/Toolbar";
import { FilterBar } from "./components/FilterBar";
import { FolderPanel } from "./components/FolderPanel";
import { ThumbnailGrid } from "./components/ThumbnailGrid";
import { InfoPanel } from "./components/InfoPanel";
import { StatusBar } from "./components/StatusBar";
import { Preview } from "./components/Preview";

const PRESET_SIZES: Record<ThumbPreset, number> = {
  small: 120,
  medium: 180,
  large: 260,
};

export default function App() {
  const [root, setRoot] = useState<string | null>(null);
  const [data, setData] = useState<BrowseData | null>(null);
  const [loading, setLoading] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [fatalError, setFatalError] = useState<string | null>(null);

  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [info, setInfo] = useState<InfoData | null>(null);
  const [infoLoading, setInfoLoading] = useState(false);
  const [infoError, setInfoError] = useState<string | null>(null);
  const [infoOpen, setInfoOpen] = useState(true);

  const [sortKey, setSortKey] = useState<SortKey>("name");
  const [sortDirection, setSortDirection] = useState<SortDirection>("asc");
  const [filter, setFilter] = useState<FilterState>(emptyFilter);
  const [filtersOpen, setFiltersOpen] = useState(false);
  const [thumbPreset, setThumbPreset] = useState<ThumbPreset>("medium");

  const [previewIndex, setPreviewIndex] = useState<number | null>(null);
  // Clipboard import is a single-item album that overlays whatever view was
  // open; closing it restores the folder, filters and selection untouched.
  const [clipboardItem, setClipboardItem] = useState<ImageItem | null>(null);
  const [clipboardBusy, setClipboardBusy] = useState(false);
  const [clipboardError, setClipboardError] = useState<string | null>(null);
  const [version, setVersion] = useState("1.0.1");

  const filtered = useMemo(() => {
    if (!data) return [];
    return filterAndSort(data.images, filter, sortKey, sortDirection);
  }, [data, filter, sortKey, sortDirection]);

  const navigate = useCallback(async (path: string) => {
    setLoading(true);
    setFatalError(null);
    setNotice(null);
    try {
      const result = await browse(path);
      setData(result);
      setRoot(result.root);
      setSelectedPath(null);
      setPreviewIndex(null);
    } catch (error) {
      setFatalError(describeError(error));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    appVersion()
      .then((value) => {
        if (active) setVersion(value);
      })
      .catch(() => {
        /* version display is best-effort */
      });
    return () => {
      active = false;
    };
  }, []);

  // Show a file requested through `image-viewer open`: switch to its folder,
  // clear filters so it is actually visible, then open it in the preview.
  const openExternal = useCallback(
    async (path: string) => {
      const nextFilter = emptyFilter();
      setFilter(nextFilter);
      setFatalError(null);
      try {
        const result = await browse(dirname(path));
        setData(result);
        setRoot(result.root);
        setSelectedPath(path);
        const visible = filterAndSort(
          result.images,
          nextFilter,
          sortKey,
          sortDirection
        );
        // Windows paths are case-insensitive; compare folded so a differently
        // cased CLI argument still selects the file.
        const lowered = path.toLowerCase();
        const index = visible.findIndex(
          (item) => item.path === path || item.path.toLowerCase() === lowered
        );
        setPreviewIndex(index >= 0 ? index : null);
      } catch (error) {
        setFatalError(describeError(error));
      }
    },
    [sortDirection, sortKey]
  );

  // Initial hand-off plus second-instance events from the single-instance plugin.
  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    takePendingOpen()
      .then((path) => {
        if (active && path) void openExternal(path);
      })
      .catch(() => {
        /* no pending open */
      });
    const unsubscribe = listen<string>("open-path", (event) => {
      if (event.payload) void openExternal(event.payload);
    });
    return () => {
      active = false;
      void unsubscribe.then((stop) => stop());
    };
  }, [openExternal]);

  // Load authoritative metadata for the selected image.
  useEffect(() => {
    if (!selectedPath) {
      setInfo(null);
      setInfoError(null);
      return;
    }
    let active = true;
    setInfoLoading(true);
    setInfoError(null);
    imageInfo(selectedPath)
      .then((result) => {
        if (active) setInfo(result);
      })
      .catch((error) => {
        if (active) {
          setInfo(null);
          setInfoError(describeError(error));
        }
      })
      .finally(() => {
        if (active) setInfoLoading(false);
      });
    return () => {
      active = false;
    };
  }, [selectedPath]);

  // Global "I" toggles the info panel (SPEC §4.4).
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (event.key !== "i" && event.key !== "I") return;
      const target = event.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
      setInfoOpen((value) => !value);
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  const openFolder = useCallback(async () => {
    try {
      const directory = await pickDirectory();
      if (directory) await navigate(directory);
    } catch (error) {
      setFatalError(describeError(error));
    }
  }, [navigate]);

  const openFromClipboard = useCallback(async () => {
    if (clipboardBusy) return;
    setClipboardBusy(true);
    try {
      const result = await openClipboardImage();
      setClipboardItem({
        path: result.path,
        relativePath: basename(result.path),
        format: "png",
        width: result.width,
        height: result.height,
        sizeBytes: result.sizeBytes,
        mtime: null,
      });
      setClipboardError(null);
    } catch (error) {
      setClipboardError(describeClipboardError(error));
    } finally {
      setClipboardBusy(false);
    }
  }, [clipboardBusy]);

  // Ctrl+V opens the clipboard image in both grid and preview, but never
  // steals a paste from an editable control (SPEC_V1.2 §3.1).
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (
        !(event.ctrlKey || event.metaKey) ||
        event.altKey ||
        event.key.toLowerCase() !== "v"
      ) {
        return;
      }
      const target = event.target as HTMLElement | null;
      const tag = target?.tagName;
      if (
        tag === "INPUT" ||
        tag === "TEXTAREA" ||
        tag === "SELECT" ||
        target?.isContentEditable
      ) {
        return;
      }
      event.preventDefault();
      void openFromClipboard();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [openFromClipboard]);

  useEffect(() => {
    if (!clipboardError) return;
    const timer = setTimeout(() => setClipboardError(null), 5000);
    return () => clearTimeout(timer);
  }, [clipboardError]);

  const refresh = useCallback(() => {
    if (data) void navigate(data.root);
  }, [data, navigate]);

  const openAt = useCallback(
    (index: number) => {
      const item = filtered[index];
      if (!item) return;
      setSelectedPath(item.path);
      setPreviewIndex(index);
    },
    [filtered]
  );

  const handleClearCache = useCallback(async () => {
    try {
      const removed = await clearCache();
      clearThumbnailMemory();
      setNotice(`已清理 ${removed} 个缓存文件`);
    } catch (error) {
      setFatalError(describeError(error));
    }
  }, []);

  const toggleSortDirection = useCallback(
    () =>
      setSortDirection((direction) => (direction === "asc" ? "desc" : "asc")),
    []
  );

  const selectedName = selectedPath ? basename(selectedPath) : null;

  return (
    <div className="app">
      <Toolbar
        hasFolder={data !== null}
        sortKey={sortKey}
        sortDirection={sortDirection}
        thumbPreset={thumbPreset}
        filtersOpen={filtersOpen}
        infoOpen={infoOpen}
        matchCount={filtered.length}
        totalCount={data?.images.length ?? 0}
        version={version}
        onOpenFolder={openFolder}
        onOpenClipboard={openFromClipboard}
        onRefresh={refresh}
        onSortKey={setSortKey}
        onSortDirection={toggleSortDirection}
        onPreset={setThumbPreset}
        onToggleFilters={() => setFiltersOpen((value) => !value)}
        onToggleInfo={() => setInfoOpen((value) => !value)}
        onClearCache={handleClearCache}
      />

      {filtersOpen && data ? (
        <FilterBar
          filter={filter}
          matchCount={filtered.length}
          totalCount={data.images.length}
          onChange={setFilter}
          onReset={() => setFilter(emptyFilter())}
        />
      ) : null}

      <div className="content">
        <FolderPanel
          root={data?.root ?? null}
          parent={data?.parent ?? null}
          directories={data?.directories ?? []}
          onNavigate={navigate}
        />

        <main className="center">
          {fatalError ? <div className="center__error">{fatalError}</div> : null}

          {!data && !loading ? (
            <div className="center__empty">
              点击“打开文件夹”开始浏览
              <span className="center__empty-note">
                只读：不修改、不移动、不上传任何原始图片
              </span>
            </div>
          ) : null}

          {data ? (
            <ThumbnailGrid
              images={filtered}
              selectedPath={selectedPath}
              cellSize={PRESET_SIZES[thumbPreset]}
              onSelect={setSelectedPath}
              onOpen={openAt}
            />
          ) : null}

          {loading ? <div className="center__loading">读取中…</div> : null}
        </main>

        {infoOpen ? (
          <InfoPanel
            info={info}
            loading={infoLoading}
            error={infoError}
            onClose={() => setInfoOpen(false)}
          />
        ) : null}
      </div>

      <StatusBar
        root={root}
        matched={filtered.length}
        total={data?.images.length ?? 0}
        selectedName={selectedName}
        skippedLinks={data?.skippedLinks ?? 0}
        errorCount={data?.errors.length ?? 0}
        message={notice}
      />

      {clipboardError ? (
        <div className="toast" role="status">
          {clipboardError}
        </div>
      ) : null}

      {!clipboardItem && previewIndex !== null && filtered[previewIndex] ? (
        <Preview
          images={filtered}
          index={previewIndex}
          onChange={(next) => {
            setPreviewIndex(next);
            setSelectedPath(filtered[next].path);
          }}
          onClose={() => setPreviewIndex(null)}
        />
      ) : null}

      {clipboardItem ? (
        <Preview
          images={[clipboardItem]}
          index={0}
          onChange={() => {}}
          onClose={() => setClipboardItem(null)}
          title="剪贴板图片"
          subtitle={`临时文件：${clipboardItem.path} · ${formatBytes(
            clipboardItem.sizeBytes
          )}`}
        />
      ) : null}
    </div>
  );
}
