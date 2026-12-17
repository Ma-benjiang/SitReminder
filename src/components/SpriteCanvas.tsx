import { useEffect, useRef, useState } from "react";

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

function readClampedDpr(): number {
  return Math.min(Math.max(window.devicePixelRatio || 1, 1), 3);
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
  const [dpr, setDpr] = useState<number>(readClampedDpr);
  const [reducedMotion, setReducedMotion] = useState<boolean>(
    () => window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );

  // Dynamically re-subscribe to resolution media queries when moving across 1x/2x monitors
  useEffect(() => {
    let mq: MediaQueryList | null = null;
    const onDprChange = () => {
      setDpr(readClampedDpr());
      subscribe();
    };
    const subscribe = () => {
      if (mq) mq.removeEventListener("change", onDprChange);
      const currentRaw = window.devicePixelRatio || 1;
      mq = window.matchMedia(`(resolution: ${currentRaw}dppx)`);
      mq.addEventListener("change", onDprChange, { once: true });
    };
    subscribe();
    return () => {
      if (mq) mq.removeEventListener("change", onDprChange);
    };
  }, []);

  // Track live OS prefers-reduced-motion changes
  useEffect(() => {
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    const onMotionChange = (e: MediaQueryListEvent) => {
      setReducedMotion(e.matches);
    };
    setReducedMotion(mq.matches);
    mq.addEventListener("change", onMotionChange);
    return () => {
      mq.removeEventListener("change", onMotionChange);
    };
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !sheet) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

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

    if (paused || reducedMotion || fps <= 0) {
      drawFrame(0);
      return;
    }

    let intervalId: number | null = null;
    let frame = 0;
    const frameDurationMs = Math.max(16, Math.round(1000 / fps));

    drawFrame(0);

    const tick = () => {
      if (document.hidden) {
        stopLoop();
        return;
      }
      frame = (frame + 1) % GRID_COLS;
      drawFrame(frame);
    };

    const startLoop = () => {
      if (intervalId === null && !document.hidden) {
        intervalId = window.setInterval(tick, frameDurationMs);
      }
    };

    const stopLoop = () => {
      if (intervalId !== null) {
        window.clearInterval(intervalId);
        intervalId = null;
      }
    };

    const onVisibility = () => {
      if (!document.hidden) {
        startLoop();
      } else {
        stopLoop();
      }
    };

    document.addEventListener("visibilitychange", onVisibility);
    startLoop();

    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      stopLoop();
    };
  }, [sheet, row, fps, size, flipX, paused, dpr, reducedMotion]);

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
