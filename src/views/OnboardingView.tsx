import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  ArrowRight,
  BellRinging,
  Check,
  Eye,
  Globe,
  Keyboard,
  Monitor,
} from "@phosphor-icons/react";
import {
  Divider,
  RhythmPresetPicker,
  ToggleRow,
} from "../components/FormRows";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { fallbackLanguage, getMessages } from "../i18n";
import type { SettingsData, UiSnapshot } from "../types";
import { PET_PRESETS } from "../utils/petPresets";

export function OnboardingView({
  onBackToMain,
  snap: providedSnap,
}: {
  onBackToMain?: () => void;
  snap?: UiSnapshot | null;
}) {
  const snap = useAppState(providedSnap);
  const sheet = usePetSprite(
    snap?.settings.petPreset ?? "default",
    snap?.settings.useCustomPet ?? false
  );
  const [step, setStep] = useState<1 | 2>(1);

  const onboardingCompleted = snap?.onboardingCompleted ?? false;
  const finish = useCallback(() => {
    const isRevisit = onboardingCompleted;
    invoke("complete_onboarding")
      .then(() => {
        if (isRevisit) {
          onBackToMain?.();
        }
      })
      .catch(console.error);
  }, [onboardingCompleted, onBackToMain]);

  useEffect(() => {
    if (!snap) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey) return;
      const active = document.activeElement as HTMLElement | null;
      const isInteractive = Boolean(
        active &&
          (active.matches("button, a, input, select, textarea") ||
            active.closest(
              '[role="spinbutton"], [role="radiogroup"], [role="switch"]'
            ))
      );

      if (e.key === "Enter") {
        if (isInteractive) return;
        e.preventDefault();
        if (step === 1) {
          setStep(2);
        } else {
          finish();
        }
      } else if (e.key === "ArrowRight") {
        if (isInteractive) return;
        if (step === 1) {
          e.preventDefault();
          setStep(2);
        }
      } else if (e.key === "ArrowLeft") {
        if (isInteractive) return;
        if (step === 2) {
          e.preventDefault();
          setStep(1);
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [snap, step, finish]);

  if (!snap) {
    return (
      <div className="app-shell">
        <div style={{ padding: 24, color: "var(--ink-subtle)" }}>
          {getMessages(fallbackLanguage()).loadingSettings}
        </div>
      </div>
    );
  }

  const lang = snap.settings.language;
  const all = getMessages(lang);
  const m = all.onboarding;
  const s = all.settings;

  const updateSettings = (patch: Partial<SettingsData>) => {
    const next: SettingsData = { ...snap.settings, ...patch };
    invoke("update_settings", { settings: next }).catch(console.error);
  };

  const isMac = snap.platform === "macos";

  return (
    <div className="app-shell">
      {/* Sticky Top Progress Bar */}
      <div className="app-topbar">
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          <div style={{ display: "flex", gap: 4 }}>
            {[1, 2].map((idx) => (
              <span
                key={idx}
                className="onboarding-step-bar"
                style={{
                  background:
                    idx <= step ? "var(--primary)" : "var(--hairline-strong)",
                }}
              />
            ))}
          </div>
          <span className="eyebrow tabular">{m.stepLabel(step, 2)}</span>
        </div>

        <div style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
          <button
            type="button"
            className="btn-secondary"
            style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
            onClick={() =>
              updateSettings({ language: lang === "zh" ? "en" : "zh" })
            }
          >
            <Globe size={13} weight="regular" />
            <span>{lang === "zh" ? "EN" : "中文"}</span>
          </button>

          {snap.onboardingCompleted && onBackToMain && (
            <button
              type="button"
              className="btn-secondary"
              style={{ height: 26, padding: "0 10px", fontSize: 11.5 }}
              onClick={finish}
            >
              <ArrowLeft size={13} weight="bold" />
              <span>{m.backToMain}</span>
            </button>
          )}
        </div>
      </div>

      {/* Scrollable Main Step Content */}
      <div key={step} className="app-scroll panel-enter">
        <div
          className="page-body"
          style={{ paddingTop: 20, paddingBottom: 20, gap: 16 }}
        >
          {step === 1 && (
            <>
              <div>
                <div className="eyebrow">{m.step1Eyebrow}</div>
                <div
                  style={{
                    marginTop: 2,
                    fontSize: 19,
                    fontWeight: 600,
                    letterSpacing: "-0.35px",
                    color: "var(--ink)",
                  }}
                >
                  {m.step1Title}
                </div>
                <div
                  style={{
                    marginTop: 4,
                    fontSize: 12.5,
                    color: "var(--ink-subtle)",
                    lineHeight: 1.45,
                  }}
                >
                  {m.step1Subtitle}
                </div>
              </div>

              {/* Card 1: Recommended Rhythm Presets */}
              <div className="card" style={{ overflow: "hidden" }}>
                <div style={{ padding: "12px 14px" }}>
                  <RhythmPresetPicker
                    workMinutes={snap.settings.workMinutes}
                    standMinutes={snap.settings.standMinutes}
                    ariaLabel={s.rhythmPickerAria}
                    recommendedTag={s.rhythmRecommendedTag}
                    labels={s.rhythmPresets}
                    pairLabel={s.rhythmPairLabel}
                    onSelect={(preset) =>
                      updateSettings({
                        workMinutes: preset.workMinutes,
                        standMinutes: preset.standMinutes,
                        idlePauseMinutes: preset.idlePauseMinutes,
                      })
                    }
                  />
                </div>
                <Divider />
                <div
                  style={{
                    padding: "9px 14px",
                    background: "var(--surface-2)",
                    fontSize: 11.5,
                    color: "var(--ink-subtle)",
                    lineHeight: 1.45,
                  }}
                >
                  {m.recommendedIncluded}
                </div>
              </div>

              {/* Card 2: Desktop Pet Quick Picker */}
              <div className="card" style={{ overflow: "hidden" }}>
                <ToggleRow
                  label={s.showMiniBarLabel}
                  description={s.showMiniBarDesc}
                  leading={
                    <div
                      style={{
                        width: 34,
                        height: 34,
                        borderRadius: "var(--rounded-md)",
                        background: "var(--surface-2)",
                        border: "1px solid var(--hairline)",
                        display: "inline-flex",
                        alignItems: "center",
                        justifyContent: "center",
                        flexShrink: 0,
                      }}
                    >
                      <SpriteCanvas
                        sheet={sheet}
                        row={4}
                        fps={6}
                        size={30}
                        paused={step !== 1}
                      />
                    </div>
                  }
                  checked={snap.settings.showMiniBar}
                  onChange={(checked) =>
                    updateSettings({ showMiniBar: checked })
                  }
                />
                {snap.settings.showMiniBar && (
                  <>
                    <Divider />
                    <div
                      role="radiogroup"
                      aria-label={m.petSectionLabel}
                      style={{
                        padding: "10px 14px 12px",
                        display: "grid",
                        gridTemplateColumns: "repeat(7, minmax(0, 1fr))",
                        gap: 6,
                      }}
                    >
                      {PET_PRESETS.map((preset) => {
                        const active =
                          !snap.settings.useCustomPet &&
                          snap.settings.petPreset === preset.id;
                        const label =
                          lang === "en" ? preset.labelEn : preset.labelZh;
                        return (
                          <button
                            key={preset.id}
                            type="button"
                            role="radio"
                            aria-checked={active}
                            className={`pet-preset-btn${active ? " is-active" : ""}`}
                            style={{ padding: "6px 2px 5px", gap: 4 }}
                            onClick={() =>
                              updateSettings({
                                petPreset: preset.id,
                                useCustomPet: false,
                              })
                            }
                          >
                            <span
                              aria-hidden="true"
                              className="pet-thumb"
                              style={{
                                width: 30,
                                height: 30,
                                backgroundImage: `url(${preset.url})`,
                              }}
                            />
                            <span
                              style={{
                                fontSize: 10,
                                fontWeight: active ? 500 : 400,
                                maxWidth: "100%",
                                overflow: "hidden",
                                textOverflow: "ellipsis",
                                whiteSpace: "nowrap",
                              }}
                            >
                              {label}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  </>
                )}
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <div>
                <div className="eyebrow">{m.step2Eyebrow}</div>
                <div
                  style={{
                    marginTop: 2,
                    fontSize: 19,
                    fontWeight: 600,
                    letterSpacing: "-0.35px",
                    color: "var(--ink)",
                  }}
                >
                  {m.step2Title}
                </div>
                <div
                  style={{
                    marginTop: 4,
                    fontSize: 12.5,
                    color: "var(--ink-subtle)",
                    lineHeight: 1.45,
                  }}
                >
                  {m.step2Subtitle}
                </div>
              </div>

              {/* Preview Card */}
              <div
                className="card"
                style={{
                  padding: "12px 14px",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 12,
                }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <BellRinging
                    size={16}
                    weight="duotone"
                    style={{ color: "var(--primary)", flexShrink: 0 }}
                  />
                  <div>
                    <div
                      style={{
                        fontSize: 13,
                        fontWeight: 500,
                        color: "var(--ink)",
                      }}
                    >
                      {m.previewCardTitle}
                    </div>
                    <div
                      style={{
                        marginTop: 1,
                        fontSize: 11.5,
                        color: "var(--ink-subtle)",
                      }}
                    >
                      {m.previewCardDesc}
                    </div>
                  </div>
                </div>

                <button
                  type="button"
                  className="btn-secondary"
                  style={{
                    height: 28,
                    padding: "0 11px",
                    fontSize: 12,
                    flexShrink: 0,
                  }}
                  onClick={() =>
                    invoke("trigger_test_prompt").catch(console.error)
                  }
                >
                  <Eye size={13.5} weight="regular" />
                  <span>{s.previewButton}</span>
                </button>
              </div>

              {/* Quick Controls Tip Card */}
              <div className="card" style={{ overflow: "hidden" }}>
                <div
                  style={{
                    padding: "11px 14px",
                    display: "flex",
                    alignItems: "flex-start",
                    justifyContent: "space-between",
                    gap: 12,
                  }}
                >
                  <div style={{ display: "flex", gap: 10 }}>
                    <Keyboard
                      size={15}
                      weight="duotone"
                      style={{
                        color: "var(--primary)",
                        marginTop: 2,
                        flexShrink: 0,
                      }}
                    />
                    <div>
                      <div
                        style={{
                          fontSize: 13,
                          fontWeight: 500,
                          color: "var(--ink)",
                        }}
                      >
                        {m.shortcutCardTitle}
                      </div>
                      <div
                        style={{
                          marginTop: 2,
                          fontSize: 11.5,
                          color: "var(--ink-subtle)",
                          lineHeight: 1.4,
                        }}
                      >
                        {m.shortcutCardDesc(snap.shortcutLabel)}
                      </div>
                    </div>
                  </div>
                  <kbd
                    className="kbd-chip"
                    style={{ flexShrink: 0, padding: "2px 7px" }}
                  >
                    {snap.shortcutLabel}
                  </kbd>
                </div>
                <Divider />
                <div
                  style={{
                    padding: "11px 14px",
                    display: "flex",
                    alignItems: "flex-start",
                    gap: 10,
                  }}
                >
                  <Monitor
                    size={15}
                    weight="duotone"
                    style={{
                      color: "var(--primary)",
                      marginTop: 2,
                      flexShrink: 0,
                    }}
                  />
                  <div>
                    <div
                      style={{
                        fontSize: 13,
                        fontWeight: 500,
                        color: "var(--ink)",
                      }}
                    >
                      {isMac ? m.trayCardTitleMac : m.trayCardTitleWin}
                    </div>
                    <div
                      style={{
                        marginTop: 2,
                        fontSize: 11.5,
                        color: "var(--ink-subtle)",
                        lineHeight: 1.4,
                      }}
                    >
                      {isMac ? m.trayCardDescMac : m.trayCardDescWin}
                    </div>
                  </div>
                </div>
              </div>

              {/* Autostart toggle (default OFF) */}
              <div className="card" style={{ overflow: "hidden" }}>
                <ToggleRow
                  label={s.autostartLabel}
                  checked={snap.launchAtLogin}
                  onChange={() =>
                    invoke("toggle_autostart").catch(console.error)
                  }
                />
              </div>
            </>
          )}
        </div>
      </div>

      {/* Sticky Bottom Action Footer */}
      <div className="app-footer">
        {step === 1 ? (
          snap.onboardingCompleted ? (
            <span />
          ) : (
            <button
              type="button"
              className="ghost-link"
              onClick={finish}
              style={{ fontSize: 12.5, padding: "6px 4px" }}
            >
              {m.skip}
            </button>
          )
        ) : (
          <button
            type="button"
            className="btn-secondary"
            onClick={() => setStep(1)}
          >
            {m.back}
          </button>
        )}

        {step === 1 ? (
          <button
            type="button"
            className="btn-primary"
            onClick={() => setStep(2)}
          >
            <span>{m.next}</span>
            <ArrowRight size={13.5} weight="bold" />
          </button>
        ) : (
          <button type="button" className="btn-primary" onClick={finish}>
            <Check size={13.5} weight="bold" />
            <span>
              {snap.onboardingCompleted ? m.doneRevisit : m.startNow}
            </span>
          </button>
        )}
      </div>
    </div>
  );
}
