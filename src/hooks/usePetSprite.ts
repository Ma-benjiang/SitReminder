import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import defaultPetUrl from "../assets/default-pet-sprite.png";
import { processSpriteSheet } from "../utils/chromaKey";

function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error("Failed to load sprite image"));
    img.src = src;
  });
}

export function usePetSprite(useCustomPet: boolean): HTMLCanvasElement | null {
  const [sheet, setSheet] = useState<HTMLCanvasElement | null>(null);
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
    let blobUrl: string | null = null;

    async function load() {
      if (useCustomPet) {
        try {
          const bytes = await invoke<number[] | null>("get_custom_pet_sprite");
          if (bytes && bytes.length > 0 && !cancelled) {
            const blob = new Blob([new Uint8Array(bytes)], { type: "image/png" });
            blobUrl = URL.createObjectURL(blob);
            const img = await loadImage(blobUrl);
            if (!cancelled) {
              setSheet(processSpriteSheet(img));
              return;
            }
          }
        } catch (err) {
          console.warn("Custom pet sprite fallback to default:", err);
        }
      }

      try {
        const img = await loadImage(defaultPetUrl);
        if (!cancelled) {
          setSheet(processSpriteSheet(img));
        }
      } catch (err) {
        console.error("Failed to load default pet sprite:", err);
      }
    }

    load();

    return () => {
      cancelled = true;
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
      }
    };
  }, [useCustomPet, reloadSeq]);

  return sheet;
}
