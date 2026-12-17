import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  ArrowRight,
  BellRinging,
  Check,
  Clock,
  Eye,
  Globe,
  Keyboard,
  Monitor,
  PauseCircle,
  Sparkle,
} from "@phosphor-icons/react";
import {
  Divider,
  SegmentedRow,
  StepperRow,
  ToggleRow,
  themeOptions,
} from "../components/FormRows";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { fallbackLanguage, getMessages } from "../i18n";
import type { Language, SettingsData, ThemeMode, UiSnapshot } from "../types";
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
  const [step, setStep] = useState<1 | 2 | 3>(1);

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
        if (step < 3) {
          setStep((step + 1) as 2 | 3);
        } else {
          finish();
        }
      } else if (e.key === "ArrowRight") {
        if (isInteractive) return;
        if (step < 3) {
          e.preventDefault();
          setStep((step + 1) as 2 | 3);
        }
      } else if (e.key === "ArrowLeft") {
        if (isInteractive) return;
        if (step > 1) {
          e.preventDefault();
          setStep((step - 1) as 1 | 2);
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
  const isWin = snap.platform === "windows";

  return (
    <div className="app-shell">
      {/* Sticky Top Progress Bar */}
      <div className="app-topbar">
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          <div style={{ display: "flex", gap: 4 }}>
            {[1, 2, 3].map((idx) => (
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
          <span className="eyebrow tabular">{m.stepLabel(step, 3)}</span>
        </div>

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

      {/* Scrollable Main Step Content */}
      <div key={step} className="app-scroll panel-enter">
        <div
          className="page-body"
          style={{ paddingTop: 18, paddingBottom: 20 }}
        >
        {step === 1 && (
          <>
            <div>
              <div className="eyebrow">{m.step1Eyebrow}</div>
              <div
                style={{
                  marginTop: 2,
                  fontSize: 18,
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

            <div className="card" style={{ overflow: "hidden" }}>
              <SegmentedRow<Language>
                label={s.languageLabel}
                value={snap.settings.language}
                options={[
                  {
                    id: "zh",
                    label: s.languageZh,
                    icon: (active: boolean) => (
                      <Globe size={13} weight={active ? "fill" : "regular"} />
                    ),
                  },
                  { id: "en", label: s.languageEn },
                ]}
                onChange={(language) => updateSettings({ language })}
              />
              <Divider />
              <SegmentedRow<ThemeMode>
                label={s.themeLabel}
                value={snap.settings.theme}
                options={themeOptions(s)}
                onChange={(theme) => updateSettings({ theme })}
              />
            </div>

            <div style={{ display: "flex", flexDirection: "column", gap: 9 }}>
              {m.principles.map((item, idx) => {
                const Icon =
                  idx === 0 ? Clock : idx === 1 ? PauseCircle : Sparkle;
                return (
                  <div
                    key={item.title}
                    className="card"
                    style={{
                      padding: "11px 14px",
                      display: "flex",
                      alignItems: "flex-start",
                      gap: 11,
                    }}
                  >
                    <div
                      style={{
                        width: 26,
                        height: 26,
                        borderRadius: "var(--rounded-sm)",
                        background: "var(--surface-2)",
                        border: "1px solid var(--hairline)",
                        display: "inline-flex",
                        alignItems: "center",
                        justifyContent: "center",
                        color: "var(--primary)",
                        flexShrink: 0,
                        marginTop: 1,
                      }}
                    >
                      <Icon size={15} weight="duotone" />
                    </div>
                    <div style={{ minWidth: 0 }}>
                      <div
                        style={{
                          fontSize: 13,
                          fontWeight: 500,
                          color: "var(--ink)",
                          lineHeight: 1.35,
                        }}
                      >
                        {item.title}
                      </div>
                      <div
                        style={{
                          marginTop: 2,
                          fontSize: 11.5,
                          color: "var(--ink-subtle)",
                          lineHeight: 1.45,
                        }}
                      >
                        {item.desc}
                      </div>
                    </div>
                  </div>
                );
              })}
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
                  fontSize: 18,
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

            <div className="card" style={{ overflow: "hidden" }}>
              <StepperRow
                label={s.workMinutesLabel}
                unit={s.minuteUnit}
                decAria={s.decAria(s.workMinutesLabel)}
                incAria={s.incAria(s.workMinutesLabel)}
                value={Math.round(snap.settings.workMinutes)}
                min={10}
                max={120}
                step={5}
                onChange={(v) => updateSettings({ workMinutes: v })}
              />
              <Divider />
              <StepperRow
                label={s.standMinutesLabel}
                unit={s.minuteUnit}
                decAria={s.decAria(s.standMinutesLabel)}
                incAria={s.incAria(s.standMinutesLabel)}
                value={Math.round(snap.settings.standMinutes)}
                min={1}
                max={30}
                step={1}
                onChange={(v) => updateSettings({ standMinutes: v })}
              />
              <Divider />
              <StepperRow
                label={s.idleMinutesLabel}
                unit={s.minuteUnit}
                decAria={s.decAria(s.idleMinutesLabel)}
                incAria={s.incAria(s.idleMinutesLabel)}
                value={Math.round(snap.settings.idlePauseMinutes)}
                min={1}
                max={15}
                step={1}
                onChange={(v) => updateSettings({ idlePauseMinutes: v })}
              />
            </div>

            <div className="card" style={{ overflow: "hidden" }}>
              <ToggleRow
                label={s.showMiniBarLabel}
                description={s.showMiniBarDesc}
                leading={
                  <div
                    style={{
                      width: 32,
                      height: 32,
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
                      size={28}
                      paused={step !== 2}
                    />
                  </div>
                }
                checked={snap.settings.showMiniBar}
                onChange={(checked) => updateSettings({ showMiniBar: checked })}
              />
              {snap.settings.showMiniBar && (
                <>
                  <Divider />
                  <div
                    role="radiogroup"
                    aria-label={s.petPickerAria}
                    style={{
                      padding: "8px 14px 10px",
                      display: "grid",
                      gridTemplateColumns: "repeat(7, minmax(0, 1fr))",
                      gap: 5,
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
                          style={{ padding: "5px 2px 4px", gap: 3 }}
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
                              width: 28,
                              height: 28,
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
              <Divider />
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

        {step === 3 && (
          <>
            <div>
              <div className="eyebrow">{m.step3Eyebrow}</div>
              <div
                style={{
                  marginTop: 2,
                  fontSize: 18,
                  fontWeight: 600,
                  letterSpacing: "-0.35px",
                  color: "var(--ink)",
                }}
              >
                {m.step3Title}
              </div>
              <div
                style={{
                  marginTop: 4,
                  fontSize: 12.5,
                  color: "var(--ink-subtle)",
                  lineHeight: 1.45,
                }}
              >
                {m.step3Subtitle}
              </div>
            </div>

            <div className="card" style={{ overflow: "hidden" }}>
              <ToggleRow
                label={isWin ? s.showOverlayLabelWin : s.showOverlayLabel}
                description={isWin ? s.showOverlayDescWin : s.showOverlayDesc}
                checked={snap.settings.showOverlay}
                onChange={(checked) => updateSettings({ showOverlay: checked })}
              />
              <Divider />
              <ToggleRow
                label={s.playSoundLabel}
                checked={snap.settings.playSound}
                onChange={(checked) => updateSettings({ playSound: checked })}
              />
              <Divider />
              <ToggleRow
                label={s.useNotificationLabel}
                description={s.useNotificationDesc}
                checked={snap.settings.useNotification}
                onChange={(checked) =>
                  updateSettings({ useNotification: checked })
                }
              />
            </div>

            <div className="card" style={{ overflow: "hidden" }}>
              <div
                style={{
                  padding: "10px 14px",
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
                <kbd className="kbd-chip" style={{ flexShrink: 0, padding: "2px 7px" }}>
                  {snap.shortcutLabel}
                </kbd>
              </div>
              <Divider />
              <div
                style={{
                  padding: "10px 14px",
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

            <div
              className="card"
              style={{
                padding: "10px 14px",
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 12,
              }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                <BellRinging
                  size={15}
                  weight="duotone"
                  style={{ color: "var(--primary)", flexShrink: 0 }}
                />
                <div>
                  <div
                    style={{
                      fontSize: 12.5,
                      fontWeight: 500,
                      color: "var(--ink)",
                    }}
                  >
                    {m.previewCardTitle}
                  </div>
                  <div style={{ fontSize: 11, color: "var(--ink-subtle)" }}>
                    {m.previewCardDesc}
                  </div>
                </div>
              </div>

              <button
                type="button"
                className="btn-secondary"
                style={{ height: 28, padding: "0 11px", fontSize: 12, flexShrink: 0 }}
                onClick={() =>
                  invoke("trigger_test_prompt").catch(console.error)
                }
              >
                <Eye size={13.5} weight="regular" />
                <span>{s.previewButton}</span>
              </button>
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
            onClick={() => setStep((step - 1) as 1 | 2)}
          >
            {m.back}
          </button>
        )}

        {step < 3 ? (
          <button
            type="button"
            className="btn-primary"
            onClick={() => setStep((step + 1) as 2 | 3)}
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
