# SitReminder（久坐提醒）

跨平台（**macOS & Windows**）轻量级久坐与站立办公提醒工具，基于 **Tauri v2（Rust + React + TypeScript）** 构建，界面严格遵循 [DESIGN.md](./DESIGN.md)（Linear 极简设计规范），支持 **Dark / Light / 跟随系统** 外观与 **中文 / English** 双语。

> 原 macOS Swift/AppKit v1/v2 源码归档在 [`legacy-macos/`](./legacy-macos/)。

---

## 核心特性（v3.0.0）

- **低打扰正计时**：实时展示已坐 / 已站时长（全局等宽数字 `tabular-nums` 不抖动），默认坐满 **50 分钟** 提醒站立、站满 **10 分钟** 轻提醒坐下，不制造倒计时焦虑。
- **可互动桌面桌宠（Desktop Pet）**：内置 **7 款桌面伙伴**（小助手、乌萨奇、小刺猬、Labubu、初音未来、派蒙、芙莉莲），支持跨显示器记忆位置、贴靠屏幕左右边缘自动半身隐藏与鼠标悬停平滑探出、双击快速切换站立 / 就坐；并提供 **自定义 8×7 动作精灵图弹窗**（实时动画与 8×7 网格预览校验、PNG / JPG / WebP 自动抠除 `#ff00ff` 背景，以及一键复制的通用 AI 生成提示词指南）。
- **原生双端提醒横幅 & 轻提示**：
  - **macOS**：屏幕右上角向下堆叠的原生 Liquid Glass 提醒横幅（`18px`）与 `Toast` 轻提示；
  - **Windows 10/11**：屏幕右下角任务栏上方向上堆叠的 DWM 圆角（`8px`）非抢焦点浮层 + 托盘浅深色图标自适应；
  - 到点 90 秒无操作自动顺延 5 分钟，鼠标悬停在提醒卡上即暂停倒计时；
  - 支持关闭浮层时自动降级系统原生通知 / `Toast`，并内置统一响度曲线的柔和双音提示。
- **智能离开 / 锁屏 / 休眠 / 全屏识别**：
  - **离开 & 锁屏冻结**：结合系统键鼠空闲与锁屏状态识别（macOS `IOKit` + `CGSessionCopyCurrentDictionary`，Windows `GetLastInputInfo` + 安全桌面检测），离开座位自动冻结计时并在超时休息后自动重算新一轮；
  - **合盖休眠跳过**：超过 30 秒的休眠挂起时段自动跳过，不误记久坐；
  - **全屏应用静默延后**：全屏演示、视频或屏幕共享时自动隐藏桌宠并暂缓弹窗，退出全屏后再温柔提醒。
- **统一主窗口（`520×640`，自适应小屏高度）**：
  - **统计（Analytics）**：实时状态控制条、今日 4 列概览 + 站坐比例条、近 7 天互动柱状图与明细表、近 30 天及累计汇总（支持 `久坐提醒 --stats` 直达）；
  - **偏好设置（Preferences）**：按工作节律、提醒方式、桌面桌宠、通用与外观 4 组清晰划分，调整即时生效并支持无污染的提醒卡片预览；
  - **3 步首次使用引导（Guide）**：初次安装时完成语言、主题、节奏与提醒方式配置后正式开始计时。
- **全局快捷键 & 临时免打扰**：macOS `⌃⌥S` / Windows `Ctrl+Alt+S` 一键切换站立或坐下；支持免打扰 30 分钟 / 1 小时 / 2 小时 / 至明早 8 点，重启自动衔接。

---

## Linear 设计语言（`DESIGN.md`）

根目录的 [DESIGN.md](./DESIGN.md) 来自 [`VoltAgent/awesome-design-md`](https://github.com/VoltAgent/awesome-design-md) 的 Linear 设计规范：

- **画布与表面阶梯**：暗色模式使用 `#010102` 画布与 `#0f1011`–`#191a1b` 阶梯表面配 `1px` hairline 边框（`#23252a` / `#34343a`），浅色模式使用对应的明快高对比阶梯表面；
- **克制色彩与语义图标**：稀缺薰衣草蓝 `#5e6ad2` 用于主 CTA、站立态与今日重点数据，搭配多字重 Phosphor 矢量图标与自研高精多分辨率应用/托盘图标；
- **几何纪律**：常规按钮统一 `8px` 圆角，卡片统一 `12px` 圆角，仅状态胶囊与进度条使用全圆角。

---

## 开发与构建

### 环境要求
- Node.js >= 20 & pnpm
- Rust >= 1.90
- Windows 打包需要 MSVC Build Tools 与 WebView2（Windows 10/11 通常已预装）

### 常用命令

```bash
# 安装依赖
pnpm install

# 前端类型检查与构建
pnpm run build

# 运行 Rust 状态机、双端几何、持久化与多语言单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 启动本地开发调试（注意先退出已运行的后台单实例）
pnpm tauri dev

# 打包当前平台安装包（macOS 生成 .app/.dmg，Windows 生成 .exe/.msi）
pnpm tauri build

# macOS 快速构建并原地覆盖更新 /Applications/久坐提醒.app
pnpm run deploy:mac
```

---

## 下载与安装（GitHub Releases）

可前往 [Releases 最新版本](https://github.com/Ma-benjiang/SitReminder/releases/latest) 直接下载打包好的双端安装包：

- **macOS（Apple Silicon `aarch64`）**：下载 `SitReminder_<version>_aarch64.dmg` 并拖入「应用程序」。由于暂未接入 Apple Developer 签名，若首次打开提示“无法验证开发者”或“已损坏”，可执行一次移除隔离属性命令后再打开：
  ```bash
  xattr -cr /Applications/久坐提醒.app
  ```
- **Windows（x64）**：下载 `SitReminder_<version>_x64-setup.exe`（NSIS 安装包）或 `.msi` 安装包；若 Windows SmartScreen 弹出未知发布者提示，点击 **更多信息 → 仍要运行**。

---

## 自动构建与发版（GitHub Actions）

仓库已配置 [`.github/workflows/release.yml`](./.github/workflows/release.yml)，推送形如 `v*` 的版本标签（或在 GitHub Actions 页面手动触发 `workflow_dispatch`）即可在云端并行构建 macOS 与 Windows 安装包并自动发布 GitHub Release：

```bash
git tag -a v3.0.0 -m "Release v3.0.0"
git push origin v3.0.0
```
