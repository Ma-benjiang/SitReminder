export type Phase =
  | "idle"
  | "working"
  | "prompted"
  | "paused"
  | "standing"
  | "suspended";

export type ThemeMode = "system" | "dark" | "light";
export type Language = "zh" | "en";
export type PetDockEdge = "none" | "left" | "right";

export interface PetDockState {
  edge: PetDockEdge;
  tucked: boolean;
  dragging: boolean;
}

export interface SettingsData {
  workMinutes: number;
  standMinutes: number;
  idlePauseMinutes: number;
  showOverlay: boolean;
  pauseInFullscreen: boolean;
  playSound: boolean;
  showMiniBar: boolean;
  petEdgeAutoHide: boolean;
  useCustomPet: boolean;
  useNotification: boolean;
  theme: ThemeMode;
  language: Language;
}

export interface DayStatDto {
  date: string;
  label: string;
  fullDate: string;
  isToday: boolean;
  rounds: number;
  standMinutes: number;
  sitMinutes: number;
  standMaxMinutes: number;
  standCount: number;
  averageStandMinutes: number;
  standRatioPercent: number | null;
}

export interface UiSnapshot {
  phase: Phase;
  away: boolean;
  sitPrompted: boolean;
  promptPreview: boolean;
  onboardingCompleted: boolean;
  fullscreenBusy: boolean;
  shortcutRegistered: boolean;
  workElapsedSecs: number;
  workTargetSecs: number;
  stoodSecs: number;
  standTargetSecs: number;
  suspendRemainingSecs: number;
  workClock: string;
  overtimeClock: string;
  standClock: string;
  suspendText: string;
  shortcutLabel: string;
  platform: string;
  launchAtLogin: boolean;
  settings: SettingsData;
  today: DayStatDto;
  recent7Days: DayStatDto[];
  weekRounds: number;
  weekStandMinutes: number;
  totalRounds: number;
  totalStandMinutes: number;
  activeDays30: number;
}

export interface ToastPayload {
  title: string;
  body: string;
  seconds: number;
  variant: "primary" | "success" | "muted";
}

export type PromptAnchorMode = "standalone" | "bubbleLeft" | "bubbleRight";

export interface PromptPlacement {
  mode: PromptAnchorMode;
  tailY: number;
}
