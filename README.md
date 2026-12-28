<div align="center">

<img src="src-tauri/icons/icon.png" width="88" height="88" alt="SitReminder Logo" />

# SitReminder

**Low-distraction posture & standing desk companion for macOS and Windows**

*Break sitting streaks without breaking focus.*

<p>
  <strong>English</strong> · <a href="./README.zh-CN.md">简体中文</a>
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

[Download](#-download--install) · [Highlights](#-highlights) · [Desktop Pets](#-desktop-companions--custom-87-sprites) · [Shortcuts](#️-shortcuts--controls) · [Development](#-local-development)

</div>

---

Most break reminders rely on **stressful countdowns** and **jarring full-screen popups**.

**SitReminder** tracks calm elapsed time instead, pairing system-level idle, lock-screen, and fullscreen detection with an edge-docking desktop companion so you stay in flow while maintaining a healthy sit/stand rhythm.

---

## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⏱️ Stress-Free Elapsed Timer</h3>
      <ul>
        <li>Gently cues you to stand after <strong>60 min</strong> (default) and sit back down after <strong>10 min</strong> — or snooze 5 min in one click</li>
        <li>Crisp <code>tabular-nums</code> clocks show how long you have been sitting or standing without countdown anxiety</li>
        <li>Explicit stand/sit confirmation prevents accidental or false rounds</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🪟 Native Non-Intrusive Alerts</h3>
      <ul>
        <li><strong>macOS</strong>: Native Liquid Glass corner banner sliding in at the top-right notification area</li>
        <li><strong>Windows 10/11</strong>: Rounded DWM corner banner stacking upward above the taskbar with adaptive tray icons</li>
        <li>Zero focus stealing; hovering pauses the 90s auto-defer, with gentle chime cues and system notification fallback</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Smart Presence Awareness</h3>
      <ul>
        <li><strong>Idle &amp; Lock Freeze</strong>: Automatically pauses when you step away or lock the screen, and resets cleanly after a real break</li>
        <li><strong>Sleep Skip</strong>: Ignores system sleep or lid-close spans longer than 30s so breaks never count as sitting</li>
        <li><strong>Fullscreen Silencing</strong>: Auto-hides the pet and defers banners during slides, videos, or screen sharing</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>📊 Clear Analytics &amp; Tiny Footprint</h3>
      <ul>
        <li>Live session bar, 4-card Today summary with stand/sit ratio bar, interactive 7-day chart, and 30-day totals</li>
        <li><strong>Single-Instance Background App</strong>: Powered by Tauri v2 + Rust with Dark / Light / Auto themes and EN / ZH UI</li>
        <li>2-step first-launch setup, launch at login, and quick Do Not Disturb presets (30m, 1h, 2h, or until 8 AM)</li>
      </ul>
    </td>
  </tr>
</table>

---

## 🐾 Desktop Companions & Custom 8×7 Sprites

- **7 Built-in Companions**: `Companion`, `Usagi`, `Hedgehog`, `Labubu`, `Miku`, `Paimon`, and `Frieren` with per-display position memory.
- **Screen-Edge Auto-Hide**: Drag the pet to the left or right screen edge to tuck it neatly aside; hover over the edge to glide back out.
- **Flexible Pet Timer Pill**: Switch between **Hover** (default), **Always**, and **Hidden** modes in Preferences or directly from the pet/tray context menu.
- **Custom 8×7 Sprite Import & Validation**:
  - Drop in any `PNG`, `WebP`, or `JPG` sheet (transparent backgrounds or solid magenta keys are automatically matted cleanly).
  - Preview all **7 animated states** and toggle an **8×7 alignment grid** before applying to catch aspect-ratio mismatches, opaque backgrounds, or empty rows early.
  - Includes a built-in **Universal AI Prompt Guide** (one-click copy in English or Chinese) so you can generate compatible 8×7 sheets from your own character art with any AI image tool.

---

## 📦 Download & Install

Grab the latest installers from [**GitHub Releases**](https://github.com/Ma-benjiang/SitReminder/releases/latest):

| OS | Architecture | Installer Format | Notes |
| :--- | :--- | :--- | :--- |
| **macOS** | Apple Silicon (`aarch64`) | `.dmg` | Open the image and drag `久坐提醒.app` to Applications |
| **Windows** | x64 (Windows 10 / 11) | `-setup.exe` / `.msi` | Includes both English & Simplified Chinese setup UI |

> [!TIP]
> - **macOS First Launch**: Builds are currently unsigned. If Gatekeeper blocks the first launch, clear the quarantine attribute once in Terminal:
>   ```bash
>   xattr -cr /Applications/久坐提醒.app
>   ```
> - **Windows SmartScreen**: If Windows shows an unrecognized app prompt, click **More info → Run anyway**.

---

## ⌨️ Shortcuts & Controls

| Action | macOS | Windows | Behavior |
| :--- | :--- | :--- | :--- |
| **Global Shortcut** | `⌃⌥S` | `Ctrl + Alt + S` | Toggle between standing and sitting down from any app |
| **Double-Click Pet** | Double-click desktop pet | Double-click desktop pet | Quick toggle between standing and sitting |
| **Context / Tray Menu** | Right-click pet or menu bar icon | Right-click pet or system tray icon | Pause timer, defer 5m, enable DND, or open Analytics |
| **Edge Dock** | Drag to left/right edge | Drag to left/right edge | Tuck half-hidden at screen edge; hover to peek out |
| **Open Stats via CLI** | `--args --stats` | `--stats` | Launch directly into the Analytics view |

---

## 🛠 Local Development

<details>
<summary>Expand prerequisites and build commands</summary>

### Prerequisites

- **Node.js** >= 20.19 (22 LTS recommended) & **pnpm**
- **Rust** >= 1.90
- **Windows builds** require MSVC Build Tools and WebView2 (pre-installed on Windows 10/11)

### Commands

```bash
# Install frontend dependencies
pnpm install

# Start hot-reload development mode (quit any running background instance first)
pnpm tauri dev

# Type-check and build frontend assets
pnpm run build

# Run Rust state-machine, geometry, and persistence unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build installer bundle for the current OS (macOS .app/.dmg or Windows .exe/.msi)
pnpm tauri build
```

> Original macOS Swift/AppKit (v1 / v2) source code is archived under [`legacy-macos/`](./legacy-macos/).

</details>

---

## License

SitReminder is licensed under the [PolyForm Noncommercial License 1.0.0](./LICENSE). You may use, modify, and share it for noncommercial purposes, including personal use and use by nonprofits, schools, and government institutions. Commercial use is not allowed.

---

<div align="center">

If **SitReminder** helps keep you moving at your desk, consider giving it a ⭐️ **Star**!

</div>
