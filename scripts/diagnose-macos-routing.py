#!/usr/bin/env python3
"""临时只读观察主控机的安全输入、事件监听与已有交接日志，不订阅输入事件。"""
import argparse
import ctypes as c
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

MAX_BYTES = 16 * 1024 * 1024
APP = b"/Applications/RoamKey.app/Contents/MacOS/roamkey"
LOGS = Path.home() / "Library/Logs/RoamKey"


class Tap(c.Structure):
    # CGEventTypes.h 中的 CGEventTapInformation
    _fields_ = [("id", c.c_uint32), ("location", c.c_uint32),
                ("options", c.c_uint32), ("mask", c.c_uint64),
                ("pid", c.c_int), ("target", c.c_int), ("enabled", c.c_bool),
                ("minimum", c.c_float), ("average", c.c_float), ("maximum", c.c_float)]


class System:
    def __init__(self):
        self.secure = c.CDLL("/System/Library/Frameworks/Carbon.framework/Carbon").IsSecureEventInputEnabled
        self.secure.restype = c.c_ubyte
        self.taps = c.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics").CGGetEventTapList
        self.taps.argtypes = [c.c_uint32, c.POINTER(Tap), c.POINTER(c.c_uint32)]
        self.path = c.CDLL("/usr/lib/libproc.dylib").proc_pidpath

    def monitor(self):
        taps, count = (Tap * 256)(), c.c_uint32()
        if self.taps(len(taps), taps, c.byref(count)) or count.value >= len(taps):
            return "unknown", None
        path = c.create_string_buffer(4096)
        # 排除只读监听、单独的粘贴钩子和其他进程。
        matches = []
        for tap in taps[:count.value]:
            if tap.location != 1 or tap.options != 0 or not tap.mask & 0x1c20:
                continue
            if self.path(tap.pid, path, len(path)) > 0 and path.value == APP:
                matches.append(tap)
        if len(matches) != 1:
            return ("ambiguous" if matches else "not_seen"), None
        tap = matches[0]
        if not tap.enabled:
            return "disabled", tap.pid
        return ("enabled" if tap.mask & 0x1c20 == 0x1c20 else "partial"), tap.pid

    @staticmethod
    def owner():
        # 只提取进程号。宿主可能在查询完成前已经释放安全输入。
        try:
            result = subprocess.check_output(
                ["/usr/sbin/ioreg", "-l", "-w0", "-d", "1"],
                timeout=0.5, stderr=subprocess.DEVNULL)
        except (OSError, subprocess.SubprocessError):
            return None
        ids = set(re.findall(rb'"kCGSSessionSecureInputPID"\s*=\s*(\d+)', result))
        return int(ids.pop()) if len(ids) == 1 else None


class Journal:
    def __init__(self, directory, limit=MAX_BYTES):
        fd, self.name = tempfile.mkstemp(dir=directory, prefix="routing-", suffix=".jsonl")
        self.stream = os.fdopen(fd, "wb", buffering=0)
        self.limit = limit

    def write(self, kind, **fields):
        data = dict(utc_ms=time.time_ns() // 1000000, kind=kind, **fields)
        line = (json.dumps(data, separators=(",", ":")) + "\n").encode()
        if kind != "stop" and self.stream.tell() + len(line) > self.limit - 256:
            raise OverflowError
        self.stream.write(line)


class Handover:
    """只保留既有日志中的白名单数字。轮转或漏读时清空交接上下文。"""
    def __init__(self, path):
        self.path = path
        self.identity = self.serial = None
        self.offset = self.motion = 0
        self.partial = b""

    def read(self, journal):
        try:
            with self.path.open("rb") as f:
                stat = os.fstat(f.fileno())
                identity = (stat.st_dev, stat.st_ino)
                changed = identity != self.identity or stat.st_size < self.offset
                initial = self.identity is None
                if changed or stat.st_size - self.offset > 1024 * 1024:
                    self.serial = None
                    self.partial = b""
                    self.offset = max(0, stat.st_size - 1024 * 1024)
                    self.identity = identity
                    journal.write("source", initial=initial, skipped=self.offset > 0)
                    f.seek(self.offset)
                    if self.offset:
                        f.readline(1024 * 1024)
                    self.offset = f.tell()
                f.seek(self.offset)
                data = f.read(1024 * 1024)
                self.offset = f.tell()
        except OSError:
            if self.identity != "missing":
                journal.write("missing")
                self.identity = "missing"
                self.serial = None
            return
        lines = (self.partial + data).split(b"\n")
        self.partial = lines.pop()[:4096]
        for line in lines:
            if b"[wp-motion]" in line:
                if not initial:
                    self.motion += 1
                continue
            if b"roamkey::capture]" not in line:
                continue
            stamp = re.match(rb"\[([0-9TZ:.-]{20,32}) ", line)
            if not stamp:
                continue
            at = stamp[1].decode("ascii")
            start = re.search(rb"client (\d{1,20}) session (\d{1,20}) acknowledged handover (\d{1,10})$", line)
            end = re.search(rb"handover (\d{1,10}) to client (\d{1,20}): items=(\d{1,20}) keys=(\d{1,20}) applied=(\d{1,20}) ", line)
            if start:
                client, session, self.serial = map(int, start.groups())
                if not initial:
                    journal.write("enter", at=at, client=client, session=session, serial=self.serial)
            elif end:
                serial, client, items, keys, applied = map(int, end.groups())
                if not initial:
                    journal.write("summary", at=at, serial=serial, client=client,
                                  items=items, keys=keys, applied=applied)
                if self.serial == serial:
                    self.serial = None
            elif b"releasing capture:" in line:
                if not initial:
                    journal.write("release", at=at, serial=self.serial)
                self.serial = None


def observe(system, journal, source, seconds):
    stop = False

    def interrupt(*_):
        nonlocal stop
        stop = True

    signal.signal(signal.SIGTERM, interrupt)
    signal.signal(signal.SIGINT, interrupt)
    start = last = next_check = time.monotonic()
    deadline = time.time() + seconds
    next_owner = start
    previous = owner = tap = pid = None
    gap = 0
    reason = "expired"
    journal.write("start", pid=os.getpid(), seconds=seconds, internal=False)
    print(f"诊断进程 {os.getpid()}，日志 {journal.name}", flush=True)
    try:
        while not stop:
            now = time.monotonic()
            if now - start >= seconds or time.time() >= deadline:
                break
            gap = max(gap, round((now - last) * 1000))
            last = now
            secure = bool(system.secure())
            due = now >= next_check
            if secure != previous:
                journal.write("secure", enabled=secure, gap_ms=gap)
                previous = secure
                owner = None
                due = True
            if due:
                if secure and (owner is None or now >= next_owner):
                    owner = system.owner()
                    next_owner = now + 5
                    if not system.secure():
                        owner = None
                tap, pid = system.monitor()
                source.read(journal)
                journal.write("sample", secure=secure, owner=owner, tap=tap, pid=pid,
                              serial=source.serial, motion=source.motion, gap_ms=gap)
                source.motion = gap = 0
                next_check = now + 1
            time.sleep(0.1)
        if stop:
            reason = "signal"
    except OverflowError:
        reason = "limit"
    except Exception:
        reason = "error"
        raise
    finally:
        journal.write("stop", reason=reason)


def self_test():
    with tempfile.TemporaryDirectory() as directory:
        log = Path(directory) / "roamkey.log"
        source = Handover(log)
        out = Journal(directory, 2048)
        prefix = "[2026-12-27T14:35:51Z INFO  roamkey::capture] "
        with out.stream:
            source.read(out)
            log.write_text(prefix + "client 2 session 4454 acknowledged handover 957\n[wp-motion] secret\n" + prefix + "handover 957 to client 2: items=15")
            source.read(out)
            assert source.serial == 957 and source.motion == 1
            with log.open("a") as f:
                f.write(" keys=3 applied=15 secret\n")
            source.read(out)
            assert source.serial is None
            log.rename(log.with_suffix(".old"))
            log.write_text(prefix + "client 2 session 4454 acknowledged handover 958\n")
            source.read(out)
            assert source.serial == 958
            try:
                for _ in range(100):
                    out.write("sample", gap_ms=100)
            except OverflowError:
                out.write("stop", reason="limit")
        path = Path(out.name)
        assert path.stat().st_mode & 0o777 == 0o600
        content = path.read_text()
        assert "secret" not in content and path.stat().st_size <= 2048
        rows = [json.loads(line) for line in content.splitlines()]
        assert rows[-1]["reason"] == "limit"
        assert any(row.get("keys") == 3 for row in rows)
    print("交接、分行、轮转、输出字段、权限和容量自检通过")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="只运行合成样本")
    parser.add_argument("--seconds", type=int, default=1800, help="运行秒数，最多 86400")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        sys.exit(0)
    if not 1 <= args.seconds <= 86400:
        parser.error("时长应为 1 到 86400 秒")
    if sys.platform != "darwin" or not LOGS.is_dir():
        parser.error("请在有 RoamKey 日志目录的 Mac 上运行")
    system = System()
    output = Journal(LOGS)
    with output.stream:
        observe(system, output, Handover(LOGS / "roamkey.log"), args.seconds)
