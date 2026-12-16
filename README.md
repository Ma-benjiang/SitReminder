# SitReminder（久坐提醒）

跨平台（**macOS & Windows**）轻量级久坐与站立办公提醒工具，基于 **Tauri v2（Rust + React + TypeScript）** 构建，UI 严格遵循 [DESIGN.md](./DESIGN.md)（Linear 极简暗黑设计规范）。

> 原纯 macOS Swift/AppKit 版本源码已完整归档在 [`legacy-macos/`](./legacy-macos/)。

---

## 核心特性

- **低打扰正计时**：实时显示已坐 / 已站时长（等宽数字 `tabular-nums` 不抖动），默认坐满 **50 分钟** 提醒站立、站满 **10 分钟** 轻提醒坐下。
- **显式确认机制**：坐满后不自动替你记录站立，支持「我站起来了」或「再坐 5 / 10 分钟」（90 秒无人理会自动按再坐 5 分钟处理）。
- **智能防误判**：
  - **离开自动冻结**：通过系统键鼠空闲接口（macOS `CGEventSourceSecondsSinceLastEventType` / Windows `GetLastInputInfo`）识别离开座位（默认 2 分钟），期间不累计久坐时长；
  - **休眠/锁屏跳过**：超过 30 秒的挂起时段自动跳过，不计入久坐或站立。
- **多形态提示 & 全局快捷键**：
  - 可拖动桌面悬浮胶囊 `MiniBar`（记忆跨屏坐标、跨工作区常驻）；
  - 右下角不遮屏 `StandPrompt` 提醒卡片；
  - 系统原生通知 + 右上角自动消隐 `Toast` 降级 + 平台提示音；
  - 全局快捷键切换站立 / 坐下：macOS `⌃⌥S`，Windows `Ctrl+Alt+S`。
- **临时免打扰**：支持暂停 30 分钟 / 1 小时 / 2 小时，或今天不再提醒（到明早 8 点），重启应用后仍维持暂停状态并衔接剩余进度。
- **统计与偏好设置**：
  - 统计面板（支持 `久坐提醒 --stats` 直达）：今日 2×2 KPI、近 7 天交互式柱状图、7 天明细表与近 30 天 / 累计汇总；
  - 设置面板：步进调整即时生效、开机自启（macOS LaunchAgent / Windows 注册表）、提醒开关与测试入口。

---

## Linear 设计语言（`DESIGN.md`）

本项目根目录的 [DESIGN.md](./DESIGN.md) 来自 [`VoltAgent/awesome-design-md`](https://github.com/VoltAgent/awesome-design-md) 的 Linear 设计规范：

- **画布与四级表面阶梯**：`#010102` 画布、`#0f1011`–`#191a1b` 阶梯表面、1px hairline 边框（`#23252a` / `#34343a`）与顶部微弱高光；
- **克制色彩系统**：主强调色 `#5e6ad2`（薰衣草蓝）仅用于主 CTA、站立态与今日数据高亮，`#27a644` 用于坐姿正常态指示；
- **几何纪律**：操作按钮统一 `8px` 圆角，卡片统一 `12px` 圆角，仅悬浮状态条与徽章使用全圆角。

---

## 开发与构建

### 环境要求
- Node.js >= 20 & pnpm
- Rust >= 1.90（或最新稳定版）
- Windows 打包需要 MSVC Build Tools 与 WebView2（Windows 10/11 通常已预装）

### 常用命令

```bash
# 安装依赖
pnpm install

# 前端类型检查与构建
pnpm run build

# 运行 Rust 状态机与统计单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 启动本地开发调试
pnpm tauri dev

# 打包当前平台安装包（macOS 生成 .app/.dmg，Windows 生成 .exe/.msi）
pnpm tauri build
```
