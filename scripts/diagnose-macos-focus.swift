#!/usr/bin/swift
// 仅在接收端手动运行。用法：swift scripts/diagnose-macos-focus.swift --seconds 1800
import AppKit
import Darwin

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

let roamKey = "/Applications/RoamKey.app/Contents/MacOS/roamkey"
let weCom = "/Applications/企业微信.app/Contents/MacOS/企业微信"

func executable(_ pid: pid_t) -> String {
    var path = [CChar](repeating: 0, count: 4096)
    guard pid > 0, proc_pidpath(pid, &path, UInt32(path.count)) > 0 else { return "" }
    return String(cString: path)
}

func child(_ parent: AXUIElement, _ name: String) -> AXUIElement? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(parent, name as CFString, &value) == .success,
          let value, CFGetTypeID(value) == AXUIElementGetTypeID() else { return nil }
    return (value as! AXUIElement)
}

// 这个非公开符号只在独立诊断工具中使用。没有它时不按标题或前后顺序猜测。
typealias WindowNumber = @convention(c) (AXUIElement, UnsafeMutablePointer<CGWindowID>) -> AXError
let getWindow = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "_AXUIElementGetWindow")
    .map { unsafeBitCast($0, to: WindowNumber.self) }

func number(_ element: AXUIElement?) -> UInt32 {
    var id: CGWindowID = 0
    guard let element, getWindow?(element, &id) == .success else { return 0 }
    return id
}

func window(_ id: UInt32) -> String { id == 0 ? "未知" : "0x" + String(id, radix: 16) }
func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds }
let ms: UInt64 = 1_000_000

struct Focus {
    let pid: pid_t
    let windowID, editorID: UInt32
    let time: UInt64
}

func sample(_ pid: pid_t) -> Focus {
    let app = AXUIElementCreateApplication(pid)
    AXUIElementSetMessagingTimeout(app, 0.05)
    let focused = number(child(app, kAXFocusedWindowAttribute))
    let editor = child(app, kAXFocusedUIElementAttribute)
    let owner = editor.flatMap { child($0, kAXWindowAttribute) }
    return Focus(pid: pid, windowID: focused, editorID: number(owner), time: now())
}

func describe(_ focus: Focus?, _ time: UInt64) -> String {
    guard let focus else { return "未知" }
    let offset = (Int64(focus.time) - Int64(time)) / Int64(ms)
    return "窗口=\(window(focus.windowID)) 控件所属窗口=\(window(focus.editorID)) 时差毫秒=\(offset)"
}

let types: [CGEventType] = [.leftMouseDown, .leftMouseUp, .rightMouseDown, .rightMouseUp,
                            .otherMouseDown, .otherMouseUp]
let mask = types.reduce(CGEventMask(0)) { $0 | (1 << $1.rawValue) }

struct Click {
    let target: pid_t
    let time: UInt64
    let date: Date
    let fields: String

    init?(_ type: CGEventType, _ event: CGEvent, source: String, destination: String) {
        guard types.contains(type), source == roamKey, destination == weCom else { return nil }
        target = pid_t(truncatingIfNeeded: event.getIntegerValueField(.eventTargetUnixProcessID))
        let observed = now()
        // 优先按事件产生时刻挑选之前的快照，不能把回调后的读取当作点击前状态。
        time = event.timestamp > 0 && event.timestamp <= observed ? event.timestamp : observed
        date = Date()
        let p = event.location
        let down = [CGEventType.leftMouseDown, .rightMouseDown, .otherMouseDown].contains(type)
        let mods: [(CGEventFlags, String)] = [(.maskCommand, "⌘"), (.maskAlternate, "⌥"),
                                              (.maskControl, "⌃"), (.maskShift, "⇧")]
        let flags = mods.filter { event.flags.contains($0.0) }.map { $0.1 }.joined()
        let hit = UInt32(truncatingIfNeeded: event.getIntegerValueField(.mouseEventWindowUnderMousePointer))
        let handler = UInt32(truncatingIfNeeded: event.getIntegerValueField(.mouseEventWindowUnderMousePointerThatCanHandleThisEvent))
        fields = "鼠标=\(event.getIntegerValueField(.mouseEventButtonNumber)) 动作=\(down ? "按下" : "松开")"
            + " 连击=\(event.getIntegerValueField(.mouseEventClickState))"
            + " 位置=(\(Int(p.x)),\(Int(p.y))) 修饰=\(flags.isEmpty ? "无" : flags)"
            + " 指针下=\(window(hit)) 可接收=\(window(handler))"
    }

    func before(_ history: [Focus]) -> Focus? {
        guard let last = history.last(where: { $0.time < time }),
              last.pid == target, time - last.time <= 350 * ms else { return nil }
        return last
    }
}

func selfTest() {
    // 仅在内存里构造鼠标事件，绝不发布。
    let e = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown,
                    mouseCursorPosition: CGPoint(x: -17, y: 88), mouseButton: .left)!
    e.flags = [.maskCommand, .maskShift]
    e.setIntegerValueField(.mouseEventClickState, value: 2)
    e.setIntegerValueField(.eventTargetUnixProcessID, value: 42)
    e.setIntegerValueField(.mouseEventWindowUnderMousePointer, value: 0x123)
    e.setIntegerValueField(.mouseEventWindowUnderMousePointerThatCanHandleThisEvent, value: 0x124)
    e.timestamp = 500 * ms
    func make(_ type: CGEventType, _ from: String, _ to: String) -> Click? {
        Click(type, e, source: from, destination: to)
    }
    precondition(make(.keyDown, roamKey, weCom) == nil && mask & (1 << CGEventType.keyDown.rawValue) == 0)
    precondition(make(.leftMouseDown, "", weCom) == nil && make(.leftMouseDown, roamKey, "") == nil)
    let click = make(.leftMouseDown, roamKey, weCom)!
    precondition(click.fields == "鼠标=0 动作=按下 连击=2 位置=(-17,88) 修饰=⌘⇧ 指针下=0x123 可接收=0x124")
    e.flags = []
    precondition(make(.leftMouseUp, roamKey, weCom)!.fields.contains("动作=松开 连击=2 位置=(-17,88) 修饰=无"))
    let a = Focus(pid: 42, windowID: 5, editorID: 5, time: 440 * ms)
    let b = Focus(pid: 42, windowID: 6, editorID: 5, time: 580 * ms)
    precondition(describe(click.before([a,b]), click.time) == "窗口=0x5 控件所属窗口=0x5 时差毫秒=-60")
    precondition(describe(b, click.time) == "窗口=0x6 控件所属窗口=0x5 时差毫秒=80")
    precondition(click.before([b]) == nil && click.before([Focus(pid: 42, windowID: 5, editorID: 5, time: 0)]) == nil)
    precondition(click.before([Focus(pid: 99, windowID: 5, editorID: 5, time: 440 * ms)]) == nil)
    precondition(window(0) == "未知")
    print("自检通过：来源与目标筛选、鼠标字段、修饰状态、焦点时序和未知值。")
}

let args = Array(CommandLine.arguments.dropFirst())
if args == ["--self-test"] { selfTest(); exit(0) }
guard args.count == 2, args[0] == "--seconds", let seconds = Int(args[1]),
      (1...3600).contains(seconds) else { fail("请用 --seconds 指定 1 至 3600 秒，或用 --self-test 自检。") }
guard AXIsProcessTrusted(), CGPreflightListenEventAccess() else {
    fail("当前终端缺少辅助功能或输入监听权限，未启动。")
}
let workspace = NSWorkspace.shared
func running(_ path: String) -> Bool {
    workspace.runningApplications.contains { $0.executableURL?.path == path }
}
guard running(roamKey), running(weCom) else { fail("未找到已安装并运行的 RoamKey 和企业微信。") }

let queue = DispatchQueue(label: "roamkey.focus.samples")
let clock = ISO8601DateFormatter()
clock.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
let deadline = Date().addingTimeInterval(Double(seconds))
let folder = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Logs/RoamKey")
let path = folder.appendingPathComponent("focus-\(UUID().uuidString).log").path
var history = [Focus]()
var count = 0
var bytes = 0

func writeLine(_ line: String) {
    let data = Data((line + "\n").utf8)
    guard bytes + data.count <= 2_000_000 else { fail("临时日志已满，停止诊断。") }
    do { try output.write(contentsOf: data); bytes += data.count }
    catch { fail("诊断日志写入失败，停止诊断。") }
}

func record(_ click: Click) {
    count += 1
    let seq = count
    let prefix = "\(clock.string(from: click.date)) 序号=\(seq)"
    writeLine("\(prefix) \(click.fields) 前[\(describe(click.before(history), click.time))]")
    for delay in [80, 350] {
        queue.asyncAfter(deadline: .now() + .milliseconds(delay)) {
            guard Date() < deadline else { return }
            let active = workspace.frontmostApplication?.processIdentifier == click.target
            let focus = active && executable(click.target) == weCom ? sample(click.target) : nil
            writeLine("\(prefix) 后[\(describe(focus, click.time))] 计划毫秒=\(delay) 后续事件数=\(count - seq)")
        }
    }
}

func observe(_: CGEventTapProxy, _ type: CGEventType, _ event: CGEvent,
             _: UnsafeMutableRawPointer?) -> Unmanaged<CGEvent>? {
    if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
        fail("系统停用了只读监听，诊断已停止。")
    }
    let from = pid_t(truncatingIfNeeded: event.getIntegerValueField(.eventSourceUnixProcessID))
    let to = pid_t(truncatingIfNeeded: event.getIntegerValueField(.eventTargetUnixProcessID))
    let source = executable(from)
    if source == roamKey, let click = Click(type, event, source: source, destination: executable(to)) {
        queue.async { if Date() < deadline { record(click) } }
    }
    return Unmanaged.passUnretained(event)
}

guard let tap = CGEvent.tapCreate(tap: .cgAnnotatedSessionEventTap, place: .tailAppendEventTap,
                                  options: .listenOnly, eventsOfInterest: mask,
                                  callback: observe, userInfo: nil) else { fail("无法建立只读鼠标监听。") }
let fd = open(path, O_CREAT | O_EXCL | O_WRONLY | O_NOFOLLOW | O_CLOEXEC, 0o600)
guard fd >= 0 else { fail("无法在 ~/Library/Logs/RoamKey 新建私有日志。") }
let output = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
writeLine("\(clock.string(from: Date())) 开始 进程=\(getpid()) 到期=\(clock.string(from: deadline)) 窗口编号=\(getWindow == nil ? "不可用" : "可用")")
print("日志 \(path)\n进程 \(getpid())，\(seconds) 秒后停止，按 Control+C 提前结束。")
fflush(stdout)
CFRunLoopAddSource(CFRunLoopGetMain(), CFMachPortCreateRunLoopSource(nil, tap, 0), .commonModes)
let poll = DispatchSource.makeTimerSource(queue: queue)
poll.schedule(deadline: .now(), repeating: .milliseconds(120), leeway: .milliseconds(15))
poll.setEventHandler {
    guard Date() < deadline else { CFRunLoopStop(CFRunLoopGetMain()); return }
    guard let app = workspace.frontmostApplication, app.executableURL?.path == weCom else {
        history.removeAll()
        return
    }
    let focus = sample(app.processIdentifier)
    guard workspace.frontmostApplication?.processIdentifier == focus.pid else {
        history.removeAll()
        return
    }
    if history.count == 6 { history.removeFirst() }
    history.append(focus)
}
poll.resume()
let stops = [SIGINT, SIGTERM].map { sig -> DispatchSourceSignal in
    signal(sig, SIG_IGN)
    let source = DispatchSource.makeSignalSource(signal: sig, queue: .main)
    source.setEventHandler { CFRunLoopStop(CFRunLoopGetMain()) }
    source.resume()
    return source
}
CFRunLoopRunInMode(.defaultMode, Double(seconds), false)
CGEvent.tapEnable(tap: tap, enable: false)
poll.cancel()
queue.sync {
    writeLine("\(clock.string(from: Date())) 结束 鼠标事件数=\(count)")
    try? output.close()
}
