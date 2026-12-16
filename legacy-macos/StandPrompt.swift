import Cocoa

/// 右下角的「该站起来了」提示卡片（不抢焦点、不遮屏，开会也不尴尬）
final class StandPromptPanel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

final class StandPrompt: NSObject {

    static let width: CGFloat = 318
    static let height: CGFloat = 112

    /// 我站起来了
    var onStandUp: (() -> Void)?
    /// 再坐 5 分钟
    var onSitMore: (() -> Void)?

    private var panel: StandPromptPanel!
    private var subtitleLabel: NSTextField!
    private var sitText = ""

    override init() {
        super.init()
        build()
    }

    private func build() {
        let rect = NSRect(x: 0, y: 0, width: Self.width, height: Self.height)

        let p = StandPromptPanel(contentRect: rect,
                                 styleMask: [.borderless, .nonactivatingPanel],
                                 backing: .buffered,
                                 defer: false)
        p.isOpaque = false
        p.backgroundColor = .clear
        p.hasShadow = true
        p.level = NSWindow.Level(rawValue: NSWindow.Level.floating.rawValue + 3)
        p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        p.hidesOnDeactivate = false
        p.isFloatingPanel = true
        p.becomesKeyOnlyIfNeeded = true

        let card = NSView(frame: rect)
        card.wantsLayer = true
        card.layer?.backgroundColor = NSColor(calibratedWhite: 0.12, alpha: 0.96).cgColor
        card.layer?.cornerRadius = 12
        card.layer?.borderWidth = 1
        card.layer?.borderColor = NSColor(white: 1, alpha: 0.12).cgColor

        let title = NSTextField(labelWithString: "该站起来办公了")
        title.font = .systemFont(ofSize: 14, weight: .semibold)
        title.textColor = .white
        title.frame = NSRect(x: 16, y: 68, width: Self.width - 32, height: 20)
        card.addSubview(title)

        let sub = NSTextField(labelWithString: "已经连续坐了一会儿 · 站着接着干")
        sub.font = .systemFont(ofSize: 11)
        sub.textColor = NSColor(white: 0.66, alpha: 1)
        sub.frame = NSRect(x: 16, y: 48, width: Self.width - 32, height: 16)
        card.addSubview(sub)

        let standW: CGFloat = 132
        let sitW: CGFloat = 132

        let stand = NSButton(title: "我站起来了", target: self, action: #selector(standUp))
        stand.isBordered = false
        stand.wantsLayer = true
        stand.layer?.backgroundColor = NSColor.systemBlue.withAlphaComponent(0.95).cgColor
        stand.layer?.cornerRadius = 8
        stand.attributedTitle = NSAttributedString(
            string: "我站起来了",
            attributes: [.foregroundColor: NSColor.white,
                         .font: NSFont.systemFont(ofSize: 12, weight: .semibold)])
        stand.frame = NSRect(x: 16, y: 14, width: standW, height: 28)
        card.addSubview(stand)

        let sit = NSButton(title: "再坐 5 分钟", target: self, action: #selector(sitMore))
        sit.isBordered = false
        sit.wantsLayer = true
        sit.layer?.backgroundColor = NSColor(white: 1, alpha: 0.12).cgColor
        sit.layer?.cornerRadius = 8
        sit.layer?.borderWidth = 1
        sit.layer?.borderColor = NSColor(white: 1, alpha: 0.18).cgColor
        sit.attributedTitle = NSAttributedString(
            string: "再坐 5 分钟",
            attributes: [.foregroundColor: NSColor.white,
                         .font: NSFont.systemFont(ofSize: 12, weight: .regular)])
        sit.frame = NSRect(x: 16 + standW + 10, y: 14, width: sitW, height: 28)
        card.addSubview(sit)

        p.contentView = card
        panel = p
        subtitleLabel = sub
    }

    // MARK: - 对外

    func show(sitting: String) {
        sitText = sitting
        subtitleLabel.stringValue = "已经连续坐了 \(sitting) · 站着接着干活，不算久坐"
        position()
        panel.orderFrontRegardless()
    }

    func update(sitting: String) {
        guard sitText != sitting else { return }
        sitText = sitting
        subtitleLabel.stringValue = "已经连续坐了 \(sitting) · 站着接着干活，不算久坐"
    }

    func hide() {
        panel.orderOut(nil)
    }

    @objc private func standUp() { onStandUp?() }

    @objc private func sitMore() { onSitMore?() }

    private func position() {
        guard let screen = NSScreen.main else { return }
        let v = screen.visibleFrame
        panel.setFrameOrigin(NSPoint(x: v.maxX - Self.width - 24, y: v.minY + 72))
    }
}
