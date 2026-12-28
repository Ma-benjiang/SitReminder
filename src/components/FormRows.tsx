import { useCallback, useEffect, useRef, type ReactNode } from "react";
import { Minus, Monitor, Moon, Plus, Sun } from "@phosphor-icons/react";
import type { ThemeMode } from "../types";

export function themeOptions(labels: {
  themeSystem: string;
  themeDark: string;
  themeLight: string;
}): { id: ThemeMode; label: string; icon: (active: boolean) => ReactNode }[] {
  return [
    {
      id: "system",
      label: labels.themeSystem,
      icon: (active: boolean) => (
        <Monitor size={13} weight={active ? "fill" : "regular"} />
      ),
    },
    {
      id: "dark",
      label: labels.themeDark,
      icon: (active: boolean) => (
        <Moon size={13} weight={active ? "fill" : "regular"} />
      ),
    },
    {
      id: "light",
      label: labels.themeLight,
      icon: (active: boolean) => (
        <Sun size={13} weight={active ? "fill" : "regular"} />
      ),
    },
  ];
}

export interface RhythmPreset {
  id: "light" | "recommended" | "deep";
  workMinutes: number;
  standMinutes: number;
  idlePauseMinutes: number;
  recommended?: boolean;
}

export const RHYTHM_PRESETS: readonly RhythmPreset[] = [
  { id: "light", workMinutes: 45, standMinutes: 10, idlePauseMinutes: 5 },
  {
    id: "recommended",
    workMinutes: 60,
    standMinutes: 10,
    idlePauseMinutes: 5,
    recommended: true,
  },
  { id: "deep", workMinutes: 90, standMinutes: 15, idlePauseMinutes: 5 },
];

export function RhythmPresetPicker({
  workMinutes,
  standMinutes,
  ariaLabel,
  recommendedTag,
  labels,
  pairLabel,
  onSelect,
}: {
  workMinutes: number;
  standMinutes: number;
  ariaLabel: string;
  recommendedTag: string;
  labels: Record<RhythmPreset["id"], string>;
  pairLabel: (work: number, stand: number) => string;
  onSelect: (preset: RhythmPreset) => void;
}) {
  const btnRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const activeIdx = RHYTHM_PRESETS.findIndex(
    (p) =>
      Math.round(workMinutes) === p.workMinutes &&
      Math.round(standMinutes) === p.standMinutes
  );

  const handleKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    e.preventDefault();
    const cur = activeIdx >= 0 ? activeIdx : 0;
    const delta = e.key === "ArrowRight" ? 1 : -1;
    const nextIdx = (cur + delta + RHYTHM_PRESETS.length) % RHYTHM_PRESETS.length;
    onSelect(RHYTHM_PRESETS[nextIdx]);
    btnRefs.current[nextIdx]?.focus();
  };

  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      onKeyDown={handleKeyDown}
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
        gap: 8,
      }}
    >
      {RHYTHM_PRESETS.map((preset, idx) => {
        const active = idx === activeIdx;
        const tabStop = activeIdx >= 0 ? active : idx === 0;
        return (
          <button
            key={preset.id}
            ref={(el) => {
              btnRefs.current[idx] = el;
            }}
            type="button"
            role="radio"
            aria-checked={active}
            tabIndex={tabStop ? 0 : -1}
            className={`rhythm-preset-btn${active ? " is-active" : ""}`}
            onClick={() => onSelect(preset)}
          >
            <span
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 5,
                minWidth: 0,
              }}
            >
              <span
                style={{
                  fontSize: 13,
                  fontWeight: 600,
                  color: active ? "var(--ink)" : "var(--ink-muted)",
                  lineHeight: 1.25,
                }}
              >
                {labels[preset.id]}
              </span>
              {preset.recommended && (
                <span className="rhythm-badge">{recommendedTag}</span>
              )}
            </span>
            <span
              className="tabular"
              style={{
                fontSize: 11,
                color: active ? "var(--ink-muted)" : "var(--ink-subtle)",
                lineHeight: 1.3,
              }}
            >
              {pairLabel(preset.workMinutes, preset.standMinutes)}
            </span>
          </button>
        );
      })}
    </div>
  );
}

export function Divider() {
  return <div style={{ height: 1, background: "var(--hairline)" }} />;
}

export function StepperRow({
  label,
  description,
  unit,
  decAria,
  incAria,
  value,
  min,
  max,
  step,
  onChange,
}: {
  label: string;
  description?: string;
  unit: string;
  decAria: string;
  incAria: string;
  value: number;
  min: number;
  max: number;
  step: number;
  onChange: (next: number) => void;
}) {
  const canDec = value > min;
  const canInc = value < max;

  const latestRef = useRef({ value, min, max, step, onChange });
  latestRef.current = { value, min, max, step, onChange };

  const delayTimerRef = useRef<number | null>(null);
  const repeatTimerRef = useRef<number | null>(null);
  const didRepeatRef = useRef(false);

  const stopRepeat = useCallback(() => {
    if (delayTimerRef.current !== null) {
      window.clearTimeout(delayTimerRef.current);
      delayTimerRef.current = null;
    }
    if (repeatTimerRef.current !== null) {
      window.clearInterval(repeatTimerRef.current);
      repeatTimerRef.current = null;
    }
  }, []);

  useEffect(() => {
    window.addEventListener("blur", stopRepeat);
    return () => {
      window.removeEventListener("blur", stopRepeat);
      stopRepeat();
    };
  }, [stopRepeat]);

  const applyDelta = useCallback((delta: number) => {
    const cur = latestRef.current;
    const next = Math.max(cur.min, Math.min(cur.max, cur.value + delta));
    if (next !== cur.value) {
      cur.value = next;
      cur.onChange(next);
      return true;
    }
    return false;
  }, []);

  const startRepeat = (dir: -1 | 1) => (e: React.PointerEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    if ((dir === -1 && !canDec) || (dir === 1 && !canInc)) return;
    stopRepeat();
    didRepeatRef.current = false;

    delayTimerRef.current = window.setTimeout(() => {
      didRepeatRef.current = true;
      if (!applyDelta(dir * latestRef.current.step)) {
        stopRepeat();
        return;
      }
      repeatTimerRef.current = window.setInterval(() => {
        if (!applyDelta(dir * latestRef.current.step)) {
          stopRepeat();
        }
      }, 75);
    }, 380);
  };

  const handleStepClick = (dir: -1 | 1) => () => {
    stopRepeat();
    if (didRepeatRef.current) {
      didRepeatRef.current = false;
      return;
    }
    applyDelta(dir * step);
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "ArrowUp" || e.key === "ArrowRight") {
      e.preventDefault();
      applyDelta(step);
    } else if (e.key === "ArrowDown" || e.key === "ArrowLeft") {
      e.preventDefault();
      applyDelta(-step);
    } else if (e.key === "PageUp") {
      e.preventDefault();
      applyDelta(step * 5);
    } else if (e.key === "PageDown") {
      e.preventDefault();
      applyDelta(-step * 5);
    } else if (e.key === "Home") {
      e.preventDefault();
      if (value !== min) onChange(min);
    } else if (e.key === "End") {
      e.preventDefault();
      if (value !== max) onChange(max);
    }
  };

  return (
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
        <div style={{ fontSize: 13, color: "var(--ink)", lineHeight: 1.3 }}>
          {label}
        </div>
        {description && (
          <div
            style={{
              marginTop: 2,
              fontSize: 11,
              color: "var(--ink-subtle)",
              lineHeight: 1.35,
            }}
          >
            {description}
          </div>
        )}
      </div>

      <div
        role="spinbutton"
        tabIndex={0}
        aria-label={label}
        aria-valuemin={min}
        aria-valuemax={max}
        aria-valuenow={value}
        aria-valuetext={`${value} ${unit}`}
        onKeyDown={handleKeyDown}
        className="stepper-shell"
      >
        <button
          type="button"
          tabIndex={-1}
          className="stepper-btn"
          disabled={!canDec}
          onPointerDown={startRepeat(-1)}
          onPointerUp={stopRepeat}
          onPointerLeave={stopRepeat}
          onPointerCancel={stopRepeat}
          onClick={handleStepClick(-1)}
          aria-label={decAria}
          style={{ borderRight: "1px solid var(--hairline)" }}
        >
          <Minus size={12.5} weight="bold" />
        </button>

        <span
          className="tabular"
          style={{
            minWidth: 66,
            textAlign: "center",
            fontSize: 12.5,
            fontWeight: 500,
            color: "var(--ink)",
          }}
        >
          {value} {unit}
        </span>

        <button
          type="button"
          tabIndex={-1}
          className="stepper-btn"
          disabled={!canInc}
          onPointerDown={startRepeat(1)}
          onPointerUp={stopRepeat}
          onPointerLeave={stopRepeat}
          onPointerCancel={stopRepeat}
          onClick={handleStepClick(1)}
          aria-label={incAria}
          style={{ borderLeft: "1px solid var(--hairline)" }}
        >
          <Plus size={12.5} weight="bold" />
        </button>
      </div>
    </div>
  );
}

export function SegmentedRow<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: {
    id: T;
    label: string;
    icon?: ReactNode | ((active: boolean) => ReactNode);
  }[];
  onChange: (next: T) => void;
}) {
  const btnRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const handleGroupKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    e.preventDefault();
    const curIdx = Math.max(
      0,
      options.findIndex((opt) => opt.id === value)
    );
    const delta = e.key === "ArrowRight" ? 1 : -1;
    const nextIdx = (curIdx + delta + options.length) % options.length;
    onChange(options[nextIdx].id);
    btnRefs.current[nextIdx]?.focus();
  };

  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: 12,
        padding: "9px 14px",
      }}
    >
      <span style={{ fontSize: 13, color: "var(--ink)" }}>{label}</span>

      <div
        role="radiogroup"
        aria-label={label}
        onKeyDown={handleGroupKeyDown}
        className="segmented-control"
      >
        {options.map((opt, idx) => {
          const active = value === opt.id;
          return (
            <button
              key={opt.id}
              ref={(el) => {
                btnRefs.current[idx] = el;
              }}
              type="button"
              role="radio"
              aria-checked={active}
              tabIndex={active ? 0 : -1}
              className={`segment-btn${active ? " is-active" : ""}`}
              onClick={() => onChange(opt.id)}
            >
              {typeof opt.icon === "function" ? opt.icon(active) : opt.icon}
              <span>{opt.label}</span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

export function ToggleRow({
  label,
  description,
  leading,
  checked,
  onChange,
}: {
  label: string;
  description?: string;
  leading?: ReactNode;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      className="row-interactive"
      onClick={() => onChange(!checked)}
      style={{
        width: "100%",
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: 12,
        padding: description ? "9px 14px" : "10px 14px",
        textAlign: "left",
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
        {leading}
        <div style={{ minWidth: 0 }}>
          <div style={{ fontSize: 13, color: "var(--ink)", lineHeight: 1.3 }}>
            {label}
          </div>
          {description && (
            <div
              style={{
                marginTop: 2,
                fontSize: 11,
                color: "var(--ink-subtle)",
                lineHeight: 1.35,
              }}
            >
              {description}
            </div>
          )}
        </div>
      </div>

      <span
        aria-hidden="true"
        className={`toggle-track${checked ? " is-checked" : ""}`}
      >
        <span className="toggle-thumb" />
      </span>
    </button>
  );
}
