import type { Language } from "./types";

export interface Messages {
  loadingStats: string;
  loadingSettings: string;
  mainTabs: {
    tablistAria: string;
    stats: string;
    settings: string;
    guide: string;
  };
  miniBar: {
    idle: string;
    away: string;
    sitting: string;
    paused: string;
    dueStand: string;
    dueSit: string;
    standing: string;
    dnd: string;
    standUpTooltip: (shortcut: string) => string;
    pauseTooltip: string;
    resumeTooltip: string;
    sitDownButton: string;
    sitDownTooltip: (shortcut: string) => string;
    resumeDndTooltip: string;
    startTooltip: string;
    menuTooltip: string;
    petTooltip: (summary: string, shortcut: string) => string;
  };
  prompt: {
    eyebrowLive: string;
    eyebrowPreview: string;
    satBadge: (clock: string) => string;
    previewBadge: string;
    title: string;
    subtitleLive: string;
    subtitlePreview: string;
    subtitlePreviewWin: string;
    autoDeferHint: string;
    quietOneHour: string;
    previewHint: string;
    dismissTooltip: string;
    standNow: string;
    deferFive: string;
    closePreview: string;
    sitEyebrow: string;
    stoodBadge: (clock: string) => string;
    sitTitle: string;
    sitSubtitle: string;
    sitNow: string;
    standMoreFive: string;
    sitAutoHideHint: string;
  };
  stats: {
    eyebrow: string;
    title: string;
    openSettings: string;
    actionStand: string;
    actionSit: string;
    actionResume: string;
    actionStart: string;
    actionPauseTooltip: string;
    actionResumeTimerTooltip: string;
    kpiRounds: string;
    kpiRoundsUnit: string;
    kpiStand: string;
    kpiSit: string;
    kpiAvg: string;
    chartTitle: string;
    chartSummary: (rounds: number, standText: string) => string;
    chartHover: (dayLabel: string, standText: string, sitText: string) => string;
    chartEmpty: string;
    todayLabel: string;
    colDate: string;
    colStands: string;
    colStand: string;
    colSit: string;
    colLongest: string;
    colRatio: string;
    footer: (rounds: number, standText: string, activeDays30: number) => string;
  };
  settings: {
    eyebrow: string;
    title: string;
    openStats: string;
    openOnboarding: string;
    subtitle: string;
    workMinutesLabel: string;
    standMinutesLabel: string;
    idleMinutesLabel: string;
    idleMinutesDesc: string;
    minuteUnit: string;
    decAria: (label: string) => string;
    incAria: (label: string) => string;
    themeLabel: string;
    themeSystem: string;
    themeDark: string;
    themeLight: string;
    languageLabel: string;
    languageZh: string;
    languageEn: string;
    showOverlayLabel: string;
    showOverlayLabelWin: string;
    showOverlayDesc: string;
    showOverlayDescWin: string;
    pauseFullscreenLabel: string;
    pauseFullscreenDesc: string;
    playSoundLabel: string;
    useNotificationLabel: string;
    useNotificationDesc: string;
    showMiniBarLabel: string;
    showMiniBarDesc: string;
    petEdgeAutoHideLabel: string;
    petEdgeAutoHideDesc: string;
    petSpriteLabel: string;
    petSpriteDefaultName: string;
    petSpriteCustomName: string;
    petSpriteHint: string;
    petImportButton: string;
    petResetButton: string;
    petImportError: string;
    autostartLabel: string;
    shortcutLabel: string;
    shortcutConflict: string;
    shortcutConflictTooltip: string;
    previewButton: string;
    footer: (rounds: number, standText: string) => string;
  };
  onboarding: {
    stepLabel: (step: number, total: number) => string;
    step1Eyebrow: string;
    step1Title: string;
    step1Subtitle: string;
    principles: { title: string; desc: string }[];
    step2Eyebrow: string;
    step2Title: string;
    step2Subtitle: string;
    step3Eyebrow: string;
    step3Title: string;
    step3Subtitle: string;
    shortcutCardTitle: string;
    shortcutCardDesc: (shortcut: string) => string;
    trayCardTitleMac: string;
    trayCardDescMac: string;
    trayCardTitleWin: string;
    trayCardDescWin: string;
    previewCardTitle: string;
    previewCardDesc: string;
    skip: string;
    back: string;
    next: string;
    startNow: string;
    doneRevisit: string;
    backToMain: string;
  };
}

export function formatCompactDuration(minutes: number, lang: Language): string {
  const m = Math.max(0, Math.round(minutes));
  if (m >= 60) {
    const h = Math.floor(m / 60);
    const rem = m % 60;
    return rem > 0 ? `${h}h ${rem}m` : `${h}h`;
  }
  return lang === "zh" ? `${m} 分` : `${m}m`;
}

export function formatLongDuration(minutes: number, lang: Language): string {
  const m = Math.max(0, Math.round(minutes));
  if (m >= 60) {
    const h = Math.floor(m / 60);
    const rem = m % 60;
    if (lang === "zh") {
      return rem > 0 ? `${h} 小时 ${rem} 分` : `${h} 小时`;
    }
    return rem > 0 ? `${h}h ${rem}m` : `${h}h`;
  }
  return lang === "zh" ? `${m} 分钟` : `${m} min`;
}

export function splitKpiDuration(
  minutes: number,
  lang: Language
): { value: string; unit: string } {
  const m = Math.max(0, Math.round(minutes));
  if (m >= 60) {
    const h = Math.floor(m / 60);
    const rem = m % 60;
    return {
      value: rem > 0 ? `${h}h ${rem}m` : `${h}h`,
      unit: "",
    };
  }
  return {
    value: `${m}`,
    unit: lang === "zh" ? "分" : "min",
  };
}

const MESSAGES: Record<Language, Messages> = {
  zh: {
    loadingStats: "正在加载统计…",
    loadingSettings: "正在加载设置…",
    mainTabs: {
      tablistAria: "主视图切换",
      stats: "统计",
      settings: "设置",
      guide: "引导",
    },
    miniBar: {
      idle: "未开始",
      away: "离开",
      sitting: "就坐",
      paused: "已暂停",
      dueStand: "该站了",
      dueSit: "该坐了",
      standing: "站立",
      dnd: "免打扰",
      standUpTooltip: (sc) => `我站起来了（${sc}）`,
      pauseTooltip: "暂停计时",
      resumeTooltip: "继续计时",
      sitDownButton: "坐下了",
      sitDownTooltip: (sc) => `确认坐下，开启下一轮（${sc}）`,
      resumeDndTooltip: "结束免打扰并恢复提醒",
      startTooltip: "开始计时",
      menuTooltip: "打开菜单",
      petTooltip: (summary, sc) =>
        summary
          ? `${summary} · 拖动可贴边吸附，双击切换站立/坐下（${sc}）`
          : "拖动可贴边吸附，右键打开菜单",
    },
    prompt: {
      eyebrowLive: "站立提醒",
      eyebrowPreview: "效果预览",
      satBadge: (clock) => `已坐 ${clock}`,
      previewBadge: "预览",
      title: "该站起来了",
      subtitleLive: "站着继续办公，让身体换个姿势",
      subtitlePreview: "到点时在右上角轻柔提醒 · 仅预览",
      subtitlePreviewWin: "到点时在右下角轻柔提醒 · 仅预览",
      autoDeferHint: "90 秒无操作自动顺延 5 分钟",
      quietOneHour: "免打扰 1h",
      previewHint: "预览模式不会改动当前计时与统计",
      dismissTooltip: "关闭并顺延 5 分钟",
      standNow: "我站起来了",
      deferFive: "再坐 5 分",
      closePreview: "关闭",
      sitEyebrow: "站立达标",
      stoodBadge: (clock) => `已站 ${clock}`,
      sitTitle: "可以坐下了",
      sitSubtitle: "站立目标已达成，坐下开启下一轮",
      sitNow: "我已坐下",
      standMoreFive: "多站 5 分",
      sitAutoHideHint: "90 秒无操作自动收起，15 分钟后轻提醒",
    },
    stats: {
      eyebrow: "数据复盘",
      title: "久坐与站立统计",
      openSettings: "设置",
      actionStand: "站立",
      actionSit: "坐下了",
      actionResume: "恢复",
      actionStart: "开始",
      actionPauseTooltip: "暂停计时",
      actionResumeTimerTooltip: "继续计时",
      kpiRounds: "今日站立次数",
      kpiRoundsUnit: "次",
      kpiStand: "今日站立",
      kpiSit: "今日就坐",
      kpiAvg: "平均每次站立",
      chartTitle: "近 7 天站立时长",
      chartSummary: (rounds, standText) => `近 7 天 ${rounds} 次 · 共 ${standText}`,
      chartHover: (dayLabel, standText, sitText) =>
        `${dayLabel} · 站立 ${standText} / 就坐 ${sitText}`,
      chartEmpty: "站起来活动一次后，这里会记录每天的站立趋势",
      todayLabel: "今天",
      colDate: "日期",
      colStands: "站立次数",
      colStand: "站立",
      colSit: "就坐",
      colLongest: "最长",
      colRatio: "站坐比",
      footer: (rounds, standText, activeDays30) =>
        `累计：站立 ${rounds} 次 · 共 ${standText} · 近 30 天活跃 ${activeDays30} 天`,
    },
    settings: {
      eyebrow: "偏好配置",
      title: "提醒与外观设置",
      openStats: "统计",
      openOnboarding: "使用引导",
      subtitle: "坐满一轮后起身站立办公；界面始终显示已坐时长，修改即时生效。",
      workMinutesLabel: "久坐提醒间隔",
      standMinutesLabel: "站立目标时长",
      idleMinutesLabel: "离开座位判定",
      idleMinutesDesc: "超过该时长自动冻结；长时间离开或休眠后将重算新一轮",
      minuteUnit: "分钟",
      decAria: (label) => `减少${label}`,
      incAria: (label) => `增加${label}`,
      themeLabel: "外观模式",
      themeSystem: "跟随系统",
      themeDark: "深色",
      themeLight: "浅色",
      languageLabel: "界面语言",
      languageZh: "中文",
      languageEn: "English",
      showOverlayLabel: "到点弹出右上角桌宠通知",
      showOverlayLabelWin: "到点弹出右下角桌宠通知",
      showOverlayDesc: "从当前屏幕右上角滑出带动态桌宠的提醒横幅，醒目且不遮屏",
      showOverlayDescWin: "从当前屏幕右下角弹出带动态桌宠的提醒横幅，醒目且不遮屏",
      pauseFullscreenLabel: "全屏应用时静默延后",
      pauseFullscreenDesc: "演示、全屏视频或会议共享时暂不弹窗，退出后再提醒",
      playSoundLabel: "提醒时播放提示音",
      useNotificationLabel: "启用系统通知横幅",
      useNotificationDesc: "关闭上方提醒卡片时，改用系统通知横幅提醒站立与坐下",
      showMiniBarLabel: "显示桌面桌宠",
      showMiniBarDesc: "可拖动到屏幕左右边缘自动吸附隐藏，悬停滑出",
      petEdgeAutoHideLabel: "屏幕边缘自动隐藏",
      petEdgeAutoHideDesc: "贴靠屏幕左右边后仅露出半身，鼠标移到边缘时平滑探出",
      petSpriteLabel: "桌宠形象",
      petSpriteDefaultName: "Linear 极简小助手",
      petSpriteCustomName: "自定义 8×7 精灵图",
      petSpriteHint: "支持 8×7 网格 PNG / JPG（自动抠除 #ff00ff 品红背景）",
      petImportButton: "导入精灵图",
      petResetButton: "恢复默认",
      petImportError: "未能导入该图片，请确认是有效的 8×7 精灵图（至少 64×64）。",
      autostartLabel: "开机自动启动",
      shortcutLabel: "站立 / 坐下快捷键",
      shortcutConflict: "已被占用",
      shortcutConflictTooltip: "当前全局快捷键可能被其他应用占用",
      previewButton: "预览站立提醒",
      footer: (rounds, standText) => `累计：站立 ${rounds} 次 · 共 ${standText}`,
    },
    onboarding: {
      stepLabel: (step, total) => `第 ${step} / ${total} 步`,
      step1Eyebrow: "欢迎使用",
      step1Title: "温和打断久坐，站着也能继续工作",
      step1Subtitle: "先选择你习惯的语言与外观，所有设置日后都可在「设置」里随时调整。",
      principles: [
        {
          title: "正计时，不制造倒计时焦虑",
          desc: "界面只显示已坐或已站多久，到点轻声提示起身，你可选择站立或顺延 5 分钟。",
        },
        {
          title: "离开冻结，久离自动重算",
          desc: "短暂离开键鼠时自动冻结就坐时长；离开超过一轮休息时间或合盖休眠后，自动开启新一轮。",
        },
        {
          title: "站立计入办公时长",
          desc: "确认站起来后开始记录站立时长，坐下时点一下或按快捷键即自动开启下一轮。",
        },
      ],
      step2Eyebrow: "工作节律",
      step2Title: "设定你的久坐节奏与常驻方式",
      step2Subtitle: "推荐使用默认的 50 分钟坐姿 + 10 分钟站立，也可按个人习惯微调。",
      step3Eyebrow: "交互与控制",
      step3Title: "熟悉提醒方式与快捷操作",
      step3Subtitle: "你可以先预览一次提醒卡片的效果，确认无误后即可开始计时。",
      shortcutCardTitle: "全局快捷键切换",
      shortcutCardDesc: (sc) =>
        `工作时随时按下 ${sc} 即可在「开始站立」与「确认坐下」间快速切换。`,
      trayCardTitleMac: "顶部菜单栏 & 桌面桌宠",
      trayCardDescMac:
        "菜单栏常驻当前状态；桌面桌宠支持任意拖动、贴边自动隐藏与悬停探出，双击即可切换站立/坐下。",
      trayCardTitleWin: "系统托盘 & 桌面桌宠",
      trayCardDescWin:
        "点击右下角托盘图标打开菜单与统计；桌面桌宠支持贴边自动隐藏、悬停探出与双击切换站立/坐下。",
      previewCardTitle: "先试看一次提醒效果",
      previewCardDesc: "预览不会影响正式计时与今日统计。",
      skip: "跳过，按默认开始",
      back: "上一步",
      next: "下一步",
      startNow: "开始使用",
      doneRevisit: "完成",
      backToMain: "返回",
    },
  },
  en: {
    loadingStats: "Loading analytics…",
    loadingSettings: "Loading preferences…",
    mainTabs: {
      tablistAria: "Main navigation",
      stats: "Analytics",
      settings: "Preferences",
      guide: "Guide",
    },
    miniBar: {
      idle: "Idle",
      away: "Away",
      sitting: "Sitting",
      paused: "Paused",
      dueStand: "Stand",
      dueSit: "Sit",
      standing: "Stood",
      dnd: "Quiet",
      standUpTooltip: (sc) => `Start standing (${sc})`,
      pauseTooltip: "Pause timer",
      resumeTooltip: "Resume timer",
      sitDownButton: "Sit down",
      sitDownTooltip: (sc) => `Confirm seated & start next round (${sc})`,
      resumeDndTooltip: "End quiet mode & resume reminders",
      startTooltip: "Start timer",
      menuTooltip: "Open menu",
      petTooltip: (summary, sc) =>
        summary
          ? `${summary} · Drag to edge to auto-hide, double-click to stand/sit (${sc})`
          : "Drag to edge to auto-hide, right-click for menu",
    },
    prompt: {
      eyebrowLive: "STAND REMINDER",
      eyebrowPreview: "PREVIEW",
      satBadge: (clock) => `Sat ${clock}`,
      previewBadge: "Preview",
      title: "Time to stand up",
      subtitleLive: "Stand and stretch while you work",
      subtitlePreview: "Preview of your top-right reminder",
      subtitlePreviewWin: "Preview of your bottom-right reminder",
      autoDeferHint: "Auto-defers 5m if ignored 90s",
      quietOneHour: "Quiet 1h",
      previewHint: "Preview does not alter timers or stats",
      dismissTooltip: "Dismiss & defer 5 min",
      standNow: "Stand up",
      deferFive: "+5 min",
      closePreview: "Close",
      sitEyebrow: "GOAL REACHED",
      stoodBadge: (clock) => `Stood ${clock}`,
      sitTitle: "Ready to sit down",
      sitSubtitle: "Goal reached — ready to sit back down",
      sitNow: "Sit down",
      standMoreFive: "+5 min",
      sitAutoHideHint: "Auto-hides in 90s; gentle nudge in 15m",
    },
    stats: {
      eyebrow: "ANALYTICS",
      title: "Sitting & Standing Stats",
      openSettings: "Settings",
      actionStand: "Stand",
      actionSit: "Sit down",
      actionResume: "Resume",
      actionStart: "Start",
      actionPauseTooltip: "Pause timer",
      actionResumeTimerTooltip: "Resume timer",
      kpiRounds: "Today's stands",
      kpiRoundsUnit: "",
      kpiStand: "Stood today",
      kpiSit: "Sat today",
      kpiAvg: "Avg. stand",
      chartTitle: "Last 7 Days Standing",
      chartSummary: (rounds, standText) =>
        `7d: ${rounds} ${rounds === 1 ? "stand" : "stands"} · ${standText}`,
      chartHover: (dayLabel, standText, sitText) =>
        `${dayLabel} · Stood ${standText} / Sat ${sitText}`,
      chartEmpty: "Complete a standing session to track your daily trend here",
      todayLabel: "Today",
      colDate: "Date",
      colStands: "Stands",
      colStand: "Stand",
      colSit: "Sit",
      colLongest: "Longest",
      colRatio: "Ratio",
      footer: (rounds, standText, activeDays30) =>
        `Lifetime: ${rounds} ${rounds === 1 ? "stand" : "stands"} · ${standText} · ${activeDays30} active ${activeDays30 === 1 ? "day" : "days"} (30d)`,
    },
    settings: {
      eyebrow: "PREFERENCES",
      title: "Reminders & Appearance",
      openStats: "Analytics",
      openOnboarding: "Guide",
      subtitle:
        "Alternate sitting and standing rounds. Shows elapsed time without countdown anxiety; changes apply immediately.",
      workMinutesLabel: "Sitting interval",
      standMinutesLabel: "Standing goal",
      idleMinutesLabel: "Away threshold",
      idleMinutesDesc: "Auto-freezes after idle; resets round after long break or sleep",
      minuteUnit: "min",
      decAria: (label) => `Decrease ${label}`,
      incAria: (label) => `Increase ${label}`,
      themeLabel: "Appearance",
      themeSystem: "Auto",
      themeDark: "Dark",
      themeLight: "Light",
      languageLabel: "Language",
      languageZh: "中文",
      languageEn: "English",
      showOverlayLabel: "Top-right pet reminder banner",
      showOverlayLabelWin: "Bottom-right pet reminder banner",
      showOverlayDesc:
        "Slides in from your active screen's top-right notification area without blocking work",
      showOverlayDescWin:
        "Appears in your active screen's bottom-right notification area without blocking work",
      pauseFullscreenLabel: "Silence in fullscreen apps",
      pauseFullscreenDesc: "Defer popups during presentations, videos, or screen sharing",
      playSoundLabel: "Play sound cues",
      useNotificationLabel: "System notifications",
      useNotificationDesc:
        "Used as fallback for reminders when the corner card is off",
      showMiniBarLabel: "Show desktop pet",
      showMiniBarDesc: "Drag to left or right screen edge to auto-hide; hover to peek out",
      petEdgeAutoHideLabel: "Auto-hide at screen edge",
      petEdgeAutoHideDesc: "Tucks into left/right edge when idle and glides out on hover",
      petSpriteLabel: "Pet sprite",
      petSpriteDefaultName: "Linear Companion Bot",
      petSpriteCustomName: "Custom 8×7 sprite",
      petSpriteHint: "Supports 8×7 grid PNG / JPG (auto chroma-keys #ff00ff)",
      petImportButton: "Import sprite",
      petResetButton: "Reset",
      petImportError: "Couldn't import image. Please choose a valid 8×7 sprite image (min 64×64).",
      autostartLabel: "Launch at login",
      shortcutLabel: "Stand / sit shortcut",
      shortcutConflict: "Conflict",
      shortcutConflictTooltip:
        "Global shortcut registration failed; may be used by another app",
      previewButton: "Preview reminder",
      footer: (rounds, standText) =>
        `Lifetime: ${rounds} ${rounds === 1 ? "stand" : "stands"} · ${standText}`,
    },
    onboarding: {
      stepLabel: (step, total) => `STEP ${step} OF ${total}`,
      step1Eyebrow: "WELCOME",
      step1Title: "Break sitting streaks without breaking focus",
      step1Subtitle:
        "Pick your preferred language and theme first — everything stays editable in Preferences.",
      principles: [
        {
          title: "Elapsed-time tracking, zero countdown stress",
          desc: "Displays how long you have been sitting or standing. Stand up when ready or defer 5 minutes.",
        },
        {
          title: "Smart away freeze & break reset",
          desc: "Freezes while you briefly step away, and automatically starts a fresh round after a long break or sleep.",
        },
        {
          title: "Explicit standing confirmation",
          desc: "Standing begins when you confirm, and sitting down automatically kicks off the next round.",
        },
      ],
      step2Eyebrow: "WORK RHYTHM",
      step2Title: "Tune your intervals & startup behavior",
      step2Subtitle:
        "The default 50 min sitting + 10 min standing rhythm works great for most desks.",
      step3Eyebrow: "CONTROLS",
      step3Title: "Configure alerts & try a live preview",
      step3Subtitle:
        "Preview how the corner reminder card looks, then start your first sitting round.",
      shortcutCardTitle: "Global keyboard shortcut",
      shortcutCardDesc: (sc) =>
        `Press ${sc} anytime to switch between standing and sitting down without leaving your app.`,
      trayCardTitleMac: "Menu bar & desktop pet",
      trayCardDescMac:
        "Menu bar keeps live status at a glance; drag the desktop pet to screen edges to auto-hide, hover to peek out, or double-click to stand/sit.",
      trayCardTitleWin: "System tray & desktop pet",
      trayCardDescWin:
        "Click the tray icon for stats or quiet mode; drag the desktop pet to screen edges to auto-hide, hover to peek out, or double-click to stand/sit.",
      previewCardTitle: "Preview the reminder card",
      previewCardDesc: "Safe preview — does not alter active timers or stats.",
      skip: "Skip with defaults",
      back: "Back",
      next: "Next",
      startNow: "Start tracking",
      doneRevisit: "Done",
      backToMain: "Back",
    },
  },
};

export function fallbackLanguage(): Language {
  return /^en/i.test(navigator.language) ? "en" : "zh";
}

export function getMessages(lang: Language): Messages {
  return MESSAGES[lang] ?? MESSAGES.zh;
}
