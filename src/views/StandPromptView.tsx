import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { X } from "@phosphor-icons/react";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { fallbackLanguage, getMessages } from "../i18n";

export function StandPromptView() {
  const snap = useAppState();
  const sheet = usePetSprite(
    snap?.settings.petPreset ?? "default",
    snap?.settings.useCustomPet ?? false
  );
  const [showSeq, setShowSeq] = useState(0);
  const [visible, setVisible] = useState(false);
  const [nudging, setNudging] = useState(false);
  const [petPatted, setPetPatted] = useState(false);
  const [hovered, setHovered] = useState(false);
  const patTimerRef = useRef<number | null>(null);
  const patBoxRef = useRef<HTMLDivElement | null>(null);
  const hoveredRef = useRef(false);

  const isPreview = snap?.promptPreview ?? false;
  const isSitMode =
    !isPreview && snap?.phase === "standing" && (snap?.sitPrompted ?? false);
  const isWin = snap?.platform === "windows";

  const setHoverState = useCallback((next: boolean, notifyBackend: boolean) => {
    if (hoveredRef.current === next) return;
    hoveredRef.current = next;
    setHovered(next);
    if (notifyBackend) {
      invoke("set_prompt_hovered", { hovered: next }).catch(() => {});
    }
  }, []);

  useEffect(() => {
    const unlistenShow = listen("prompt-show", () => {
      setVisible(true);
      setNudging(false);
      setPetPatted(false);
      patBoxRef.current?.classList.remove("pet-pat-bounce");
      hoveredRef.current = false;
      setHovered(false);
      setShowSeq((n) => n + 1);
      (document.activeElement as HTMLElement | null)?.blur();
    });
    const unlistenHide = listen("prompt-hide", () => {
      setVisible(false);
      setNudging(false);
      if (hoveredRef.current) {
        hoveredRef.current = false;
        setHovered(false);
      }
    });
    return () => {
      unlistenShow.then((u) => u());
      unlistenHide.then((u) => u());
      if (patTimerRef.current) window.clearTimeout(patTimerRef.current);
      if (hoveredRef.current) {
        hoveredRef.current = false;
        invoke("set_prompt_hovered", { hovered: false }).catch(() => {});
      }
    };
  }, []);

  useEffect(() => {
    if (
      snap &&
      !snap.promptPreview &&
      snap.phase !== "prompted" &&
      !(snap.phase === "standing" && snap.sitPrompted)
    ) {
      setVisible(false);
    }
  }, [snap]);

  // Periodic gentle pet nudge every 15s (paused when hidden, in preview, or while hovered)
  useEffect(() => {
    if (!visible || isPreview || hovered) {
      setNudging(false);
      return;
    }
    let resetTimer: number | null = null;
    const interval = window.setInterval(() => {
      setNudging(true);
      if (resetTimer) window.clearTimeout(resetTimer);
      resetTimer = window.setTimeout(() => {
        setNudging(false);
      }, 480);
    }, 15000);

    return () => {
      window.clearInterval(interval);
      if (resetTimer) window.clearTimeout(resetTimer);
    };
  }, [visible, isPreview, hovered, showSeq]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        invoke("dismiss_prompt_card").catch(console.error);
      } else if (e.key === "Enter") {
        if (document.activeElement instanceof HTMLButtonElement) return;
        e.preventDefault();
        if (isPreview) {
          invoke("dismiss_prompt_card").catch(console.error);
        } else if (isSitMode) {
          invoke("confirm_sit_down").catch(console.error);
        } else {
          invoke("start_standing").catch(console.error);
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isPreview, isSitMode]);

  const lang = snap?.settings.language ?? fallbackLanguage();
  const m = getMessages(lang).prompt;
  const sitClock = snap?.workClock ?? "50:00";
  const standClock = snap?.standClock ?? "10:00";
  const overtimeSecs = snap
    ? Math.max(0, snap.workElapsedSecs - snap.workTargetSecs)
    : 0;

  const dismiss = () => invoke("dismiss_prompt_card").catch(console.error);
  const triggerPat = () => {
    if (patTimerRef.current) window.clearTimeout(patTimerRef.current);
    setPetPatted(true);
    const box = patBoxRef.current;
    if (box) {
      box.classList.remove("pet-pat-bounce");
      void box.offsetWidth;
      box.classList.add("pet-pat-bounce");
    }
    patTimerRef.current = window.setTimeout(() => {
      setPetPatted(false);
    }, 900);
  };

  const handleMouseEnter = () => {
    setHoverState(true, !isPreview);
  };

  const handleMouseMove = () => {
    // Handle case where banner appears directly underneath a stationary cursor
    if (!hoveredRef.current) {
      setHoverState(true, !isPreview);
    }
  };

  const handleMouseLeave = () => {
    setHoverState(false, !isPreview);
  };

  const showPet = snap?.settings.showMiniBar !== false;
  const dismissRatio =
    !isPreview && typeof snap?.promptAutoDismissRatio === "number"
      ? Math.max(0, Math.min(1, snap.promptAutoDismissRatio))
      : null;
  const isCountdownPaused = hovered || (snap?.promptHovered ?? false);
  const subtitle = isPreview
    ? isWin
      ? m.subtitlePreviewWin
      : m.subtitlePreview
    : isSitMode
      ? m.sitSubtitle
      : m.subtitleLive;
  const metaClock = isSitMode
    ? standClock
    : overtimeSecs >= 5
      ? `${sitClock} +${snap?.overtimeClock ?? "00:00"}`
      : sitClock;

  return (
    <div
      key={showSeq}
      className="banner-enter"
      onMouseEnter={handleMouseEnter}
      onMouseMove={handleMouseMove}
      onMouseLeave={handleMouseLeave}
      style={{
        position: "relative",
        width: "100vw",
        height: "100vh",
        padding: showPet ? "12px 14px" : "12px 16px",
        borderRadius: "var(--overlay-radius-prompt)",
        background: "var(--glass-surface-bg)",
        border: "1px solid var(--glass-surface-border)",
        boxShadow: "var(--glass-surface-highlight)",
        display: "flex",
        alignItems: "center",
        gap: 12,
        overflow: "hidden",
      }}
    >
      {showPet && (
        <div
          onClick={triggerPat}
          className={nudging ? "banner-nudging" : undefined}
          style={{
            width: 64,
            height: 64,
            flexShrink: 0,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            background: "transparent",
            cursor: "pointer",
          }}
        >
          <div
            ref={patBoxRef}
            onAnimationEnd={(e) => {
              e.currentTarget.classList.remove("pet-pat-bounce");
            }}
            style={{
              width: 64,
              height: 64,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
            }}
          >
            <SpriteCanvas
              sheet={sheet}
              row={petPatted ? 1 : isSitMode ? 2 : 5}
              fps={9}
              size={64}
              paused={!visible}
            />
          </div>
        </div>
      )}

      <div
        style={{
          flex: 1,
          minWidth: 0,
          display: "flex",
          flexDirection: "column",
          justifyContent: "center",
        }}
      >
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 8,
          }}
        >
          <div
            style={{
              fontSize: 13.5,
              fontWeight: 600,
              letterSpacing: "-0.2px",
              color: "var(--ink)",
              lineHeight: 1.25,
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
            }}
          >
            {isSitMode ? m.sitTitle : m.title}
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 6,
              flexShrink: 0,
            }}
          >
            {isPreview ? (
              <span
                style={{
                  fontSize: 11,
                  color: "var(--ink-tertiary)",
                  lineHeight: 1.2,
                }}
              >
                {m.previewBadge}
              </span>
            ) : (
              <span
                className="tabular"
                style={{
                  fontSize: 11.5,
                  fontWeight: 500,
                  color: isSitMode
                    ? "var(--semantic-success)"
                    : "var(--ink-subtle)",
                  lineHeight: 1.2,
                }}
              >
                {metaClock}
              </span>
            )}

            <button
              type="button"
              tabIndex={-1}
              className="glass-close-btn"
              title={isPreview ? m.closePreview : m.dismissTooltip}
              aria-label={isPreview ? m.closePreview : m.dismissTooltip}
              onClick={dismiss}
            >
              <X size={12.5} weight="bold" />
            </button>
          </div>
        </div>

        <div
          style={{
            marginTop: 2,
            fontSize: 12,
            color: "var(--ink-subtle)",
            lineHeight: 1.35,
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
          title={subtitle}
        >
          {subtitle}
        </div>

        <div
          style={{
            marginTop: 9,
            display: "flex",
            alignItems: "center",
            gap: 7,
          }}
        >
          <button
            type="button"
            className={isSitMode ? "glass-btn-success" : "glass-btn-primary"}
            onClick={() =>
              isPreview
                ? dismiss()
                : isSitMode
                  ? invoke("confirm_sit_down").catch(console.error)
                  : invoke("start_standing").catch(console.error)
            }
          >
            {isSitMode ? m.sitNow : m.standNow}
          </button>

          <button
            type="button"
            className="glass-btn-secondary"
            title={
              !isPreview && !isSitMode
                ? m.autoDeferHint
                : isSitMode
                  ? m.sitAutoHideHint
                  : undefined
            }
            onClick={() =>
              isPreview
                ? dismiss()
                : isSitMode
                  ? invoke("stand_more", { minutes: 5 }).catch(console.error)
                  : invoke("extend_sitting", { minutes: 5 }).catch(console.error)
            }
          >
            {isPreview
              ? isSitMode
                ? m.standMoreFive
                : m.deferFive
              : isSitMode
                ? m.standMoreFive
                : m.deferFive}
          </button>

          {!isSitMode && (
            <button
              type="button"
              className="ghost-link"
              style={{
                marginLeft: "auto",
                fontSize: 11,
                color: "var(--ink-subtle)",
                padding: "2px 4px",
                whiteSpace: "nowrap",
              }}
              onClick={() =>
                isPreview
                  ? dismiss()
                  : invoke("suspend_minutes", { minutes: 60 }).catch(
                      console.error
                    )
              }
            >
              {m.quietOneHour}
            </button>
          )}
        </div>
      </div>

      {dismissRatio !== null && (
        <span
          aria-hidden="true"
          style={{
            position: "absolute",
            left: "var(--overlay-radius-prompt)",
            right: "var(--overlay-radius-prompt)",
            bottom: 0,
            height: 1.5,
            borderRadius: "var(--rounded-pill)",
            background: "var(--prompt-progress-track)",
            overflow: "hidden",
            pointerEvents: "none",
          }}
        >
          <span
            key={`${showSeq}-${isSitMode ? "sit" : "stand"}`}
            className={`prompt-progress-bar${isCountdownPaused ? " is-paused" : ""}`}
            style={{
              transform: `scaleX(${dismissRatio})`,
              background: isSitMode
                ? "var(--prompt-progress-fill-sit)"
                : "var(--prompt-progress-fill)",
            }}
          />
        </span>
      )}
    </div>
  );
}
