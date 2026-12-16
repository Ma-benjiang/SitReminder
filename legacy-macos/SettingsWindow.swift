import Cocoa

/// 把任意按钮/滑块事件转成闭包
final class ClosureTarget: NSObject {
    private let handler: (Any) -> Void
    init(_ handler: @escaping (Any) -> Void) { self.handler = handler }
    @objc func handle(_ sender: Any) { handler(sender) }
}

final class SettingsWindowController: NSWindowController {

    private var onTestHandler: (() -> Void)?
    private var onChangeHandler: (() -> Void)?
    private var targets: [ClosureTarget] = []

    init(onTest: @escaping () -> Void, onChange: @escaping () -> Void) {
        self.onTestHandler = onTest
        self.onChangeHandler = onChange
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 440, height: 420),
                         styleMask: [.titled, .closable],
                         backing: .buffered,
                         defer: false)
        w.title = "久坐提醒 · 设置"
        w.isReleasedWhenClosed = false
        w.center()
        super.init(window: w)
        buildUI()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) has not been implemented") }

    private func buildUI() {
        guard let content = window?.contentView else { return }

        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 16
        stack.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(stack)

        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 26),
            stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 26),
            stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -26)
        ])

        let intro = NSTextField(wrappingLabelWithString: "坐满一轮就起来站着办公，站完再坐下。状态显示的是你已经坐了多久，不是倒计时；改动立刻生效。")
        intro.font = .systemFont(ofSize: 12)
        intro.textColor = .secondaryLabelColor
        intro.widthAnchor.constraint(equalToConstant: 388).isActive = true
        stack.addArrangedSubview(intro)

        stack.addArrangedSubview(minutesRow(title: "专注时长",
                                           key: PrefKey.workMinutes,
                                           value: Settings.shared.workMinutes,
                                           range: 10...120,
                                           step: 5))
        stack.addArrangedSubview(minutesRow(title: "站立办公时长",
                                           key: PrefKey.standMinutes,
                                           value: Settings.shared.standMinutes,
                                           range: 1...30,
                                           step: 1))
        stack.addArrangedSubview(minutesRow(title: "离开多久算“不在座位”",
                                           key: PrefKey.idlePauseMinutes,
                                           value: Settings.shared.idlePauseMinutes,
                                           range: 1...15,
                                           step: 1))

        let line = NSBox()
        line.boxType = .separator
        line.widthAnchor.constraint(equalToConstant: 388).isActive = true
        stack.addArrangedSubview(line)

        stack.addArrangedSubview(checkRow(title: "到点弹右下角提醒卡片（不遮屏）",
                                         key: PrefKey.showOverlay,
                                         value: Settings.shared.showOverlay))
        stack.addArrangedSubview(checkRow(title: "提醒时播放提示音",
                                         key: PrefKey.playSound,
                                         value: Settings.shared.playSound))
        stack.addArrangedSubview(checkRow(title: "关掉遮罩时推送系统通知",
                                         key: PrefKey.useNotification,
                                         value: Settings.shared.useNotification))

        let test = NSButton(title: "测试一次站立提醒", target: nil, action: nil)
        test.bezelStyle = .rounded
        let t = ClosureTarget { [weak self] _ in self?.onTestHandler?() }
        targets.append(t)
        test.target = t
        test.action = #selector(ClosureTarget.handle(_:))
        stack.addArrangedSubview(test)

        let total = Settings.shared.totalStats
        let summary = NSTextField(wrappingLabelWithString:
            "累计：坐满 \(total.rounds) 轮 · 累计站立 \(Int(total.stand / 60)) 分钟")
        summary.font = .systemFont(ofSize: 11)
        summary.textColor = .tertiaryLabelColor
        summary.widthAnchor.constraint(equalToConstant: 388).isActive = true
        stack.addArrangedSubview(summary)
    }

    // MARK: - 行组件

    private func minutesRow(title: String,
                            key: String,
                            value: Double,
                            range: ClosedRange<Double>,
                            step: Double) -> NSView {
        let row = NSStackView()
        row.orientation = .horizontal
        row.spacing = 8
        row.alignment = .centerY
        row.widthAnchor.constraint(equalToConstant: 388).isActive = true

        let label = NSTextField(labelWithString: title)
        label.font = .systemFont(ofSize: 13)
        label.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let valueLabel = NSTextField(labelWithString: "\(Int(value)) 分钟")
        valueLabel.font = .monospacedDigitSystemFont(ofSize: 13, weight: .regular)
        valueLabel.alignment = .right
        valueLabel.textColor = .secondaryLabelColor
        valueLabel.widthAnchor.constraint(equalToConstant: 72).isActive = true

        let stepper = NSStepper()
        stepper.minValue = range.lowerBound
        stepper.maxValue = range.upperBound
        stepper.increment = step
        stepper.doubleValue = value

        let target = ClosureTarget { [weak self, weak valueLabel] sender in
            guard let stepper = sender as? NSStepper else { return }
            UserDefaults.standard.set(stepper.doubleValue, forKey: key)
            valueLabel?.stringValue = "\(Int(stepper.doubleValue)) 分钟"
            self?.onChangeHandler?()
        }
        targets.append(target)
        stepper.target = target
        stepper.action = #selector(ClosureTarget.handle(_:))

        row.addArrangedSubview(label)
        row.addArrangedSubview(valueLabel)
        row.addArrangedSubview(stepper)
        return row
    }

    private func checkRow(title: String, key: String, value: Bool) -> NSView {
        let box = NSButton(checkboxWithTitle: title, target: nil, action: nil)
        box.state = value ? .on : .off
        box.font = .systemFont(ofSize: 13)

        let target = ClosureTarget { sender in
            guard let box = sender as? NSButton else { return }
            UserDefaults.standard.set(box.state == .on, forKey: key)
        }
        targets.append(target)
        box.target = target
        box.action = #selector(ClosureTarget.handle(_:))
        return box
    }
}
