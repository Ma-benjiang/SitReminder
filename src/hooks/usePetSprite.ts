import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { processSpriteSheet } from "../utils/chromaKey";
import { getPetPreset } from "../utils/petPresets";

const builtInSheetCache = new Map<string, HTMLCanvasElement>();

function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error("Failed to load sprite image"));
    img.src = src;
  });
}

export function usePetSprite(
  petPreset: string,
  useCustomPet: boolean
): HTMLCanvasElement | null {
  const [sheet, setSheet] = useState<HTMLCanvasElement | null>(() => {
    if (!useCustomPet) {
      return builtInSheetCache.get(getPetPreset(petPreset).id) ?? null;
    }
    return null;
  });
  const [reloadSeq, setReloadSeq] = useState(0);

  useEffect(() => {
    const unlistenPromise = listen("pet-sprite-updated", () => {
      setReloadSeq((n) => n + 1);
    });
    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      if (useCustomPet) {
        try {
          const buf = await invoke<ArrayBuffer>("get_custom_pet_sprite");
          if (buf && buf.byteLength > 0 && !cancelled) {
            const blob = new Blob([buf], { type: "image/png" });
            const blobUrl = URL.createObjectURL(blob);
            try {
              const img = await loadImage(blobUrl);
              if (!cancelled) {
                setSheet(processSpriteSheet(img));
                return;
              }
            } finally {
              URL.revokeObjectURL(blobUrl);
            }
          }
        } catch (err) {
          console.warn("Custom pet sprite fallback to built-in preset:", err);
        }
      }

      const preset = getPetPreset(petPreset);
      const cached = builtInSheetCache.get(preset.id);
      if (cached) {
        if (!cancelled) setSheet(cached);
        return;
      }

      try {
        const img = await loadImage(preset.url);
        const processed = processSpriteSheet(img);
        builtInSheetCache.set(preset.id, processed);
        if (!cancelled) {
          setSheet(processed);
        }
      } catch (err) {
        console.error("Failed to load built-in pet sprite:", err);
      }
    }

    load();

    return () => {
      cancelled = true;
    };
  }, [petPreset, useCustomPet, reloadSeq]);

  return sheet;
}
