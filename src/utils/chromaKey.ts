const GRID_COLS = 8;
const GRID_ROWS = 7;

function isMagentaCore(r: number, g: number, b: number): boolean {
  return r > 180 && b > 180 && g < 110 && Math.min(r, b) - g > 90;
}

function magentaDistance(r: number, g: number, b: number): number {
  const dr = 255 - r;
  const dg = g;
  const db = 255 - b;
  return Math.sqrt(dr * dr + dg * dg + db * db);
}

/**
 * Processes an 8x7 sprite sheet image:
 * - Preserves existing alpha transparency if already present.
 * - Otherwise detects #ff00ff magenta backgrounds and removes them via
 *   per-cell flood-fill + edge feathering + boundary-only despill.
 */
export function processSpriteSheet(img: HTMLImageElement): HTMLCanvasElement {
  const w = img.naturalWidth || img.width;
  const h = img.naturalHeight || img.height;
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, w);
  canvas.height = Math.max(1, h);
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx || w < 8 || h < 7) {
    return canvas;
  }

  ctx.drawImage(img, 0, 0, w, h);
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

  // Already transparent PNG: return unmodified
  if (totalSamples > 0 && transparentSamples / totalSamples >= 0.3) {
    return canvas;
  }

  // No magenta chroma key detected: return unmodified
  if (totalSamples === 0 || magentaSamples / totalSamples < 0.25) {
    return canvas;
  }

  const visited = new Uint8Array(w * h);
  const cleared = new Uint8Array(w * h);
  const queue = new Int32Array(w * h);

  // Per-cell flood-fill from cell boundaries so interior sprite magenta cannot leak out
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

      for (let x = x0; x <= x1; x++) {
        tryEnqueue(x, y0);
        tryEnqueue(x, y1);
      }
      for (let y = y0 + 1; y < y1; y++) {
        tryEnqueue(x0, y);
        tryEnqueue(x1, y);
      }

      while (head < tail) {
        const pos = queue[head++];
        const x = pos % w;
        const y = (pos - x) / w;
        tryEnqueue(x - 1, y);
        tryEnqueue(x + 1, y);
        tryEnqueue(x, y - 1);
        tryEnqueue(x, y + 1);
      }
    }
  }

  // Boundary-only despill pass to eliminate purple fringe around cleared background
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const pos = y * w + x;
      const idx = pos * 4;
      const a = data[idx + 3];
      if (a === 0) continue;

      let nearCleared = a < 245;
      if (!nearCleared) {
        if (
          (x > 0 && cleared[pos - 1]) ||
          (x + 1 < w && cleared[pos + 1]) ||
          (y > 0 && cleared[pos - w]) ||
          (y + 1 < h && cleared[pos + w])
        ) {
          nearCleared = true;
        }
      }
      if (!nearCleared) continue;

      const r = data[idx];
      const g = data[idx + 1];
      const b = data[idx + 2];
      if (r > g && b > g) {
        const spill = Math.min(r, b) - g;
        if (spill > 0) {
          data[idx] = Math.max(g, r - Math.round(spill * 0.85));
          data[idx + 2] = Math.max(g, b - Math.round(spill * 0.85));
        }
      }
    }
  }

  ctx.putImageData(imageData, 0, 0);
  return canvas;
}

export async function fileToNormalizedPngBytes(file: File): Promise<Uint8Array> {
  const objectUrl = URL.createObjectURL(file);
  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error("Invalid image file"));
      el.src = objectUrl;
    });

    const srcW = img.naturalWidth || img.width;
    const srcH = img.naturalHeight || img.height;
    if (srcW < 64 || srcH < 64) {
      throw new Error("Image resolution too small (minimum 64x64)");
    }

    const maxDim = 2048;
    const scale = Math.max(srcW, srcH) > maxDim ? maxDim / Math.max(srcW, srcH) : 1;
    const dstW = Math.max(64, Math.round(srcW * scale));
    const dstH = Math.max(64, Math.round(srcH * scale));

    const canvas = document.createElement("canvas");
    canvas.width = dstW;
    canvas.height = dstH;
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      throw new Error("Canvas context unavailable");
    }
    ctx.drawImage(img, 0, 0, dstW, dstH);

    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, "image/png")
    );
    if (!blob) {
      throw new Error("Failed to encode PNG");
    }
    const buf = await blob.arrayBuffer();
    return new Uint8Array(buf);
  } finally {
    URL.revokeObjectURL(objectUrl);
  }
}
