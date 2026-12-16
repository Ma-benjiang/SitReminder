import Cocoa
import UserNotifications

/// 系统通知（只在以 .app 方式运行时启用；权限被拒时由调用方回退到 Toast）
final class NotificationDelegate: NSObject, UNUserNotificationCenterDelegate {
    func userNotificationCenter(_ center: UNUserNotificationCenter,
                                willPresent notification: UNNotification,
                                withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        completionHandler([.banner, .list])
    }
}

enum Notify {

    private static var granted: Bool?
    private static let delegate = NotificationDelegate()

    /// 无 bundle 的直接运行场景（命令行调试）不走通知，避免异常
    static var available: Bool {
        Bundle.main.bundleURL.pathExtension == "app"
    }

    static func setup() {
        guard available else { return }
        UNUserNotificationCenter.current().delegate = delegate
    }

    /// 发一条横幅通知。返回 true 表示已交给系统通知中心
    @discardableResult
    static func post(title: String, body: String, sound: Bool = false) -> Bool {
        guard available else { return false }
        let center = UNUserNotificationCenter.current()

        if granted == true {
            deliver(title: title, body: body, sound: sound)
            return true
        }
        if granted == false {
            return false
        }
        // 第一次用到时再申请权限
        center.requestAuthorization(options: [.alert, .sound]) { ok, _ in
            DispatchQueue.main.async {
                granted = ok
                if ok { deliver(title: title, body: body, sound: sound) }
            }
        }
        return true
    }

    private static func deliver(title: String, body: String, sound: Bool) {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        if sound { content.sound = .default }
        let request = UNNotificationRequest(identifier: UUID().uuidString,
                                            content: content,
                                            trigger: nil)
        UNUserNotificationCenter.current().add(request, withCompletionHandler: nil)
    }
}
