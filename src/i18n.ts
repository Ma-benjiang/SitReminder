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
    menuTooltip: string;
    petTooltip: (summary: string, shortcut: string) => string;
  };
  prompt: {
    previewBadge: string;
    title: string;
    subtitleLive: string;
    subtitlePreview: string;
    subtitlePreviewWin: string;
    autoDeferHint: string;
    quietOneHour: string;
    dismissTooltip: string;
    standNow: string;
    deferFive: string;
    closePreview: string;
    sitTitle: string;
    sitSubtitle: string;
    sitNow: string;
    standMoreFive: string;
    sitAutoHideHint: string;
  };
  stats: {
    title: string;
    openSettings: string;
    actionStand: string;
    actionSit: string;
    actionResume: string;
    actionStart: string;
    actionPauseTooltip: string;
    actionResumeTimerTooltip: string;
    todayStandRatio: (pct: number) => string;
    todayNoActivity: string;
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
    title: string;
    openStats: string;
    sectionRhythm: string;
    sectionPet: string;
    sectionGeneral: string;
    sectionAdvanced: string;
    advancedTitle: string;
    advancedSummary: (idleMins: number) => string;
    rhythmPickerAria: string;
    rhythmPresets: {
      light: string;
      recommended: string;
      deep: string;
    };
    rhythmRecommendedTag: string;
    rhythmPairLabel: (work: number, stand: number) => string;
    resetRecommendedLabel: string;
    resetRecommendedDesc: string;
    resetRecommendedButton: string;
    alreadyRecommended: string;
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
    petTimerDisplayLabel: string;
    petTimerHover: string;
    petTimerAlways: string;
    petTimerHidden: string;
    petSpriteLabel: string;
    petSpriteCustomName: string;
    petPickerAria: string;
    petSpriteHint: string;
    petCustomSlot: string;
    petImportButton: string;
    petReplaceButton: string;
    petResetButton: string;
    autostartLabel: string;
    shortcutLabel: string;
    shortcutConflict: string;
    shortcutConflictTooltip: string;
    previewButton: string;
  };
  onboarding: {
    stepLabel: (step: number, total: number) => string;
    step1Eyebrow: string;
    step1Title: string;
    step1Subtitle: string;
    recommendedIncluded: string;
    petSectionLabel: string;
    step2Eyebrow: string;
    step2Title: string;
    step2Subtitle: string;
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
  customPet: {
    title: string;
    closeAria: string;
    tabImport: string;
    tabGuide: string;
    dropTitle: string;
    dropSubtitle: string;
    changeFile: string;
    currentActiveBadge: string;
    bgTransparent: string;
    bgMagentaKeyed: string;
    bgOpaque: string;
    modeAnimation: string;
    modeGrid: string;
    gridHint: string;
    rows: { short: string; desc: string }[];
    statusPass: string;
    errInvalidFile: string;
    errTooSmall: string;
    errEmptyImage: string;
    warnAspect: (ratioText: string) => string;
    warnOpaque: string;
    warnEmptyRows: (count: number) => string;
    needHelpLink: string;
    guideSteps: string[];
    promptHeader: string;
    promptLangZh: string;
    promptLangEn: string;
    copyPrompt: string;
    copiedPrompt: string;
    rowLegendTitle: string;
    aiPromptZh: string;
    aiPromptEn: string;
    specNote: string;
    removeCustom: string;
    cancel: string;
    apply: string;
    applying: string;
    saveError: string;
    goToImport: string;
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
      menuTooltip: "打开菜单",
      petTooltip: (summary, sc) =>
        summary
          ? `${summary} · 拖动可贴边吸附，双击切换站立/坐下（${sc}）`
          : "拖动可贴边吸附，右键打开菜单",
    },
    prompt: {
      previewBadge: "预览",
      title: "该站起来了",
      subtitleLive: "站着继续办公，让身体换个姿势",
      subtitlePreview: "到点时在右上角轻柔提醒 · 仅预览",
      subtitlePreviewWin: "到点时在右下角轻柔提醒 · 仅预览",
      autoDeferHint: "90 秒无操作自动顺延 5 分钟",
      quietOneHour: "免打扰 1h",
      dismissTooltip: "关闭并顺延 5 分钟",
      standNow: "我站起来了",
      deferFive: "再坐 5 分",
      closePreview: "关闭",
      sitTitle: "可以坐下了",
      sitSubtitle: "站立目标已达成，坐下开启下一轮",
      sitNow: "我已坐下",
      standMoreFive: "多站 5 分",
      sitAutoHideHint: "90 秒无操作自动收起，15 分钟后轻提醒",
    },
    stats: {
      title: "久坐与站立统计",
      openSettings: "设置",
      actionStand: "站立",
      actionSit: "坐下了",
      actionResume: "恢复",
      actionStart: "开始",
      actionPauseTooltip: "暂停计时",
      actionResumeTimerTooltip: "继续计时",
      todayStandRatio: (pct) => `站坐比 ${pct}%`,
      todayNoActivity: "开始计时后显示站坐比例",
      kpiRounds: "站立次数",
      kpiRoundsUnit: "次",
      kpiStand: "今日站立",
      kpiSit: "今日就坐",
      kpiAvg: "平均站立",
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
      title: "提醒与外观设置",
      openStats: "统计",
      sectionRhythm: "工作节律",
      sectionPet: "桌面桌宠",
      sectionGeneral: "通用与外观",
      sectionAdvanced: "高级选项",
      advancedTitle: "高级选项",
      advancedSummary: (idleMins) =>
        `离开判定 ${idleMins} 分钟 · 提醒横幅 · 全屏静默 · 快捷键`,
      rhythmPickerAria: "选择节奏预设",
      rhythmPresets: {
        light: "轻松",
        recommended: "标准",
        deep: "深度",
      },
      rhythmRecommendedTag: "推荐",
      rhythmPairLabel: (work, stand) => `坐 ${work} 分 · 站 ${stand} 分`,
      resetRecommendedLabel: "恢复推荐设置",
      resetRecommendedDesc: "将提醒节奏与高级选项恢复为默认推荐值，保留语言与外观",
      resetRecommendedButton: "恢复默认",
      alreadyRecommended: "已是推荐",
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
      petTimerDisplayLabel: "桌宠时间",
      petTimerHover: "悬停",
      petTimerAlways: "常驻",
      petTimerHidden: "隐藏",
      petSpriteLabel: "桌宠形象",
      petSpriteCustomName: "自定义 8×7 精灵图",
      petPickerAria: "选择桌宠形象",
      petSpriteHint: "选择内置形象，或导入自定义 8×7 动作图",
      petCustomSlot: "自定义",
      petImportButton: "导入",
      petReplaceButton: "更换",
      petResetButton: "恢复默认",
      autostartLabel: "开机自动启动",
      shortcutLabel: "站立 / 坐下快捷键",
      shortcutConflict: "已被占用",
      shortcutConflictTooltip: "当前全局快捷键可能被其他应用占用",
      previewButton: "预览站立提醒",
    },
    onboarding: {
      stepLabel: (step, total) => `第 ${step} / ${total} 步`,
      step1Eyebrow: "欢迎使用",
      step1Title: "已为你准备好推荐节奏",
      step1Subtitle: "无需繁琐配置，一路点下一步就能开始；想微调随时可去「设置」。",
      recommendedIncluded:
        "已默认启用：离开 5 分钟自动冻结 · 全屏会议静默 · 桌宠贴边伴随 · 跟随系统外观",
      petSectionLabel: "选择桌面桌宠",
      step2Eyebrow: "最后一步",
      step2Title: "试看提醒效果，即刻开始",
      step2Subtitle: "开机自启默认关闭，按需开启即可。",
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
      skip: "直接按推荐开始",
      back: "上一步",
      next: "下一步",
      startNow: "开始使用",
      doneRevisit: "完成",
      backToMain: "返回",
    },
    customPet: {
      title: "自定义 8×7 桌宠",
      closeAria: "关闭弹窗",
      tabImport: "导入与预览",
      tabGuide: "AI 制作指南",
      dropTitle: "点击选择或拖入 8×7 动作图",
      dropSubtitle: "支持 PNG / WebP / JPG · 透明底或品红底 (#FF00FF) 自动抠图",
      changeFile: "重选图片",
      currentActiveBadge: "当前使用中",
      bgTransparent: "透明背景",
      bgMagentaKeyed: "已自动抠除品红底",
      bgOpaque: "不透明背景",
      modeAnimation: "动画预览",
      modeGrid: "8×7 网格",
      gridHint: "检查每个动作是否完整落在单格内，避免跨格裁切",
      rows: [
        { short: "1 待机", desc: "未开始计时 / 静态呼吸" },
        { short: "2 站立", desc: "站立办公中" },
        { short: "3 达标", desc: "站满目标，可坐下" },
        { short: "4 休息", desc: "离开座位 / 暂停 / 免打扰" },
        { short: "5 办公", desc: "就坐专注计时中" },
        { short: "6 提醒", desc: "坐满提醒起身" },
        { short: "7 拖拽", desc: "拖动桌宠位置时" },
      ],
      statusPass: "校验通过 · 比例符合 8:7，7 行动作完整，可直接启用",
      errInvalidFile: "无法读取该文件，请选择有效的 PNG、WebP 或 JPG 图片。",
      errTooSmall: "图片尺寸过小（至少需要 64×56 像素），无法切分为 8×7 动作帧。",
      errEmptyImage: "未检测到有效不透明画面，请确认图片不是空白透明图。",
      warnAspect: (ratioText) =>
        `图片比例为 ${ratioText}，标准 8×7 动作图接近 8:7（约 1.14:1）；请切换下方「8×7 网格」确认未被裁切。`,
      warnOpaque:
        "未检测到透明通道或品红 (#FF00FF) 背景，桌宠周围可能出现方形底色。",
      warnEmptyRows: (count) =>
        `仅检测到 ${count} / 7 行有效画面，空白状态行会显示为空，请确认动作完整。`,
      needHelpLink: "还没有 8×7 动作图？查看 AI 生成提示词",
      guideSteps: [
        "准备一张清晰的角色正面全身参考图，风格与配色越简洁越容易生成一致的动作序列。",
        "复制下方提示词，连同参考图一起发给任意支持生图的 AI 工具（如 ChatGPT、Gemini、即梦或豆包）。",
        "将生成的图片保存到本地后切回「导入与预览」拖入窗口，核对 8×7 网格与动画效果即可启用。",
      ],
      promptHeader: "通用 AI 生成提示词",
      promptLangZh: "中文",
      promptLangEn: "EN",
      copyPrompt: "复制提示词",
      copiedPrompt: "已复制",
      rowLegendTitle: "7 行状态动作对照",
      aiPromptZh: `请基于我提供的角色参考图，生成一张严格的「8 列 × 7 行」2D 桌面宠物动作精灵图（Sprite Sheet）：

1. 画幅与网格规范：
- 整体画幅严格为 8:7 比例（推荐 2048×1792 或 1024×896 像素），共 56 个大小完全相等的 1:1 正方形单元格（8 列 × 7 行）。
- 绝对不要画网格线、边框、序号、文字标签或水印。
- 角色在所有 56 格中保持相同的画风、轮廓粗细与身体比例，居中对齐，四周留出约 12% 安全留白，动作肢体严禁超出所在格子边界。

2. 背景规范（非常重要）：
- 统一使用纯平、无任何阴影/渐变/光晕的品红纯色背景（#FF00FF）或纯透明 PNG 背景；角色边缘保持干净锐利，避免紫粉色反光溢色。

3. 7 行循环动画序列（每行从左到右为 8 帧无缝循环）：
- 第 1 行（待机呼吸）：安静站姿，微微起伏与眨眼。
- 第 2 行（站立活力）：站立办公时的轻快晃动或伸展动作。
- 第 3 行（开心达标）：完成目标时挥手、比耶或轻跳欢呼。
- 第 4 行（休息打盹）：闭眼打瞌睡、伸懒腰或安静歇息。
- 第 5 行（专心办公）：认真看屏幕、轻微敲击或忙碌工作的姿态。
- 第 6 行（起身提醒）：主动招手、举牌或轻跳提醒“该起来活动啦”。
- 第 7 行（被拎起拖拽）：双脚悬空、四肢轻晃或好奇张望的可爱姿态。`,
      aiPromptEn: `Generate a strict 8-column × 7-row 2D desktop pet sprite sheet based on the attached character reference image:

1. Canvas & Grid Rules:
- Exact 8:7 aspect ratio (e.g., 2048×1792 or 1024×896 px) divided into 56 uniform 1:1 square cells (8 columns × 7 rows).
- Do NOT draw any grid lines, borders, frame numbers, text labels, or watermarks.
- Keep identical character proportions, line weight, and scale centered inside every cell with ~12% safe margin; no limb or prop may cross into neighboring cells.

2. Background Rule (Critical):
- Use a completely flat, solid magenta chroma-key background (#FF00FF) or clean transparent PNG — zero floor shadows, zero gradients, zero pink edge glow.

3. 7-Row Looping Animations (8 frames left-to-right per row):
- Row 1 (Idle): Calm resting stance with subtle breathing and blinking.
- Row 2 (Standing): Upbeat standing posture with gentle bounce or stretch.
- Row 3 (Goal Reached): Happy celebration wave or cheer when stand goal completes.
- Row 4 (Resting / Away): Sleepy dozing, yawning, or quiet resting pose.
- Row 5 (Working / Sitting): Focused typing/reading rhythm while working at desk.
- Row 6 (Stand-Up Alert): Energetic waving, pointing, or hopping to remind the user to stand up.
- Row 7 (Dragging): Cute dangling or surprised wiggle pose while picked up.`,
      specNote: "规范：8 列 × 7 行 · 建议 1024×896",
      removeCustom: "恢复内置形象",
      cancel: "取消",
      apply: "确认启用",
      applying: "正在保存…",
      saveError: "保存自定义桌宠失败，请重试。",
      goToImport: "去导入图片",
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
      menuTooltip: "Open menu",
      petTooltip: (summary, sc) =>
        summary
          ? `${summary} · Drag to edge to auto-hide, double-click to stand/sit (${sc})`
          : "Drag to edge to auto-hide, right-click for menu",
    },
    prompt: {
      previewBadge: "Preview",
      title: "Time to stand up",
      subtitleLive: "Stand and stretch while you work",
      subtitlePreview: "Preview of your top-right reminder",
      subtitlePreviewWin: "Preview of your bottom-right reminder",
      autoDeferHint: "Auto-defers 5m if ignored 90s",
      quietOneHour: "Quiet 1h",
      dismissTooltip: "Dismiss & defer 5 min",
      standNow: "Stand up",
      deferFive: "+5 min",
      closePreview: "Close",
      sitTitle: "Ready to sit down",
      sitSubtitle: "Goal reached — ready to sit back down",
      sitNow: "Sit down",
      standMoreFive: "+5 min",
      sitAutoHideHint: "Auto-hides in 90s; gentle nudge in 15m",
    },
    stats: {
      title: "Sitting & Standing Stats",
      openSettings: "Preferences",
      actionStand: "Stand",
      actionSit: "Sit down",
      actionResume: "Resume",
      actionStart: "Start",
      actionPauseTooltip: "Pause timer",
      actionResumeTimerTooltip: "Resume timer",
      todayStandRatio: (pct) => `${pct}% standing`,
      todayNoActivity: "Balance appears once today's activity starts",
      kpiRounds: "Stands",
      kpiRoundsUnit: "",
      kpiStand: "Stood",
      kpiSit: "Sat",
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
      title: "Reminders & Appearance",
      openStats: "Analytics",
      sectionRhythm: "RHYTHM",
      sectionPet: "DESKTOP PET",
      sectionGeneral: "GENERAL",
      sectionAdvanced: "ADVANCED",
      advancedTitle: "Advanced",
      advancedSummary: (idleMins) =>
        `Away ${idleMins}m · Banners · Fullscreen · Shortcut`,
      rhythmPickerAria: "Choose work rhythm preset",
      rhythmPresets: {
        light: "Light",
        recommended: "Balanced",
        deep: "Deep",
      },
      rhythmRecommendedTag: "Recommended",
      rhythmPairLabel: (work, stand) => `${work}m sit · ${stand}m stand`,
      resetRecommendedLabel: "Reset to recommended",
      resetRecommendedDesc:
        "Restores intervals and alert defaults while keeping language, theme, and pet",
      resetRecommendedButton: "Reset",
      alreadyRecommended: "Default",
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
      petTimerDisplayLabel: "Pet timer",
      petTimerHover: "Hover",
      petTimerAlways: "Always",
      petTimerHidden: "Hidden",
      petSpriteLabel: "Pet sprite",
      petSpriteCustomName: "Custom 8×7 sprite",
      petPickerAria: "Choose desktop pet",
      petSpriteHint:
        "Pick a built-in companion or import a custom 8×7 sprite sheet",
      petCustomSlot: "Custom",
      petImportButton: "Import",
      petReplaceButton: "Replace",
      petResetButton: "Reset",
      autostartLabel: "Launch at login",
      shortcutLabel: "Stand / sit shortcut",
      shortcutConflict: "Conflict",
      shortcutConflictTooltip:
        "Global shortcut registration failed; may be used by another app",
      previewButton: "Preview reminder",
    },
    onboarding: {
      stepLabel: (step, total) => `STEP ${step} OF ${total}`,
      step1Eyebrow: "WELCOME",
      step1Title: "Ready with recommended defaults",
      step1Subtitle:
        "No heavy setup needed — click Next to get started, or fine-tune anytime in Preferences.",
      recommendedIncluded:
        "Enabled by default: 5m away auto-freeze · fullscreen silence · auto-hiding pet · system theme",
      petSectionLabel: "Choose a desktop pet",
      step2Eyebrow: "ALMOST READY",
      step2Title: "Preview your reminder and start",
      step2Subtitle:
        "Launch at login is off by default — toggle below if you'd like it.",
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
      skip: "Start with defaults",
      back: "Back",
      next: "Next",
      startNow: "Start tracking",
      doneRevisit: "Done",
      backToMain: "Back",
    },
    customPet: {
      title: "Custom 8×7 Pet",
      closeAria: "Close dialog",
      tabImport: "Import & Preview",
      tabGuide: "AI Prompt Guide",
      dropTitle: "Click or drop an 8×7 sprite sheet",
      dropSubtitle:
        "PNG, WebP, or JPG · Transparent or #FF00FF magenta background auto-keyed",
      changeFile: "Choose another",
      currentActiveBadge: "Currently active",
      bgTransparent: "Transparent",
      bgMagentaKeyed: "Magenta auto-keyed",
      bgOpaque: "Opaque background",
      modeAnimation: "Animation",
      modeGrid: "8×7 Grid",
      gridHint:
        "Verify each frame sits cleanly inside its 8×7 cell without clipping",
      rows: [
        { short: "1 Idle", desc: "Not started / gentle breathing" },
        { short: "2 Standing", desc: "Working while standing" },
        { short: "3 Goal", desc: "Stand goal reached, ready to sit" },
        { short: "4 Resting", desc: "Away, paused, or quiet mode" },
        { short: "5 Working", desc: "Focused sitting session" },
        { short: "6 Remind", desc: "Time to stand up alert" },
        { short: "7 Dragging", desc: "While dragging pet" },
      ],
      statusPass: "Ready · 8:7 aspect verified and all 7 rows detected",
      errInvalidFile:
        "Unable to decode this file. Please choose a valid PNG, WebP, or JPG image.",
      errTooSmall:
        "Image is too small (minimum 64×56 px) to slice into an 8×7 grid.",
      errEmptyImage:
        "No visible pixels detected. Please check that the image is not blank.",
      warnAspect: (ratioText) =>
        `Aspect ratio is ${ratioText} (standard 8×7 is ~1.14:1). Check "8×7 Grid" above to verify frames aren't clipped.`,
      warnOpaque:
        "No alpha transparency or #FF00FF magenta key detected — cells may show a solid box.",
      warnEmptyRows: (count) =>
        `Only ${count} of 7 rows contain visible frames — empty rows will appear blank.`,
      needHelpLink: "Need an 8×7 sheet? View AI prompt guide",
      guideSteps: [
        "Prepare a clear front-facing character reference image. Cleaner outfits and silhouettes yield more consistent motion frames.",
        "Copy the universal prompt below and send it along with your reference to any image-generation AI tool.",
        "Download the generated sheet, switch back to \"Import & Preview\" to drop it in, inspect the 8×7 grid, and apply.",
      ],
      promptHeader: "Universal AI Generation Prompt",
      promptLangZh: "中文",
      promptLangEn: "EN",
      copyPrompt: "Copy prompt",
      copiedPrompt: "Copied",
      rowLegendTitle: "7-Row State Mapping",
      aiPromptZh: `请基于我提供的角色参考图，生成一张严格的「8 列 × 7 行」2D 桌面宠物动作精灵图（Sprite Sheet）：

1. 画幅与网格规范：
- 整体画幅严格为 8:7 比例（推荐 2048×1792 或 1024×896 像素），共 56 个大小完全相等的 1:1 正方形单元格（8 列 × 7 行）。
- 绝对不要画网格线、边框、序号、文字标签或水印。
- 角色在所有 56 格中保持相同的画风、轮廓粗细与身体比例，居中对齐，四周留出约 12% 安全留白，动作肢体严禁超出所在格子边界。

2. 背景规范（非常重要）：
- 统一使用纯平、无任何阴影/渐变/光晕的品红纯色背景（#FF00FF）或纯透明 PNG 背景；角色边缘保持干净锐利，避免紫粉色反光溢色。

3. 7 行循环动画序列（每行从左到右为 8 帧无缝循环）：
- 第 1 行（待机呼吸）：安静站姿，微微起伏与眨眼。
- 第 2 行（站立活力）：站立办公时的轻快晃动或伸展动作。
- 第 3 行（开心达标）：完成目标时挥手、比耶或轻跳欢呼。
- 第 4 行（休息打盹）：闭眼打瞌睡、伸懒腰或安静歇息。
- 第 5 行（专心办公）：认真看屏幕、轻微敲击或忙碌工作的姿态。
- 第 6 行（起身提醒）：主动招手、举牌或轻跳提醒“该起来活动啦”。
- 第 7 行（被拎起拖拽）：双脚悬空、四肢轻晃或好奇张望的可爱姿态。`,
      aiPromptEn: `Generate a strict 8-column × 7-row 2D desktop pet sprite sheet based on the attached character reference image:

1. Canvas & Grid Rules:
- Exact 8:7 aspect ratio (e.g., 2048×1792 or 1024×896 px) divided into 56 uniform 1:1 square cells (8 columns × 7 rows).
- Do NOT draw any grid lines, borders, frame numbers, text labels, or watermarks.
- Keep identical character proportions, line weight, and scale centered inside every cell with ~12% safe margin; no limb or prop may cross into neighboring cells.

2. Background Rule (Critical):
- Use a completely flat, solid magenta chroma-key background (#FF00FF) or clean transparent PNG — zero floor shadows, zero gradients, zero pink edge glow.

3. 7-Row Looping Animations (8 frames left-to-right per row):
- Row 1 (Idle): Calm resting stance with subtle breathing and blinking.
- Row 2 (Standing): Upbeat standing posture with gentle bounce or stretch.
- Row 3 (Goal Reached): Happy celebration wave or cheer when stand goal completes.
- Row 4 (Resting / Away): Sleepy dozing, yawning, or quiet resting pose.
- Row 5 (Working / Sitting): Focused typing/reading rhythm while working at desk.
- Row 6 (Stand-Up Alert): Energetic waving, pointing, or hopping to remind the user to stand up.
- Row 7 (Dragging): Cute dangling or surprised wiggle pose while picked up.`,
      specNote: "Spec: 8×7 grid · 1024×896 recommended",
      removeCustom: "Remove custom",
      cancel: "Cancel",
      apply: "Apply sprite",
      applying: "Saving…",
      saveError: "Failed to save custom pet sprite. Please try again.",
      goToImport: "Go to import",
    },
  },
};

export function fallbackLanguage(): Language {
  return /^en/i.test(navigator.language) ? "en" : "zh";
}

export function getMessages(lang: Language): Messages {
  return MESSAGES[lang] ?? MESSAGES.zh;
}
