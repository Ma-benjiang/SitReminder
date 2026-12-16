import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { X } from "lucide-react";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { getMessages } from "../i18n";
import type { PromptPlacement } from "../types";

export function StandPromptView() {
  const snap = useAppState();
  const sheet = usePetSprite(snap?.settings.useCustomPet ?? false);
  const [showSeq, setShowSeq] = useState(0);
  const [placement, setPlacement] = useState<PromptPlacement>({
    mode: "standalone",
    tailY: 74,
  });

  const isPreview = snap?.promptPreview ?? false;
  const isSitMode =
    !isPreview && snap?.phase === "standing" && (snap?.sitPrompted ?? false);

  useEffect(() => {
    let active = true;
    invoke<PromptPlacement>("get_prompt_placement")
      .then((pl) => {
        if (active && pl) setPlacement(pl);
      })
      .catch(() => {});

    const unlistenPromise = listen<PromptPlacement | null>(
      "prompt-show",
      (event) => {
        if (!active) return;
        if (event.payload && typeof event.payload === "object") {
          setPlacement(event.payload);
        }
        setShowSeq((n) => n + 1);
      }
    );
    return () => {
      active = false;
      unlistenPromise.then((u) => u());
    };
  }, []);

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
  const badgeText = isPreview
    ? m.previewBadge
    : isSitMode
      ? m.stoodBadge(standClock)
      : overtimeSecs >= 5
        ? `${m.satBadge(sitClock)} · +${snap?.overtimeClock ?? "00:00"}`
        : m.satBadge(sitClock);

  const dismiss = () => invoke("dismiss_prompt_card").catch(console.error);

  const isBubbleLeft = placement.mode === "bubbleLeft";
  const isBubbleRight = placement.mode === "bubbleRight";
  const isStandalone = placement.mode === "standalone";
  const clampedTailY = Math.max(28, Math.min(120, placement.tailY));

  const enterClass = isBubbleLeft
    ? "bubble-enter-left"
    : isBubbleRight
      ? "bubble-enter-right"
      : "overlay-enter";

  const contentBody = (
    <>
      {/* Top eyebrow + timer badge + dismiss */}
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 8,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
          <span
            style={{
              width: 6,
              height: 6,
              borderRadius: "9999px",
              background: isSitMode
                ? "var(--semantic-success)"
                : "var(--primary)",
            }}
          />
          <span className="eyebrow">
            {isPreview
              ? m.eyebrowPreview
              : isSitMode
                ? m.sitEyebrow
                : m.eyebrowLive}
          </span>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 5 }}>
          <span className="status-badge tabular">{badgeText}</span>
          <button
            type="button"
            className="icon-btn"
            title={isPreview ? m.closePreview : m.dismissTooltip}
            aria-label={isPreview ? m.closePreview : m.dismissTooltip}
            onClick={dismiss}
            style={{ width: 22, height: 22 }}
          >
            <X size={13} strokeWidth={1.8} />
          </button>
        </div>
      </div>

      {/* Headline & subtitle */}
      <div>
        <div
          style={{
            fontSize: 15,
            fontWeight: 600,
            letterSpacing: "-0.2px",
            color: "var(--ink)",
            lineHeight: 1.3,
          }}
        >
          {isSitMode ? m.sitTitle : m.title}
        </div>
        <div
          style={{
            marginTop: 2,
            fontSize: 11.5,
            color: "var(--ink-subtle)",
            lineHeight: 1.38,
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
          title={
            isPreview
              ? m.subtitlePreview
              : isSitMode
                ? m.sitSubtitle
                : m.subtitleLive
          }
        >
          {isPreview
            ? m.subtitlePreview
            : isSitMode
              ? m.sitSubtitle
              : m.subtitleLive}
        </div>
      </div>

      {/* Actions + subtle footnote */}
      <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
        <div style={{ display: "flex", gap: 8 }}>
          <button
            type="button"
            className="btn-primary"
            style={{ flex: 1, height: 30 }}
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
            className="btn-secondary"
            style={{ flex: 1, height: 30 }}
            onClick={() =>
              isPreview
                ? dismiss()
                : isSitMode
                  ? invoke("stand_more", { minutes: 5 }).catch(console.error)
                  : invoke("extend_sitting", { minutes: 5 }).catch(
                      console.error
                    )
            }
          >
            {isPreview
              ? m.closePreview
              : isSitMode
                ? m.standMoreFive
                : m.deferFive}
          </button>
        </div>

        <div
          style={{
            fontSize: 10.5,
            color: "var(--ink-tertiary)",
            lineHeight: 1.2,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            gap: 6,
            whiteSpace: "nowrap",
          }}
        >
          {isPreview ? (
            <span>{m.previewHint}</span>
          ) : isSitMode ? (
            <span>{m.sitAutoHideHint}</span>
          ) : (
            <>
              <span>{m.autoDeferHint}</span>
              <span aria-hidden="true">·</span>
              <button
                type="button"
                className="ghost-link"
                style={{ fontSize: 10.5 }}
                onClick={() =>
                  invoke("suspend_minutes", { minutes: 60 }).catch(
                    console.error
                  )
                }
              >
                {m.quietOneHour}
              </button>
            </>
          )}
        </div>
      </div>
    </>
  );

  return (
    <div
      key={`${showSeq}-${placement.mode}`}
      className={enterClass}
      style={{
        width: "100vw",
        height: "100vh",
        position: "relative",
        paddingRight: isBubbleLeft ? 10 : 0,
        paddingLeft: isBubbleRight ? 10 : 0,
        background: "transparent",
      }}
    >
      <div
        style={{
          width: "100%",
          height: "100%",
          padding: isStandalone ? "12px 14px" : "12px 15px",
          background: "var(--overlay-card-bg)",
          border: "1px solid var(--overlay-border-strong)",
          borderRadius: "var(--rounded-lg)",
          boxShadow: "var(--overlay-highlight)",
          display: "flex",
          flexDirection: isStandalone ? "row" : "column",
          justifyContent: "space-between",
          gap: isStandalone ? 12 : 0,
        }}
      >
        {isStandalone ? (
          <>
            <div
              style={{
                width: 64,
                borderRadius: "var(--rounded-md)",
                background: "var(--surface-2)",
                border: "1px solid var(--hairline)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                flexShrink: 0,
              }}
            >
              <SpriteCanvas
                sheet={sheet}
                row={isSitMode ? 2 : 5}
                fps={9}
                size={56}
              />
            </div>
            <div
              style={{
                flex: 1,
                minWidth: 0,
                display: "flex",
                flexDirection: "column",
                justifyContent: "space-between",
              }}
            >
              {contentBody}
            </div>
          </>
        ) : (
          contentBody
        )}
      </div>

      {/* Speech-bubble tail pointing straight at the pet */}
      {(isBubbleLeft || isBubbleRight) && (
        <span
          aria-hidden="true"
          style={{
            position: "absolute",
            top: clampedTailY - 6,
            ...(isBubbleLeft ? { right: 4 } : { left: 4 }),
            width: 12,
            height: 12,
            transform: "rotate(45deg)",
            background: "var(--overlay-card-bg)",
            ...(isBubbleLeft
              ? {
                  borderTop: "1px solid var(--overlay-border-strong)",
                  borderRight: "1px solid var(--overlay-border-strong)",
                }
              : {
                  borderBottom: "1px solid var(--overlay-border-strong)",
                  borderLeft: "1px solid var(--overlay-border-strong)",
                }),
            pointerEvents: "none",
          }}
        />
      )}
    </div>
  );
}
