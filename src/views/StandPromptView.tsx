import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { X } from "lucide-react";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { getMessages } from "../i18n";

export function StandPromptView() {
  const snap = useAppState();
  const sheet = usePetSprite(snap?.settings.useCustomPet ?? false);
  const [showSeq, setShowSeq] = useState(0);
  const [nudging, setNudging] = useState(false);
  const [petPatted, setPetPatted] = useState(false);
  const patTimerRef = useRef<number | null>(null);

  const isPreview = snap?.promptPreview ?? false;
  const isSitMode =
    !isPreview && snap?.phase === "standing" && (snap?.sitPrompted ?? false);

  useEffect(() => {
    const unlistenPromise = listen("prompt-show", () => {
      setNudging(false);
      setPetPatted(false);
      setShowSeq((n) => n + 1);
      (document.activeElement as HTMLElement | null)?.blur();
    });
    return () => {
      unlistenPromise.then((u) => u());
      if (patTimerRef.current) window.clearTimeout(patTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (isPreview) return;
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
  }, [isPreview, showSeq]);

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

  const lang = snap?.settings.language ?? "zh";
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
    patTimerRef.current = window.setTimeout(() => {
      setPetPatted(false);
    }, 900);
  };

  const showPet = snap?.settings.showMiniBar !== false;
  const subtitle = isPreview
    ? m.subtitlePreview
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
      style={{
        width: "100vw",
        height: "100vh",
        padding: "12px 14px",
        borderRadius: 18,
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
          <SpriteCanvas
            sheet={sheet}
            row={petPatted ? 1 : isSitMode ? 2 : 5}
            fps={9}
            size={64}
          />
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
              <X size={13} strokeWidth={1.9} />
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
              ? m.closePreview
              : isSitMode
                ? m.standMoreFive
                : m.deferFive}
          </button>

          {!isPreview && !isSitMode && (
            <button
              type="button"
              className="ghost-link"
              style={{
                marginLeft: "auto",
                fontSize: 11,
                color: "var(--ink-tertiary)",
                whiteSpace: "nowrap",
              }}
              onClick={() =>
                invoke("suspend_minutes", { minutes: 60 }).catch(console.error)
              }
            >
              {m.quietOneHour}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
