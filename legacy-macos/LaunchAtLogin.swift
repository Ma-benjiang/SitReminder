import Foundation
import AppKit

/// 用 LaunchAgent 实现“开机自动启动”，不依赖 App 签名
enum LaunchAtLogin {

    static var plistPath: String {
        NSHomeDirectory() + "/Library/LaunchAgents/com.jun.sitreminder.plist"
    }

    static var isEnabled: Bool {
        FileManager.default.fileExists(atPath: plistPath)
    }

    @discardableResult
    static func enable() -> Bool {
        guard let exe = Bundle.main.executablePath else { return false }
        let plist = """
        <?xml version="1.0" encoding="UTF-8"?>
        <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
        <plist version="1.0">
        <dict>
            <key>Label</key>
            <string>com.jun.sitreminder</string>
            <key>ProgramArguments</key>
            <array>
                <string>\(exe)</string>
            </array>
            <key>RunAtLoad</key>
            <true/>
            <key>KeepAlive</key>
            <false/>
            <key>ProcessType</key>
            <string>Interactive</string>
        </dict>
        </plist>
        """

        let dir = NSHomeDirectory() + "/Library/LaunchAgents"
        do {
            try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
            // 先卸载旧任务，避免重复注册
            if isEnabled { _ = shell("/bin/launchctl", ["unload", plistPath]) }
            try plist.write(toFile: plistPath, atomically: true, encoding: .utf8)
            _ = shell("/bin/launchctl", ["load", plistPath])
            return true
        } catch {
            return false
        }
    }

    static func disable() {
        if isEnabled {
            _ = shell("/bin/launchctl", ["unload", plistPath])
        }
        try? FileManager.default.removeItem(atPath: plistPath)
    }

    @discardableResult
    private static func shell(_ path: String, _ args: [String]) -> Int32 {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: path)
        p.arguments = args
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        do {
            try p.run()
            p.waitUntilExit()
            return p.terminationStatus
        } catch {
            return -1
        }
    }
}
