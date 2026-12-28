<div align="center">

<img src="src-tauri/icons/icon.png" width="88" height="88" alt="SitReminder Logo" />

# SitReminder · 久坐提醒

**低打扰的跨平台桌面久坐与站立办公伙伴**

*Elapsed-time posture companion for macOS & Windows — break sitting streaks without breaking focus.*

<p>
  <a href="./README.md">English</a> · <strong>简体中文</strong>
</p>

<p>
  <a href="https://github.com/Ma-benjiang/SitReminder/releases/latest">
    <img src="https://img.shields.io/github/v/release/Ma-benjiang/SitReminder?style=flat-square&color=5e6ad2&label=Release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Platform-macOS%2013%2B%20%7C%20Windows%2010%2F11-1f2328?style=flat-square" alt="Platform" />
  <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-24292f?style=flat-square" alt="Tauri v2 + Rust" />
  <a href="https://github.com/Ma-benjiang/SitReminder/stargazers">
    <img src="https://img.shields.io/github/stars/Ma-benjiang/SitReminder?style=flat-square&color=27a644&label=Stars" alt="GitHub Stars" />
  </a>
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-PolyForm%20Noncommercial%201.0.0-5e6ad2?style=flat-square" alt="PolyForm Noncommercial 1.0.0" />
  </a>
</p>

[快速下载](#-快速下载与安装) · [核心亮点](#-核心亮点) · [桌面伙伴](#-桌面伙伴与自定义-87-形象) · [快捷操作](#️-快捷操作一览) · [本地开发](#-本地开发)

</div>

---

大多数久坐提醒软件都在做两件事：**焦虑的倒计时** 和 **打断思路的全屏强弹窗**。

**SitReminder** 用正计时取代倒计时，结合系统级空闲/锁屏/全屏感知与贴边隐藏的桌面伙伴，让你在专注工作时不被打扰，站着办公也轻松计入每日健康节律。

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⏱️ 无焦虑正计时循环</h3>
      <ul>
        <li>默认坐满 <strong>60 分钟</strong> 轻柔提醒起身，站满 <strong>10 分钟</strong> 提示坐下（支持一键顺延 5 分钟）</li>
        <li>全局等宽数字（<code>tabular-nums</code>）不抖动，仅显示已坐/已站时长，告别倒计时压迫感</li>
        <li>需显式确认站立或坐下，不误判、不虚记轮数</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🪟 双端原生低打扰提醒</h3>
      <ul>
        <li><strong>macOS</strong>：屏幕右上角滑出原生 Liquid Glass 提醒横幅与轻提示</li>
        <li><strong>Windows 10/11</strong>：任务栏上方向上堆叠的 DWM 圆角无焦点浮层与托盘深浅色自适应</li>
        <li>不抢焦点；鼠标悬停暂停 90 秒自动顺延，支持柔和双音与系统通知降级</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 懂你在不在工位</h3>
      <ul>
        <li><strong>离开与锁屏冻结</strong>：结合系统键鼠空闲与锁屏状态自动暂停计时，长休后自动重算新一轮</li>
        <li><strong>休眠时段跳过</strong>：合盖或系统休眠超过 30 秒自动跳过，不把休息算成久坐</li>
        <li><strong>全屏静默延后</strong>：演示、视频或屏幕共享时自动隐藏桌宠并暂缓弹窗</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>📊 清晰统计与轻量常驻</h3>
      <ul>
        <li>实时状态控制条 + 今日 4 列概览与站坐比例条 + 近 7 天柱状图及近 30 天累计统计</li>
        <li><strong>单实例低占用</strong>：Tauri v2 + Rust 驱动，支持深色 / 浅色 / 跟随系统与中英双语</li>
        <li>2 步首次使用引导、开机自启与临时免打扰（30 分钟 / 1 小时 / 2 小时 / 至明早 8 点）</li>
      </ul>
    </td>
  </tr>
</table>

---

## 🐾 桌面伙伴与自定义 8×7 形象

- **内置 7 款桌面伙伴**：`小助手`、`乌萨奇`、`小刺猬`、`Labubu`、`初音未来`、`派蒙`、`芙莉莲`，支持跨显示器记忆位置。
- **贴边自动半身隐藏**：拖拽桌宠靠向屏幕左/右边缘自动吸附贴边，鼠标移近时平滑探出，不遮挡文档与代码区。
- **桌宠时间三态显示**：支持 **悬停显示（默认）/ 常驻显示 / 隐藏** 三种模式，可在「设置 → 桌面桌宠」或桌宠/托盘右键菜单一键切换。
- **自定义 8×7 动作图导入与校验**：
  - 支持拖入 `PNG / WebP / JPG`（透明底或纯品红背景自动高精抠图与去紫边）。
  - 导入前内置 **7 状态动画预览** 与 **8×7 网格对齐校验**，提前发现尺寸、比例、方框底或空行问题。
  - 内置 **通用 AI 生成提示词指南**（支持中/英文一键复制），配合角色参考图即可在任意生图工具自制专属桌宠。

---

## 📦 快速下载与安装

前往 [**Releases 最新版本**](https://github.com/Ma-benjiang/SitReminder/releases/latest) 下载对应系统的安装包：

| 平台 | 适用架构 | 安装包格式 | 说明 |
| :--- | :--- | :--- | :--- |
| **macOS** | Apple Silicon (`aarch64`) | `.dmg` | 双击打开并拖入「应用程序」 |
| **Windows** | x64 (Windows 10 / 11) | `-setup.exe` / `.msi` | 安装器自带简体中文与英文支持 |

> [!TIP]
> - **macOS 首次打开提示**：应用暂未接入 Apple 开发者公证签名，若系统提示“无法验证开发者”或“已损坏”，在终端运行一次下方命令后即可正常打开：
>   ```bash
>   xattr -cr /Applications/久坐提醒.app
>   ```
> - **Windows SmartScreen 提示**：若弹出未知发布者保护拦截，点击 **更多信息 → 仍要运行** 即可。

---

## ⌨️ 快捷操作一览

| 操作 | macOS | Windows | 效果 |
| :--- | :--- | :--- | :--- |
| **全局快捷键** | `⌃⌥S` | `Ctrl + Alt + S` | 一键在「开始站立」与「确认坐下」间切换 |
| **双击桌宠** | 桌面桌宠左键双击 | 桌面桌宠左键双击 | 快速切换站立 / 就坐 |
| **右键桌宠 / 托盘菜单** | 右键桌宠或菜单栏图标 | 右键桌宠或系统托盘图标 | 暂停计时、顺延 5 分钟、开启免打扰、查看统计 |
| **贴边收纳** | 拖至屏幕左右边缘 | 拖至屏幕左右边缘 | 自动贴边隐藏半身，鼠标悬停探出 |
| **命令行直达统计** | `--args --stats` | `--stats` | 启动时直接打开统计面板 |

---

## 🛠 本地开发

<details>
<summary>展开查看环境要求与常用构建命令</summary>

### 环境要求

- **Node.js** >= 20.19（推荐 22 LTS）与 **pnpm**
- **Rust** >= 1.90
- **Windows 本地编译**需安装 MSVC Build Tools 与 WebView2（Windows 10/11 通常已预装）

### 常用命令

```bash
# 安装前端依赖
pnpm install

# 启动本地热更新开发模式（请先退出后台运行的单实例）
pnpm tauri dev

# 运行前端类型检查与构建
pnpm run build

# 运行 Rust 状态机、双端几何与持久化单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 打包当前平台安装包（macOS 输出 .app/.dmg，Windows 输出 .exe/.msi）
pnpm tauri build
```

> 原 macOS Swift/AppKit（v1 / v2）源码归档于 [`legacy-macos/`](./legacy-macos/)。

</details>

---

## 协议

SitReminder 使用 [PolyForm Noncommercial License 1.0.0](./LICENSE)。可以出于非商业目的使用、修改和分发，包括个人使用，以及慈善机构、学校和政府机构使用。不允许商用。

---

<div align="center">

如果 **SitReminder** 帮你少坐了几小时，欢迎点一个 ⭐️ **Star** 支持一下！

</div>
