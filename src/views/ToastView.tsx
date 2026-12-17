import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useAppState } from "../hooks/useAppState";
import type { ToastPayload } from "../types";

export function ToastView() {
  useAppState();
  const [toast, setToast] = useState<ToastPayload | null>(null);
  const [toastKey, setToastKey] = useState(0);

  useEffect(() => {
    let active = true;
    invoke<ToastPayload | null>("get_latest_toast")
      .then((latest) => {
        if (active && latest) {
          setToast(latest);
          setToastKey((k) => k + 1);
        }
      })
      .catch(() => {});

    const unlistenPromise = listen<ToastPayload>("toast-show", (event) => {
      if (active) {
        setToast(event.payload);
        setToastKey((k) => k + 1);
      }
    });

    return () => {
      active = false;
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  if (!toast) return null;

  const dotColor =
    toast.variant === "success"
      ? "var(--semantic-success)"
      : toast.variant === "primary"
        ? "var(--primary)"
        : "var(--ink-subtle)";

  return (
    <div
      key={toastKey}
      role="status"
      aria-live="polite"
      className="banner-enter"
      style={{
        width: "100vw",
        height: "100vh",
        padding: "10px 14px",
        background: "var(--glass-surface-bg)",
        border: "1px solid var(--glass-surface-border)",
        borderRadius: "var(--overlay-radius-toast)",
        boxShadow: "var(--glass-surface-highlight)",
        display: "flex",
        flexDirection: "column",
        justifyContent: "center",
        gap: 3,
        overflow: "hidden",
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: 7 }}>
        <span
          aria-hidden="true"
          style={{
            width: 6.5,
            height: 6.5,
            borderRadius: "9999px",
            background: dotColor,
            flexShrink: 0,
          }}
        />
        <span
          style={{
            fontSize: 13,
            fontWeight: 600,
            letterSpacing: "-0.15px",
            color: "var(--ink)",
            lineHeight: 1.25,
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
        >
          {toast.title}
        </span>
      </div>
      <div
        className="toast-body-clamp"
        style={{
          fontSize: 11.5,
          color: "var(--ink-subtle)",
          lineHeight: 1.32,
          paddingLeft: 13.5,
        }}
      >
        {toast.body}
      </div>
    </div>
  );
}
