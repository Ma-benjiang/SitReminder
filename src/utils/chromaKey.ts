const GRID_COLS = 8;
const GRID_ROWS = 7;

export type SpriteBackgroundKind = "transparent" | "magenta-keyed" | "opaque";

export type SpriteIssueCode =
  | "invalid-file"
  | "too-small"
  | "empty-image"
  | "aspect-mismatch"
  | "opaque-background"
  | "empty-rows";

export interface SpriteValidationIssue {
  severity: "error" | "warning";
  code: SpriteIssueCode;
  ratioText?: string;
  populatedRows?: number;
}

export interface SpriteInspectionResult {
  fileName: string;
  srcWidth: number;
  srcHeight: number;
  normalizedWidth: number;
  normalizedHeight: number;
  aspectRatio: number;
  backgroundKind: SpriteBackgroundKind;
  populatedRows: number;
  rowHasContent: boolean[];
  canvas: HTMLCanvasElement;
  issues: SpriteValidationIssue[];
  hasBlockingError: boolean;
}

export interface ProcessSpriteResult {
  canvas: HTMLCanvasElement;
  backgroundKind: SpriteBackgroundKind;
}

function isMagentaCore(r: number, g: number, b: number): boolean {
  return r > 180 && b > 180 && g < 110 && Math.min(r, b) - g > 90;
}

function isEnclosedNeonMagenta(r: number, g: number, b: number): boolean {
  const minDom = Math.min(r, b) - g;
  const pinkness = (r + b) * 0.5 - g;
  return (
    minDom >= 115 &&
    pinkness >= 122 &&
    r >= 175 &&
    b >= 170 &&
    Math.abs(r - b) <= 48
  );
}

function magentaDistance(r: number, g: number, b: number): number {
  const dr = 255 - r;
  const dg = g;
  const db = 255 - b;
  return Math.sqrt(dr * dr + dg * dg + db * db);
}

function createEmptyCanvas(width = 1, height = 1): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, width);
  canvas.height = Math.max(1, height);
  return canvas;
}

/**
 * Processes an 8x7 sprite sheet image and reports how the background was handled:
 * - Preserves existing alpha transparency if already present.
 * - Otherwise detects #ff00ff magenta backgrounds and removes them via
 *   per-cell flood-fill (perimeter + enclosed pockets) + edge feathering + 2px despill.
 */
export function processSpriteSheetDetailed(
  source: HTMLImageElement | HTMLCanvasElement
): ProcessSpriteResult {
  const w =
    source instanceof HTMLImageElement
      ? source.naturalWidth || source.width
      : source.width;
  const h =
    source instanceof HTMLImageElement
      ? source.naturalHeight || source.height
      : source.height;
  const canvas = createEmptyCanvas(w, h);
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx || w < GRID_COLS || h < GRID_ROWS) {
    return { canvas, backgroundKind: "opaque" };
  }

  ctx.drawImage(source, 0, 0, w, h);
  const imageData = ctx.getImageData(0, 0, w, h);
  const data = imageData.data;

  // Sample perimeter pixels of every cell to check for existing alpha or magenta key
  let totalSamples = 0;
  let transparentSamples = 0;
  let magentaSamples = 0;

  for (let row = 0; row < GRID_ROWS; row++) {
    const y0 = Math.floor((row * h) / GRID_ROWS);
    const y1 = Math.max(y0, Math.floor(((row + 1) * h) / GRID_ROWS) - 1);
    const ym = Math.floor((y0 + y1) / 2);
    for (let col = 0; col < GRID_COLS; col++) {
      const x0 = Math.floor((col * w) / GRID_COLS);
      const x1 = Math.max(x0, Math.floor(((col + 1) * w) / GRID_COLS) - 1);
      const xm = Math.floor((x0 + x1) / 2);
      const pts: [number, number][] = [
        [x0, y0],
        [x1, y0],
        [x0, y1],
        [x1, y1],
        [xm, y0],
        [xm, y1],
        [x0, ym],
        [x1, ym],
      ];
      for (const [px, py] of pts) {
        const idx = (py * w + px) * 4;
        const r = data[idx];
        const g = data[idx + 1];
        const b = data[idx + 2];
        const a = data[idx + 3];
        totalSamples++;
        if (a < 250) transparentSamples++;
        else if (isMagentaCore(r, g, b)) magentaSamples++;
      }
    }
  }

  if (totalSamples > 0 && transparentSamples / totalSamples >= 0.3) {
    return { canvas, backgroundKind: "transparent" };
  }

  if (totalSamples === 0 || magentaSamples / totalSamples < 0.25) {
    return { canvas, backgroundKind: "opaque" };
  }

  const visited = new Uint8Array(w * h);
  const cleared = new Uint8Array(w * h);
  const queue = new Int32Array(w * h);

  // Per-cell flood-fill from cell boundaries + enclosed neon-magenta pockets
  for (let row = 0; row < GRID_ROWS; row++) {
    const y0 = Math.floor((row * h) / GRID_ROWS);
    const y1 = Math.floor(((row + 1) * h) / GRID_ROWS) - 1;
    for (let col = 0; col < GRID_COLS; col++) {
      const x0 = Math.floor((col * w) / GRID_COLS);
      const x1 = Math.floor(((col + 1) * w) / GRID_COLS) - 1;

      let head = 0;
      let tail = 0;

      const tryEnqueue = (x: number, y: number) => {
        if (x < x0 || x > x1 || y < y0 || y > y1) return;
        const pos = y * w + x;
        if (visited[pos]) return;
        const idx = pos * 4;
        const r = data[idx];
        const g = data[idx + 1];
        const b = data[idx + 2];
        const a = data[idx + 3];
        if (a === 0) {
          visited[pos] = 1;
          cleared[pos] = 1;
          queue[tail++] = pos;
          return;
        }
        const dist = magentaDistance(r, g, b);
        if (dist < 128 && Math.min(r, b) - g > 38) {
          visited[pos] = 1;
          if (dist < 68) {
            data[idx + 3] = 0;
            cleared[pos] = 1;
            queue[tail++] = pos;
          } else {
            const factor = (dist - 68) / 60;
            data[idx + 3] = Math.round(a * factor);
            if (dist < 92) {
              queue[tail++] = pos;
            }
          }
        }
      };

      const drainQueue = () => {
        while (head < tail) {
          const pos = queue[head++];
          const x = pos % w;
          const y = (pos - x) / w;
          tryEnqueue(x - 1, y);
          tryEnqueue(x + 1, y);
          tryEnqueue(x, y - 1);
          tryEnqueue(x, y + 1);
        }
      };

      for (let x = x0; x <= x1; x++) {
        tryEnqueue(x, y0);
        tryEnqueue(x, y1);
      }
      for (let y = y0 + 1; y < y1; y++) {
        tryEnqueue(x0, y);
        tryEnqueue(x1, y);
      }
      drainQueue();

      // Seed high-confidence interior neon-magenta holes (e.g. between hair/arms/glasses)
      // while leaving pastel pinks (cheeks, ears, outfits) untouched.
      for (let y = y0 + 1; y < y1; y++) {
        for (let x = x0 + 1; x < x1; x++) {
          const pos = y * w + x;
          if (visited[pos]) continue;
          const idx = pos * 4;
          const a = data[idx + 3];
          if (a === 0) continue;
          if (isEnclosedNeonMagenta(data[idx], data[idx + 1], data[idx + 2])) {
            tryEnqueue(x, y);
            drainQueue();
          }
        }
      }
    }
  }

  // Build 1px boundary mask first, then apply 2px graduated despill around cleared regions
  const near1 = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const pos = y * w + x;
      const a = data[pos * 4 + 3];
      if (a === 0) continue;
      if (
        a < 245 ||
        (x > 0 && cleared[pos - 1]) ||
        (x + 1 < w && cleared[pos + 1]) ||
        (y > 0 && cleared[pos - w]) ||
        (y + 1 < h && cleared[pos + w])
      ) {
        near1[pos] = 1;
      }
    }
  }

  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const pos = y * w + x;
      const idx = pos * 4;
      const a = data[idx + 3];
      if (a === 0) continue;

      const inNear1 = near1[pos] === 1;
      const inNear2 =
        !inNear1 &&
        ((x > 0 && near1[pos - 1] === 1) ||
          (x + 1 < w && near1[pos + 1] === 1) ||
          (y > 0 && near1[pos - w] === 1) ||
          (y + 1 < h && near1[pos + w] === 1));
      if (!inNear1 && !inNear2) continue;

      const r = data[idx];
      const g = data[idx + 1];
      const b = data[idx + 2];
      if (r > g && b > g) {
        const spill = Math.min(r, b) - g;
        if (spill > 0) {
          const strength = inNear1 ? 0.9 : 0.55;
          data[idx] = Math.max(g, r - Math.round(spill * strength));
          data[idx + 2] = Math.max(g, b - Math.round(spill * strength));
        }
      }
    }
  }

  ctx.putImageData(imageData, 0, 0);
  return { canvas, backgroundKind: "magenta-keyed" };
}

export function processSpriteSheet(
  source: HTMLImageElement | HTMLCanvasElement
): HTMLCanvasElement {
  return processSpriteSheetDetailed(source).canvas;
}

export async function inspectSpriteFile(
  file: File
): Promise<SpriteInspectionResult> {
  const objectUrl = URL.createObjectURL(file);
  try {
    let img: HTMLImageElement;
    try {
      img = await new Promise<HTMLImageElement>((resolve, reject) => {
        const el = new Image();
        el.onload = () => resolve(el);
        el.onerror = () => reject(new Error("Invalid image file"));
        el.src = objectUrl;
      });
    } catch {
      return {
        fileName: file.name,
        srcWidth: 0,
        srcHeight: 0,
        normalizedWidth: 0,
        normalizedHeight: 0,
        aspectRatio: 0,
        backgroundKind: "transparent",
        populatedRows: 0,
        rowHasContent: Array(GRID_ROWS).fill(false),
        canvas: createEmptyCanvas(),
        issues: [{ severity: "error", code: "invalid-file" }],
        hasBlockingError: true,
      };
    }

    const srcW = img.naturalWidth || img.width;
    const srcH = img.naturalHeight || img.height;
    const aspectRatio = srcH > 0 ? srcW / srcH : 0;

    if (srcW < 64 || srcH < 56) {
      return {
        fileName: file.name,
        srcWidth: srcW,
        srcHeight: srcH,
        normalizedWidth: srcW,
        normalizedHeight: srcH,
        aspectRatio,
        backgroundKind: "transparent",
        populatedRows: 0,
        rowHasContent: Array(GRID_ROWS).fill(false),
        canvas: createEmptyCanvas(),
        issues: [{ severity: "error", code: "too-small" }],
        hasBlockingError: true,
      };
    }

    const maxDim = 1024;
    const scale =
      Math.max(srcW, srcH) > maxDim ? maxDim / Math.max(srcW, srcH) : 1;
    const dstW = Math.max(64, Math.round(srcW * scale));
    const dstH = Math.max(56, Math.round(srcH * scale));

    const rawCanvas = createEmptyCanvas(dstW, dstH);
    const rawCtx = rawCanvas.getContext("2d");
    if (!rawCtx) {
      throw new Error("Canvas context unavailable");
    }
    rawCtx.drawImage(img, 0, 0, dstW, dstH);

    const { canvas: processed, backgroundKind } =
      processSpriteSheetDetailed(rawCanvas);
    const procCtx = processed.getContext("2d", { willReadFrequently: true });
    const rowHasContent = Array<boolean>(GRID_ROWS).fill(false);

    if (procCtx) {
      const data = procCtx.getImageData(0, 0, dstW, dstH).data;
      for (let row = 0; row < GRID_ROWS; row++) {
        const y0 = Math.floor((row * dstH) / GRID_ROWS);
        const y1 = Math.floor(((row + 1) * dstH) / GRID_ROWS);
        const totalRowPixels = Math.max(1, (y1 - y0) * dstW);
        let visiblePixels = 0;
        for (let y = y0; y < y1; y++) {
          const rowStart = y * dstW;
          for (let x = 0; x < dstW; x++) {
            if (data[(rowStart + x) * 4 + 3] > 20) {
              visiblePixels++;
            }
          }
        }
        rowHasContent[row] = visiblePixels / totalRowPixels >= 0.004;
      }
    }

    const populatedRows = rowHasContent.filter(Boolean).length;
    const issues: SpriteValidationIssue[] = [];

    if (populatedRows === 0) {
      issues.push({ severity: "error", code: "empty-image" });
    } else if (populatedRows < GRID_ROWS) {
      issues.push({
        severity: "warning",
        code: "empty-rows",
        populatedRows,
      });
    }

    const idealRatio = GRID_COLS / GRID_ROWS;
    if (Math.abs(aspectRatio - idealRatio) / idealRatio > 0.1) {
      issues.push({
        severity: "warning",
        code: "aspect-mismatch",
        ratioText: `${aspectRatio.toFixed(2)}:1`,
      });
    }

    if (backgroundKind === "opaque") {
      issues.push({ severity: "warning", code: "opaque-background" });
    }

    return {
      fileName: file.name,
      srcWidth: srcW,
      srcHeight: srcH,
      normalizedWidth: dstW,
      normalizedHeight: dstH,
      aspectRatio,
      backgroundKind,
      populatedRows,
      rowHasContent,
      canvas: processed,
      issues,
      hasBlockingError: issues.some((i) => i.severity === "error"),
    };
  } finally {
    URL.revokeObjectURL(objectUrl);
  }
}

export async function canvasToPngBytes(
  canvas: HTMLCanvasElement
): Promise<Uint8Array> {
  const blob = await new Promise<Blob | null>((resolve) =>
    canvas.toBlob(resolve, "image/png")
  );
  if (!blob) {
    throw new Error("Failed to encode PNG");
  }
  const buf = await blob.arrayBuffer();
  return new Uint8Array(buf);
}
