import Foundation

enum PrefKey {
    static let workMinutes = "workMinutes"
    static let idlePauseMinutes = "idlePauseMinutes"
    static let showOverlay = "showOverlay"
    static let playSound = "playSound"
    static let showMiniBar = "showMiniBar"
    static let useNotification = "useNotification"
    static let standMinutes = "standMinutes"
}

/// 一天的数据
struct DayStat {
    let date: Date
    /// 坐满几轮（也就是站立次数，按确认站起来的次数算）
    let rounds: Int
    /// 站立总秒数
    let stand: Double
    /// 坐着总秒数
    let sit: Double
    /// 最长一次站立
    let standMax: Double
    /// 站立次数（点“我站起来了”的次数）
    let standCount: Int
    /// 最近一次站起来的时间
    let lastStand: Date?

    var standMinutes: Int { Int((stand / 60).rounded()) }
    var sitMinutes: Int { Int((sit / 60).rounded()) }
    var averageStand: Double { standCount > 0 ? stand / Double(standCount) : 0 }
}

/// 偏好设置 + 今日统计，全部落在 UserDefaults
final class Settings {
    static let shared = Settings()
    private let d = UserDefaults.standard

    private init() {
        d.register(defaults: [
            PrefKey.workMinutes: 50.0,
            PrefKey.idlePauseMinutes: 2.0,
            PrefKey.showOverlay: true,
            PrefKey.playSound: true,
            PrefKey.showMiniBar: true,
            PrefKey.useNotification: true,
            PrefKey.standMinutes: 10.0
        ])
    }

    /// 站立办公时长（也算休息）
    var standMinutes: Double {
        get { d.double(forKey: PrefKey.standMinutes) }
        set { d.set(newValue, forKey: PrefKey.standMinutes) }
    }

    var workMinutes: Double {
        get { d.double(forKey: PrefKey.workMinutes) }
        set { d.set(newValue, forKey: PrefKey.workMinutes) }
    }

    /// 离开电脑多久算“不在座位上”，计时自动暂停
    var idlePauseMinutes: Double {
        get { d.double(forKey: PrefKey.idlePauseMinutes) }
        set { d.set(newValue, forKey: PrefKey.idlePauseMinutes) }
    }

    var showOverlay: Bool {
        get { d.bool(forKey: PrefKey.showOverlay) }
        set { d.set(newValue, forKey: PrefKey.showOverlay) }
    }

    var playSound: Bool {
        get { d.bool(forKey: PrefKey.playSound) }
        set { d.set(newValue, forKey: PrefKey.playSound) }
    }

    /// 桌面悬浮小窗是否显示
    var showMiniBar: Bool {
        get { d.bool(forKey: PrefKey.showMiniBar) }
        set { d.set(newValue, forKey: PrefKey.showMiniBar) }
    }

    /// 关掉遮罩时是否用系统通知横幅提醒
    var useNotification: Bool {
        get { d.bool(forKey: PrefKey.useNotification) }
        set { d.set(newValue, forKey: PrefKey.useNotification) }
    }

    // MARK: 暂停提醒

    /// 暂停到什么时候（nil 表示未暂停）
    var suspendUntil: Date? {
        get {
            let t = d.double(forKey: "suspendUntil")
            return t > 0 ? Date(timeIntervalSince1970: t) : nil
        }
        set { d.set(newValue?.timeIntervalSince1970 ?? 0, forKey: "suspendUntil") }
    }

    /// 暂停那一刻剩余的专注秒数，恢复后接着走
    var suspendedRemaining: Double {
        get { d.double(forKey: "suspendedRemaining") }
        set { d.set(newValue, forKey: "suspendedRemaining") }
    }

    // MARK: 今日统计

    private static var todayKey: String {
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd"
        return f.string(from: Date())
    }

    var todayRounds: Int {
        get { d.integer(forKey: "rounds." + Self.todayKey) }
        set { d.set(newValue, forKey: "rounds." + Self.todayKey) }
    }

    /// 站立办公累计秒数（站立也算离开久坐）
    var todayStandSeconds: Double {
        get { d.double(forKey: "standsec." + Self.todayKey) }
        set { d.set(newValue, forKey: "standsec." + Self.todayKey) }
    }

    /// 今日累计坐着（真正在工位）的秒数
    var todaySitSeconds: Double {
        get { d.double(forKey: "sitsec." + Self.todayKey) }
        set { d.set(newValue, forKey: "sitsec." + Self.todayKey) }
    }

    // MARK: - 一次站立结束时的记录

    /// 结束一段站立：累计次数、最长一次、最近一次时间
    func recordStand(_ seconds: Double) {
        guard seconds > 0 else { return }
        let day = Self.todayKey
        d.set(d.integer(forKey: "standcount." + day) + 1, forKey: "standcount." + day)
        let oldMax = d.double(forKey: "standmax." + day)
        if seconds > oldMax { d.set(seconds, forKey: "standmax." + day) }
        d.set(Date().timeIntervalSince1970, forKey: "laststand." + day)
    }

    /// 某一天的完整数据
    func dayStat(_ day: String) -> DayStat {
        let date = Self.parseDay(day) ?? Date()
        let last = d.double(forKey: "laststand." + day)
        return DayStat(date: date,
                       rounds: d.integer(forKey: "rounds." + day),
                       stand: d.double(forKey: "standsec." + day),
                       sit: d.double(forKey: "sitsec." + day),
                       standMax: d.double(forKey: "standmax." + day),
                       standCount: d.integer(forKey: "standcount." + day),
                       lastStand: last > 0 ? Date(timeIntervalSince1970: last) : nil)
    }

    var todayStat: DayStat { dayStat(Self.todayKey) }

    /// 最近 N 天（含今天），按时间正序
    func recentDays(_ days: Int) -> [DayStat] {
        let cal = Calendar.current
        let today = cal.startOfDay(for: Date())
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd"
        f.timeZone = .current
        return (0..<days).reversed().compactMap { offset in
            guard let date = cal.date(byAdding: .day, value: -offset, to: today) else { return nil }
            return dayStat(f.string(from: date))
        }
    }

    // MARK: 历史统计（按天存，可回溯）

    private static func parseDay(_ text: String) -> Date? {
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd"
        f.timeZone = .current
        return f.date(from: text)
    }

    /// 累计所有记录
    var totalStats: (rounds: Int, stand: Double) {
        var rounds = 0
        var stand = 0.0
        for key in d.dictionaryRepresentation().keys where key.hasPrefix("rounds.") {
            let day = String(key.dropFirst("rounds.".count))
            rounds += d.integer(forKey: "rounds." + day)
            stand += d.double(forKey: "standsec." + day)
        }
        return (rounds, stand)
    }

    /// 最近 N 天（含今天）
    func stats(lastDays: Int) -> (rounds: Int, stand: Double) {
        let start = Calendar.current.startOfDay(for: Date())
            .addingTimeInterval(-Double(lastDays - 1) * 86400)
        var rounds = 0
        var stand = 0.0
        for key in d.dictionaryRepresentation().keys where key.hasPrefix("rounds.") {
            let day = String(key.dropFirst("rounds.".count))
            guard let date = Self.parseDay(day), date >= start else { continue }
            rounds += d.integer(forKey: "rounds." + day)
            stand += d.double(forKey: "standsec." + day)
        }
        return (rounds, stand)
    }
}
