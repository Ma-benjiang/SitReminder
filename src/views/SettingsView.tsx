import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowCounterClockwise,
  CaretRight,
  ChartBar,
  Eye,
  Globe,
  Plus,
  UploadSimple,
  WarningCircle,
} from "@phosphor-icons/react";
import { CustomPetModal } from "../components/CustomPetModal";
import {
  Divider,
  RhythmPresetPicker,
  SegmentedRow,
  StepperRow,
  ToggleRow,
  themeOptions,
} from "../components/FormRows";
import { SpriteCanvas } from "../components/SpriteCanvas";
import { useAppState } from "../hooks/useAppState";
import { usePetSprite } from "../hooks/usePetSprite";
import { fallbackLanguage, getMessages } from "../i18n";
import type {
  Language,
  PetTimerDisplay,
  SettingsData,
  ThemeMode,
  UiSnapshot,
} from "../types";
import { getPetPresetLabel, PET_PRESETS } from "../utils/petPresets";

export function SettingsView({
  embedded = false,
  snap: providedSnap,
}: {
  embedded?: boolean;
  snap?: UiSnapshot | null;
}) {
  const snap = useAppState(providedSnap);
  const sheet = usePetSprite(
    snap?.settings.petPreset ?? "default",
    snap?.settings.useCustomPet ?? false
  );
  const presetBtnRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const [customModalOpen, setCustomModalOpen] = useState(false);
  const [advancedOpen, setAdvancedOpen] = useState(false);

  const lang = snap?.settings.language ?? fallbackLanguage();
  const m = getMessages(lang).settings;
  const isWin = snap?.platform === "windows";

  if (!snap) {
    const loader = (
      <div style={{ padding: 24, color: "var(--ink-subtle)" }}>
        {getMessages(lang).loadingSettings}
      </div>
    );
    return embedded ? loader : <div className="app-shell">{loader}</div>;
  }

  const updateSettings = (patch: Partial<SettingsData>) => {
    const next: SettingsData = { ...snap.settings, ...patch };
    invoke("update_settings", { settings: next }).catch(console.error);
  };

  const handleResetSprite = async () => {
    try {
      await invoke("reset_custom_pet_sprite");
    } catch (err) {
      console.error("Failed to reset custom pet sprite:", err);
    }
  };

  const handleResetRecommended = () => {
    invoke("reset_recommended_settings").catch(console.error);
  };

  const isAtRecommended =
    Math.round(snap.settings.workMinutes) === 60 &&
    Math.round(snap.settings.standMinutes) === 10 &&
    Math.round(snap.settings.idlePauseMinutes) === 5 &&
    snap.settings.showOverlay &&
    snap.settings.pauseInFullscreen &&
    snap.settings.playSound &&
    snap.settings.showMiniBar &&
    snap.settings.petEdgeAutoHide &&
    (snap.settings.petTimerDisplay ?? "hover") === "hover" &&
    snap.settings.useNotification;

  const content = (
    <div
      className="page-body"
      style={{ padding: "14px var(--page-x) 22px", gap: "var(--section-gap)" }}
    >
      {/* Section 1: Rhythm */}
      <div className="section-block">
        <div className="section-header">
          <span className="eyebrow">{m.sectionRhythm}</span>
        </div>
        <div className="card" style={{ overflow: "hidden" }}>
          <div style={{ padding: "12px 14px" }}>
            <RhythmPresetPicker
              workMinutes={snap.settings.workMinutes}
              standMinutes={snap.settings.standMinutes}
              ariaLabel={m.rhythmPickerAria}
              recommendedTag={m.rhythmRecommendedTag}
              labels={m.rhythmPresets}
              pairLabel={m.rhythmPairLabel}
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
          <StepperRow
            label={m.workMinutesLabel}
            unit={m.minuteUnit}
            decAria={m.decAria(m.workMinutesLabel)}
            incAria={m.incAria(m.workMinutesLabel)}
            value={Math.round(snap.settings.workMinutes)}
            min={10}
            max={180}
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
        </div>
      </div>

      {/* Section 2: Desktop Pet */}
      <div className="section-block">
        <div className="section-header">
          <span className="eyebrow">{m.sectionPet}</span>
        </div>
        <div className="card" style={{ overflow: "hidden" }}>
          <ToggleRow
            label={m.showMiniBarLabel}
            description={m.showMiniBarDesc}
            checked={snap.settings.showMiniBar}
            onChange={(checked) => updateSettings({ showMiniBar: checked })}
          />
          {snap.settings.showMiniBar && (
            <>
              <Divider />
              <SegmentedRow<PetTimerDisplay>
                label={m.petTimerDisplayLabel}
                value={snap.settings.petTimerDisplay ?? "hover"}
                options={[
                  { id: "hover", label: m.petTimerHover },
                  { id: "always", label: m.petTimerAlways },
                  { id: "hidden", label: m.petTimerHidden },
                ]}
                onChange={(petTimerDisplay) =>
                  updateSettings({ petTimerDisplay })
                }
              />
              <Divider />
              <div style={{ padding: "10px 14px 12px" }}>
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
                          fontSize: 13,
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
                            : getPetPresetLabel(snap.settings.petPreset, lang)}
                        </span>
                      </div>
                      <div
                        style={{
                          marginTop: 2,
                          fontSize: 11,
                          color: "var(--ink-subtle)",
                          lineHeight: 1.38,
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
                    <button
                      type="button"
                      className="btn-secondary"
                      aria-haspopup="dialog"
                      onClick={() => setCustomModalOpen(true)}
                      style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
                    >
                      <UploadSimple size={13} weight="bold" />
                      <span>
                        {snap.settings.useCustomPet
                          ? m.petReplaceButton
                          : m.petImportButton}
                      </span>
                    </button>
                    {snap.settings.useCustomPet && (
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => void handleResetSprite()}
                        title={m.petResetButton}
                        style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
                      >
                        <ArrowCounterClockwise size={13} weight="regular" />
                        <span>{m.petResetButton}</span>
                      </button>
                    )}
                  </div>
                </div>

                <div
                  role="group"
                  aria-label={m.petPickerAria}
                  onKeyDown={(e) => {
                    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
                    const focusedIdx = presetBtnRefs.current.indexOf(
                      document.activeElement as HTMLButtonElement
                    );
                    if (focusedIdx < 0) return;
                    e.preventDefault();
                    const delta = e.key === "ArrowRight" ? 1 : -1;
                    const nextIdx =
                      (focusedIdx + delta + PET_PRESETS.length) %
                      PET_PRESETS.length;
                    updateSettings({
                      petPreset: PET_PRESETS[nextIdx].id,
                      useCustomPet: false,
                    });
                    presetBtnRefs.current[nextIdx]?.focus();
                  }}
                  style={{
                    marginTop: 10,
                    display: "grid",
                    gridTemplateColumns: "repeat(4, minmax(0, 1fr))",
                    gap: 6,
                  }}
                >
                  {PET_PRESETS.map((preset, idx) => {
                    const active =
                      !snap.settings.useCustomPet &&
                      snap.settings.petPreset === preset.id;
                    const presetLabel =
                      lang === "en" ? preset.labelEn : preset.labelZh;
                    return (
                      <button
                        key={preset.id}
                        ref={(el) => {
                          presetBtnRefs.current[idx] = el;
                        }}
                        type="button"
                        aria-pressed={active}
                        className={`pet-preset-btn${active ? " is-active" : ""}`}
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
                          style={{ backgroundImage: `url(${preset.url})` }}
                        />
                        <span
                          style={{
                            fontSize: 11,
                            fontWeight: active ? 500 : 400,
                            maxWidth: "100%",
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            whiteSpace: "nowrap",
                          }}
                        >
                          {presetLabel}
                        </span>
                      </button>
                    );
                  })}

                  <button
                    type="button"
                    aria-haspopup="dialog"
                    aria-pressed={snap.settings.useCustomPet}
                    className={`pet-preset-btn is-custom-slot${snap.settings.useCustomPet ? " is-active" : ""}`}
                    onClick={() => setCustomModalOpen(true)}
                  >
                    {snap.settings.useCustomPet ? (
                      <SpriteCanvas sheet={sheet} row={4} fps={6} size={36} />
                    ) : (
                      <span
                        aria-hidden="true"
                        style={{
                          width: 36,
                          height: 36,
                          display: "inline-flex",
                          alignItems: "center",
                          justifyContent: "center",
                          flexShrink: 0,
                        }}
                      >
                        <Plus size={18} weight="regular" />
                      </span>
                    )}
                    <span
                      style={{
                        fontSize: 11,
                        fontWeight: snap.settings.useCustomPet ? 500 : 400,
                        maxWidth: "100%",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {m.petCustomSlot}
                    </span>
                  </button>
                </div>
              </div>
            </>
          )}
        </div>
      </div>

      {/* Section 3: General & Appearance */}
      <div className="section-block">
        <div className="section-header">
          <span className="eyebrow">{m.sectionGeneral}</span>
          <button
            type="button"
            className="btn-secondary"
            style={{ height: 24, padding: "0 9px", fontSize: 11.5 }}
            onClick={() => invoke("trigger_test_prompt").catch(console.error)}
          >
            <Eye size={12.5} weight="regular" />
            <span>{m.previewButton}</span>
          </button>
        </div>
        <div className="card" style={{ overflow: "hidden" }}>
          <ToggleRow
            label={m.playSoundLabel}
            checked={snap.settings.playSound}
            onChange={(checked) => updateSettings({ playSound: checked })}
          />
          <Divider />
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
            label={m.autostartLabel}
            checked={snap.launchAtLogin}
            onChange={() => invoke("toggle_autostart").catch(console.error)}
          />
        </div>
      </div>

      {/* Section 4: Collapsible Advanced Settings */}
      <div className="section-block">
        <div className="card" style={{ overflow: "hidden" }}>
          <button
            type="button"
            className="disclosure-trigger"
            aria-expanded={advancedOpen}
            onClick={() => setAdvancedOpen((v) => !v)}
          >
            <div style={{ minWidth: 0 }}>
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  gap: 6,
                  fontSize: 13,
                  fontWeight: 500,
                  color: "var(--ink)",
                  lineHeight: 1.3,
                }}
              >
                <CaretRight
                  size={13}
                  weight="bold"
                  className={`disclosure-chevron${advancedOpen ? " is-open" : ""}`}
                />
                <span>{m.advancedTitle}</span>
              </div>
              {!advancedOpen && (
                <div
                  style={{
                    marginTop: 2,
                    paddingLeft: 19,
                    fontSize: 11,
                    color: "var(--ink-subtle)",
                    lineHeight: 1.35,
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                  }}
                >
                  {m.advancedSummary(Math.round(snap.settings.idlePauseMinutes))}
                </div>
              )}
            </div>

            {!snap.shortcutRegistered && !advancedOpen && (
              <span
                role="status"
                className="alert-inline"
                title={m.shortcutConflictTooltip}
                style={{ flexShrink: 0 }}
              >
                <WarningCircle
                  size={12.5}
                  weight="fill"
                  style={{ flexShrink: 0 }}
                />
                <span>{m.shortcutConflict}</span>
              </span>
            )}
          </button>

          {advancedOpen && (
            <>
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
                onChange={(checked) =>
                  updateSettings({ pauseInFullscreen: checked })
                }
              />
              <Divider />
              <ToggleRow
                label={m.useNotificationLabel}
                description={m.useNotificationDesc}
                checked={snap.settings.useNotification}
                onChange={(checked) =>
                  updateSettings({ useNotification: checked })
                }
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
                </>
              )}
              <Divider />
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 12,
                  padding: "9px 14px",
                }}
              >
                <span style={{ fontSize: 13, color: "var(--ink)" }}>
                  {m.shortcutLabel}
                </span>
                <div
                  style={{
                    display: "inline-flex",
                    alignItems: "center",
                    gap: 8,
                  }}
                >
                  {!snap.shortcutRegistered && (
                    <span
                      role="status"
                      className="alert-inline"
                      title={m.shortcutConflictTooltip}
                    >
                      <WarningCircle
                        size={12.5}
                        weight="fill"
                        style={{ flexShrink: 0 }}
                      />
                      <span>{m.shortcutConflict}</span>
                    </span>
                  )}
                  <kbd className="kbd-chip">{snap.shortcutLabel}</kbd>
                </div>
              </div>
              <Divider />
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 12,
                  padding: "9px 14px",
                }}
              >
                <div style={{ minWidth: 0 }}>
                  <div
                    style={{
                      fontSize: 13,
                      color: "var(--ink)",
                      lineHeight: 1.3,
                    }}
                  >
                    {m.resetRecommendedLabel}
                  </div>
                  <div
                    style={{
                      marginTop: 2,
                      fontSize: 11,
                      color: "var(--ink-subtle)",
                      lineHeight: 1.35,
                    }}
                  >
                    {m.resetRecommendedDesc}
                  </div>
                </div>
                <button
                  type="button"
                  className="btn-secondary"
                  disabled={isAtRecommended}
                  onClick={handleResetRecommended}
                  style={{
                    height: 26,
                    padding: "0 10px",
                    fontSize: 11.5,
                    flexShrink: 0,
                  }}
                >
                  <ArrowCounterClockwise size={12.5} weight="regular" />
                  <span>
                    {isAtRecommended
                      ? m.alreadyRecommended
                      : m.resetRecommendedButton}
                  </span>
                </button>
              </div>
            </>
          )}
        </div>
      </div>

      <CustomPetModal
        open={customModalOpen}
        lang={lang}
        useCustomPet={snap.settings.useCustomPet}
        currentCustomSheet={snap.settings.useCustomPet ? sheet : null}
        onClose={() => setCustomModalOpen(false)}
        onResetCustom={handleResetSprite}
      />
    </div>
  );

  if (embedded) return content;

  return (
    <div className="app-shell">
      <div className="app-topbar">
        <span
          style={{
            fontSize: 14,
            fontWeight: 600,
            letterSpacing: "-0.25px",
            color: "var(--ink)",
          }}
        >
          {m.title}
        </span>
        <button
          type="button"
          className="btn-secondary"
          style={{ height: 26, padding: "0 10px", fontSize: 11.5 }}
          onClick={() => invoke("open_stats").catch(console.error)}
        >
          <ChartBar size={13.5} weight="regular" />
          <span>{m.openStats}</span>
        </button>
      </div>
      <div className="app-scroll">{content}</div>
    </div>
  );
}
