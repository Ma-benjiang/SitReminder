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
import type { DayStatDto, UiSnapshot } from "../types";
import { getPhaseIndicator } from "../utils/phase";

export function StatsView({
  embedded = false,
  snap: providedSnap,
}: {
  embedded?: boolean;
  snap?: UiSnapshot | null;
}) {
  const snap = useAppState(providedSnap);
  const [hoveredDate, setHoveredDate] = useState<string | null>(null);

  const lang = snap?.settings.language ?? fallbackLanguage();
  const m = getMessages(lang).stats;

  if (!snap) {
    const loader = (
      <div style={{ padding: 24, color: "var(--ink-subtle)" }}>
        {getMessages(lang).loadingStats}
      </div>
    );
    return embedded ? loader : <div className="app-shell">{loader}</div>;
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
  const isDue =
    snap.phase === "prompted" || (snap.phase === "standing" && snap.sitPrompted);
  const todayStandKpi = splitKpiDuration(today.standMinutes, lang);
  const todaySitKpi = splitKpiDuration(today.sitMinutes, lang);
  const avgStandKpi =
    today.standCount > 0
      ? splitKpiDuration(today.averageStandMinutes, lang)
      : { value: "—", unit: "" };

  const standPct =
    today.standRatioPercent !== null
      ? Math.max(0, Math.min(100, today.standRatioPercent))
      : null;

  const content = (
    <div
      className="page-body"
      style={{ padding: "12px var(--page-x) 14px", gap: 9 }}
    >
      {/* 1. Live Session Status Strip */}
      <div
        className="card"
        style={{
          position: "relative",
          overflow: "hidden",
          padding: "9px 14px",
        }}
      >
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
              gap: 8,
              minWidth: 0,
            }}
          >
            <span
              aria-hidden="true"
              className={isDue ? "banner-pulse-dot" : undefined}
              style={{
                width: 7,
                height: 7,
                borderRadius: "var(--rounded-pill)",
                background: vis.dotColor,
                boxShadow: vis.dotHalo ? "var(--dot-halo)" : "none",
                flexShrink: 0,
              }}
            />
            <span
              style={{
                fontSize: 13,
                fontWeight: 500,
                color: "var(--ink-muted)",
                whiteSpace: "nowrap",
              }}
            >
              {vis.label}
            </span>
            {vis.clock && (
              <>
                <span style={{ fontSize: 12, color: "var(--ink-tertiary)" }}>
                  ·
                </span>
                <span
                  className="tabular"
                  style={{
                    fontSize: 14,
                    fontWeight: 600,
                    letterSpacing: "-0.25px",
                    color: "var(--ink)",
                    whiteSpace: "nowrap",
                  }}
                >
                  {vis.clock}
                </span>
              </>
            )}
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 6,
              flexShrink: 0,
            }}
          >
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
                  width: 28,
                  height: 28,
                  border: "1px solid var(--hairline)",
                  background: "var(--surface-2)",
                }}
              >
                {snap.phase === "paused" ? (
                  <Play size={13} weight="fill" />
                ) : (
                  <Pause size={13} weight="fill" />
                )}
              </button>
            )}

            <button
              type="button"
              className={
                isDue || snap.phase === "idle" ? "btn-primary" : "btn-secondary"
              }
              style={{
                height: 28,
                padding: "0 11px",
                fontSize: 12,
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
        </div>

        {vis.progress > 0 && (
          <span
            aria-hidden="true"
            style={{
              position: "absolute",
              left: 12,
              right: 12,
              bottom: 0,
              height: 1.5,
              borderRadius: "var(--rounded-pill)",
              overflow: "hidden",
              pointerEvents: "none",
            }}
          >
            <span
              className="session-progress-fill"
              style={{
                width: `${Math.round(vis.progress * 100)}%`,
                background: vis.progressColor,
              }}
            />
          </span>
        )}
      </div>

      {/* 2. Unified Today Overview Card */}
      <div className="card" style={{ overflow: "hidden" }}>
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(4, minmax(0, 1fr))",
          }}
        >
          <KpiCell
            label={m.kpiRounds}
            value={`${today.rounds}`}
            unit={m.kpiRoundsUnit}
          />
          <KpiCell
            label={m.kpiStand}
            value={todayStandKpi.value}
            unit={todayStandKpi.unit}
            accent
          />
          <KpiCell
            label={m.kpiSit}
            value={todaySitKpi.value}
            unit={todaySitKpi.unit}
          />
          <KpiCell
            label={m.kpiAvg}
            value={avgStandKpi.value}
            unit={avgStandKpi.unit}
            isLast
          />
        </div>

        <div
          style={{
            padding: "7px 12px",
            borderTop: "1px solid var(--hairline)",
            background: "var(--surface-2)",
            display: "flex",
            alignItems: "center",
            gap: 10,
          }}
        >
          <div
            aria-hidden="true"
            style={{
              flex: 1,
              height: 4,
              borderRadius: "var(--rounded-pill)",
              background: "var(--ratio-track)",
              overflow: "hidden",
              display: "flex",
            }}
          >
            {standPct !== null && (
              <>
                <span
                  className="ratio-bar-segment"
                  style={{
                    width: `${standPct}%`,
                    background: "var(--primary)",
                  }}
                />
                <span
                  className="ratio-bar-segment"
                  style={{
                    width: `${100 - standPct}%`,
                    background: "var(--ratio-sit)",
                  }}
                />
              </>
            )}
          </div>
          <span
            className="tabular"
            style={{
              fontSize: 11,
              color: "var(--ink-subtle)",
              whiteSpace: "nowrap",
              flexShrink: 0,
            }}
          >
            {standPct !== null ? m.todayStandRatio(standPct) : m.todayNoActivity}
          </span>
        </div>
      </div>

      {/* 3. 7-day SVG Bar Chart */}
      <div className="card" style={{ padding: "10px 14px 8px" }}>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            marginBottom: 6,
            gap: 8,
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

        <div
          aria-hidden="true"
          style={{ position: "relative", width: "100%", height: 96 }}
        >
          <svg
            viewBox="0 0 440 96"
            width="100%"
            height="96"
            style={{ display: "block", overflow: "visible" }}
          >
            <line
              x1="4"
              y1="14"
              x2="436"
              y2="14"
              stroke="var(--hairline)"
              strokeWidth="1"
              strokeDasharray="2 3"
            />
            <line
              x1="4"
              y1="45"
              x2="436"
              y2="45"
              stroke="var(--hairline)"
              strokeWidth="1"
              strokeDasharray="2 3"
            />
            <line
              x1="4"
              y1="76"
              x2="436"
              y2="76"
              stroke="var(--hairline)"
              strokeWidth="1"
            />

            {recent7Days.map((day, idx) => {
              const slotW = 440 / recent7Days.length;
              const cx = slotW * (idx + 0.5);
              const barW = 26;
              const maxH = 62;
              const ratio = day.standMinutes / maxStand;
              const h = day.standMinutes > 0 ? Math.max(4, ratio * maxH) : 0;
              const y = 76 - h;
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
                    height={96}
                    fill="transparent"
                  />
                  <rect
                    x={cx - barW / 2}
                    y={14}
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
                  {day.standMinutes > 0 && (
                    <text
                      className="chart-bar-label tabular"
                      x={cx}
                      y={y - 4}
                      textAnchor="middle"
                      fill="var(--ink-muted)"
                      fontSize="10"
                      fontWeight="500"
                    >
                      {day.standMinutes >= 60
                        ? formatCompactDuration(day.standMinutes, lang)
                        : day.standMinutes}
                    </text>
                  )}
                  <text
                    x={cx}
                    y={91}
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
                top: 35,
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

      {/* 4. 7-day Detail Table (today first) */}
      <div
        role="table"
        aria-label={m.chartTitle}
        className="card"
        style={{ overflow: "hidden" }}
      >
        <div role="rowgroup">
          <div
            role="row"
            style={{
              display: "grid",
              gridTemplateColumns: "1.35fr 0.9fr 1fr 1fr 0.95fr 0.8fr",
              padding: "6px 14px",
              borderBottom: "1px solid var(--hairline)",
              fontSize: 11,
              fontWeight: 500,
              color: "var(--ink-subtle)",
            }}
          >
            <span role="columnheader">{m.colDate}</span>
            <span role="columnheader" style={{ textAlign: "right" }}>
              {m.colStands}
            </span>
            <span role="columnheader" style={{ textAlign: "right" }}>
              {m.colStand}
            </span>
            <span role="columnheader" style={{ textAlign: "right" }}>
              {m.colSit}
            </span>
            <span role="columnheader" style={{ textAlign: "right" }}>
              {m.colLongest}
            </span>
            <span role="columnheader" style={{ textAlign: "right" }}>
              {m.colRatio}
            </span>
          </div>
        </div>

        <div role="rowgroup">
          {tableDays.map((day, idx) => (
            <div
              key={day.date}
              role="row"
              className={`tabular row-interactive${
                hoveredDate === day.date ? " is-highlighted" : ""
              }`}
              onMouseEnter={() => setHoveredDate(day.date)}
              onMouseLeave={() => setHoveredDate(null)}
              style={{
                display: "grid",
                gridTemplateColumns: "1.35fr 0.9fr 1fr 1fr 0.95fr 0.8fr",
                padding: "5.5px 14px",
                fontSize: 12,
                color: day.isToday ? "var(--ink)" : "var(--ink-muted)",
                borderBottom:
                  idx === tableDays.length - 1
                    ? "none"
                    : "1px solid var(--hairline)",
              }}
            >
              <span
                role="cell"
                style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
              >
                {day.isToday && (
                  <span
                    aria-hidden="true"
                    style={{
                      width: 5,
                      height: 5,
                      borderRadius: "var(--rounded-pill)",
                      background: "var(--primary)",
                    }}
                  />
                )}
                {day.isToday ? m.todayLabel : day.fullDate}
              </span>
              <span role="cell" style={{ textAlign: "right" }}>
                {day.rounds}
              </span>
              <span role="cell" style={{ textAlign: "right" }}>
                {formatCompactDuration(day.standMinutes, lang)}
              </span>
              <span
                role="cell"
                style={{ textAlign: "right", color: "var(--ink-subtle)" }}
              >
                {formatCompactDuration(day.sitMinutes, lang)}
              </span>
              <span
                role="cell"
                style={{ textAlign: "right", color: "var(--ink-subtle)" }}
              >
                {formatCompactDuration(day.standMaxMinutes, lang)}
              </span>
              <span
                role="cell"
                style={{ textAlign: "right", color: "var(--ink-subtle)" }}
              >
                {day.standRatioPercent !== null
                  ? `${day.standRatioPercent}%`
                  : "—"}
              </span>
            </div>
          ))}
        </div>
      </div>

      {/* 5. Footer lifetime summary */}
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
          onClick={() => invoke("open_settings").catch(console.error)}
        >
          <GearSix size={13.5} weight="regular" />
          <span>{m.openSettings}</span>
        </button>
      </div>
      <div className="app-scroll">{content}</div>
    </div>
  );
}

function KpiCell({
  label,
  value,
  unit,
  accent = false,
  isLast = false,
}: {
  label: string;
  value: string;
  unit: string;
  accent?: boolean;
  isLast?: boolean;
}) {
  return (
    <div
      style={{
        padding: "10px 12px",
        borderRight: isLast ? "none" : "1px solid var(--hairline)",
        minWidth: 0,
      }}
    >
      <div
        style={{
          fontSize: 11,
          color: "var(--ink-subtle)",
          marginBottom: 2,
          display: "flex",
          alignItems: "center",
          gap: 5,
          whiteSpace: "nowrap",
          overflow: "hidden",
          textOverflow: "ellipsis",
        }}
      >
        {accent && (
          <span
            style={{
              width: 5,
              height: 5,
              borderRadius: "var(--rounded-pill)",
              background: "var(--primary)",
              flexShrink: 0,
            }}
          />
        )}
        <span
          style={{
            overflow: "hidden",
            textOverflow: "ellipsis",
          }}
        >
          {label}
        </span>
      </div>
      <div
        className="tabular"
        style={{
          display: "flex",
          alignItems: "baseline",
          gap: 3,
        }}
      >
        <span
          style={{
            fontSize: 18.5,
            fontWeight: 600,
            letterSpacing: "-0.4px",
            color: "var(--ink)",
            lineHeight: 1.2,
          }}
        >
          {value}
        </span>
        {unit && (
          <span style={{ fontSize: 11.5, color: "var(--ink-subtle)" }}>
            {unit}
          </span>
        )}
      </div>
    </div>
  );
}
