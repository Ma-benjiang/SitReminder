import { useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowCounterClockwise,
  ArrowRight,
  Check,
  CheckCircle,
  Copy,
  GridFour,
  Play,
  Sparkle,
  UploadSimple,
  WarningCircle,
  X,
} from "@phosphor-icons/react";
import { SpriteCanvas } from "./SpriteCanvas";
import { getMessages, type Messages } from "../i18n";
import type { Language } from "../types";
import {
  canvasToPngBytes,
  inspectSpriteFile,
  type SpriteBackgroundKind,
  type SpriteInspectionResult,
  type SpriteValidationIssue,
} from "../utils/chromaKey";

const ROW_FPS = [6, 8, 9, 5, 8, 10, 10];
const GRID_CELL_COUNT = 56;

export interface CustomPetModalProps {
  open: boolean;
  lang: Language;
  useCustomPet: boolean;
  currentCustomSheet: HTMLCanvasElement | null;
  onClose: () => void;
  onResetCustom: () => Promise<void> | void;
}

function formatIssueText(
  issue: SpriteValidationIssue,
  m: Messages["customPet"]
): string {
  switch (issue.code) {
    case "invalid-file":
      return m.errInvalidFile;
    case "too-small":
      return m.errTooSmall;
    case "empty-image":
      return m.errEmptyImage;
    case "aspect-mismatch":
      return m.warnAspect(issue.ratioText ?? "");
    case "opaque-background":
      return m.warnOpaque;
    case "empty-rows":
      return m.warnEmptyRows(issue.populatedRows ?? 0);
  }
}

function formatBgKind(
  kind: SpriteBackgroundKind,
  m: Messages["customPet"]
): string {
  switch (kind) {
    case "transparent":
      return m.bgTransparent;
    case "magenta-keyed":
      return m.bgMagentaKeyed;
    case "opaque":
      return m.bgOpaque;
  }
}

async function copyTextToClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fallback below for restricted WebView contexts
  }
  try {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.setAttribute("readonly", "");
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    ta.style.pointerEvents = "none";
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(ta);
    return ok;
  } catch {
    return false;
  }
}

function GridPreviewCanvas({ sheet }: { sheet: HTMLCanvasElement }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = Math.min(Math.max(window.devicePixelRatio || 1, 1), 3);
    const drawW = 248;
    const drawH = 217;
    const backingW = Math.round(drawW * dpr);
    const backingH = Math.round(drawH * dpr);
    if (canvas.width !== backingW || canvas.height !== backingH) {
      canvas.width = backingW;
      canvas.height = backingH;
    }
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, backingW, backingH);
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(sheet, 0, 0, backingW, backingH);
  }, [sheet]);

  return (
    <div
      className="sprite-stage-checker"
      style={{
        position: "relative",
        width: "100%",
        maxWidth: 248,
        aspectRatio: "8 / 7",
        borderRadius: "var(--rounded-md)",
        border: "1px solid var(--hairline)",
        overflow: "hidden",
      }}
    >
      <canvas
        ref={canvasRef}
        style={{
          width: "100%",
          height: "100%",
          display: "block",
          pointerEvents: "none",
        }}
      />
      <div className="sprite-grid-overlay" aria-hidden="true">
        {Array.from({ length: GRID_CELL_COUNT }, (_, idx) => (
          <div key={idx} className="sprite-grid-cell" />
        ))}
      </div>
    </div>
  );
}

export function CustomPetModal({
  open,
  lang,
  useCustomPet,
  currentCustomSheet,
  onClose,
  onResetCustom,
}: CustomPetModalProps) {
  const titleId = useId();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const copyTimerRef = useRef<number | null>(null);
  const inspectTokenRef = useRef(0);

  const [modalTab, setModalTab] = useState<"import" | "guide">("import");
  const [previewMode, setPreviewMode] = useState<"animation" | "grid">(
    "animation"
  );
  const [previewRow, setPreviewRow] = useState<number>(4);
  const [candidate, setCandidate] = useState<SpriteInspectionResult | null>(
    null
  );
  const [draggingOver, setDraggingOver] = useState(false);
  const [inspecting, setInspecting] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [promptLang, setPromptLang] = useState<Language>(lang);
  const [copied, setCopied] = useState(false);

  const allMessages = getMessages(lang);
  const m = allMessages.customPet;
  const customPetDisplayName = allMessages.settings.petSpriteCustomName;

  useEffect(() => {
    if (!open) {
      inspectTokenRef.current += 1;
      setCandidate(null);
      setDraggingOver(false);
      setInspecting(false);
      setSaving(false);
      setSaveError(null);
      return;
    }
    setModalTab("import");
    setPreviewMode("animation");
    setPreviewRow(4);
    setPromptLang(lang);
    setCopied(false);
  }, [open, lang]);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopImmediatePropagation();
        onClose();
      }
    };
    const preventNavDrag = (e: DragEvent) => {
      e.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown, { capture: true });
    window.addEventListener("dragover", preventNavDrag);
    window.addEventListener("drop", preventNavDrag);
    return () => {
      window.removeEventListener("keydown", onKeyDown, { capture: true });
      window.removeEventListener("dragover", preventNavDrag);
      window.removeEventListener("drop", preventNavDrag);
    };
  }, [open, onClose]);

  if (!open) return null;

  const inspectFile = async (file: File) => {
    const token = ++inspectTokenRef.current;
    setInspecting(true);
    setSaveError(null);
    try {
      const result = await inspectSpriteFile(file);
      if (inspectTokenRef.current !== token) return;
      setCandidate(result);
    } catch {
      if (inspectTokenRef.current !== token) return;
      setSaveError(m.errInvalidFile);
    } finally {
      if (inspectTokenRef.current === token) {
        setInspecting(false);
      }
    }
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (file) {
      void inspectFile(file);
    }
  };

  const handleDropFile = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDraggingOver(false);
    const file = e.dataTransfer.files?.[0];
    if (file) {
      setModalTab("import");
      void inspectFile(file);
    }
  };

  const handleApply = async () => {
    if (!candidate || candidate.hasBlockingError || saving) return;
    setSaving(true);
    setSaveError(null);
    try {
      const pngBytes = await canvasToPngBytes(candidate.canvas);
      await invoke("import_custom_pet_sprite", pngBytes);
      onClose();
    } catch (err) {
      console.error("Failed to save custom pet sprite:", err);
      setSaveError(m.saveError);
    } finally {
      setSaving(false);
    }
  };

  const handleReset = async () => {
    if (saving) return;
    setSaving(true);
    try {
      await onResetCustom();
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const handleCopyPrompt = async () => {
    const promptText = promptLang === "zh" ? m.aiPromptZh : m.aiPromptEn;
    const ok = await copyTextToClipboard(promptText);
    if (!ok) return;
    setCopied(true);
    if (copyTimerRef.current !== null) {
      window.clearTimeout(copyTimerRef.current);
    }
    copyTimerRef.current = window.setTimeout(() => {
      setCopied(false);
    }, 1800);
  };

  const activeCandidate = candidate;
  const existingSheet = useCustomPet ? currentCustomSheet : null;
  const previewSheet =
    activeCandidate && !activeCandidate.hasBlockingError
      ? activeCandidate.canvas
      : !activeCandidate
        ? existingSheet
        : null;

  const canApply =
    Boolean(activeCandidate) &&
    !activeCandidate?.hasBlockingError &&
    !inspecting &&
    !saving;

  return createPortal(
    <div
      className="modal-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        className="modal-dialog"
        onMouseDown={(e) => e.stopPropagation()}
      >
        <input
          ref={fileInputRef}
          type="file"
          accept="image/png,image/jpeg,image/webp"
          style={{ display: "none" }}
          onChange={handleFileChange}
        />

        {/* Modal Header */}
        <div className="modal-header">
          <span
            id={titleId}
            style={{
              fontSize: 13.5,
              fontWeight: 600,
              letterSpacing: "-0.2px",
              color: "var(--ink)",
              whiteSpace: "nowrap",
            }}
          >
            {m.title}
          </span>

          <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
            <div className="segmented-control" role="tablist">
              <button
                type="button"
                role="tab"
                aria-selected={modalTab === "import"}
                className={`segment-btn${modalTab === "import" ? " is-active" : ""}`}
                style={{ height: 22, padding: "0 9px", fontSize: 11.5 }}
                onClick={() => setModalTab("import")}
              >
                {m.tabImport}
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={modalTab === "guide"}
                className={`segment-btn${modalTab === "guide" ? " is-active" : ""}`}
                style={{ height: 22, padding: "0 9px", fontSize: 11.5 }}
                onClick={() => setModalTab("guide")}
              >
                {m.tabGuide}
              </button>
            </div>

            <button
              type="button"
              className="icon-btn"
              aria-label={m.closeAria}
              onClick={onClose}
            >
              <X size={14} weight="bold" />
            </button>
          </div>
        </div>

        {/* Modal Body */}
        <div
          className="modal-body"
          onDragOver={(e) => {
            if (modalTab !== "import") return;
            e.preventDefault();
            setDraggingOver(true);
          }}
          onDragLeave={(e) => {
            if (e.currentTarget.contains(e.relatedTarget as Node | null)) {
              return;
            }
            setDraggingOver(false);
          }}
          onDrop={modalTab === "import" ? handleDropFile : undefined}
        >
          {modalTab === "import" ? (
            previewSheet ? (
              <>
                {/* File summary bar */}
                <div
                  className="card"
                  style={{
                    padding: "8px 11px",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: 10,
                    background: draggingOver ? "var(--surface-3)" : undefined,
                    borderColor: draggingOver ? "var(--primary)" : undefined,
                  }}
                >
                  <div style={{ minWidth: 0 }}>
                    <div
                      style={{
                        fontSize: 12.5,
                        fontWeight: 500,
                        color: "var(--ink)",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {activeCandidate
                        ? activeCandidate.fileName
                        : customPetDisplayName}
                    </div>
                    <div
                      className="tabular"
                      style={{
                        marginTop: 1,
                        fontSize: 11,
                        color: "var(--ink-subtle)",
                        display: "flex",
                        alignItems: "center",
                        gap: 6,
                        flexWrap: "wrap",
                      }}
                    >
                      <span>
                        {activeCandidate
                          ? `${activeCandidate.srcWidth}×${activeCandidate.srcHeight}`
                          : `${previewSheet.width}×${previewSheet.height}`}
                      </span>
                      <span>·</span>
                      <span>
                        {activeCandidate
                          ? formatBgKind(activeCandidate.backgroundKind, m)
                          : m.currentActiveBadge}
                      </span>
                    </div>
                  </div>

                  <button
                    type="button"
                    className="btn-secondary"
                    style={{
                      height: 26,
                      padding: "0 9px",
                      fontSize: 11.5,
                      flexShrink: 0,
                    }}
                    disabled={inspecting || saving}
                    onClick={() => fileInputRef.current?.click()}
                  >
                    <UploadSimple size={12.5} weight="bold" />
                    <span>{m.changeFile}</span>
                  </button>
                </div>

                {/* Live Animation / 8x7 Grid Preview Card */}
                <div className="card" style={{ overflow: "hidden" }}>
                  <div
                    style={{
                      padding: "8px 11px",
                      borderBottom: "1px solid var(--hairline)",
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "space-between",
                      gap: 10,
                    }}
                  >
                    <div className="segmented-control">
                      <button
                        type="button"
                        className={`segment-btn${previewMode === "animation" ? " is-active" : ""}`}
                        style={{ height: 22, padding: "0 8px", fontSize: 11 }}
                        onClick={() => setPreviewMode("animation")}
                      >
                        <Play
                          size={11}
                          weight={previewMode === "animation" ? "fill" : "regular"}
                        />
                        <span>{m.modeAnimation}</span>
                      </button>
                      <button
                        type="button"
                        className={`segment-btn${previewMode === "grid" ? " is-active" : ""}`}
                        style={{ height: 22, padding: "0 8px", fontSize: 11 }}
                        onClick={() => setPreviewMode("grid")}
                      >
                        <GridFour
                          size={11.5}
                          weight={previewMode === "grid" ? "fill" : "regular"}
                        />
                        <span>{m.modeGrid}</span>
                      </button>
                    </div>

                    <span
                      style={{
                        fontSize: 11,
                        color: "var(--ink-subtle)",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {previewMode === "animation"
                        ? m.rows[previewRow]?.desc
                        : m.gridHint}
                    </span>
                  </div>

                  {previewMode === "animation" ? (
                    <div
                      style={{
                        padding: "12px",
                        display: "flex",
                        alignItems: "center",
                        gap: 12,
                      }}
                    >
                      <div
                        className="sprite-stage-checker"
                        style={{
                          width: 88,
                          height: 88,
                          borderRadius: "var(--rounded-md)",
                          border: "1px solid var(--hairline)",
                          display: "inline-flex",
                          alignItems: "center",
                          justifyContent: "center",
                          flexShrink: 0,
                        }}
                      >
                        <SpriteCanvas
                          sheet={previewSheet}
                          row={previewRow}
                          fps={ROW_FPS[previewRow] ?? 6}
                          size={76}
                        />
                      </div>

                      <div
                        style={{
                          display: "flex",
                          flexWrap: "wrap",
                          gap: 5,
                          minWidth: 0,
                        }}
                      >
                        {m.rows.map((rowMeta, idx) => {
                          const isActive = previewRow === idx;
                          const isRowEmpty =
                            activeCandidate != null &&
                            !activeCandidate.rowHasContent[idx];
                          return (
                            <button
                              key={rowMeta.short}
                              type="button"
                              className={`state-chip${isActive ? " is-active" : ""}${isRowEmpty ? " is-empty" : ""}`}
                              title={rowMeta.desc}
                              onClick={() => setPreviewRow(idx)}
                            >
                              {isRowEmpty && (
                                <span
                                  aria-hidden="true"
                                  style={{
                                    width: 5,
                                    height: 5,
                                    borderRadius: "var(--rounded-pill)",
                                    background: "var(--warning)",
                                    flexShrink: 0,
                                  }}
                                />
                              )}
                              <span>{rowMeta.short}</span>
                            </button>
                          );
                        })}
                      </div>
                    </div>
                  ) : (
                    <div
                      style={{
                        padding: "12px",
                        display: "flex",
                        justifyContent: "center",
                      }}
                    >
                      <GridPreviewCanvas sheet={previewSheet} />
                    </div>
                  )}
                </div>

                {/* Validation feedback for newly chosen file */}
                {activeCandidate && (
                  <div
                    style={{
                      display: "flex",
                      flexDirection: "column",
                      gap: 6,
                    }}
                  >
                    {activeCandidate.issues.length === 0 ? (
                      <div
                        className="alert-inline is-success"
                        style={{ width: "100%" }}
                      >
                        <CheckCircle
                          size={13}
                          weight="fill"
                          style={{ flexShrink: 0 }}
                        />
                        <span>{m.statusPass}</span>
                      </div>
                    ) : (
                      activeCandidate.issues.map((issue) => (
                        <div
                          key={issue.code}
                          role={issue.severity === "error" ? "alert" : "status"}
                          className={`alert-inline${issue.severity === "error" ? " is-danger" : ""}`}
                          style={{ width: "100%" }}
                        >
                          <WarningCircle
                            size={13}
                            weight="fill"
                            style={{ flexShrink: 0 }}
                          />
                          <span>{formatIssueText(issue, m)}</span>
                        </div>
                      ))
                    )}
                  </div>
                )}

                {saveError && (
                  <div
                    role="alert"
                    className="alert-inline is-danger"
                    style={{ width: "100%" }}
                  >
                    <WarningCircle
                      size={13}
                      weight="fill"
                      style={{ flexShrink: 0 }}
                    />
                    <span>{saveError}</span>
                  </div>
                )}
              </>
            ) : (
              <>
                {/* Empty / Replace Dropzone */}
                <button
                  type="button"
                  className={`sprite-dropzone${draggingOver ? " is-dragging" : ""}`}
                  disabled={inspecting}
                  onClick={() => fileInputRef.current?.click()}
                >
                  <div
                    style={{
                      width: 34,
                      height: 34,
                      borderRadius: "var(--rounded-md)",
                      background: "var(--surface-1)",
                      border: "1px solid var(--hairline)",
                      display: "inline-flex",
                      alignItems: "center",
                      justifyContent: "center",
                      color: "var(--primary)",
                    }}
                  >
                    <UploadSimple size={16} weight="bold" />
                  </div>
                  <div
                    style={{
                      fontSize: 13,
                      fontWeight: 500,
                      color: "var(--ink)",
                    }}
                  >
                    {m.dropTitle}
                  </div>
                  <div
                    style={{
                      fontSize: 11.5,
                      color: "var(--ink-subtle)",
                      lineHeight: 1.4,
                    }}
                  >
                    {m.dropSubtitle}
                  </div>
                </button>

                {activeCandidate?.hasBlockingError && (
                  <div
                    style={{
                      display: "flex",
                      flexDirection: "column",
                      gap: 6,
                    }}
                  >
                    {activeCandidate.issues.map((issue) => (
                      <div
                        key={issue.code}
                        role="alert"
                        className="alert-inline is-danger"
                        style={{ width: "100%" }}
                      >
                        <WarningCircle
                          size={13}
                          weight="fill"
                          style={{ flexShrink: 0 }}
                        />
                        <span>{formatIssueText(issue, m)}</span>
                      </div>
                    ))}
                  </div>
                )}

                {saveError && (
                  <div
                    role="alert"
                    className="alert-inline is-danger"
                    style={{ width: "100%" }}
                  >
                    <WarningCircle
                      size={13}
                      weight="fill"
                      style={{ flexShrink: 0 }}
                    />
                    <span>{saveError}</span>
                  </div>
                )}

                <div style={{ display: "flex", justifyContent: "center" }}>
                  <button
                    type="button"
                    className="ghost-link"
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 5,
                      padding: "4px 8px",
                    }}
                    onClick={() => setModalTab("guide")}
                  >
                    <Sparkle size={12.5} weight="fill" />
                    <span>{m.needHelpLink}</span>
                    <ArrowRight size={11.5} weight="bold" />
                  </button>
                </div>
              </>
            )
          ) : (
            <>
              {/* AI Prompt Guide Tab */}
              <div
                className="card"
                style={{
                  padding: "10px 12px",
                  display: "flex",
                  flexDirection: "column",
                  gap: 8,
                }}
              >
                {m.guideSteps.map((stepText, idx) => (
                  <div
                    key={idx}
                    style={{
                      display: "flex",
                      alignItems: "flex-start",
                      gap: 9,
                    }}
                  >
                    <span
                      className="tabular"
                      style={{
                        width: 18,
                        height: 18,
                        borderRadius: "var(--rounded-pill)",
                        background: "var(--surface-2)",
                        border: "1px solid var(--hairline-strong)",
                        fontSize: 10.5,
                        fontWeight: 600,
                        color: "var(--ink)",
                        display: "inline-flex",
                        alignItems: "center",
                        justifyContent: "center",
                        flexShrink: 0,
                        marginTop: 1,
                      }}
                    >
                      {idx + 1}
                    </span>
                    <span
                      style={{
                        fontSize: 12,
                        color: "var(--ink-muted)",
                        lineHeight: 1.45,
                      }}
                    >
                      {stepText}
                    </span>
                  </div>
                ))}
              </div>

              {/* Universal Prompt Card */}
              <div className="card" style={{ overflow: "hidden" }}>
                <div
                  style={{
                    padding: "8px 11px",
                    borderBottom: "1px solid var(--hairline)",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: 8,
                  }}
                >
                  <span
                    style={{
                      fontSize: 12,
                      fontWeight: 500,
                      color: "var(--ink)",
                    }}
                  >
                    {m.promptHeader}
                  </span>

                  <div
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <div className="segmented-control">
                      <button
                        type="button"
                        className={`segment-btn${promptLang === "zh" ? " is-active" : ""}`}
                        style={{ height: 20, padding: "0 7px", fontSize: 11 }}
                        onClick={() => setPromptLang("zh")}
                      >
                        {m.promptLangZh}
                      </button>
                      <button
                        type="button"
                        className={`segment-btn${promptLang === "en" ? " is-active" : ""}`}
                        style={{ height: 20, padding: "0 7px", fontSize: 11 }}
                        onClick={() => setPromptLang("en")}
                      >
                        {m.promptLangEn}
                      </button>
                    </div>

                    <button
                      type="button"
                      className="btn-secondary"
                      style={{ height: 24, padding: "0 9px", fontSize: 11 }}
                      onClick={() => void handleCopyPrompt()}
                    >
                      {copied ? (
                        <Check size={12} weight="bold" />
                      ) : (
                        <Copy size={12} weight="regular" />
                      )}
                      <span>{copied ? m.copiedPrompt : m.copyPrompt}</span>
                    </button>
                  </div>
                </div>

                <div style={{ padding: 10 }}>
                  <pre className="prompt-code-box">
                    {promptLang === "zh" ? m.aiPromptZh : m.aiPromptEn}
                  </pre>
                </div>
              </div>

              {/* 7-Row Legend */}
              <div className="card" style={{ padding: "10px 12px" }}>
                <div className="eyebrow" style={{ marginBottom: 7 }}>
                  {m.rowLegendTitle}
                </div>
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "repeat(2, minmax(0, 1fr))",
                    gap: "5px 12px",
                  }}
                >
                  {m.rows.map((rowMeta) => (
                    <div
                      key={rowMeta.short}
                      style={{
                        display: "flex",
                        alignItems: "baseline",
                        gap: 6,
                        minWidth: 0,
                      }}
                    >
                      <span
                        style={{
                          fontSize: 11,
                          fontWeight: 500,
                          color: "var(--ink)",
                          flexShrink: 0,
                        }}
                      >
                        {rowMeta.short}
                      </span>
                      <span
                        style={{
                          fontSize: 11,
                          color: "var(--ink-subtle)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {rowMeta.desc}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            </>
          )}
        </div>

        {/* Modal Footer */}
        <div className="modal-footer">
          {useCustomPet ? (
            <button
              type="button"
              className="btn-secondary"
              style={{ height: 28, padding: "0 10px", fontSize: 12 }}
              disabled={saving}
              onClick={() => void handleReset()}
            >
              <ArrowCounterClockwise size={12.5} weight="regular" />
              <span>{m.removeCustom}</span>
            </button>
          ) : (
            <span style={{ fontSize: 11, color: "var(--ink-subtle)" }}>
              {m.specNote}
            </span>
          )}

          <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
            <button
              type="button"
              className="btn-secondary"
              style={{ height: 28, padding: "0 12px", fontSize: 12 }}
              onClick={onClose}
            >
              {m.cancel}
            </button>

            {modalTab === "guide" ? (
              <button
                type="button"
                className="btn-primary"
                style={{ height: 28, padding: "0 12px", fontSize: 12 }}
                onClick={() => setModalTab("import")}
              >
                {m.goToImport}
              </button>
            ) : (
              <button
                type="button"
                className="btn-primary"
                style={{ height: 28, padding: "0 12px", fontSize: 12 }}
                disabled={!canApply}
                onClick={() => void handleApply()}
              >
                {saving ? m.applying : m.apply}
              </button>
            )}
          </div>
        </div>
      </div>
    </div>,
    document.body
  );
}
