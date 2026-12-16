import { useEffect, useRef } from "react";

const GRID_COLS = 8;
const GRID_ROWS = 7;

export interface SpriteCanvasProps {
  sheet: HTMLCanvasElement | null;
  row: number;
  fps: number;
  size: number;
  flipX?: boolean;
  paused?: boolean;
}

export function SpriteCanvas({
  sheet,
  row,
  fps,
  size,
  flipX = false,
  paused = false,
}: SpriteCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !sheet) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 3);
    const backing = Math.max(1, Math.round(size * dpr));
    if (canvas.width !== backing || canvas.height !== backing) {
      canvas.width = backing;
      canvas.height = backing;
    }

    const safeRow = Math.max(0, Math.min(GRID_ROWS - 1, row));
    const cellW = sheet.width / GRID_COLS;
    const cellH = sheet.height / GRID_ROWS;

    const drawFrame = (frameIdx: number) => {
      const col = frameIdx % GRID_COLS;
      ctx.clearRect(0, 0, backing, backing);
      ctx.save();
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = "high";
      if (flipX) {
        ctx.translate(backing, 0);
        ctx.scale(-1, 1);
      }
      ctx.drawImage(
        sheet,
        col * cellW,
        safeRow * cellH,
        cellW,
        cellH,
        0,
        0,
        backing,
        backing
      );
      ctx.restore();
    };

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (paused || reducedMotion || fps <= 0) {
      drawFrame(0);
      return;
    }

    let rafId = 0;
    let lastTs = performance.now();
    let accMs = 0;
    let frame = 0;
    const frameDurationMs = 1000 / fps;

    drawFrame(0);

    const step = (now: number) => {
      if (document.hidden) {
        rafId = 0;
        return;
      }
      const delta = Math.min(250, Math.max(0, now - lastTs));
      lastTs = now;
      accMs += delta;
      if (accMs >= frameDurationMs) {
        const advance = Math.floor(accMs / frameDurationMs);
        accMs %= frameDurationMs;
        frame = (frame + advance) % GRID_COLS;
        drawFrame(frame);
      }
      rafId = requestAnimationFrame(step);
    };

    const startLoop = () => {
      if (!rafId && !document.hidden) {
        lastTs = performance.now();
        rafId = requestAnimationFrame(step);
      }
    };

    const onVisibility = () => {
      if (!document.hidden) {
        startLoop();
      } else if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
    };

    document.addEventListener("visibilitychange", onVisibility);
    startLoop();

    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      if (rafId) cancelAnimationFrame(rafId);
    };
  }, [sheet, row, fps, size, flipX, paused]);

  return (
    <canvas
      ref={canvasRef}
      style={{
        width: size,
        height: size,
        display: "block",
        pointerEvents: "none",
      }}
    />
  );
}
