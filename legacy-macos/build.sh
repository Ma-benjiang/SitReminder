#!/bin/bash
# 编译「久坐提醒」为 macOS 原生 .app
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"   # 项目目录
SRC="$ROOT/SitReminder"
APP="$ROOT/久坐提醒.app"

echo "==> 清理旧产物"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

echo "==> 拷贝 Info.plist"
cp "$SRC/Resources/Info.plist" "$APP/Contents/Info.plist"
cp "$SRC/Resources/AppIcon.icns" "$APP/Contents/Resources/AppIcon.icns"

echo "==> 编译 Swift 源码"
swiftc -O -whole-module-optimization \
    -swift-version 5 \
    -framework Cocoa \
    -framework UserNotifications \
    "$SRC/main.swift" \
    "$SRC/AppDelegate.swift" \
    "$SRC/Settings.swift" \
    "$SRC/SettingsWindow.swift" \
    "$SRC/Toast.swift" \
    "$SRC/Notify.swift" \
    "$SRC/MiniBar.swift" \
    "$SRC/StandPrompt.swift" \
    "$SRC/StatsWindow.swift" \
    "$SRC/LaunchAtLogin.swift" \
    -o "$APP/Contents/MacOS/SitReminder"

echo "==> Ad-hoc 签名"
codesign --force --sign - "$APP" >/dev/null 2>&1 || echo "（签名跳过，不影响本地运行）"

echo "==> 完成：$APP"
