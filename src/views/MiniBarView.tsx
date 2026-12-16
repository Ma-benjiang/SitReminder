import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowUpFromLine, MoreHorizontal, Pause, Play } from "lucide-react";
import { useAppState } from "../hooks/useAppState";
import { getMessages } from "../i18n";
import type { UiSnapshot } from "../types";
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
      return "";
  }
}

export function MiniBarView() {
  const snap = useAppState();
  const dragStartRef = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    const clearDrag = () => {
      dragStartRef.current = null;
    };
    window.addEventListener("blur", clearDrag);
    return () => window.removeEventListener("blur", clearDrag);
  }, []);

  if (!snap) return null;

  const m = getMessages(snap.settings.language).miniBar;
  const vis = getPhaseIndicator(snap);
  const canStand =
    snap.phase === "working" ||
    snap.phase === "paused" ||
    snap.phase === "prompted";
  const canPause = snap.phase === "working" || snap.phase === "paused";
  const isStanding = snap.phase === "standing";
  const statusSummary = getStatusSummary(snap, vis);

  const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("[data-no-drag]")) return;
    dragStartRef.current = { x: e.screenX, y: e.screenY };
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!dragStartRef.current || e.buttons !== 1) return;
    const dx = e.screenX - dragStartRef.current.x;
    const dy = e.screenY - dragStartRef.current.y;
    if (Math.hypot(dx, dy) > 4) {
      dragStartRef.current = null;
      getCurrentWindow()
        .startDragging()
        .catch(() => {});
    }
  };

  const handleMouseUp = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0 || !dragStartRef.current) return;
    dragStartRef.current = null;
    // 主体点击统一打开菜单，避免站立时误触结束站立
    invoke("popup_minibar_menu").catch(console.error);
  };

  const handleMouseLeave = () => {
    dragStartRef.current = null;
  };

  const handleContextMenu = (e: React.MouseEvent<HTMLDivElement>) => {
    e.preventDefault();
    invoke("popup_minibar_menu").catch(console.error);
  };

  return (
    <div
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      onMouseLeave={handleMouseLeave}
      onContextMenu={handleContextMenu}
      title={m.bodyTooltip(statusSummary)}
      style={{
        position: "relative",
        width: "100vw",
        height: "100vh",
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "0 8px 0 13px",
        borderRadius: "var(--rounded-pill)",
        background: "var(--overlay-bg)",
        border: `1px solid ${
          vis.accentBorder
            ? "var(--overlay-border-strong)"
            : "var(--overlay-border)"
        }`,
        boxShadow: "var(--overlay-highlight)",
        overflow: "hidden",
        cursor: "default",
      }}
    >
      {/* Left status + timer */}
      <div
        style={{
          display: "flex",
          alignItems: "center",
          gap: 8,
          minWidth: 0,
          overflow: "hidden",
        }}
      >
        <span
          style={{
            width: 7,
            height: 7,
            borderRadius: "9999px",
            backgroundColor: vis.dotColor,
            boxShadow: vis.dotHalo ? "var(--dot-halo)" : "none",
            flexShrink: 0,
          }}
        />
        <span
          className="tabular"
          style={{
            fontSize: 12.5,
            fontWeight: 500,
            color: "var(--ink)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
        >
          {vis.clock ? `${vis.label} · ${vis.clock}` : vis.label}
        </span>
      </div>

      {/* Right compact controls */}
      <div
        data-no-drag
        style={{
          display: "flex",
          alignItems: "center",
          gap: 2,
          flexShrink: 0,
        }}
      >
        {canStand && (
          <IconBtn
            title={m.standUpTooltip(snap.shortcutLabel)}
            onClick={() => invoke("start_standing")}
          >
            <ArrowUpFromLine size={13} strokeWidth={1.8} />
          </IconBtn>
        )}

        {canPause && (
          <IconBtn
            title={snap.phase === "paused" ? m.resumeTooltip : m.pauseTooltip}
            onClick={() => invoke("toggle_pause")}
          >
            {snap.phase === "paused" ? (
              <Play size={12.5} strokeWidth={1.9} />
            ) : (
              <Pause size={12.5} strokeWidth={1.9} />
            )}
          </IconBtn>
        )}

        {isStanding && (
          <button
            type="button"
            className={snap.sitPrompted ? "pill-action-primary" : "pill-action"}
            title={m.sitDownTooltip(snap.shortcutLabel)}
            onClick={(e) => {
              e.stopPropagation();
              invoke("confirm_sit_down").catch(console.error);
            }}
          >
            {m.sitDownButton}
          </button>
        )}

        {snap.phase === "suspended" && (
          <IconBtn
            title={m.resumeDndTooltip}
            onClick={() => invoke("resume_suspension")}
          >
            <Play size={12.5} strokeWidth={1.9} />
          </IconBtn>
        )}

        {snap.phase === "idle" && (
          <IconBtn
            title={m.startTooltip}
            onClick={() => invoke("start_work")}
          >
            <Play size={12.5} strokeWidth={1.9} />
          </IconBtn>
        )}

        <IconBtn
          title={m.menuTooltip}
          onClick={() => invoke("popup_minibar_menu")}
        >
          <MoreHorizontal size={13.5} strokeWidth={1.8} />
        </IconBtn>
      </div>

      {/* Subtle 1.5px bottom progress line */}
      {vis.progress > 0 && (
        <div
          aria-hidden="true"
          style={{
            position: "absolute",
            left: 14,
            right: 14,
            bottom: 0,
            height: 1.5,
            background: "transparent",
            pointerEvents: "none",
          }}
        >
          <div
            style={{
              height: "100%",
              width: `${Math.round(vis.progress * 100)}%`,
              background: vis.progressColor,
              opacity: 0.72,
              borderRadius: 9999,
              transition: "width 400ms linear, background-color 200ms ease",
            }}
          />
        </div>
      )}
    </div>
  );
}

function IconBtn({
  title,
  onClick,
  children,
}: {
  title: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      className="icon-btn"
      title={title}
      onClick={(e) => {
        e.stopPropagation();
        onClick();
      }}
    >
      {children}
    </button>
  );
}
