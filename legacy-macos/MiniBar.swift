import Cocoa

/// 可拖动、点击弹出菜单的卡片视图
final class DraggableBarView: NSView {
    var onClick: (() -> Void)?
    var onMoved: (() -> Void)?
    var onReset: (() -> Void)?
    var onPause: (() -> Void)?
    var onSit: (() -> Void)?
    var onStand: (() -> Void)?
    /// 卡片内属于「重新计时」按钮的区域（窗口坐标）
    var resetHit: NSRect = .zero
    /// 卡片内属于「暂停 / 继续」按钮的区域（窗口坐标）
    var pauseHit: NSRect = .zero
    /// 卡片内属于「我已坐下」按钮的区域（窗口坐标）
    var sitHit: NSRect = .zero
    /// 卡片内属于「站起来」按钮的区域（窗口坐标）
    var standHit: NSRect = .zero
    var resetActive = true
    var pauseActive = true
    var sitActive = false
    var standActive = false

    private var startMouse = NSPoint.zero
    private var startOrigin = NSPoint.zero
    private var dragged = false

    override func mouseDown(with event: NSEvent) {
        startMouse = NSEvent.mouseLocation
        startOrigin = window?.frame.origin ?? .zero
        dragged = false
    }

    override func mouseDragged(with event: NSEvent) {
        guard let window = window else { return }
        let p = NSEvent.mouseLocation
        let dx = p.x - startMouse.x
        let dy = p.y - startMouse.y
        if abs(dx) > 2 || abs(dy) > 2 { dragged = true }
        if dragged {
            window.setFrameOrigin(NSPoint(x: startOrigin.x + dx, y: startOrigin.y + dy))
        }
    }

    override func mouseUp(with event: NSEvent) {
        if dragged {
            onMoved?()
            return
        }
        let p = convert(event.locationInWindow, from: nil)
        if resetActive, resetHit.contains(p) {
            onReset?()
        } else if pauseActive, pauseHit.contains(p) {
            onPause?()
        } else if sitActive, sitHit.contains(p) {
            onSit?()
        } else if standActive, standHit.contains(p) {
            onStand?()
        } else {
            onClick?()
        }
    }
}

final class MiniBarPanel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

/// 桌面角落常驻的计时小窗（菜单栏被系统折叠时的主力显示）
final class MiniBar: NSObject {

    static let width: CGFloat = 246
    static let height: CGFloat = 38

    var onOpenMenu: (() -> Void)?
    /// 点右侧小圆箭头：从 0 重新计时
    var onReset: (() -> Void)?
    /// 点暂停/继续按钮
    var onTogglePause: (() -> Void)?
    /// 站立阶段点「我已坐下」
    var onSitDown: (() -> Void)?
    /// 坐着时点「站起来」
    var onStandUp: (() -> Void)?

    private var panel: MiniBarPanel!
    private var card: DraggableBarView!
    private let titleLabel = NSTextField(labelWithString: "")
    private let dot = NSView()
    private var resetButton: NSButton!
    private var pauseButton: NSButton!
    private var sitButton: NSButton!
    private var standButton: NSButton!

    override init() {
        super.init()
        build()
    }

    private func build() {
        let rect = NSRect(x: 0, y: 0, width: Self.width, height: Self.height)

        let p = MiniBarPanel(contentRect: rect,
                             styleMask: [.borderless, .nonactivatingPanel],
                             backing: .buffered,
                             defer: false)
        p.isOpaque = false
        p.backgroundColor = .clear
        p.hasShadow = true
        p.level = .floating
        p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        p.hidesOnDeactivate = false
        p.isFloatingPanel = true
        p.becomesKeyOnlyIfNeeded = true

        let c = DraggableBarView(frame: rect)
        c.wantsLayer = true
        c.layer?.backgroundColor = NSColor(calibratedWhite: 0.10, alpha: 0.90).cgColor
        c.layer?.cornerRadius = Self.height / 2
        c.layer?.borderWidth = 1
        c.layer?.borderColor = NSColor(white: 1, alpha: 0.14).cgColor
        c.onClick = { [weak self] in self?.onOpenMenu?() }
        c.onMoved = { [weak self] in self?.savePosition() }
        c.onReset = { [weak self] in self?.onReset?() }
        c.onPause = { [weak self] in self?.onTogglePause?() }
        c.onSit = { [weak self] in self?.onSitDown?() }
        c.onStand = { [weak self] in self?.onStandUp?() }
        c.resetHit = NSRect(x: Self.width - 32, y: 0, width: 32, height: Self.height)
        c.pauseHit = NSRect(x: Self.width - 64, y: 0, width: 32, height: Self.height)
        c.sitHit = NSRect(x: Self.width - 44, y: 0, width: 44, height: Self.height)
        c.standHit = NSRect(x: Self.width - 96, y: 0, width: 32, height: Self.height)

        dot.wantsLayer = true
        dot.layer?.cornerRadius = 4
        dot.layer?.backgroundColor = NSColor.systemGreen.cgColor
        dot.frame = NSRect(x: 15, y: (Self.height - 8) / 2, width: 8, height: 8)
        c.addSubview(dot)

        titleLabel.font = .monospacedDigitSystemFont(ofSize: 12.5, weight: .medium)
        titleLabel.textColor = .white
        titleLabel.frame = NSRect(x: 31, y: (Self.height - 17) / 2, width: Self.width - 31 - 98, height: 17)
        c.addSubview(titleLabel)

        // 「站起来」按钮：坐着时点一下就开始站立计时
        let tb = NSButton(frame: NSRect(x: Self.width - 94, y: (Self.height - 22) / 2, width: 22, height: 22))
        tb.isBordered = false
        tb.bezelStyle = .regularSquare
        tb.imagePosition = .imageOnly
        tb.image = NSImage(systemSymbolName: "figure.stand", accessibilityDescription: "切换为站立")
        tb.contentTintColor = NSColor(white: 1, alpha: 0.66)
        tb.toolTip = "我站起来了，开始站立计时（⌃⌥S）"
        tb.target = self
        tb.action = #selector(standTapped)
        c.addSubview(tb)
        standButton = tb

        // 「暂停 / 继续」按钮：开会前点一下
        let pb = NSButton(frame: NSRect(x: Self.width - 62, y: (Self.height - 22) / 2, width: 22, height: 22))
        pb.isBordered = false
        pb.bezelStyle = .regularSquare
        pb.imagePosition = .imageOnly
        pb.image = NSImage(systemSymbolName: "pause.fill", accessibilityDescription: "暂停提醒")
        pb.contentTintColor = NSColor(white: 1, alpha: 0.62)
        pb.toolTip = "暂停提醒"
        pb.target = self
        pb.action = #selector(pauseTapped)
        c.addSubview(pb)
        pauseButton = pb

        // 站立阶段的「我已坐下」按钮（不用了自动隐藏）
        let sb = NSButton(frame: NSRect(x: Self.width - 30, y: (Self.height - 22) / 2, width: 22, height: 22))
        sb.isBordered = false
        sb.bezelStyle = .regularSquare
        sb.imagePosition = .imageOnly
        sb.image = NSImage(systemSymbolName: "figure.seated.side", accessibilityDescription: "我已坐下")
        sb.contentTintColor = NSColor(white: 1, alpha: 0.72)
        sb.toolTip = "我已坐下，开始下一轮"
        sb.target = self
        sb.action = #selector(sitTapped)
        sb.isHidden = true
        c.addSubview(sb)
        sitButton = sb

        // 右侧「重新计时」按钮：站起来了没被识别、或者去倒水回来，点一下就当新的一轮
        let rb = NSButton(frame: NSRect(x: Self.width - 30, y: (Self.height - 22) / 2, width: 22, height: 22))
        rb.isBordered = false
        rb.bezelStyle = .regularSquare
        rb.imagePosition = .imageOnly
        rb.image = NSImage(systemSymbolName: "arrow.counterclockwise",
                           accessibilityDescription: "重新计时")
        rb.contentTintColor = NSColor(white: 1, alpha: 0.62)
        rb.toolTip = "重新计时：我刚离开过，从 0 开始算"
        rb.target = self
        rb.action = #selector(resetTapped)
        c.addSubview(rb)
        resetButton = rb

        p.contentView = c
        panel = p
        card = c

        restorePosition()
    }

    // MARK: - 对外

    func show() { panel.orderFrontRegardless() }
    func hide() { panel.orderOut(nil) }
    var isVisible: Bool { panel.isVisible }

    func update(text: String, tint: NSColor) {
        titleLabel.stringValue = text
        dot.layer?.backgroundColor = tint.cgColor
    }

    /// 只在「坐着 / 暂停 / 该站了」这些能重新计时的阶段显示按钮
    func setResetEnabled(_ enabled: Bool) {
        resetButton.isHidden = !enabled
        card.resetActive = enabled
    }

    /// 坐着/暂停/坐满待确认时显示「站起来」
    func setStandEnabled(_ enabled: Bool) {
        standButton.isHidden = !enabled
        card.standActive = enabled
    }

    /// 站立阶段才显示「我已坐下」
    func setSitEnabled(_ enabled: Bool) {
        sitButton.isHidden = !enabled
        card.sitActive = enabled
    }

    /// 暂停按钮只在「坐着 / 已暂停」时出现，图标跟着状态变
    func setPauseState(enabled: Bool, paused: Bool) {
        pauseButton.isHidden = !enabled
        let name = paused ? "play.fill" : "pause.fill"
        let desc = paused ? "继续计时" : "暂停提醒"
        pauseButton.image = NSImage(systemSymbolName: name, accessibilityDescription: desc)
        pauseButton.toolTip = desc
        card.pauseActive = enabled
    }

    @objc private func resetTapped() {
        onReset?()
    }

    @objc private func pauseTapped() {
        onTogglePause?()
    }

    @objc private func sitTapped() {
        onSitDown?()
    }

    @objc private func standTapped() {
        onStandUp?()
    }

    // MARK: - 位置

    private func restorePosition() {
        let d = UserDefaults.standard
        if d.object(forKey: "miniBar.x") != nil {
            let origin = NSPoint(x: d.double(forKey: "miniBar.x"), y: d.double(forKey: "miniBar.y"))
            panel.setFrameOrigin(clamp(origin))
        } else if let screen = NSScreen.main {
            let v = screen.visibleFrame
            panel.setFrameOrigin(NSPoint(x: v.maxX - Self.width - 24, y: v.minY + 24))
        }
    }

    private func savePosition() {
        let origin = clamp(panel.frame.origin)
        panel.setFrameOrigin(origin)
        UserDefaults.standard.set(Double(origin.x), forKey: "miniBar.x")
        UserDefaults.standard.set(Double(origin.y), forKey: "miniBar.y")
    }

    /// 保证小窗不会被拖到屏幕外
    private func clamp(_ origin: NSPoint) -> NSPoint {
        let frame = NSRect(origin: origin, size: NSSize(width: Self.width, height: Self.height))
        let screen = NSScreen.screens.first { $0.frame.intersects(frame) } ?? NSScreen.main
        guard let v = screen?.visibleFrame else { return origin }
        let x = min(max(origin.x, v.minX + 4), v.maxX - Self.width - 4)
        let y = min(max(origin.y, v.minY + 4), v.maxY - Self.height - 4)
        return NSPoint(x: x, y: y)
    }
}
