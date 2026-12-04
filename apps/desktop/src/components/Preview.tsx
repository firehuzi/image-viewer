import {
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import { describeError, getPreview } from "../api";
import type { ImageItem, PreviewData } from "../types";
import { basename } from "../lib/sortFilter";
import {
  fitScale,
  IDENTITY,
  steppedScale,
  zoomAtPoint,
  type ViewTransform,
} from "../lib/zoom";

interface PreviewProps {
  images: ImageItem[];
  index: number;
  onChange: (index: number) => void;
  onClose: () => void;
}

/** Full-screen preview: zoom 10%–800% anchored at the pointer, pan, prev/next,
 *  and the keyboard map from SPEC §4.4. */
export function Preview({ images, index, onChange, onClose }: PreviewProps) {
  const item = images[index];

  const [data, setData] = useState<PreviewData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [transform, setTransform] = useState<ViewTransform>(IDENTITY);

  const stageRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<{ x: number; y: number; tx: number; ty: number } | null>(
    null
  );
  const [stageSize, setStageSize] = useState({ width: 0, height: 0 });

  // Load the selected image's original bytes (read-only).
  useEffect(() => {
    let active = true;
    setLoading(true);
    setError(null);
    setData(null);
    getPreview(item.path)
      .then((result) => {
        if (!active) return;
        setData(result);
        setLoading(false);
      })
      .catch((err) => {
        if (!active) return;
        setError(describeError(err));
        setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [item.path]);

  // Measure the stage.
  useEffect(() => {
    const element = stageRef.current;
    if (!element) return;
    const update = () =>
      setStageSize({
        width: element.clientWidth,
        height: element.clientHeight,
      });
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  // Fit whenever the image loads or the stage size changes.
  useEffect(() => {
    if (!data) return;
    setTransform({
      scale: fitScale(stageSize.width, stageSize.height, data.width, data.height),
      tx: 0,
      ty: 0,
    });
  }, [data, stageSize.width, stageSize.height]);

  // Wheel zoom, anchored at the pointer. Native listener so preventDefault
  // reliably stops the webview's own scroll.
  useEffect(() => {
    const element = stageRef.current;
    if (!element) return;
    const handler = (event: WheelEvent) => {
      event.preventDefault();
      const rect = element.getBoundingClientRect();
      const pointer = {
        x: event.clientX - rect.left - rect.width / 2,
        y: event.clientY - rect.top - rect.height / 2,
      };
      setTransform((previous) =>
        zoomAtPoint(
          previous,
          steppedScale(previous.scale, event.deltaY < 0),
          pointer
        )
      );
    };
    element.addEventListener("wheel", handler, { passive: false });
    return () => element.removeEventListener("wheel", handler);
  }, []);

  // Keyboard map.
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      switch (event.key) {
        case "Escape":
          event.preventDefault();
          onClose();
          break;
        case "ArrowLeft":
          event.preventDefault();
          if (index > 0) onChange(index - 1);
          break;
        case "ArrowRight":
          event.preventDefault();
          if (index < images.length - 1) onChange(index + 1);
          break;
        case "+":
        case "=":
          event.preventDefault();
          setTransform((previous) =>
            zoomAtPoint(previous, steppedScale(previous.scale, true), {
              x: 0,
              y: 0,
            })
          );
          break;
        case "-":
          event.preventDefault();
          setTransform((previous) =>
            zoomAtPoint(previous, steppedScale(previous.scale, false), {
              x: 0,
              y: 0,
            })
          );
          break;
        case "0":
          event.preventDefault();
          if (data) {
            setTransform({
              scale: fitScale(
                stageSize.width,
                stageSize.height,
                data.width,
                data.height
              ),
              tx: 0,
              ty: 0,
            });
          }
          break;
        case "1":
          event.preventDefault();
          setTransform({ scale: 1, tx: 0, ty: 0 });
          break;
        default:
          break;
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [
    index,
    images.length,
    onChange,
    onClose,
    data,
    stageSize.width,
    stageSize.height,
  ]);

  function handlePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.button !== 0) return;
    dragRef.current = {
      x: event.clientX,
      y: event.clientY,
      tx: transform.tx,
      ty: transform.ty,
    };
  }

  function handlePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = dragRef.current;
    if (!drag) return;
    setTransform((previous) => ({
      ...previous,
      tx: drag.tx + (event.clientX - drag.x),
      ty: drag.ty + (event.clientY - drag.y),
    }));
  }

  function endDrag() {
    dragRef.current = null;
  }

  return (
    <div className="preview" role="dialog" aria-label="大图预览">
      <div className="preview__bar">
        <div className="preview__title" title={item.path}>
          {basename(item.path)}
          {data ? ` — ${data.width}×${data.height}` : ""}
        </div>
        <div className="preview__controls">
          <button
            type="button"
            className="btn"
            onClick={() => onChange(index - 1)}
            disabled={index <= 0}
          >
            上一张
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => onChange(index + 1)}
            disabled={index >= images.length - 1}
          >
            下一张
          </button>
          <span className="preview__sep" />
          <button
            type="button"
            className="btn"
            onClick={() =>
              setTransform((previous) =>
                zoomAtPoint(previous, steppedScale(previous.scale, false), {
                  x: 0,
                  y: 0,
                })
              )
            }
          >
            缩小
          </button>
          <span className="preview__zoom">{Math.round(transform.scale * 100)}%</span>
          <button
            type="button"
            className="btn"
            onClick={() =>
              setTransform((previous) =>
                zoomAtPoint(previous, steppedScale(previous.scale, true), {
                  x: 0,
                  y: 0,
                })
              )
            }
          >
            放大
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              if (data) {
                setTransform({
                  scale: fitScale(
                    stageSize.width,
                    stageSize.height,
                    data.width,
                    data.height
                  ),
                  tx: 0,
                  ty: 0,
                });
              }
            }}
          >
            适应窗口
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => setTransform({ scale: 1, tx: 0, ty: 0 })}
          >
            原始尺寸
          </button>
          <span className="preview__sep" />
          <button type="button" className="btn btn--primary" onClick={onClose}>
            关闭
          </button>
        </div>
      </div>

      <div
        ref={stageRef}
        className="preview__stage"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={endDrag}
        onPointerLeave={endDrag}
      >
        {data ? (
          <img
            className="preview__image"
            src={data.dataUrl}
            alt={basename(item.path)}
            draggable={false}
            style={{
              transform: `translate(-50%, -50%) translate(${transform.tx}px, ${transform.ty}px) scale(${transform.scale})`,
            }}
          />
        ) : loading ? (
          <div className="preview__hint">加载中…</div>
        ) : (
          <div className="preview__error">{error}</div>
        )}
      </div>

      <div className="preview__hintbar">
        ← / → 上一张 / 下一张 · + / - 缩放 · 0 适应窗口 · 1 原始尺寸 · Esc 返回网格
      </div>
    </div>
  );
}
