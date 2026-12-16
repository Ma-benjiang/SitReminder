import type { ReactNode } from "react";
import { Minus, Monitor, Moon, Plus, Sun } from "lucide-react";
import type { ThemeMode } from "../types";

export function themeOptions(labels: {
  themeSystem: string;
  themeDark: string;
  themeLight: string;
}): { id: ThemeMode; label: string; icon: ReactNode }[] {
  return [
    {
      id: "system",
      label: labels.themeSystem,
      icon: <Monitor size={11.5} strokeWidth={1.8} />,
    },
    {
      id: "dark",
      label: labels.themeDark,
      icon: <Moon size={12} strokeWidth={1.9} />,
    },
    {
      id: "light",
      label: labels.themeLight,
      icon: <Sun size={12} strokeWidth={1.9} />,
    },
  ];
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
  const dec = () => onChange(Math.max(min, value - step));
  const inc = () => onChange(Math.min(max, value + step));

  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: 12,
        padding: "7px 14px",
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
        style={{
          display: "inline-flex",
          alignItems: "center",
          background: "var(--surface-2)",
          border: "1px solid var(--hairline)",
          borderRadius: "var(--rounded-md)",
          overflow: "hidden",
          flexShrink: 0,
        }}
      >
        <button
          type="button"
          className="stepper-btn"
          disabled={!canDec}
          onClick={dec}
          aria-label={decAria}
          style={{ borderRight: "1px solid var(--hairline)" }}
        >
          <Minus size={12} />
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
          className="stepper-btn"
          disabled={!canInc}
          onClick={inc}
          aria-label={incAria}
          style={{ borderLeft: "1px solid var(--hairline)" }}
        >
          <Plus size={12} />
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
  options: { id: T; label: string; icon?: ReactNode }[];
  onChange: (next: T) => void;
}) {
  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "7px 14px",
      }}
    >
      <span style={{ fontSize: 13, color: "var(--ink)" }}>{label}</span>

      <div
        role="group"
        aria-label={label}
        style={{
          display: "inline-flex",
          alignItems: "center",
          gap: 2,
          padding: 2,
          borderRadius: "var(--rounded-md)",
          background: "var(--surface-2)",
          border: "1px solid var(--hairline)",
        }}
      >
        {options.map((opt) => {
          const active = value === opt.id;
          return (
            <button
              key={opt.id}
              type="button"
              className={`segment-btn${active ? " is-active" : ""}`}
              onClick={() => onChange(opt.id)}
            >
              {opt.icon}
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
  checked,
  onChange,
}: {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      className="row-interactive"
      onClick={() => onChange(!checked)}
      style={{
        width: "100%",
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: 12,
        padding: description ? "7px 14px" : "8px 14px",
        textAlign: "left",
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

      <span
        aria-hidden="true"
        style={{
          width: 32,
          height: 18,
          borderRadius: "9999px",
          background: checked ? "var(--primary)" : "var(--surface-3)",
          border: `1px solid ${
            checked ? "var(--primary)" : "var(--hairline-strong)"
          }`,
          padding: 2,
          display: "inline-flex",
          alignItems: "center",
          transition: "background-color 140ms ease, border-color 140ms ease",
          flexShrink: 0,
        }}
      >
        <span
          style={{
            width: 12,
            height: 12,
            borderRadius: "9999px",
            background: "var(--on-primary)",
            transform: checked ? "translateX(14px)" : "translateX(0px)",
            transition: "transform 140ms ease",
          }}
        />
      </span>
    </button>
  );
}
