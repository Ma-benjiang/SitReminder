import Cocoa

/// 右上角浮出的小提示卡片（不抢焦点，几秒后自动消失）
enum Toast {

    private static var window: NSWindow?
    private static var hideWork: DispatchWorkItem?

    static func show(title: String, body: String, seconds: Double = 6) {
        hideWork?.cancel()
        window?.orderOut(nil)
        window = nil

        guard let screen = NSScreen.main else { return }
        let size = NSSize(width: 340, height: 112)
        let visible = screen.visibleFrame
        let origin = NSPoint(x: visible.maxX - size.width - 20,
                             y: visible.maxY - size.height - 20)

        let w = NSWindow(contentRect: NSRect(origin: origin, size: size),
                         styleMask: .borderless,
                         backing: .buffered,
                         defer: false)
        w.isOpaque = false
        w.backgroundColor = .clear
        w.level = .floating
        w.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        w.hasShadow = true

        let container = NSView(frame: NSRect(origin: .zero, size: size))
        container.wantsLayer = true
        container.layer?.backgroundColor = NSColor(calibratedWhite: 0.12, alpha: 0.96).cgColor
        container.layer?.cornerRadius = 14
        container.layer?.borderWidth = 1
        container.layer?.borderColor = NSColor(white: 1, alpha: 0.12).cgColor

        let t = NSTextField(labelWithString: title)
        t.font = .systemFont(ofSize: 15, weight: .semibold)
        t.textColor = .white
        t.frame = NSRect(x: 18, y: size.height - 40, width: size.width - 36, height: 22)
        container.addSubview(t)

        let b = NSTextField(wrappingLabelWithString: body)
        b.font = .systemFont(ofSize: 12)
        b.textColor = NSColor(white: 0.78, alpha: 1)
        b.frame = NSRect(x: 18, y: 14, width: size.width - 36, height: 52)
        container.addSubview(b)

        w.contentView = container
        w.orderFrontRegardless()
        window = w

        let item = DispatchWorkItem { [weak w] in w?.orderOut(nil) }
        hideWork = item
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds, execute: item)
    }
}
