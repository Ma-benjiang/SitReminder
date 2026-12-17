import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ThemeMode, UiSnapshot } from "../types";
import { applyTheme } from "../utils/theme";

export function useAppState(providedSnap?: UiSnapshot | null): UiSnapshot | null {
  const [snap, setSnap] = useState<UiSnapshot | null>(null);
  const themeRef = useRef<ThemeMode>("system");

  useEffect(() => {
    if (providedSnap !== undefined) return;
    let active = true;

    const applySnapshot = (next: UiSnapshot) => {
      themeRef.current = next.settings.theme;
      applyTheme(next.settings.theme);
      document.documentElement.lang =
        next.settings.language === "en" ? "en" : "zh-CN";
      if (active) setSnap(next);
    };

    const refreshState = () => {
      invoke<UiSnapshot>("get_state")
        .then(applySnapshot)
        .catch((err) => console.error("get_state error:", err));
    };

    refreshState();

    const unlistenPromise = listen<UiSnapshot>("state-updated", (event) => {
      applySnapshot(event.payload);
    });

    const onVisibilityChange = () => {
      if (!document.hidden) {
        refreshState();
      }
    };
    const onFocus = () => {
      refreshState();
    };

    document.addEventListener("visibilitychange", onVisibilityChange);
    window.addEventListener("focus", onFocus);

    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    const onSystemThemeChange = () => {
      if (themeRef.current === "system") {
        applyTheme("system");
      }
    };
    mediaQuery.addEventListener("change", onSystemThemeChange);

    return () => {
      active = false;
      document.removeEventListener("visibilitychange", onVisibilityChange);
      window.removeEventListener("focus", onFocus);
      mediaQuery.removeEventListener("change", onSystemThemeChange);
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, [providedSnap !== undefined]);

  return providedSnap !== undefined ? providedSnap : snap;
}
