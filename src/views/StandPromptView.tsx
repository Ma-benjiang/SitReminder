import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { X } from "lucide-react";
import { useAppState } from "../hooks/useAppState";
import { getMessages } from "../i18n";

export function StandPromptView() {
  const snap = useAppState();
  const [showSeq, setShowSeq] = useState(0);
  const isPreview = snap?.promptPreview ?? false;
  const isSitMode =
    !isPreview && snap?.phase === "standing" && (snap?.sitPrompted ?? false);

  useEffect(() => {
    const unlistenPromise = listen("prompt-show", () => {
      setShowSeq((n) => n + 1);
    });
    return () => {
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

  return (
    <div
      key={showSeq}
      className="overlay-enter"
      style={{
        width: "100vw",
        height: "100vh",
        padding: "12px 15px 12px",
        background: "var(--overlay-card-bg)",
        border: "1px solid var(--overlay-border-strong)",
        borderRadius: "var(--rounded-lg)",
        boxShadow: "var(--overlay-highlight)",
        display: "flex",
        flexDirection: "column",
        justifyContent: "space-between",
      }}
    >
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

        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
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
            fontSize: 12,
            color: "var(--ink-subtle)",
            lineHeight: 1.4,
          }}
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
    </div>
  );
}
