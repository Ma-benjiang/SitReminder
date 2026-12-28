import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { getMessages } from "../i18n";
import type { PetDockState, UiSnapshot } from "../types";
import { getPhaseIndicator, type PhaseIndicator } from "../utils/phase";

function getStatusSummary(snap: UiSnapshot, vis: PhaseIndicator): string {
  const unit = snap.settings.language === "zh" ? " 分钟" : "m";
  switch (snap.phase) {
    case "working":
    case "paused": {
      const targetM = Math.max(1, Math.round(snap.workTargetSecs / 60));
      return `${vis.label} ${snap.workClock} / ${targetM}${unit}`;
    }
    case "prompted":
      return `${vis.label} · ${snap.workClock}`;
    case "standing": {
      const targetM = Math.max(1, Math.round(snap.standTargetSecs / 60));
      return `${vis.label} ${snap.standClock} / ${targetM}${unit}`;
    }
    case "suspended":
      return `${vis.label} · ${snap.suspendText}`;
    case "idle":
      return vis.label;
  }
}

function resolvePetAnimation(
  snap: UiSnapshot,
  dragging: boolean,
  reaction: "none" | "happy" | "alert"
): { row: number; fps: number } {
  if (dragging) return { row: 6, fps: 10 };
  if (reaction === "alert") return { row: 5, fps: 10 };
  if (reaction === "happy") return { row: 1, fps: 9 };

  if (snap.promptPreview || snap.phase === "prompted") return { row: 5, fps: 10 };
  if (snap.phase === "standing" && snap.sitPrompted) return { row: 2, fps: 9 };
  if (snap.phase === "standing" && !snap.away) return { row: 1, fps: 8 };
  if (snap.away || snap.phase === "paused" || snap.phase === "suspended") {
    return { row: 3, fps: 5 };
  }
  if (snap.phase === "working") return { row: 4, fps: 8 };
  return { row: 0, fps: 6 };
}

export function PetWidgetView() {
  const snap = useAppState();
  const sheet = usePetSprite(
    snap?.settings.petPreset ?? "default",
    snap?.settings.useCustomPet ?? false
  );
  const [dock, setDock] = useState<PetDockState>({
    edge: "none",
    tucked: false,
    dragging: false,
  });
  const [petVisible, setPetVisible] = useState(true);
  const [hovered, setHovered] = useState(false);
  const [reaction, setReaction] = useState<"none" | "happy" | "alert">("none");
  const [pillFlashed, setPillFlashed] = useState(false);

  const dragStartRef = useRef<{ x: number; y: number } | null>(null);
  const reactionTimerRef = useRef<number | null>(null);
  const pillFlashTimerRef = useRef<number | null>(null);
  const dblClickTimerRef = useRef<number | null>(null);
  const rapidClicksRef = useRef<number[]>([]);

  useEffect(() => {
    let active = true;
    invoke<PetDockState>("get_pet_dock_state")
      .then((initial) => {
        if (active) setDock(initial);
      })
      .catch(() => {});

    const unlistenDockPromise = listen<PetDockState>(
      "pet-dock-state",
      (event) => {
        if (active) setDock(event.payload);
      }
    );

    const unlistenVisPromise = listen<boolean>("pet-visibility", (event) => {
      if (active) setPetVisible(Boolean(event.payload));
    });

    const clearOnBlur = () => {
      dragStartRef.current = null;
      setHovered(false);
    };
    window.addEventListener("blur", clearOnBlur);

    return () => {
      active = false;
      window.removeEventListener("blur", clearOnBlur);
      unlistenDockPromise.then((unlisten) => unlisten());
      unlistenVisPromise.then((unlisten) => unlisten());
      if (reactionTimerRef.current) window.clearTimeout(reactionTimerRef.current);
      if (pillFlashTimerRef.current) window.clearTimeout(pillFlashTimerRef.current);
      if (dblClickTimerRef.current) window.clearTimeout(dblClickTimerRef.current);
    };
  }, []);

  const timerDisplay = snap?.settings.petTimerDisplay ?? "hover";

  useEffect(() => {
    if (timerDisplay !== "hover") {
      if (pillFlashTimerRef.current) {
        window.clearTimeout(pillFlashTimerRef.current);
        pillFlashTimerRef.current = null;
      }
      setPillFlashed(false);
    }
  }, [timerDisplay]);

  if (!snap) return null;

  const m = getMessages(snap.settings.language).miniBar;
  const vis = getPhaseIndicator(snap);
  const { row, fps } = resolvePetAnimation(snap, dock.dragging, reaction);
  const statusSummary = getStatusSummary(snap, vis);

  const isDue =
    snap.phase === "prompted" ||
    (snap.phase === "standing" && snap.sitPrompted);

  const showPill =
    !dock.tucked &&
    (timerDisplay === "always"
      ? true
      : timerDisplay === "hidden"
        ? false
        : hovered || pillFlashed || isDue);

  const triggerReaction = (kind: "happy" | "alert", durationMs = 1400) => {
    if (reactionTimerRef.current) window.clearTimeout(reactionTimerRef.current);
    setReaction(kind);
    reactionTimerRef.current = window.setTimeout(() => {
      setReaction("none");
    }, durationMs);
  };

  const flashPill = (durationMs = 2200) => {
    if (timerDisplay !== "hover") return;
    if (pillFlashTimerRef.current) window.clearTimeout(pillFlashTimerRef.current);
    setPillFlashed(true);
    pillFlashTimerRef.current = window.setTimeout(() => {
      setPillFlashed(false);
    }, durationMs);
  };

  const handleMouseEnter = () => {
    setHovered(true);
    invoke("pet_pointer_enter").catch(() => {});
  };

  const handleMouseLeave = () => {
    dragStartRef.current = null;
    setHovered(false);
    invoke("pet_pointer_leave").catch(() => {});
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("[data-no-drag]")) return;
    dragStartRef.current = { x: e.screenX, y: e.screenY };
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!dragStartRef.current || e.buttons !== 1) return;
    const dx = e.screenX - dragStartRef.current.x;
    const dy = e.screenY - dragStartRef.current.y;
    if (Math.hypot(dx, dy) > 5) {
      dragStartRef.current = null;
      if (dblClickTimerRef.current) {
        window.clearTimeout(dblClickTimerRef.current);
        dblClickTimerRef.current = null;
      }
      invoke("pet_drag_start")
        .then(() => getCurrentWindow().startDragging())
        .catch(() => {});
    }
  };

  const handleMouseUp = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0 || !dragStartRef.current) return;
    dragStartRef.current = null;

    const now = Date.now();
    rapidClicksRef.current = rapidClicksRef.current.filter((t) => now - t <= 2500);
    rapidClicksRef.current.push(now);

    if (e.detail >= 3) {
      if (dblClickTimerRef.current) {
        window.clearTimeout(dblClickTimerRef.current);
        dblClickTimerRef.current = null;
      }
      if (rapidClicksRef.current.length >= 5) {
        rapidClicksRef.current = [];
        triggerReaction("alert", 1400);
        flashPill(2200);
      } else {
        triggerReaction("happy", 1400);
      }
      return;
    }

    if (e.detail === 2) {
      if (dblClickTimerRef.current) {
        window.clearTimeout(dblClickTimerRef.current);
      }
      dblClickTimerRef.current = window.setTimeout(() => {
        dblClickTimerRef.current = null;
        invoke("toggle_stand_sit").catch(console.error);
        flashPill(2000);
      }, 210);
      return;
    }

    triggerReaction("happy", 1400);
    flashPill(2200);
  };

  const handleContextMenu = (e: React.MouseEvent<HTMLDivElement>) => {
    e.preventDefault();
    invoke("popup_minibar_menu").catch(console.error);
  };

  const stageTransform =
    dock.tucked && dock.edge === "right"
      ? "translateX(80px)"
      : dock.tucked && dock.edge === "left"
        ? "translateX(-80px)"
        : "translateX(0px)";

  const stageHorizontalStyle: React.CSSProperties =
    dock.edge === "right" ? { right: 26 } : { left: 26 };

  return (
    <div
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      onContextMenu={handleContextMenu}
      title={m.petTooltip(statusSummary, snap.shortcutLabel)}
      style={{
        position: "relative",
        width: "100vw",
        height: "100vh",
        overflow: "hidden",
        background: "transparent",
        cursor: dock.dragging ? "grabbing" : "default",
      }}
    >
      {/* Pet Sprite Stage */}
      <div
        className="pet-stage"
        style={{
          position: "absolute",
          top: 4,
          width: 96,
          height: 96,
          transform: stageTransform,
          pointerEvents: "none",
          ...stageHorizontalStyle,
        }}
      >
        <SpriteCanvas
          sheet={sheet}
          row={row}
          fps={fps}
          size={96}
          flipX={dock.tucked && dock.edge === "right"}
          paused={!petVisible}
        />

        {/* Subtle edge-peek status indicator dot when tucked */}
        {dock.tucked && (
          <span
            aria-hidden="true"
            className={isDue ? "banner-pulse-dot" : undefined}
            style={{
              position: "absolute",
              top: 10,
              ...(dock.edge === "right" ? { left: 4 } : { right: 4 }),
              width: 6,
              height: 6,
              borderRadius: "9999px",
              backgroundColor: vis.dotColor,
              boxShadow: vis.dotHalo ? "var(--dot-halo)" : "none",
            }}
          />
        )}
      </div>

      {/* Minimal Linear Timing Pill (shown on hover, prompt, or click flash) */}
      <button
        type="button"
        tabIndex={-1}
        aria-hidden={!showPill}
        data-no-drag
        className="pet-pill"
        onClick={(e) => {
          e.stopPropagation();
          invoke("popup_minibar_menu").catch(console.error);
        }}
        title={m.menuTooltip}
        style={{
          position: "absolute",
          left: "50%",
          bottom: 4,
          transform: showPill
            ? "translate(-50%, 0px)"
            : "translate(-50%, 4px)",
          opacity: showPill ? 1 : 0,
          pointerEvents: showPill ? "auto" : "none",
          display: "inline-flex",
          alignItems: "center",
          gap: 6,
          height: 26,
          padding: "0 9px",
          maxWidth: 144,
          borderRadius: "var(--rounded-pill)",
          background: "var(--pet-pill-bg)",
          border: `1px solid ${
            vis.accentBorder
              ? "var(--pet-pill-border-accent)"
              : "var(--pet-pill-border)"
          }`,
          boxShadow: "var(--pet-pill-shadow)",
          overflow: "hidden",
        }}
      >
        <span
          aria-hidden="true"
          className={isDue ? "banner-pulse-dot" : undefined}
          style={{
            width: 6,
            height: 6,
            borderRadius: "9999px",
            backgroundColor: vis.dotColor,
            boxShadow: vis.dotHalo ? "var(--dot-halo)" : "none",
            flexShrink: 0,
          }}
        />
        <span
          className="tabular"
          style={{
            fontSize: 11.5,
            fontWeight: 500,
            color: "var(--ink)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
        >
          {(() => {
            if (!vis.clock) return vis.label;
            if (
              snap.phase === "suspended" &&
              snap.suspendRemainingSecs >= 3600
            ) {
              const hrs = Math.max(
                1,
                Math.floor(snap.suspendRemainingSecs / 3600)
              );
              const concise =
                snap.settings.language === "zh" ? `${hrs} 小时` : `${hrs}h`;
              return `${vis.label} · ${concise}`;
            }
            return `${vis.label} · ${vis.clock}`;
          })()}
        </span>

        {vis.progress > 0 && (
          <span
            aria-hidden="true"
            style={{
              position: "absolute",
              left: 11,
              right: 11,
              bottom: 0,
              height: 1.5,
              pointerEvents: "none",
            }}
          >
            <span
              className="pet-pill-progress"
              style={{
                width: `${Math.round(vis.progress * 100)}%`,
                background: vis.progressColor,
              }}
            />
          </span>
        )}
      </button>
    </div>
  );
}
