import Cocoa

/// 近 7 天站立时长的柱状图
final class StandBarChart: NSView {

    var data: [DayStat] = [] { didSet { needsDisplay = true } }

    private let formatter: DateFormatter = {
        let f = DateFormatter()
        f.dateFormat = "M/d"
        return f
    }()

    override func draw(_ dirtyRect: NSRect) {
        guard let ctx = NSGraphicsContext.current?.cgContext else { return }
        ctx.clear(bounds)
        guard !data.isEmpty else { return }

        let bottom: CGFloat = 22          // 留给日期
        let topPad: CGFloat = 16          // 留给数值
        let chartH = bounds.height - bottom - topPad
        let slot = bounds.width / CGFloat(data.count)
        let barW = min(26, slot * 0.5)

        let maxValue = max(1.0, data.map { Double($0.standMinutes) }.max() ?? 1)

        for (i, day) in data.enumerated() {
            let cx = slot * (CGFloat(i) + 0.5)
            let value = Double(day.standMinutes)
            let h = chartH * CGFloat(value / maxValue)

            // 底槽
            let slotRect = NSRect(x: cx - barW / 2, y: bottom, width: barW, height: chartH)
            NSColor(white: 1, alpha: 0.06).setFill()
            NSBezierPath(roundedRect: slotRect, xRadius: 5, yRadius: 5).fill()

            // 柱子
            if value > 0 {
                let barRect = NSRect(x: cx - barW / 2, y: bottom, width: barW, height: max(4, h))
                let isToday = Calendar.current.isDateInToday(day.date)
                (isToday ? NSColor.systemBlue : NSColor.systemBlue.withAlphaComponent(0.55)).setFill()
                NSBezierPath(roundedRect: barRect, xRadius: 5, yRadius: 5).fill()
            }

            // 数值
            let vText = "\(day.standMinutes)"
            let vAttr: [NSAttributedString.Key: Any] = [
                .font: NSFont.monospacedDigitSystemFont(ofSize: 10, weight: .medium),
                .foregroundColor: NSColor(white: 0.85, alpha: 1)
            ]
            let vSize = vText.size(withAttributes: vAttr)
            vText.draw(at: NSPoint(x: cx - vSize.width / 2, y: bottom + max(4, h) + 3), withAttributes: vAttr)

            // 日期
            let dText = formatter.string(from: day.date)
            let dAttr: [NSAttributedString.Key: Any] = [
                .font: NSFont.systemFont(ofSize: 9),
                .foregroundColor: NSColor(white: 0.55, alpha: 1)
            ]
            let dSize = dText.size(withAttributes: dAttr)
            dText.draw(at: NSPoint(x: cx - dSize.width / 2, y: 5), withAttributes: dAttr)
        }
    }
}

/// 统计窗口：今日明细 + 近 7 天 + 累计
final class StatsWindowController: NSWindowController {

    private var todayLabels: [String: NSTextField] = [:]
    private var chart: StandBarChart!
    private var listLabel: NSTextField!
    private var totalLabel: NSTextField!

    init() {
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 460, height: 600),
                         styleMask: [.titled, .closable],
                         backing: .buffered,
                         defer: false)
        w.title = "久坐提醒 · 统计"
        w.isReleasedWhenClosed = false
        w.center()
        super.init(window: w)
        buildUI()
        refresh()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) has not been implemented") }

    // MARK: - 构建

    private func buildUI() {
        guard let content = window?.contentView else { return }

        let head = label("今日", font: .systemFont(ofSize: 13, weight: .semibold), y: 562, h: 18)
        head.textColor = .secondaryLabelColor
        content.addSubview(head)

        // 四个数字：坐满 / 站立 / 坐着 / 平均站立
        let cardW: CGFloat = 200
        let gap: CGFloat = 16
        let titles = ["坐满", "站立", "坐着", "平均每次站立"]
        let keys = ["rounds", "stand", "sit", "avg"]
        for i in 0..<4 {
            let col = CGFloat(i % 2)
            let row = CGFloat(i / 2)
            let x = 20 + col * (cardW + gap)
            let cy = 486 - row * 66

            let card = NSView(frame: NSRect(x: x, y: cy, width: cardW, height: 56))
            card.wantsLayer = true
            card.layer?.backgroundColor = NSColor(white: 1, alpha: 0.06).cgColor
            card.layer?.cornerRadius = 10

            let t = NSTextField(labelWithString: titles[i])
            t.font = .systemFont(ofSize: 11)
            t.textColor = .secondaryLabelColor
            t.frame = NSRect(x: 12, y: 32, width: cardW - 24, height: 15)
            card.addSubview(t)

            let v = NSTextField(labelWithString: "—")
            v.font = .monospacedDigitSystemFont(ofSize: 19, weight: .semibold)
            v.frame = NSRect(x: 12, y: 9, width: cardW - 24, height: 24)
            card.addSubview(v)
            todayLabels[keys[i]] = v
            content.addSubview(card)
        }

        let chartTitle = label("近 7 天站立（分钟）", font: .systemFont(ofSize: 13, weight: .semibold), y: 388, h: 18)
        chartTitle.textColor = .secondaryLabelColor
        content.addSubview(chartTitle)

        chart = StandBarChart(frame: NSRect(x: 20, y: 218, width: 420, height: 160))
        content.addSubview(chart)

        listLabel = NSTextField(wrappingLabelWithString: "")
        listLabel.font = .monospacedDigitSystemFont(ofSize: 11, weight: .regular)
        listLabel.textColor = .secondaryLabelColor
        listLabel.frame = NSRect(x: 20, y: 66, width: 420, height: 140)
        content.addSubview(listLabel)

        totalLabel = NSTextField(labelWithString: "")
        totalLabel.font = .systemFont(ofSize: 11)
        totalLabel.textColor = .tertiaryLabelColor
        totalLabel.frame = NSRect(x: 20, y: 34, width: 420, height: 16)
        content.addSubview(totalLabel)
    }

    private func label(_ text: String, font: NSFont, y: CGFloat, h: CGFloat) -> NSTextField {
        let l = NSTextField(labelWithString: text)
        l.font = font
        l.frame = NSRect(x: 20, y: y, width: 420, height: h)
        return l
    }

    // MARK: - 刷新

    func refresh() {
        let s = Settings.shared
        let today = s.todayStat
        todayLabels["rounds"]?.stringValue = "\(today.rounds) 轮"
        todayLabels["stand"]?.stringValue = "\(today.standMinutes) 分"
        todayLabels["sit"]?.stringValue = "\(today.sitMinutes) 分"
        todayLabels["avg"]?.stringValue = String(format: "%.0f 分", today.averageStand / 60)

        let week = s.recentDays(7)
        chart.data = week

        let f = DateFormatter()
        f.dateFormat = "MM-dd"
        var lines: [String] = ["日期        坐满   站立   坐着   最长站立   次数"]
        for day in week {
            let mark = Calendar.current.isDateInToday(day.date) ? "今天" : f.string(from: day.date)
            let name = mark.padding(toLength: 8, withPad: " ", startingAt: 0)
            let rounds = "\(day.rounds)".padding(toLength: 6, withPad: " ", startingAt: 0)
            let stand = "\(day.standMinutes)分".padding(toLength: 7, withPad: " ", startingAt: 0)
            let sit = "\(day.sitMinutes)分".padding(toLength: 7, withPad: " ", startingAt: 0)
            let maxS = "\(Int((day.standMax / 60).rounded()))分".padding(toLength: 10, withPad: " ", startingAt: 0)
            lines.append(name + rounds + stand + sit + maxS + "\(day.standCount)")
        }
        listLabel.stringValue = lines.joined(separator: "\n")

        let total = s.totalStats
        let days = s.recentDays(30)
        let activeDays = days.filter { $0.stand > 0 }.count
        totalLabel.stringValue = "累计：坐满 \(total.rounds) 轮 · 站立 \(Int(total.stand / 60)) 分钟 · 近 30 天有站立 \(activeDays) 天"
    }
}
