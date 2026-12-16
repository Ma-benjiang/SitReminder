import { invoke } from "@tauri-apps/api/core";
import { BarChart3, Globe } from "lucide-react";
import {
  Divider,
  SegmentedRow,
  StepperRow,
  ToggleRow,
  themeOptions,
} from "../components/FormRows";
import { useAppState } from "../hooks/useAppState";
import { getMessages } from "../i18n";
import type { Language, SettingsData, ThemeMode } from "../types";

export function SettingsView({ embedded = false }: { embedded?: boolean }) {
  const snap = useAppState();

  const lang = snap?.settings.language ?? "zh";
  const m = getMessages(lang).settings;

  if (!snap) {
    return (
      <div style={{ padding: 24, color: "var(--ink-subtle)" }}>
        {getMessages(lang).loadingSettings}
      </div>
    );
  }

  const updateSettings = (patch: Partial<SettingsData>) => {
    const next: SettingsData = { ...snap.settings, ...patch };
    invoke("update_settings", { settings: next }).catch(console.error);
  };

  return (
    <div
      style={{
        minHeight: embedded ? "auto" : "100vh",
        background: "var(--canvas)",
        padding: embedded ? "8px 20px 8px" : "14px 20px 14px",
        display: "flex",
        flexDirection: "column",
        gap: embedded ? 7 : 9,
      }}
    >
      {/* Header */}
      <div
        style={{
          display: "flex",
          alignItems: "flex-start",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <div style={{ minWidth: 0 }}>
          <div className="eyebrow">{m.eyebrow}</div>
          <div
            style={{
              marginTop: 1,
              fontSize: 17,
              fontWeight: 600,
              letterSpacing: "-0.4px",
              color: "var(--ink)",
            }}
          >
            {m.title}
          </div>
          <div
            style={{
              marginTop: 3,
              fontSize: 12,
              color: "var(--ink-subtle)",
              lineHeight: 1.4,
            }}
          >
            {m.subtitle}
          </div>
        </div>

        {!embedded && (
          <button
            type="button"
            className="btn-secondary"
            style={{ height: 28, padding: "0 10px", fontSize: 12, flexShrink: 0 }}
            onClick={() => invoke("open_stats").catch(console.error)}
          >
            <BarChart3 size={12.5} strokeWidth={1.8} />
            <span>{m.openStats}</span>
          </button>
        )}
      </div>

      {/* Group 1: Timing Steppers */}
      <div className="card" style={{ overflow: "hidden" }}>
        <StepperRow
          label={m.workMinutesLabel}
          unit={m.minuteUnit}
          decAria={m.decAria(m.workMinutesLabel)}
          incAria={m.incAria(m.workMinutesLabel)}
          value={Math.round(snap.settings.workMinutes)}
          min={10}
          max={120}
          step={5}
          onChange={(v) => updateSettings({ workMinutes: v })}
        />
        <Divider />
        <StepperRow
          label={m.standMinutesLabel}
          unit={m.minuteUnit}
          decAria={m.decAria(m.standMinutesLabel)}
          incAria={m.incAria(m.standMinutesLabel)}
          value={Math.round(snap.settings.standMinutes)}
          min={1}
          max={30}
          step={1}
          onChange={(v) => updateSettings({ standMinutes: v })}
        />
        <Divider />
        <StepperRow
          label={m.idleMinutesLabel}
          description={m.idleMinutesDesc}
          unit={m.minuteUnit}
          decAria={m.decAria(m.idleMinutesLabel)}
          incAria={m.incAria(m.idleMinutesLabel)}
          value={Math.round(snap.settings.idlePauseMinutes)}
          min={1}
          max={15}
          step={1}
          onChange={(v) => updateSettings({ idlePauseMinutes: v })}
        />
      </div>

      {/* Group 2: Appearance, Language, Notifications & Behavior */}
      <div className="card" style={{ overflow: "hidden" }}>
        <SegmentedRow<ThemeMode>
          label={m.themeLabel}
          value={snap.settings.theme}
          options={themeOptions(m)}
          onChange={(theme) => updateSettings({ theme })}
        />
        <Divider />
        <SegmentedRow<Language>
          label={m.languageLabel}
          value={snap.settings.language}
          options={[
            {
              id: "zh",
              label: m.languageZh,
              icon: <Globe size={11.5} strokeWidth={1.8} />,
            },
            {
              id: "en",
              label: m.languageEn,
            },
          ]}
          onChange={(language) => updateSettings({ language })}
        />
        <Divider />
        <ToggleRow
          label={m.showOverlayLabel}
          description={m.showOverlayDesc}
          checked={snap.settings.showOverlay}
          onChange={(checked) => updateSettings({ showOverlay: checked })}
        />
        <Divider />
        <ToggleRow
          label={m.pauseFullscreenLabel}
          description={m.pauseFullscreenDesc}
          checked={snap.settings.pauseInFullscreen}
          onChange={(checked) => updateSettings({ pauseInFullscreen: checked })}
        />
        <Divider />
        <ToggleRow
          label={m.playSoundLabel}
          checked={snap.settings.playSound}
          onChange={(checked) => updateSettings({ playSound: checked })}
        />
        <Divider />
        <ToggleRow
          label={m.useNotificationLabel}
          description={m.useNotificationDesc}
          checked={snap.settings.useNotification}
          onChange={(checked) => updateSettings({ useNotification: checked })}
        />
        <Divider />
        <ToggleRow
          label={m.showMiniBarLabel}
          checked={snap.settings.showMiniBar}
          onChange={(checked) => updateSettings({ showMiniBar: checked })}
        />
        <Divider />
        <ToggleRow
          label={m.autostartLabel}
          checked={snap.launchAtLogin}
          onChange={() => invoke("toggle_autostart").catch(console.error)}
        />
      </div>

      {/* Shortcut badge + Preview button */}
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <div
          style={{
            display: "inline-flex",
            alignItems: "center",
            gap: 8,
            padding: "5px 10px",
            borderRadius: "var(--rounded-md)",
            background: "var(--surface-1)",
            border: "1px solid var(--hairline)",
            fontSize: 12,
            color: "var(--ink-subtle)",
          }}
        >
          <span>{m.shortcutLabel}</span>
          <kbd
            style={{
              fontFamily: "var(--font-mono)",
              fontSize: 11.5,
              color: "var(--ink)",
              background: "var(--surface-2)",
              border: "1px solid var(--hairline-strong)",
              borderRadius: "var(--rounded-xs)",
              padding: "1px 6px",
            }}
          >
            {snap.shortcutLabel}
          </kbd>
          {!snap.shortcutRegistered && (
            <span
              title={m.shortcutConflictTooltip}
              style={{
                fontSize: 11,
                fontWeight: 500,
                color: "var(--primary-hover)",
              }}
            >
              {m.shortcutConflict}
            </span>
          )}
        </div>

        <button
          type="button"
          className="btn-secondary"
          onClick={() => invoke("trigger_test_prompt").catch(console.error)}
        >
          {m.previewButton}
        </button>
      </div>
    </div>
  );
}
