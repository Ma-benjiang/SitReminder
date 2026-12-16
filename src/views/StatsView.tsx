import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { GearSix, Pause, Play } from "@phosphor-icons/react";
import { useAppState } from "../hooks/useAppState";
import {
  fallbackLanguage,
  formatCompactDuration,
  formatLongDuration,
  getMessages,
  splitKpiDuration,
} from "../i18n";
import type { DayStatDto } from "../types";
import { getPhaseIndicator } from "../utils/phase";

export function StatsView({ embedded = false }: { embedded?: boolean }) {
  const snap = useAppState();
  const [hoveredDate, setHoveredDate] = useState<string | null>(null);

  const lang = snap?.settings.language ?? fallbackLanguage();
  const m = getMessages(lang).stats;

  if (!snap) {
    return (
      <div style={{ padding: 24, color: "var(--ink-subtle)" }}>
        {getMessages(lang).loadingStats}
      </div>
    );
  }

  const { today, recent7Days } = snap;
  const maxStand = Math.max(1, ...recent7Days.map((d) => d.standMinutes));
  const hasAnyWeekStand = recent7Days.some((d) => d.standMinutes > 0);
  const hoveredDay: DayStatDto | null =
    hoveredDate !== null
      ? (recent7Days.find((d) => d.date === hoveredDate) ?? null)
      : null;
  const tableDays = [...recent7Days].reverse();

  const vis = getPhaseIndicator(snap);
  const todayStandKpi = splitKpiDuration(today.standMinutes, lang);
  const todaySitKpi = splitKpiDuration(today.sitMinutes, lang);
  const avgStandKpi =
    today.standCount > 0
      ? splitKpiDuration(today.averageStandMinutes, lang)
      : { value: "—", unit: "" };

  return (
    <div
      style={{
        minHeight: embedded ? "auto" : "100vh",
        background: "var(--canvas)",
        padding: embedded ? "12px 20px 12px" : "16px 20px 16px",
        display: "flex",
        flexDirection: "column",
        gap: 10,
      }}
    >
      {/* Header */}
      <div
        style={{
          display: "flex",
          alignItems: "center",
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
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
            }}
          >
            {m.title}
          </div>
        </div>

        {embedded ? (
          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 6,
              flexShrink: 0,
            }}
          >
            <div className="status-badge tabular" style={{ whiteSpace: "nowrap" }}>
              <span
                style={{
                  width: 6,
                  height: 6,
                  borderRadius: "9999px",
                  background: vis.dotColor,
                  boxShadow: vis.dotHalo ? "var(--dot-halo)" : "none",
                  flexShrink: 0,
                }}
              />
              <span>
                {vis.clock ? `${vis.label} · ${vis.clock}` : vis.label}
              </span>
            </div>

            {(snap.phase === "working" || snap.phase === "paused") && (
              <button
                type="button"
                className="icon-btn"
                title={
                  snap.phase === "paused"
                    ? m.actionResumeTimerTooltip
                    : m.actionPauseTooltip
                }
                aria-label={
                  snap.phase === "paused"
                    ? m.actionResumeTimerTooltip
                    : m.actionPauseTooltip
                }
                onClick={() => invoke("toggle_pause").catch(console.error)}
                style={{
                  width: 26,
                  height: 26,
                  border: "1px solid var(--hairline)",
                  background: "var(--surface-1)",
                }}
              >
                {snap.phase === "paused" ? (
                  <Play size={12.5} weight="fill" />
                ) : (
                  <Pause size={12.5} weight="fill" />
                )}
              </button>
            )}

            <button
              type="button"
              className={
                snap.phase === "prompted" ||
                (snap.phase === "standing" && snap.sitPrompted) ||
                snap.phase === "idle"
                  ? "btn-primary"
                  : "btn-secondary"
              }
              style={{
                height: 26,
                padding: "0 10px",
                fontSize: 11.5,
                whiteSpace: "nowrap",
              }}
              onClick={() => {
                const cmd =
                  snap.phase === "standing"
                    ? "confirm_sit_down"
                    : snap.phase === "suspended"
                      ? "resume_suspension"
                      : snap.phase === "idle"
                        ? "start_work"
                        : "start_standing";
                invoke(cmd).catch(console.error);
              }}
            >
              {snap.phase === "standing"
                ? m.actionSit
                : snap.phase === "suspended"
                  ? m.actionResume
                  : snap.phase === "idle"
                    ? m.actionStart
                    : m.actionStand}
            </button>
          </div>
        ) : (
          <button
            type="button"
            className="btn-secondary"
            style={{ height: 28, padding: "0 10px", fontSize: 12 }}
            onClick={() => invoke("open_settings").catch(console.error)}
          >
            <GearSix size={13.5} weight="regular" />
            <span>{m.openSettings}</span>
          </button>
        )}
      </div>

      {/* 2x2 Today KPI Grid */}
      <div
        style={{
          display: "grid",
          gridTemplateColumns: "1fr 1fr",
          gap: 8,
        }}
      >
        <KpiCard
          label={m.kpiRounds}
          value={`${today.rounds}`}
          unit={m.kpiRoundsUnit}
        />
        <KpiCard
          label={m.kpiStand}
          value={todayStandKpi.value}
          unit={todayStandKpi.unit}
          accent
        />
        <KpiCard
          label={m.kpiSit}
          value={todaySitKpi.value}
          unit={todaySitKpi.unit}
        />
        <KpiCard
          label={m.kpiAvg}
          value={avgStandKpi.value}
          unit={avgStandKpi.unit}
        />
      </div>

      {/* 7-day SVG Bar Chart */}
      <div className="card" style={{ padding: "11px 14px 9px" }}>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            marginBottom: 8,
          }}
        >
          <span
            style={{
              fontSize: 12.5,
              fontWeight: 500,
              letterSpacing: "-0.1px",
              color: "var(--ink-muted)",
            }}
          >
            {m.chartTitle}
          </span>
          <span
            className="tabular"
            style={{ fontSize: 11.5, color: "var(--ink-subtle)" }}
          >
            {hoveredDay
              ? m.chartHover(
                  hoveredDay.isToday ? m.todayLabel : hoveredDay.label,
                  formatCompactDuration(hoveredDay.standMinutes, lang),
                  formatCompactDuration(hoveredDay.sitMinutes, lang)
                )
              : m.chartSummary(
                  snap.weekRounds,
                  formatLongDuration(snap.weekStandMinutes, lang)
                )}
          </span>
        </div>

        <div style={{ position: "relative", width: "100%", height: 106 }}>
          <svg
            viewBox="0 0 400 106"
            width="100%"
            height="106"
            style={{ display: "block", overflow: "visible" }}
          >
            <line
              x1="4"
              y1="18"
              x2="396"
              y2="18"
              stroke="var(--hairline)"
              strokeWidth="1"
              strokeDasharray="2 3"
            />
            <line
              x1="4"
              y1="51"
              x2="396"
              y2="51"
              stroke="var(--hairline)"
              strokeWidth="1"
              strokeDasharray="2 3"
            />
            <line
              x1="4"
              y1="84"
              x2="396"
              y2="84"
              stroke="var(--hairline)"
              strokeWidth="1"
            />

            {recent7Days.map((day, idx) => {
              const slotW = 400 / recent7Days.length;
              const cx = slotW * (idx + 0.5);
              const barW = 24;
              const maxH = 66;
              const ratio = day.standMinutes / maxStand;
              const h = day.standMinutes > 0 ? Math.max(4, ratio * maxH) : 0;
              const y = 84 - h;
              const isHovered = hoveredDate === day.date;
              const fill = day.isToday
                ? isHovered
                  ? "var(--primary-hover)"
                  : "var(--primary)"
                : isHovered
                  ? "var(--brand-secure-hover)"
                  : "var(--brand-secure)";

              return (
                <g
                  key={day.date}
                  style={{ cursor: "default" }}
                  onMouseEnter={() => setHoveredDate(day.date)}
                  onMouseLeave={() => setHoveredDate(null)}
                >
                  <rect
                    x={slotW * idx}
                    y={0}
                    width={slotW}
                    height={106}
                    fill="transparent"
                  />
                  <rect
                    x={cx - barW / 2}
                    y={18}
                    width={barW}
                    height={maxH}
                    rx={4}
                    fill="var(--chart-track)"
                  />
                  <rect
                    className="chart-bar"
                    x={cx - barW / 2}
                    y={y}
                    width={barW}
                    height={h}
                    rx={4}
                    fill={fill}
                    opacity={h > 0 ? 1 : 0}
                  />
                  <text
                    className="chart-bar-label tabular"
                    x={cx}
                    y={h > 0 ? y - 4 : 78}
                    textAnchor="middle"
                    fill={
                      day.standMinutes > 0
                        ? "var(--ink-muted)"
                        : "var(--ink-tertiary)"
                    }
                    fontSize="10"
                    fontWeight="500"
                  >
                    {day.standMinutes}
                  </text>
                  <text
                    x={cx}
                    y={100}
                    textAnchor="middle"
                    fill={day.isToday ? "var(--ink)" : "var(--ink-subtle)"}
                    fontSize="10.5"
                    fontWeight={day.isToday ? "600" : "400"}
                  >
                    {day.isToday ? m.todayLabel : day.label}
                  </text>
                </g>
              );
            })}
          </svg>

          {!hasAnyWeekStand && (
            <div
              style={{
                position: "absolute",
                left: 0,
                right: 0,
                top: 40,
                textAlign: "center",
                fontSize: 11.5,
                color: "var(--ink-tertiary)",
                pointerEvents: "none",
              }}
            >
              {m.chartEmpty}
            </div>
          )}
        </div>
      </div>

      {/* 7-day table (today first) */}
      <div className="card" style={{ overflow: "hidden" }}>
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "1.3fr 0.9fr 0.95fr 0.95fr 0.9fr 0.8fr",
            padding: "6px 14px",
            borderBottom: "1px solid var(--hairline)",
            fontSize: 11,
            fontWeight: 500,
            color: "var(--ink-subtle)",
          }}
        >
          <span>{m.colDate}</span>
          <span style={{ textAlign: "right" }}>{m.colStands}</span>
          <span style={{ textAlign: "right" }}>{m.colStand}</span>
          <span style={{ textAlign: "right" }}>{m.colSit}</span>
          <span style={{ textAlign: "right" }}>{m.colLongest}</span>
          <span style={{ textAlign: "right" }}>{m.colRatio}</span>
        </div>

        {tableDays.map((day, idx) => (
          <div
            key={day.date}
            className={`tabular row-interactive${
              hoveredDate === day.date ? " is-highlighted" : ""
            }`}
            onMouseEnter={() => setHoveredDate(day.date)}
            onMouseLeave={() => setHoveredDate(null)}
            style={{
              display: "grid",
              gridTemplateColumns: "1.3fr 0.9fr 0.95fr 0.95fr 0.9fr 0.8fr",
              padding: "5px 14px",
              fontSize: 12,
              color: day.isToday ? "var(--ink)" : "var(--ink-muted)",
              borderBottom:
                idx === tableDays.length - 1
                  ? "none"
                  : "1px solid var(--hairline)",
            }}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              {day.isToday && (
                <span
                  style={{
                    width: 5,
                    height: 5,
                    borderRadius: "9999px",
                    background: "var(--primary)",
                  }}
                />
              )}
              {day.isToday ? m.todayLabel : day.fullDate}
            </span>
            <span style={{ textAlign: "right" }}>{day.rounds}</span>
            <span style={{ textAlign: "right" }}>
              {formatCompactDuration(day.standMinutes, lang)}
            </span>
            <span style={{ textAlign: "right", color: "var(--ink-subtle)" }}>
              {formatCompactDuration(day.sitMinutes, lang)}
            </span>
            <span style={{ textAlign: "right", color: "var(--ink-subtle)" }}>
              {formatCompactDuration(day.standMaxMinutes, lang)}
            </span>
            <span style={{ textAlign: "right", color: "var(--ink-subtle)" }}>
              {day.standRatioPercent !== null ? `${day.standRatioPercent}%` : "—"}
            </span>
          </div>
        ))}
      </div>

      {/* Footer lifetime summary */}
      <div
        className="tabular"
        style={{
          fontSize: 11.5,
          color: "var(--ink-tertiary)",
          textAlign: "center",
        }}
      >
        {m.footer(
          snap.totalRounds,
          formatLongDuration(snap.totalStandMinutes, lang),
          snap.activeDays30
        )}
      </div>
    </div>
  );
}

function KpiCard({
  label,
  value,
  unit,
  accent = false,
}: {
  label: string;
  value: string;
  unit: string;
  accent?: boolean;
}) {
  return (
    <div className="card" style={{ padding: "9px 13px" }}>
      <div
        style={{
          fontSize: 11.5,
          color: "var(--ink-subtle)",
          marginBottom: 3,
          display: "flex",
          alignItems: "center",
          gap: 6,
        }}
      >
        {accent && (
          <span
            style={{
              width: 5,
              height: 5,
              borderRadius: "9999px",
              background: "var(--primary)",
            }}
          />
        )}
        <span>{label}</span>
      </div>
      <div
        className="tabular"
        style={{
          display: "flex",
          alignItems: "baseline",
          gap: 4,
        }}
      >
        <span
          style={{
            fontSize: 20,
            fontWeight: 600,
            letterSpacing: "-0.4px",
            color: "var(--ink)",
            lineHeight: 1.2,
          }}
        >
          {value}
        </span>
        {unit && (
          <span style={{ fontSize: 12, color: "var(--ink-subtle)" }}>
            {unit}
          </span>
        )}
      </div>
    </div>
  );
}
