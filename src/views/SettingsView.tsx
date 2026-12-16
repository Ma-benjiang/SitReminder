import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowCounterClockwise,
  ChartBar,
  Globe,
  UploadSimple,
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
import type { Language, SettingsData, ThemeMode } from "../types";
import { fileToNormalizedPngBytes } from "../utils/chromaKey";

export function SettingsView({ embedded = false }: { embedded?: boolean }) {
  const snap = useAppState();
  const sheet = usePetSprite(snap?.settings.useCustomPet ?? false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [importError, setImportError] = useState<string | null>(null);
  const [importing, setImporting] = useState(false);

  const lang = snap?.settings.language ?? fallbackLanguage();
  const m = getMessages(lang).settings;
  const isWin = snap?.platform === "windows";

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

  const handleImportClick = () => {
    setImportError(null);
    fileInputRef.current?.click();
  };

  const handleFileChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file) return;
    setImportError(null);
    setImporting(true);
    try {
      const pngBytes = await fileToNormalizedPngBytes(file);
      await invoke("import_custom_pet_sprite", {
        pngBytes: Array.from(pngBytes),
      });
    } catch (err) {
      console.error("Failed to import custom pet sprite:", err);
      setImportError(m.petImportError);
    } finally {
      setImporting(false);
    }
  };

  const handleResetSprite = () => {
    setImportError(null);
    invoke("reset_custom_pet_sprite").catch(console.error);
  };

  return (
    <div
      style={{
        minHeight: embedded ? "auto" : "100vh",
        background: "var(--canvas)",
        padding: embedded ? "6px 20px 8px" : "12px 20px 12px",
        display: "flex",
        flexDirection: "column",
        gap: embedded ? 6 : 8,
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
            <ChartBar size={13.5} weight="regular" />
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

      {/* Group 2: Appearance, Language, Notifications, Pet & Startup */}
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
              icon: (active: boolean) => (
                <Globe size={13} weight={active ? "fill" : "regular"} />
              ),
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
          label={isWin ? m.showOverlayLabelWin : m.showOverlayLabel}
          description={isWin ? m.showOverlayDescWin : m.showOverlayDesc}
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
          description={m.showMiniBarDesc}
          checked={snap.settings.showMiniBar}
          onChange={(checked) => updateSettings({ showMiniBar: checked })}
        />
        {snap.settings.showMiniBar && (
          <>
            <Divider />
            <ToggleRow
              label={m.petEdgeAutoHideLabel}
              description={m.petEdgeAutoHideDesc}
              checked={snap.settings.petEdgeAutoHide}
              onChange={(checked) =>
                updateSettings({ petEdgeAutoHide: checked })
              }
            />
            <Divider />
            <div style={{ padding: "7px 14px" }}>
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 10,
                }}
              >
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: 10,
                    minWidth: 0,
                  }}
                >
                  <div
                    style={{
                      width: 36,
                      height: 36,
                      borderRadius: "var(--rounded-md)",
                      background: "var(--surface-2)",
                      border: "1px solid var(--hairline)",
                      display: "inline-flex",
                      alignItems: "center",
                      justifyContent: "center",
                      flexShrink: 0,
                    }}
                  >
                    <SpriteCanvas sheet={sheet} row={4} fps={6} size={32} />
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div
                      style={{
                        fontSize: 12.5,
                        color: "var(--ink)",
                        lineHeight: 1.3,
                        display: "flex",
                        alignItems: "center",
                        gap: 6,
                      }}
                    >
                      <span>{m.petSpriteLabel}</span>
                      <span
                        style={{
                          fontSize: 11.5,
                          color: "var(--ink-subtle)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        ·{" "}
                        {snap.settings.useCustomPet
                          ? m.petSpriteCustomName
                          : m.petSpriteDefaultName}
                      </span>
                    </div>
                    <div
                      title={m.petSpriteHint}
                      style={{
                        marginTop: 2,
                        fontSize: 11,
                        color: "var(--ink-subtle)",
                        lineHeight: 1.3,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {m.petSpriteHint}
                    </div>
                  </div>
                </div>

                <div
                  style={{
                    display: "inline-flex",
                    alignItems: "center",
                    gap: 6,
                    flexShrink: 0,
                  }}
                >
                  <input
                    ref={fileInputRef}
                    type="file"
                    accept="image/png,image/jpeg,image/webp"
                    style={{ display: "none" }}
                    onChange={handleFileChange}
                  />
                  <button
                    type="button"
                    className="btn-secondary"
                    disabled={importing}
                    onClick={handleImportClick}
                    style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
                  >
                    <UploadSimple size={13} weight="bold" />
                    <span>{m.petImportButton}</span>
                  </button>
                  {snap.settings.useCustomPet && (
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={handleResetSprite}
                      title={m.petResetButton}
                      style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
                    >
                      <ArrowCounterClockwise size={13} weight="regular" />
                      <span>{m.petResetButton}</span>
                    </button>
                  )}
                </div>
              </div>
              {importError && (
                <div
                  style={{
                    marginTop: 5,
                    fontSize: 11,
                    color: "var(--primary-hover)",
                    lineHeight: 1.35,
                  }}
                >
                  {importError}
                </div>
              )}
            </div>
          </>
        )}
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
