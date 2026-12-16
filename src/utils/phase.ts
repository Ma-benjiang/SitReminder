import { getMessages } from "../i18n";
import type { UiSnapshot } from "../types";

export interface PhaseIndicator {
  label: string;
  clock: string;
  dotColor: string;
  accentBorder: boolean;
  dotHalo: boolean;
  progress: number;
  progressColor: string;
}

export function getPhaseIndicator(snap: UiSnapshot): PhaseIndicator {
  const m = getMessages(snap.settings.language).miniBar;
  switch (snap.phase) {
    case "idle":
      return {
        label: m.idle,
        clock: "",
        dotColor: "var(--ink-tertiary)",
        accentBorder: false,
        dotHalo: false,
        progress: 0,
        progressColor: "transparent",
      };
    case "working": {
      const ratio =
        snap.workTargetSecs > 0
          ? Math.min(1, snap.workElapsedSecs / snap.workTargetSecs)
          : 0;
      return snap.away
        ? {
            label: m.away,
            clock: snap.workClock,
            dotColor: "var(--ink-tertiary)",
            accentBorder: false,
            dotHalo: false,
            progress: ratio,
            progressColor: "var(--ink-tertiary)",
          }
        : {
            label: m.sitting,
            clock: snap.workClock,
            dotColor: "var(--semantic-success)",
            accentBorder: false,
            dotHalo: false,
            progress: ratio,
            progressColor: "var(--semantic-success)",
          };
    }
    case "paused": {
      const ratio =
        snap.workTargetSecs > 0
          ? Math.min(1, snap.workElapsedSecs / snap.workTargetSecs)
          : 0;
      return {
        label: m.paused,
        clock: snap.workClock,
        dotColor: "var(--ink-muted)",
        accentBorder: false,
        dotHalo: false,
        progress: ratio,
        progressColor: "var(--ink-subtle)",
      };
    }
    case "prompted":
      return {
        label: m.dueStand,
        clock: snap.workClock,
        dotColor: "var(--primary-hover)",
        accentBorder: true,
        dotHalo: true,
        progress: 1,
        progressColor: "var(--primary-hover)",
      };
    case "standing": {
      const ratio =
        snap.standTargetSecs > 0
          ? Math.min(1, snap.stoodSecs / snap.standTargetSecs)
          : 0;
      return snap.sitPrompted
        ? {
            label: m.dueSit,
            clock: snap.standClock,
            dotColor: "var(--primary-hover)",
            accentBorder: true,
            dotHalo: true,
            progress: 1,
            progressColor: "var(--primary-hover)",
          }
        : snap.away
          ? {
              label: m.away,
              clock: snap.standClock,
              dotColor: "var(--ink-tertiary)",
              accentBorder: false,
              dotHalo: false,
              progress: ratio,
              progressColor: "var(--ink-tertiary)",
            }
          : {
              label: m.standing,
              clock: snap.standClock,
              dotColor: "var(--primary)",
              accentBorder: true,
              dotHalo: false,
              progress: ratio,
              progressColor: "var(--primary)",
            };
    }
    case "suspended":
      return {
        label: m.dnd,
        clock: snap.suspendText,
        dotColor: "var(--brand-secure)",
        accentBorder: false,
        dotHalo: false,
        progress: 0,
        progressColor: "transparent",
      };
  }
}
