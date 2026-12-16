import Cocoa
import CoreGraphics
import Carbon.HIToolbox

enum Phase {
    case idle
    case working
    /// 坐满了、正在问你要不要站起来（既不算坐，也不算站）
    case prompted
    case paused
    case standing
    case suspended
}

final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate {

    // MARK: - 状态

    private var statusItem: NSStatusItem!
    private let menu = NSMenu()
    private var timer: Timer?
    private var lastTick = Date()

    private var phase: Phase = .idle
    /// 本轮已经坐了多久（秒），而不是“到几点结束”，这样改设置能立刻重算
    private var workElapsed: TimeInterval = 0
    /// “再坐一会儿”累计的额外分钟数
    private var sitExtraMinutes: Double = 0
    /// 是否是从“等你站起来”这个状态进入暂停提醒的
    private var suspendFromPrompted = false
    private var standStart: Date?
    private var standExtraMinutes: Double = 0
    private var sitPrompted = false
    private var pausedRemaining: TimeInterval = 0
    private var away = false

    private var standPrompt: StandPrompt?
    private var miniBar: MiniBar?
    private var settingsController: SettingsWindowController?
    private var statsController: StatsWindowController?
    private var promptDismissTimer: Timer?
    private var hotKeyRef: EventHotKeyRef?
    private var hotKeyHandler: EventHandlerRef?

    // MARK: - 生命周期

    func applicationDidFinishLaunching(_ notification: Notification) {
        let sp = StandPrompt()
        sp.onStandUp = { [weak self] in
            // 明确点了“我站起来了”，才开始算站立
            self?.startStanding()
        }
        sp.onSitMore = { [weak self] in
            // 还想坐着：本轮往后延 5 分钟，不算站过
            self?.extendSitting(minutes: 5, announce: true)
        }
        standPrompt = sp

        let bar = MiniBar()
        bar.onOpenMenu = { [weak self] in
            guard let self = self else { return }
            // 站立阶段：点一下小窗就表示“我坐下了”；其它阶段照常弹菜单
            if self.phase == .standing {
                self.confirmSitDown()
            } else {
                self.popupMenuAtMouse()
            }
        }
        bar.onReset = { [weak self] in self?.resetSitting() }
        bar.onTogglePause = { [weak self] in self?.togglePause() }
        bar.onSitDown = { [weak self] in self?.confirmSitDown() }
        bar.onStandUp = { [weak self] in self?.startStanding() }
        miniBar = bar

        Notify.setup()
        installStandHotKey()
        setupStatusItem()
        startTicking()
        beginWork()

        // 重启后如果仍处于“暂停提醒”期间，继续保持暂停
        if let until = Settings.shared.suspendUntil, until > Date() {
            phase = .suspended
        } else {
            Settings.shared.suspendUntil = nil
        }

        syncMiniBarVisibility()

        // 方便从命令行直接看统计：open -a 久坐提醒 --args --stats
        if CommandLine.arguments.contains("--stats") {
            DispatchQueue.main.async { [weak self] in self?.openStatsAction() }
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        timer?.invalidate()
        promptDismissTimer?.invalidate()
        if let h = hotKeyRef { UnregisterEventHotKey(h) }
    }

    // MARK: - 全局快捷键

    /// ⌃⌥S：坐着 → 站起来；正在站立 → 我坐下了
    private func installStandHotKey() {
        var spec = EventTypeSpec(eventClass: OSType(kEventClassKeyboard),
                                 eventKind: UInt32(kEventHotKeyPressed))
        let selfPtr = Unmanaged.passUnretained(self).toOpaque()
        InstallEventHandler(GetApplicationEventTarget(), { _, event, userData -> OSStatus in
            guard let userData = userData else { return noErr }
            let app = Unmanaged<AppDelegate>.fromOpaque(userData).takeUnretainedValue()
            var hkID = EventHotKeyID()
            GetEventParameter(event,
                              EventParamName(kEventParamDirectObject),
                              EventParamType(typeEventHotKeyID),
                              nil,
                              MemoryLayout<EventHotKeyID>.size,
                              nil,
                              &hkID)
            DispatchQueue.main.async { app.handleStandHotKey() }
            return noErr
        }, 1, &spec, selfPtr, &hotKeyHandler)

        var ref: EventHotKeyRef?
        let id = EventHotKeyID(signature: OSType(0x53495431), id: 1)  // 'SIT1'
        RegisterEventHotKey(UInt32(kVK_ANSI_S),
                            UInt32(controlKey | optionKey),
                            id,
                            GetApplicationEventTarget(),
                            0,
                            &ref)
        hotKeyRef = ref
    }

    private func handleStandHotKey() {
        switch phase {
        case .working, .prompted, .paused:
            startStanding()
        case .standing:
            confirmSitDown()
        case .idle, .suspended:
            // 没在计时的时候不硬切状态
            NSSound.beep()
        }
    }

    private func setupStatusItem() {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let button = statusItem.button {
            button.font = NSFont.monospacedDigitSystemFont(ofSize: 12, weight: .medium)
            button.imagePosition = .imageLeading
        }
        statusItem.menu = menu
        menu.delegate = self
        refreshUI()
    }

    private func startTicking() {
        let t = Timer(timeInterval: 0.5, repeats: true) { [weak self] _ in
            self?.tick()
        }
        RunLoop.main.add(t, forMode: .common)
        timer = t
        lastTick = Date()
    }

    // MARK: - 主循环

    private func tick() {
        let now = Date()
        let dt = now.timeIntervalSince(lastTick)
        lastTick = now
        guard dt > 0 else { return }

        // 合盖休眠 / 长时间挂起回来：这段时间不算久坐，直接跳过
        if dt > 30 {
            if let s = standStart { standStart = s.addingTimeInterval(dt) }
            refreshUI()
            return
        }

        let idle = currentIdleSeconds()
        away = idle >= Settings.shared.idlePauseMinutes * 60

        // 处于“暂停提醒”期间：只维护暂停倒计时，到点自动恢复
        if phase == .suspended {
            if let until = Settings.shared.suspendUntil, now < until {
                refreshUI()
                return
            }
            resumeFromSuspension(announce: true)
        }

        switch phase {
        case .working:
            if away {
                // 人不在座位上：计时冻结，避免“回来就被逼站立”
            } else {
                workElapsed += dt
                Settings.shared.todaySitSeconds += dt
                if workElapsed >= workTargetSeconds() {
                    promptStandUp()
                }
            }
        case .prompted:
            // 坐满了但还没确认站起来：继续如实记录你还在坐，并显示超时多久
            if !away {
                workElapsed += dt
                Settings.shared.todaySitSeconds += dt
            }
            standPrompt?.update(sitting: clock(workElapsed))
        case .standing:
            Settings.shared.todayStandSeconds += dt
            let elapsed = stoodSeconds(now: now)
            if !sitPrompted, elapsed >= standTargetSeconds() {
                sitPrompted = true
                promptSitDown(elapsed: elapsed)
            }
        case .idle, .paused, .suspended:
            break
        }

        refreshUI()
    }

    private func currentIdleSeconds() -> TimeInterval {
        let anyEvent = CGEventType(rawValue: UInt32.max)!
        let s = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: anyEvent)
        guard s.isFinite, s >= 0 else { return 0 }
        return s
    }

    // MARK: - 状态切换

    private func beginWork() {
        phase = .working
        workElapsed = 0
        sitExtraMinutes = 0
        standStart = nil
        standExtraMinutes = 0
        sitPrompted = false
        hideOverlay()
        lastTick = Date()
        refreshUI()
    }

    /// 坐满了：先问你是站起来了还是想再坐，别替你决定
    private func promptStandUp() {
        phase = .prompted
        hideOverlay()
        lastTick = Date()

        if Settings.shared.playSound {
            NSSound(named: NSSound.Name("Glass"))?.play()
        }

        let sit = Int(workElapsed / 60)

        if Settings.shared.showOverlay {
            // 右下角小卡片，不遮屏、不抢焦点，开会也不尴尬
            standPrompt?.show(sitting: clock(workElapsed))
            schedulePromptAutoDismiss(seconds: 90)
        } else {
            let body = "已经坐满 \(sit) 分钟。站起来了就开始站立计时，还想坐就点“再坐 5 分钟”。"
            let sent = Settings.shared.useNotification
                && Notify.post(title: "该站起来办公了", body: body, sound: false)
            if !sent {
                Toast.show(title: "该站起来办公了", body: body, seconds: 10)
            }
        }
        refreshUI()
    }

    /// 还想再坐一会儿：把本轮目标往后延，仍然算坐着
    private func extendSitting(minutes: Double, announce: Bool) {
        sitExtraMinutes += minutes
        phase = .working
        hideOverlay()
        lastTick = Date()
        if announce {
            Toast.show(title: "再坐 \(Int(minutes)) 分钟",
                       body: "到点还会提醒你；站起来时记得点“我站起来了”。",
                       seconds: 6)
        }
        refreshUI()
    }

    /// 确认站起来了 → 从这一刻开始算站立时长（计时往上累加）
    private func startStanding() {
        phase = .standing
        standStart = Date()
        standExtraMinutes = 0
        sitPrompted = false
        Settings.shared.todayRounds += 1
        hideOverlay()
        lastTick = Date()

        if Settings.shared.playSound {
            NSSound(named: NSSound.Name("Glass"))?.play()
        }
        Toast.show(title: "开始站立计时",
                   body: "站了多久都会显示在右下角；坐下时点那个按钮就结束。",
                   seconds: 5)
        refreshUI()
    }

    /// 站够时间了：不打断你，只在旁边提醒一句，点右下角小窗就坐下
    private func promptSitDown(elapsed: TimeInterval) {
        if Settings.shared.playSound {
            NSSound(named: NSSound.Name("Glass"))?.play()
        }
        let minutes = Int(elapsed / 60)
        let next = Int(max(1, Settings.shared.workMinutes.rounded()))
        let body = "你已经站了 \(minutes) 分钟，坐下时点一下右下角小窗，就开下一轮 \(next) 分钟。"
        let sent = Settings.shared.useNotification
            && Notify.post(title: "站够了，回来坐下时点一下", body: body, sound: false)
        if !sent {
            Toast.show(title: "站够了", body: body, seconds: 10)
        }
        refreshUI()
    }

    /// 确认坐下 → 开始下一轮坐姿计时
    private func confirmSitDown() {
        hideOverlay()
        Settings.shared.recordStand(stoodSeconds(now: Date()))
        let stood = Int(stoodSeconds(now: Date()) / 60)
        if Settings.shared.playSound {
            NSSound(named: NSSound.Name("Ping"))?.play()
        }
        Toast.show(title: "坐下，开始计时",
                   body: "这轮站了 \(stood) 分钟。下一轮 \(Int(max(1, Settings.shared.workMinutes.rounded()))) 分钟后提醒。",
                   seconds: 6)
        beginWork()
    }

    private func stoodSeconds(now: Date) -> TimeInterval {
        guard let s = standStart else { return 0 }
        return max(0, now.timeIntervalSince(s))
    }

    private func standTargetSeconds() -> TimeInterval {
        (Settings.shared.standMinutes + standExtraMinutes) * 60
    }

    private func hideOverlay() {
        promptDismissTimer?.invalidate()
        promptDismissTimer = nil
        standPrompt?.hide()
    }

    /// 卡片没人理就自己退掉：默认按“再坐 5 分钟”处理，绝不替你算站过
    private func schedulePromptAutoDismiss(seconds: TimeInterval) {
        promptDismissTimer?.invalidate()
        let t = Timer(timeInterval: seconds, repeats: false) { [weak self] _ in
            guard let self = self else { return }
            if self.phase == .prompted {
                self.extendSitting(minutes: 5, announce: true)
            } else {
                self.standPrompt?.hide()
            }
        }
        RunLoop.main.add(t, forMode: .common)
        promptDismissTimer = t
    }

    private func togglePause() {
        if phase == .working {
            pausedRemaining = remainingWork()
            phase = .paused
        } else if phase == .paused {
            workElapsed = max(0, workTargetSeconds() - pausedRemaining)
            phase = .working
        }
        refreshUI()
    }

    // MARK: - 暂停提醒（临时免打扰）

    /// 暂停提醒一段时间，到点自动恢复
    private func suspend(minutes: Double) {
        suspendFromPrompted = (phase == .prompted)
        if phase == .working {
            Settings.shared.suspendedRemaining = remainingWork()
        } else if phase == .paused {
            Settings.shared.suspendedRemaining = pausedRemaining
        }
        if phase == .standing || phase == .prompted {
            hideOverlay()
            }
        Settings.shared.suspendUntil = Date().addingTimeInterval(minutes * 60)
        phase = .suspended
        lastTick = Date()
        refreshUI()
    }

    /// 暂停到明天早上 8 点
    private func suspendUntilTomorrow() {
        let cal = Calendar.current
        let startOfTomorrow = cal.startOfDay(for: Date()).addingTimeInterval(24 * 3600)
        let tomorrow8 = cal.date(byAdding: .hour, value: 8, to: startOfTomorrow)
            ?? Date().addingTimeInterval(8 * 3600)
        let minutes = max(1, tomorrow8.timeIntervalSinceNow / 60)
        suspend(minutes: minutes)
    }

    private func resumeFromSuspension(announce: Bool) {
        let left = Settings.shared.suspendedRemaining
        Settings.shared.suspendedRemaining = 0
        Settings.shared.suspendUntil = nil

        if phase == .suspended {
            if suspendFromPrompted {
                // 暂停前本来就坐满了：恢复后继续问你要不要站起来
                suspendFromPrompted = false
                lastTick = Date()
                promptStandUp()
                return
            }
            phase = .working
            let left = left > 5 ? min(left, workTargetSeconds()) : workTargetSeconds()
            workElapsed = max(0, workTargetSeconds() - left)
        }
        lastTick = Date()

        if announce {
            Toast.show(title: "久坐提醒已恢复",
                       body: "继续每 \(Int(max(1, Settings.shared.workMinutes.rounded()))) 分钟提醒你站起来。",
                       seconds: 5)
        }
        refreshUI()
    }

    /// 暂停剩余时间的可读文本
    private func suspendText() -> String {
        let r = remaining(of: Settings.shared.suspendUntil)
        if r >= 3600 {
            let h = Int(r) / 3600
            let m = (Int(r) % 3600) / 60
            return m > 0 ? "\(h) 小时 \(m) 分" : "\(h) 小时"
        }
        return clock(r)
    }

    // MARK: - 菜单栏显示

    private func remaining(of date: Date?) -> TimeInterval {
        guard let date = date else { return 0 }
        return max(0, date.timeIntervalSinceNow)
    }

    /// 本轮专注目标时长（秒），每次现取设置值 + “再坐一会儿”的延长
    private func workTargetSeconds() -> TimeInterval {
        TimeInterval(max(1, Settings.shared.workMinutes.rounded()) + sitExtraMinutes) * 60
    }

    /// 本轮还剩多少秒，跟着设置实时变
    private func remainingWork() -> TimeInterval {
        max(0, workTargetSeconds() - workElapsed)
    }

    private func clock(_ t: TimeInterval) -> String {
        let s = Int(max(0, t))
        return String(format: "%02d:%02d", s / 60, s % 60)
    }

    private func refreshUI() {
        let stood = stoodSeconds(now: Date())

        // 菜单栏
        if let button = statusItem?.button {
            let symbol: String
            let title: String

            switch phase {
            case .idle:
                symbol = "figure.seated.side"
                title = " 未开始"
            case .working:
                symbol = away ? "cup.and.saucer" : "figure.seated.side"
                // 只显示已经坐了多久，不显示还剩多少
                title = " 已坐 " + clock(workElapsed)
            case .prompted:
                symbol = "figure.stand"
                title = " 该站了"
            case .paused:
                symbol = "pause.circle"
                title = " 已暂停"
            case .standing:
                symbol = "figure.stand"
                title = " " + clock(stood)
            case .suspended:
                symbol = "moon.zzz"
                let left = remaining(of: Settings.shared.suspendUntil)
                title = left >= 3600 ? " 暂停中" : " 暂停 " + clock(left)
            }

            button.image = NSImage(systemSymbolName: symbol, accessibilityDescription: "久坐提醒")
                ?? NSImage(systemSymbolName: "timer", accessibilityDescription: "久坐提醒")
            button.title = title
        }

        // 桌面悬浮小窗
        miniBar?.setResetEnabled(phase == .working || phase == .paused || phase == .prompted)
        miniBar?.setPauseState(enabled: phase == .working || phase == .paused,
                               paused: phase == .paused)
        miniBar?.setSitEnabled(phase == .standing)
        miniBar?.setStandEnabled(phase == .working || phase == .paused || phase == .prompted)
        guard let bar = miniBar, Settings.shared.showMiniBar else { return }
        switch phase {
        case .idle:
            bar.update(text: "未开始", tint: .systemGray)
        case .working:
            if away {
                bar.update(text: "离开 · " + clock(workElapsed), tint: .systemGray)
            } else {
                bar.update(text: "坐着 · " + clock(workElapsed), tint: .systemGreen)
            }
        case .paused:
            bar.update(text: "暂停 · " + clock(workElapsed), tint: .systemYellow)
        case .prompted:
            bar.update(text: "该站了 · 已坐 " + clock(workElapsed), tint: .systemOrange)
        case .standing:
            if sitPrompted {
                bar.update(text: "该坐了 · " + clock(stood), tint: .systemOrange)
            } else {
                bar.update(text: "站立 · " + clock(stood), tint: .systemBlue)
            }
        case .suspended:
            bar.update(text: "暂停 · " + suspendText(), tint: .systemOrange)
        }
    }

    private func syncMiniBarVisibility() {
        if Settings.shared.showMiniBar {
            miniBar?.show()
        } else {
            miniBar?.hide()
        }
    }

    // MARK: - 菜单

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()

        let head = NSMenuItem(title: statusLine(), action: nil, keyEquivalent: "")
        head.isEnabled = false
        menu.addItem(head)
        menu.addItem(.separator())

        switch phase {
        case .working:
            addItem("暂停专注", #selector(togglePauseAction))
            addItem("现在就站起来办公（⌃⌥S）", #selector(standNowAction))
            addItem("重新计时（我刚离开过）", #selector(resetSittingAction))
        case .paused:
            addItem("继续专注", #selector(togglePauseAction))
            addItem("重新计时（我刚离开过）", #selector(resetSittingAction))
        case .prompted:
            addItem("我站起来了，开始站立计时", #selector(standUpAction))
            addItem("再坐 5 分钟", #selector(sitFiveAction))
            addItem("再坐 10 分钟", #selector(sitTenAction))
            addItem("重新计时（我还坐着）", #selector(resetSittingAction))
        case .standing:
            addItem(sitPrompted ? "我已经坐下了，开始下一轮（⌃⌥S）" : "坐下了，开始下一轮（⌃⌥S）",
                    #selector(confirmSitAction))
            addItem("再多站 5 分钟", #selector(standMoreAction))
        case .idle:
            addItem("开始专注", #selector(startWorkAction))
        case .suspended:
            break
        }

        if phase == .suspended {
            menu.addItem(.separator())
            addItem("恢复提醒", #selector(resumeAction))
            let more = NSMenuItem(title: "延长暂停 30 分钟", action: #selector(extendSuspendAction), keyEquivalent: "")
            more.target = self
            menu.addItem(more)
            menu.addItem(.separator())
            addStatsItem()
            menu.addItem(.separator())
            addCommonItems()
            return
        }

        // 暂停提醒（临时免打扰）
        let pauseItem = NSMenuItem(title: "暂停提醒", action: nil, keyEquivalent: "")
        let sub = NSMenu()
        for (title, sel) in [("暂停 30 分钟", #selector(suspend30Action)),
                             ("暂停 1 小时", #selector(suspend60Action)),
                             ("暂停 2 小时", #selector(suspend120Action)),
                             ("今天不再提醒（到明早 8 点）", #selector(suspendTodayAction))] {
            let i = NSMenuItem(title: title, action: sel, keyEquivalent: "")
            i.target = self
            sub.addItem(i)
        }
        pauseItem.submenu = sub
        menu.addItem(pauseItem)

        menu.addItem(.separator())
        addStatsItem()
        menu.addItem(.separator())
        addCommonItems()
    }

    private func addStatsItem() {
        let week = Settings.shared.stats(lastDays: 7)
        let today = NSMenuItem(
            title: "今日：坐满 \(Settings.shared.todayRounds) 轮 · 站立 \(Int(Settings.shared.todayStandSeconds / 60)) 分钟",
            action: nil, keyEquivalent: "")
        today.isEnabled = false
        menu.addItem(today)

        let seven = NSMenuItem(
            title: "近 7 天：坐满 \(week.rounds) 轮 · 站立 \(Int(week.stand / 60)) 分钟",
            action: nil, keyEquivalent: "")
        seven.isEnabled = false
        menu.addItem(seven)
    }

    private func addCommonItems() {
        let mini = NSMenuItem(title: "显示桌面悬浮窗", action: #selector(toggleMiniBarAction), keyEquivalent: "")
        mini.target = self
        mini.state = Settings.shared.showMiniBar ? .on : .off
        menu.addItem(mini)

        let login = NSMenuItem(title: "开机自动启动", action: #selector(toggleLoginAction), keyEquivalent: "")
        login.target = self
        login.state = LaunchAtLogin.isEnabled ? .on : .off
        menu.addItem(login)

        addItem("统计…", #selector(openStatsAction))
        addItem("设置…", #selector(openSettingsAction), key: ",")

        menu.addItem(.separator())
        addItem("退出久坐提醒", #selector(quitAction), key: "q")
    }

    private func addItem(_ title: String, _ sel: Selector, key: String = "") {
        let item = NSMenuItem(title: title, action: sel, keyEquivalent: key)
        item.target = self
        menu.addItem(item)
    }

    private func statusLine() -> String {
        switch phase {
        case .idle:
            return "未开始"
        case .working:
            let sat = clock(workElapsed)
            return away
                ? "已离开座位，计时暂停 · 已坐 \(sat)"
                : "坐着工作 · 已坐 \(sat)（\(Int(max(1, Settings.shared.workMinutes.rounded()))) 分钟时提醒你站起来）"
        case .prompted:
            let over = clock(max(0, workElapsed - workTargetSeconds()))
            return "该站起来办公了 · 已坐 \(clock(workElapsed))，超时 \(over)"
        case .paused:
            return "已暂停 · 已坐 \(clock(workElapsed))"
        case .standing:
            let s = clock(stoodSeconds(now: Date()))
            return sitPrompted
                ? "已经站了 \(s) · 该坐下了（点一下确认）"
                : "站立办公中 · 已站 \(s)"
        case .suspended:
            return "提醒已暂停 · \(suspendText())后自动恢复"
        }
    }

    // MARK: - 菜单动作

    /// 点击桌面悬浮窗时在鼠标位置弹出同一个菜单
    private func popupMenuAtMouse() {
        menuNeedsUpdate(menu)
        let p = NSEvent.mouseLocation
        menu.popUp(positioning: nil, at: NSPoint(x: p.x - 40, y: p.y + 8), in: nil)
    }

    @objc private func startWorkAction() { beginWork() }

    @objc private func togglePauseAction() { togglePause() }

    @objc private func standNowAction() {
        if phase != .standing {
            hideOverlay()
            startStanding()
        }
    }

    @objc private func standUpAction() { startStanding() }

    /// 从 0 重新算这一轮：去倒水、开会回来，或者刚才离开没被识别
    private func resetSitting() {
        guard phase == .working || phase == .paused || phase == .prompted else { return }
        workElapsed = 0
        sitExtraMinutes = 0
        if phase == .prompted {
            phase = .working
            hideOverlay()
            }
        lastTick = Date()
        refreshUI()
        let m = Int(max(1, Settings.shared.workMinutes.rounded()))
        Toast.show(title: "已重新计时",
                   body: "从 00:00 重新算你坐了多久，\(m) 分钟后照样提醒你站起来。",
                   seconds: 4)
    }

    @objc private func resetSittingAction() { resetSitting() }

    @objc private func sitFiveAction() { extendSitting(minutes: 5, announce: true) }

    @objc private func sitTenAction() { extendSitting(minutes: 10, announce: true) }

    @objc private func confirmSitAction() { confirmSitDown() }

    @objc private func standMoreAction() {
        standExtraMinutes += 5
        sitPrompted = false
        hideOverlay()
        Toast.show(title: "再多站 5 分钟", body: "到点再问你要不要坐下。", seconds: 4)
        refreshUI()
    }

    @objc private func suspend30Action() { suspend(minutes: 30) }

    @objc private func suspend60Action() { suspend(minutes: 60) }

    @objc private func suspend120Action() { suspend(minutes: 120) }

    @objc private func suspendTodayAction() { suspendUntilTomorrow() }

    @objc private func extendSuspendAction() {
        guard let until = Settings.shared.suspendUntil else { return }
        Settings.shared.suspendUntil = until.addingTimeInterval(30 * 60)
        refreshUI()
    }

    @objc private func resumeAction() { resumeFromSuspension(announce: false) }

    @objc private func toggleMiniBarAction() {
        Settings.shared.showMiniBar.toggle()
        syncMiniBarVisibility()
        refreshUI()
    }

    /// 设置面板里改了数字：正在走的这一轮立刻按新时长重算剩余
    private func settingsDidChange() {
        switch phase {
        case .working:
            if workElapsed >= workTargetSeconds() {
                promptStandUp()
                return
            }
        case .paused:
            pausedRemaining = remainingWork()
        case .prompted:
            // 把时长调大到还没坐满，就退回正常计时
            if workElapsed < workTargetSeconds() {
                phase = .working
                hideOverlay()
            }
        case .standing:
            // 站立时长改短了就直接算站够；改长了就等新的目标
            if sitPrompted, stoodSeconds(now: Date()) < standTargetSeconds() {
                sitPrompted = false
            }
            if !sitPrompted, stoodSeconds(now: Date()) >= standTargetSeconds() {
                sitPrompted = true
                promptSitDown(elapsed: stoodSeconds(now: Date()))
            }
        case .idle, .suspended:
            break
        }
        refreshUI()
    }

    @objc private func openStatsAction() {
        if statsController == nil {
            statsController = StatsWindowController()
        }
        statsController?.refresh()
        statsController?.showWindow(nil)
        statsController?.window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    @objc private func openSettingsAction() {
        if settingsController == nil {
            settingsController = SettingsWindowController(
                onTest: { [weak self] in self?.startStanding() },
                onChange: { [weak self] in self?.settingsDidChange() })
        }
        settingsController?.showWindow(nil)
        settingsController?.window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    @objc private func toggleLoginAction() {
        if LaunchAtLogin.isEnabled {
            LaunchAtLogin.disable()
        } else if !LaunchAtLogin.enable() {
            Toast.show(title: "没能设置开机启动", body: "可以手动把 App 拖到“登录项”里。", seconds: 6)
        }
    }

    @objc private func quitAction() {
        NSApp.terminate(nil)
    }
}
