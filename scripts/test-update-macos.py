#!/usr/bin/env python3
"""Try real updates on this Mac: two isolated RoamKey daemons replace themselves.

    scripts/test-update-macos.py [--keep] [scenario ...]

It builds two versions of RoamKey with the cargo feature `update-test`, wraps
them as apps with an ad-hoc signature, publishes the newer one on a web server
on 127.0.0.1 with throw-away keys, and starts a host and a computer it
controls. Each has its own home folder, ports, configuration and copy of the
app, the capture and emulation backends are dummies, and nothing is announced on
the network, so an installed RoamKey is neither touched nor contacted.

The test apps have the bundle identifier of RoamKey. An unknown one could make
the firewall ask the user. With this one it has been seen to note the test app's
path, while it runs, for the rule of the installed RoamKey; when that is undone
is not known. The list of rules is compared before and after, which does not
show this. Notifications go to a stand-in for `osascript`.

In the scenarios with windows, whole apps run instead of only daemons. They
start hidden, so all that shows of them is an icon each in the menu bar; the
active program can lose the keyboard focus for a moment when they start.

Whatever is left of a run - a process, a mounted image - is reported, and its
folder kept.

Set ROAMKEY_TEST_TARGET to choose the build folder (default target/update-test).
"""

import argparse
import hashlib
import http.server
import json
import os
import pathlib
import plistlib
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
import tomllib

REPO = pathlib.Path(__file__).resolve().parent.parent
TARGET = pathlib.Path(os.environ.get("ROAMKEY_TEST_TARGET", REPO / "target/update-test")).resolve()
OLD, NEW = "0.99.1", "0.99.2"
PORTS = {"host": 48110, "member": 48111}
LSREGISTER = ("/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework"
              "/Support/lsregister")
# Of the installed RoamKey. A test that touches one of them went wrong, unless the
# user changed a setting meanwhile.
REAL_FILES = [pathlib.Path.home() / name for name in (
    "Library/Preferences/com.roamkey.RoamKey.plist", "Library/LaunchAgents/com.roamkey.RoamKey.plist",
    ".config/roamkey/config.toml")]
FIREWALL = "/usr/libexec/ApplicationFirewall/socketfilterfw"
KEY, HELD_KEY = 30, 42
# The most that keyboard and mouse may be held up while an update is prepared.
MAX_PAUSE = 0.5


def run(*command, **options):
    options.setdefault("check", True)
    options.setdefault("capture_output", True)
    return subprocess.run([str(c) for c in command], **options)


# ---- Builds and packages ----


def build():
    """The two versions and the signing tool; returns their paths."""
    made = {}
    for version in (OLD, NEW):
        env = dict(os.environ, ROAMKEY_TEST_VERSION=version, CARGO_TARGET_DIR=str(TARGET / version))
        run("cargo", "build", "--locked", "--offline", "-p", "roamkey", "--features", "update-test",
            cwd=REPO, env=env, capture_output=False)
        made[version] = TARGET / version / "debug/roamkey"
    env = dict(os.environ, ROAMKEY_TEST_VERSION=OLD, CARGO_TARGET_DIR=str(TARGET / OLD))
    run("cargo", "build", "--locked", "--offline", "-p", "roamkey", "--features", "update-test",
        "--example", "update_feed", cwd=REPO, env=env, capture_output=False)
    made["tool"] = TARGET / OLD / "debug/examples/update_feed"
    return made


def make_app(app, version, executable):
    macos = app / "Contents/MacOS"
    macos.mkdir(parents=True)
    with open(app / "Contents/Info.plist", "wb") as f:
        plistlib.dump({
            "CFBundleExecutable": "roamkey",
            "CFBundleIdentifier": "com.roamkey.RoamKey",
            "CFBundleName": "RoamKey",
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": version,
            "CFBundleVersion": version,
            "LSUIElement": True,
        }, f)
    if isinstance(executable, str):
        (macos / "roamkey").write_text(executable)
        (macos / "roamkey").chmod(0o755)
    else:
        shutil.copy2(executable, macos / "roamkey")
    run("codesign", "--force", "--deep", "--sign", "-", app)


def make_dmg(folder, version, executable):
    content = folder / "content"
    make_app(content / "RoamKey.app", version, executable)
    dmg = folder / f"RoamKey-{version}-macos-arm64.dmg"
    run("hdiutil", "create", "-quiet", "-volname", "RoamKey", "-srcfolder", content, "-format", "UDZO", dmg)
    shutil.rmtree(content)
    return dmg


# ---- The web server ----


class Site:
    """Serves a folder and writes down what was asked for."""

    def __init__(self, folder):
        self.folder, self.requests, self.rate = folder, [], None
        site = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def do_GET(self):
                site.requests.append((self.path, {k.lower(): v for k, v in self.headers.items()}))
                path = site.folder / self.path.lstrip("/")
                if not path.is_file():
                    self.send_error(404)
                    return
                data, start = path.read_bytes(), 0
                size = len(data)
                wanted = self.headers.get("Range")
                if wanted:
                    first, _, last = wanted.removeprefix("bytes=").partition("-")
                    start = int(first)
                    data = data[start:int(last) + 1 if last else None]
                    self.send_response(206)
                    self.send_header("Content-Range", f"bytes {start}-{start + len(data) - 1}/{size}")
                else:
                    self.send_response(200)
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                try:
                    for i in range(0, len(data), 1 << 18):
                        self.wfile.write(data[i:i + (1 << 18)])
                        if site.rate:
                            time.sleep((1 << 18) / site.rate)
                except OSError:
                    pass

            def log_message(self, *_):
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def close(self):
        self.server.shutdown()
        self.server.server_close()


class Publisher:
    def __init__(self, tool, site):
        self.tool, self.site, self.sequence = tool, site, 0
        key = json.loads(run(tool, "keygen", text=True).stdout)
        self.private, self.public = key["private"], key["public"]

    def publish(self, dmg, version=NEW, sha256=None, member_sha256=None, member_dmg=None, withdrawn=()):
        """`sha256`: a wrong checksum for both computers, or only the member.
        `member_dmg`: another installer for the member."""
        self.sequence += 1
        for name, dmg, checksum in (("host", dmg, sha256), ("member", member_dmg or dmg, member_sha256 or sha256)):
            # Different addresses tell who asked.
            (self.site.folder / name).mkdir(exist_ok=True)
            shutil.copy2(dmg, self.site.folder / name / dmg.name)
            self._feed(name, dmg, version, checksum, withdrawn)

    def _feed(self, name, dmg, version, sha256, withdrawn):
        payload = json.dumps({
            "sequence": self.sequence,
            "published": "2026-01-01T00:00:00Z",
            "releases": [{
                "version": version,
                "published": "2026-01-01",
                "notes": {"en": "Test version"},
                "page": f"{self.site.url}/",
                "packages": {"macos-arm64": {
                    "name": dmg.name,
                    "size": dmg.stat().st_size,
                    "sha256": sha256 or hashlib.sha256(dmg.read_bytes()).hexdigest(),
                    "min_os": "15.0",
                    "urls": [f"{self.site.url}/{name}/{dmg.name}"],
                }},
            }],
            "withdrawn": list(withdrawn),
        })
        signed = run(self.tool, "sign", input=f"{self.private}\n{payload}", text=True).stdout
        (self.site.folder / f"{name}.json").write_text(signed)


# ---- The computers ----


class Computer:
    def __init__(self, name, base, binary, publisher):
        self.name, self.port = name, PORTS[name]
        self.dir = base / name
        self.home = self.dir / "home"
        self.config_dir = self.home / ".config/roamkey"
        self.config_dir.mkdir(parents=True)
        (self.home / "Library/Caches").mkdir(parents=True)
        (self.dir / "tmp").mkdir()
        # Found before the real one, which would show a notification.
        self.notices = self.dir / "notices"
        (self.dir / "bin").mkdir()
        osascript = self.dir / "bin/osascript"
        osascript.write_text(f'#!/bin/sh\nfor last; do :; done\nprintf "%s\\n" "$last" >>"{self.notices}"\n')
        osascript.chmod(0o755)
        self.input_log = self.dir / "input.jsonl"
        self.app = self.dir / "Applications/RoamKey.app"
        make_app(self.app, OLD, binary)
        self.socket_path = self.home / "Library/Caches/roamkey-socket.sock"
        if len(str(self.socket_path)) > 103:
            sys.exit(f"path too long for a socket: {self.socket_path}")
        self.log = self.dir / "daemon.log"
        self.env = {
            "PATH": f"{self.dir}/bin:{os.environ['PATH']}",
            "HOME": str(self.home),
            # For the system's libraries, which do not look at HOME.
            "CFFIXED_USER_HOME": str(self.home),
            "USER": os.environ.get("USER", "test"),
            "LANG": "en_US.UTF-8",
            "TMPDIR": f"{self.dir}/tmp/",
            "ROAMKEY_DEVICE_NAME": f"update-test-{name}",
            "ROAMKEY_LOG_LEVEL": "info,roamkey=debug",
            "ROAMKEY_NO_CLIPBOARD": "1",
            "ROAMKEY_NO_WALLPAPER": "1",
            "ROAMKEY_DISABLE_TCC_WATCH": "1",
            # Without this the test builds end at once.
            "ROAMKEY_UPDATE_TEST": "1",
            "ROAMKEY_HIDDEN": "1",
            "ROAMKEY_DUMMY_SCREEN": "1920x1080",
            "ROAMKEY_DUMMY_LOG": str(self.input_log),
            "ROAMKEY_UPDATE_KEYS": publisher.public,
            "ROAMKEY_UPDATE_SOURCES": f"{publisher.site.url}/{name}.json",
            "ROAMKEY_UPDATE_ALLOW_UNSIGNED": "1",
        }
        self.view, self.fingerprint, self.connected = None, None, False
        self.address = None
        self.times = {}
        self.with_window = False
        self._stop = threading.Event()

    def write_config(self, text):
        # The backends as well: an app that is opened again gets no arguments.
        (self.config_dir / "config.toml").write_text(
            f'port = {self.port}\ncapture_backend = "dummy"\nemulation_backend = "dummy"\n'
            f"mdns_discovery = false\nlaunch_at_login = false\n{text}")

    def start(self):
        for kind in (socket.SOCK_DGRAM, socket.SOCK_STREAM):
            with socket.socket(socket.AF_INET, kind) as probe:
                probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                probe.bind(("0.0.0.0", self.port))
        command = [self.app / "Contents/MacOS/roamkey"]
        if not self.with_window:
            command += ["--port", str(self.port), "--config", self.config_dir / "config.toml",
                        "--capture-backend", "dummy", "--emulation-backend", "dummy", "daemon"]
        with open(self.log, "ab") as log:
            subprocess.Popen(
                command, env=self.env, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        self._stop.clear()
        self.view = None
        threading.Thread(target=self._listen, daemon=True).start()
        wait(lambda: self.fingerprint and self.view and self.address, 20, f"{self.name} to start")

    def pids(self):
        return running_below(self.dir)

    def processes(self):
        """The command lines of an app and its daemon, by process id."""
        pids = ",".join(map(str, self.pids()))
        out = run("ps", "-o", "pid=,args=", "-p", pids or "0", text=True, check=False).stdout
        return {int(pid): args for pid, _, args in (line.strip().partition(" ") for line in out.splitlines())}

    def stop(self):
        self._stop.set()
        for sig in (signal.SIGTERM, signal.SIGKILL):
            for pid in self.pids():
                try:
                    os.kill(pid, sig)
                except ProcessLookupError:
                    pass
            try:
                wait(lambda: not self.pids(), 8, f"{self.name} to stop")
                return
            except TimeoutError:
                continue
        raise RuntimeError(f"{self.name} is still running: {self.pids()}")

    def notified(self):
        return self.notices.read_text().splitlines() if self.notices.exists() else []

    def _listen(self):
        while not self._stop.is_set():
            try:
                with socket.socket(socket.AF_UNIX) as s:
                    s.connect(str(self.socket_path))
                    s.settimeout(1)
                    s.sendall(b'"Sync"\n')
                    buffer = b""
                    while not self._stop.is_set():
                        try:
                            data = s.recv(65536)
                        except TimeoutError:
                            continue
                        if not data:
                            break
                        buffer += data
                        while b"\n" in buffer:
                            line, buffer = buffer.split(b"\n", 1)
                            self._event(json.loads(line))
            except OSError:
                pass
            self.connected = False
            time.sleep(0.1)

    def _event(self, event):
        if not isinstance(event, dict):
            return
        if "PublicKeyFingerprint" in event:
            self.fingerprint = event["PublicKeyFingerprint"]
        if "LocalIdentity" in event:
            # RoamKey does not listen on 127.0.0.1.
            self.address = event["LocalIdentity"]["address"]
        if "Update" in event:
            self.view = event["Update"]
            phase = (self.view["run"] or {}).get("phase")
            key = next(iter(phase)) if isinstance(phase, dict) else phase
            self.times.setdefault(key, time.monotonic())
        if "Devices" in event:
            self.connected = any(d["status"] == "Connected" for d in event["Devices"])

    def request(self, request):
        with socket.socket(socket.AF_UNIX) as s:
            s.connect(str(self.socket_path))
            s.sendall(json.dumps(request).encode() + b"\n")
            time.sleep(0.2)

    def computer(self, name):
        """What this computer's window shows about `name`."""
        for c in (self.view or {}).get("computers", []):
            if c["name"].endswith(name) or (name == self.name and c["this"]):
                return c
        return None

    def phase(self):
        phase = ((self.view or {}).get("run") or {}).get("phase")
        return next(iter(phase)) if isinstance(phase, dict) else phase

    def journal(self):
        try:
            return json.loads((self.config_dir / "update/install.json").read_text())
        except (OSError, ValueError):
            return None

    def installed_version(self):
        with open(self.app / "Contents/Info.plist", "rb") as f:
            return plistlib.load(f)["CFBundleShortVersionString"]

    def leftovers(self):
        found = [p.name for p in self.app.parent.iterdir() if p != self.app]
        downloads = self.config_dir / "update/download"
        if downloads.is_dir():
            found += [p.name for p in downloads.iterdir()]
        update = self.config_dir / "update"
        found += [name for name in ("mount", "places.json") if (update / name).exists()]
        return found + mounted_below(self.dir)


def running_below(folder):
    """Processes whose program is inside `folder`."""
    out = run("ps", "-axo", "pid=,comm=", text=True).stdout
    found = []
    for line in out.splitlines():
        pid, _, command = line.strip().partition(" ")
        if command.strip().startswith(f"{folder}/"):
            found.append(int(pid))
    return found


def mounted_below(folder):
    """Where disk images are mounted inside `folder`."""
    lines = run("mount", text=True).stdout.splitlines()
    points = [line.partition(" on ")[2].rpartition(" (")[0] for line in lines]
    return [point for point in points if point.startswith(f"{folder}/")]


def wait(condition, seconds, what):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = condition()
        if value:
            return value
        time.sleep(0.05)
    raise TimeoutError(f"waited {seconds} s for {what}")


class Typing:
    """Keyboard and mouse input for the member, all the time: the host's dummy
    capture sends it, and the member's dummy emulation writes down what comes."""

    def __init__(self, group):
        self.group, self.go = group, group.host.dir / "go"
        # Now and then the pointer goes back to the host and over again, as it
        # has to after a restart.
        press = f"key {KEY} down\nmove 3 0\nwait 25\nkey {KEY} up\nmove 3 0\nwait 25\n"
        script = group.host.dir / "input.txt"
        # Nobody lets go of the held key: that is up to RoamKey.
        turn = f"begin right\nkey {HELD_KEY} down\n{press * 10}release\nwait 25\n"
        script.write_text(f"waitfile {self.go}\n" + turn * 1200)
        group.host.env["ROAMKEY_DUMMY_SCRIPT"] = str(script)
        self.arrivals = []
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._follow, daemon=True)

    def start(self):
        self._thread.start()
        self.go.touch()
        wait(lambda: self.arrivals, 20, "the member to get input")

    def stop(self):
        self._stop.set()
        if self._thread.is_alive():
            self._thread.join()

    def _follow(self):
        with open(self.group.member.input_log) as log:
            rest = ""
            while not self._stop.is_set():
                rest += log.read()
                *lines, rest = rest.split("\n")
                now = time.monotonic()
                self.arrivals += [now for line in lines if json.loads(line)["kind"] in ("key", "motion")]
                time.sleep(0.005)

    def longest_pause(self, begin, end):
        times = [begin] + [t for t in list(self.arrivals) if begin < t < end] + [end]
        return max(b - a for a, b in zip(times, times[1:]))

    def keys_at_the_end(self):
        """When RoamKey first ended on the member: keys that were still down,
        and how many ms before that the held key was let go."""
        down, let_go = set(), None
        for line in self.group.member.input_log.read_text().splitlines():
            entry = json.loads(line)
            if entry["kind"] == "terminate" and let_go is not None:
                return down, entry["t_ms"] - let_go
            if entry["kind"] == "key":
                (down.add if entry["state"] else down.discard)(entry["key"])
                if entry["key"] == HELD_KEY and not entry["state"]:
                    let_go = entry["t_ms"]
        raise AssertionError("the member never ended")


class Group:
    def __init__(self, base, binary, publisher):
        self.host = Computer("host", base, binary, publisher)
        self.member = Computer("member", base, binary, publisher)
        self.both = [self.host, self.member]

    def set_up(self):
        # The first start makes the certificates.
        for computer in self.both:
            computer.write_config("")
            computer.start()
            computer.stop()
        self.host.write_config(f"""role = "host"
[[clients]]
position = "right"
ips = ["{self.member.address}"]
port = {self.member.port}
activate_on_startup = true
fingerprint = "{self.member.fingerprint}"
managed = true
entered = true
[arrangement]
epoch = 1
seq = 1
[[arrangement.cell]]
fp = "{self.host.fingerprint}"
x = 0
y = 0
name = "update-test-host"
os = "macos"
[[arrangement.cell]]
fp = "{self.member.fingerprint}"
x = 1
y = 0
name = "update-test-member"
os = "macos"
""")
        self.member.write_config(f"""role = "member"
owner = "{self.host.fingerprint}"
owner_name = "update-test-host"
[authorized_fingerprints]
"{self.host.fingerprint}" = "update-test-host"
""")

    def start(self):
        self.member.start()
        self.host.start()
        wait(lambda: self.host.connected, 30, "the host to connect")
        wait(lambda: (self.host.computer("member") or {}).get("version") == OLD, 30,
             "the member's version")

    def stop(self):
        problems = []
        for computer in self.both:
            try:
                computer.stop()
            except RuntimeError as e:
                problems.append(str(e))
        if problems:
            raise RuntimeError("; ".join(problems))


# ---- Scenarios ----


def expect(condition, what):
    if not condition:
        raise AssertionError(what)
    print(f"    ok: {what}")


def settings(computer):
    """What an update must keep: all settings, and the certificate."""
    config = tomllib.loads((computer.config_dir / "config.toml").read_text())
    return config, hashlib.sha256((computer.config_dir / "roamkey.pem").read_bytes()).hexdigest()


def offered(group):
    group.host.request("CheckForUpdate")
    wait(lambda: group.host.view["check"] == "Available", 20, "the new version to be offered")


def click(group):
    for computer in group.both:
        computer.times.clear()
    group.host.request({"StartUpdate": {"version": NEW}})


def update(group, lab):
    """One click updates both; the member gets input all the time."""
    lab.publisher.publish(lab.good)
    offered(group)
    expect(group.host.view["offer"]["version"] == NEW, "the host is offered the new version")
    plans = {c["name"]: c["plan"] for c in group.host.view["computers"]}
    expect(set(plans.values()) == {"Update"} and len(plans) == 2, "both computers are listed as updatable")
    typing = group.typing
    typing.start()
    before = [settings(c) for c in group.both]
    calm = time.monotonic()
    time.sleep(5)
    usual = typing.longest_pause(calm, time.monotonic())
    expect(not any(".dmg" in path for path, _ in lab.site.requests), "nothing is downloaded before the click")
    lab.site.requests.clear()
    # The download takes about 8 seconds.
    lab.site.rate = max(lab.good.stat().st_size // 8, 1 << 18)
    clicked = time.monotonic()
    click(group)
    wait(lambda: group.host.phase() == "Countdown", 90, "the countdown")
    ready = time.monotonic()
    pause = typing.longest_pause(clicked, ready)
    print(f"    measured: longest pause of the input {pause * 1000:.0f} ms in the {ready - clicked:.1f} s of preparing,"
          f" {usual * 1000:.0f} ms before")
    expect(ready - clicked > 5, "preparing took long enough to tell")
    expect(pause < MAX_PAUSE, f"input never pauses for more than {MAX_PAUSE} s while the update is prepared")
    expect(all(c.installed_version() == OLD for c in group.both), "nothing is installed during the countdown")
    wait(lambda: group.host.phase() == "Installing", 20, "the installation")
    begin = time.monotonic()
    expect(9 <= begin - group.host.times["Countdown"] <= 13, "the countdown lasted 10 seconds")
    expect(typing.longest_pause(ready, begin) < MAX_PAUSE, "nor during the countdown")
    wait(lambda: all(c.view and c.view["current"] == NEW for c in group.both), 60, "the new versions")
    running = time.monotonic()
    wait(lambda: typing.arrivals[-1] > running, 60, "input to arrive again")
    took = next(t for t in list(typing.arrivals) if t > running) - begin
    print(f"    measured: end of the countdown to input on the updated member {took:.1f} s")
    expect(took <= 60, "keyboard and mouse work again within 60 seconds")
    wait(lambda: group.host.phase() == "Finished", 60, "the result")
    stages = {c["name"]: c["stage"] for c in group.host.view["computers"]}
    expect(set(stages.values()) == {"Done"}, f"the host reports both as done: {stages}")
    expect(all(c.installed_version() == NEW for c in group.both), "both have the new program")
    expect(all(c.journal()["status"] == "confirmed" for c in group.both), "both installations are confirmed")
    down, before_end = typing.keys_at_the_end()
    expect(not down and before_end < 700, f"the key held on the member was let go when it ended ({before_end} ms before)")
    expect([settings(c) for c in group.both] == before, "all settings and certificates are the same")
    wait(lambda: not any(c.leftovers() for c in group.both), 20, "leftovers to be removed")
    expect(True, "nothing is left behind")
    names = {name for _, headers in lab.site.requests for name in headers}
    expect(names <= {"host", "user-agent", "accept", "accept-encoding", "range", "if-range"},
           f"requests have only the usual headers: {sorted(names)}")
    agents = {headers.get("user-agent") for _, headers in lab.site.requests}
    expect(agents == {"RoamKey"}, f"which name nothing but RoamKey: {agents}")
    sent = json.dumps(lab.site.requests)
    private = [c.fingerprint for c in group.both] + ["update-test", os.environ.get("USER", "test"), OLD]
    expect("?" not in sent and not any(text in sent for text in private),
           "no request has a name, fingerprint or the installed version in it")


def broken(group, lab):
    lab.publisher.publish(lab.broken)
    before = [settings(c) for c in group.both]
    offered(group)
    click(group)
    wait(lambda: group.host.phase() == "Installing", 90, "the installation")
    begin = time.monotonic()
    for computer in group.both:
        wait(lambda: (computer.journal() or {}).get("status") == "rolled_back", 90,
             f"{computer.name} to go back")
    wait(lambda: group.host.connected and group.host.phase() == "Finished", 60, "the result")
    print(f"    measured: installation to connected again on the old version {time.monotonic() - begin:.1f} s")
    expect(all(c.view["current"] == OLD for c in group.both), "both run the old version again")
    expect(all(c.installed_version() == OLD for c in group.both), "both have the old program")
    shown = {c["name"]: (c["stage"], c["error"]) for c in group.host.view["computers"]}
    expect(set(shown.values()) == {("RolledBack", "DidNotStart")}, f"the host says so: {shown}")
    expect([settings(c) for c in group.both] == before, "all settings and certificates are the same")
    wait(lambda: not any(c.leftovers() for c in group.both), 20, "leftovers to be removed")
    expect(True, "nothing is left behind")


def tampered(group, lab):
    lab.publisher.publish(lab.good, sha256="0" * 64)
    offered(group)
    click(group)
    wait(lambda: group.host.phase() == "Blocked", 60, "the update to stop")
    shown = {c["name"]: (c["stage"], c["error"]) for c in group.host.view["computers"]}
    expect(set(shown.values()) == {("Failed", "Corrupt")}, f"a changed installer is refused: {shown}")
    group.host.request("CancelUpdate")
    wait(lambda: group.host.view["run"] is None, 10, "the update to end")
    feed = lab.site.folder / "host.json"
    feed.write_text(feed.read_text().replace(NEW, "0.99.9"))
    group.host.request("CheckForUpdate")
    wait(lambda: group.host.view["check"] == {"Failed": "BadInfo"}, 20, "the changed information to be refused")
    expect(True, "changed information is refused")
    expect(all(c.view["current"] == OLD and c.installed_version() == OLD for c in group.both),
           "both still run the old version")
    wait(lambda: not any(c.leftovers() for c in group.both), 20, "leftovers to be removed")


def cancel(group, lab):
    lab.publisher.publish(lab.good)
    offered(group)
    click(group)
    wait(lambda: group.host.phase() == "Countdown", 60, "the countdown")
    group.host.request("CancelUpdate")
    wait(lambda: group.host.view["run"] is None, 10, "the update to end")
    # Longer than the countdown would have taken, and than it takes to notify
    # of a version that no window shows.
    time.sleep(15)
    notices = {c.name: c.notified() for c in group.both}
    expect(all(len(n) == 1 and NEW in n[0] for n in notices.values()), f"each notified of it once: {notices}")
    expect("update-test-host" in notices["member"][0], "the member's one points to the host")
    expect(all(c.view["current"] == OLD and c.installed_version() == OLD for c in group.both),
           "both stay on the old version")
    wait(lambda: not any(c.leftovers() for c in group.both), 20, "leftovers to be removed")
    expect(True, "nothing is left behind")


def member_missing(group, lab):
    """The computer that was off is offered the update when it is back."""
    lab.publisher.publish(lab.good)
    offered(group)
    group.member.stop()
    wait(lambda: group.host.computer("member")["plan"] == "Offline", 60, "the member to be offline")
    expect(True, "the host shows that the member will not be updated")
    click(group)
    wait(lambda: group.host.view["current"] == NEW, 90, "the host to be updated")
    wait(lambda: group.host.phase() == "Finished", 60, "the result")
    group.host.request("DismissUpdateResult")
    group.member.start()
    wait(lambda: group.host.connected, 60, "old and new version to connect")
    expect(True, "the new version connects to the old one")
    wait(lambda: (group.host.computer("member") or {}).get("plan") == "Update"
         and group.host.view["check"] == "Available", 60, "the member to be offered")
    time.sleep(5)
    expect(group.member.view["current"] == OLD, "it is not updated without a click")
    click(group)
    wait(lambda: group.member.view["current"] == NEW, 90, "the member to be updated")
    wait(lambda: group.host.phase() == "Finished", 60, "the result")
    expect(group.host.computer("member")["stage"] == "Done", "a second click brings it up to date")


def expect_app(computer, before, hidden):
    """`computer` runs as an app that was opened anew: a frontend and a daemon."""
    wait(lambda: len(computer.pids()) == 2, 20, f"{computer.name}'s app and daemon")
    lines = computer.processes()
    expect(not before.keys() & lines.keys(), f"{computer.name}: the processes from before have ended")
    app, daemon = sorted(lines.values(), key=len)
    expect(daemon == f"{app} daemon" and app.endswith(" --hidden") == hidden,
           f"{computer.name}: the app is open again, {'hidden' if hidden else 'as if by the user'}")


def app_update(group, lab):
    """The same with whole apps, which have to end and open again."""
    lab.publisher.publish(lab.good)
    offered(group)
    before = [settings(c) for c in group.both]
    old = [c.processes() for c in group.both]
    expect(all(len(lines) == 2 for lines in old), "an app and a daemon run on each")
    click(group)
    wait(lambda: group.host.phase() == "Installing", 90, "the installation")
    begin = time.monotonic()
    wait(lambda: all(c.view and c.view["current"] == NEW for c in group.both), 90, "the new versions")
    wait(lambda: group.host.connected and group.host.phase() == "Finished", 60, "the result")
    took = time.monotonic() - begin
    print(f"    measured: end of the countdown to connected again {took:.1f} s")
    expect(took <= 60, "both are connected again within 60 seconds")
    expect(all(c.journal()["status"] == "confirmed" for c in group.both), "both installations are confirmed")
    # Only the user's own computer comes back with its window.
    expect_app(group.host, old[0], hidden=False)
    expect_app(group.member, old[1], hidden=True)
    expect([settings(c) for c in group.both] == before, "all settings and certificates are the same")
    wait(lambda: not any(c.leftovers() for c in group.both), 30, "leftovers to be removed")
    expect(True, "nothing is left behind")


def app_broken(group, lab):
    """An app that does not open is replaced by the old one, which opens."""
    lab.publisher.publish(lab.broken)
    offered(group)
    before = [settings(c) for c in group.both]
    old = [c.processes() for c in group.both]
    click(group)
    wait(lambda: group.host.phase() == "Installing", 90, "the installation")
    begin = time.monotonic()
    for computer in group.both:
        wait(lambda: (computer.journal() or {}).get("status") == "rolled_back", 90, f"{computer.name} to go back")
    wait(lambda: group.host.connected and group.host.phase() == "Finished", 60, "the result")
    print(f"    measured: installation to connected again on the old version {time.monotonic() - begin:.1f} s")
    expect(all(c.view["current"] == OLD and c.installed_version() == OLD for c in group.both),
           "both have and run the old version")
    expect([settings(c) for c in group.both] == before, "all settings and certificates are the same")
    expect_app(group.host, old[0], hidden=False)
    expect_app(group.member, old[1], hidden=True)
    wait(lambda: not any(c.leftovers() for c in group.both), 30, "leftovers to be removed")
    expect(True, "nothing is left behind")


def one_fails(group, lab):
    """The user decides what happens when one computer is not ready."""
    lab.publisher.publish(lab.good, member_sha256="0" * 64)
    offered(group)
    click(group)
    wait(lambda: group.host.phase() == "Blocked", 60, "the update to stop")
    host, member = (group.host.computer(name) for name in ("host", "member"))
    expect((host["stage"], member["stage"], member["error"]) == ("Ready", "Failed", "Corrupt"),
           "the host is ready, the member is not")
    downloads = lambda name: sum(path.startswith(f"/{name}/") for path, _ in lab.site.requests)
    before = {name: downloads(name) for name in ("host", "member")}
    time.sleep(12)
    expect(group.host.phase() == "Blocked" and all(c.installed_version() == OLD for c in group.both),
           "nothing goes on by itself")
    group.host.times.clear()
    group.host.request("RetryUpdate")
    wait(lambda: "Preparing" in group.host.times and group.host.phase() == "Blocked", 60, "the second attempt")
    expect(downloads("member") > before["member"] and downloads("host") == before["host"],
           "only the member downloads again")
    group.host.request("UpdateWithoutFailed")
    wait(lambda: group.host.view["current"] == NEW and group.host.phase() == "Finished", 90, "the host to be updated")
    wait(lambda: group.host.connected, 60, "the connection")
    host, member = (group.host.computer(name) for name in ("host", "member"))
    expect((host["stage"], member["stage"]) == ("Done", "Failed"), "the host was updated, the member was not")
    expect(group.member.view["current"] == OLD and group.member.installed_version() == OLD,
           "the member still runs the old version")
    lab.publisher.publish(lab.good)
    wait(lambda: group.host.computer("member")["plan"] == "Update", 30, "the member to be offered")
    click(group)
    wait(lambda: group.member.view["current"] == NEW, 90, "the member to be updated")
    wait(lambda: group.host.phase() == "Finished", 60, "the result")
    expect(group.host.computer("member")["stage"] == "Done", "a later click updates the member")


def one_rolls_back(group, lab):
    """The new version opens on the host but not on the member."""
    lab.publisher.publish(lab.good, member_dmg=lab.broken)
    offered(group)
    click(group)
    wait(lambda: group.host.view["current"] == NEW, 120, "the host to be updated")
    wait(lambda: group.host.phase() == "Finished", 120, "the result")
    host, member = (group.host.computer(name) for name in ("host", "member"))
    expect((host["stage"], member["stage"], member["error"]) == ("Done", "RolledBack", "DidNotStart"),
           "the host was updated and says that the member has its old version back")
    wait(lambda: group.host.connected, 60, "the connection")
    expect(group.member.view["current"] == OLD and group.member.installed_version() == OLD,
           "the member runs the old version")
    group.typing.start()
    expect(True, "and takes input from the updated host")
    lab.publisher.publish(lab.good)
    wait(lambda: group.host.computer("member")["plan"] == "Update", 30, "the member to be offered")
    downloads = len([path for path, _ in lab.site.requests if path.startswith("/host/")])
    click(group)
    wait(lambda: group.member.view["current"] == NEW, 120, "the member to be updated")
    wait(lambda: group.host.phase() == "Finished", 60, "the result")
    expect(group.host.computer("member")["stage"] == "Done", "another click updates the member")
    expect(downloads == len([path for path, _ in lab.site.requests if path.startswith("/host/")]),
           "and only the member")


def kill_all(group):
    for computer in group.both:
        for pid in computer.pids():
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
    for computer in group.both:
        computer.stop()


def after_the_cut(group, lab, before):
    """Every process was killed at once; both computers start again."""
    found = {c.name: c.installed_version() for c in group.both}
    for computer in group.both:
        run("codesign", "--verify", "--deep", "--strict", computer.app)
    expect(True, f"both have a complete program: {found}")
    group.member.start()
    group.host.start()
    wait(lambda: group.host.connected, 60, "the connection")
    expect({c.name: c.view["current"] for c in group.both} == found, "both start and connect")
    expect([settings(c) for c in group.both] == before, "all settings and certificates are the same")
    wait(lambda: not any(c.leftovers() for c in group.both), 30, "leftovers to be removed")
    states = [(c.journal() or {}).get("status") for c in group.both]
    expect(set(states) <= {"confirmed", "rolled_back", None}, f"no installation is left open: {states}")
    if OLD in found.values():
        wait(lambda: group.host.phase() in ("Finished", None), 30, "the interrupted update to end")
        wait(lambda: any(c["plan"] == "Update" for c in group.host.view["computers"])
             and group.host.view["check"] == "Available", 60, "the version to be offered again")
        click(group)
        wait(lambda: all(c.view and c.view["current"] == NEW for c in group.both), 120, "the new versions")
        wait(lambda: group.host.phase() == "Finished", 60, "the result")
        expect(True, "another click completes the update")


def cut_before(group, lab):
    """Killed when the host is about to swap its programs, wherever the member is then."""
    lab.publisher.publish(lab.good)
    offered(group)
    before = [settings(c) for c in group.both]
    click(group)
    wait(lambda: group.host.journal(), 90, "the host to start installing")
    kill_all(group)
    expect(group.host.installed_version() == OLD, "the host was cut off before the swap")
    after_the_cut(group, lab, before)


def cut_after(group, lab):
    """Killed right after the host's programs were swapped, wherever the member is then."""
    lab.publisher.publish(lab.good)
    offered(group)
    before = [settings(c) for c in group.both]
    click(group)
    wait(lambda: group.host.installed_version() == NEW, 90, "the swap")
    kill_all(group)
    expect(group.host.journal()["status"] in ("swapping", "starting"), "the host was cut off before it was confirmed")
    after_the_cut(group, lab, before)


SCENARIOS = {f.__name__: f for f in (
    update, broken, tampered, cancel, one_fails, one_rolls_back, member_missing, cut_before, cut_after,
    app_update, app_broken)}


class Lab:
    def __init__(self, base, made):
        packages = base / "packages"
        (packages / "good").mkdir(parents=True)
        (packages / "broken").mkdir()
        self.binary, self.tool = made[OLD], made["tool"]
        self.good = make_dmg(packages / "good", NEW, made[NEW])
        self.broken = make_dmg(packages / "broken", NEW, "#!/bin/sh\nexit 1\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("scenarios", nargs="*", metavar="scenario", help=", ".join(SCENARIOS))
    parser.add_argument("--keep", action="store_true", help="keep the test folder, for its logs")
    args = parser.parse_args()
    chosen = args.scenarios or list(SCENARIOS)
    if unknown := set(chosen) - set(SCENARIOS):
        parser.error(f"unknown scenario: {', '.join(sorted(unknown))}")
    if sys.platform != "darwin":
        sys.exit("this test is for macOS")

    # Also clean up when the terminal is closed or a time limit ends this.
    for sig in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda number, _: sys.exit(128 + number))

    digest = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()
    print(f"script sha256 {digest}\narguments {sys.argv[1:]}", flush=True)
    made = build()
    rules, real = firewall(), real_files()
    # Short, because of the limit on socket paths; resolved, because programs
    # see /private/tmp.
    base = pathlib.Path(tempfile.mkdtemp(prefix="rku.", dir="/tmp")).resolve()
    # `left` is what was not cleaned up or was changed on this Mac.
    failed, left, clean = list(chosen), [], False
    try:
        lab = Lab(base, made)
        for name in chosen:
            print(f"== {name}", flush=True)
            if scenario(name, base / name, lab):
                failed.remove(name)
        clean = True
    finally:
        # One that was just being opened when its scenario ended.
        time.sleep(2)
        for pid in running_below(base):
            print(f"left running, ending: {pid}")
            left.append("process")
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        # A folder that is still in use must not be deleted.
        for point in mounted_below(base):
            print(f"left mounted, unmounting: {point}")
            left.append("mount")
            run("hdiutil", "detach", "-force", point, check=False)
        if args.keep or failed or left or not clean or mounted_below(base):
            print(f"kept: {base}")
        else:
            shutil.rmtree(base)
        if firewall() != rules:
            left.append("firewall")
            print("FAILED: the rules of the firewall changed")
        if real_files() != real:
            left.append("installed RoamKey")
            print("FAILED: settings of the installed RoamKey changed")
    print(f"{len(chosen) - len(failed)} of {len(chosen)} scenarios passed, {len(left)} problems around them")
    return 1 if failed or left else 0


def real_files():
    return [path.read_bytes() if path.exists() else None for path in REAL_FILES]


def firewall():
    return run(FIREWALL, "--listapps", text=True).stdout


def scenario(name, folder, lab):
    (folder / "site").mkdir(parents=True)
    lab.site = Site(folder / "site")
    lab.publisher = Publisher(lab.tool, lab.site)
    group = Group(folder, lab.binary, lab.publisher)
    # In the environment before the first start; silent until `start`.
    group.typing = Typing(group)
    passed = False
    try:
        group.set_up()
        for computer in group.both:
            computer.with_window = name.startswith("app_")
        group.start()
        SCENARIOS[name](group, lab)
        passed = True
    except Exception as e:  # Whatever it is: the next scenario is independent.
        print(f"   FAILED: {name}: {type(e).__name__}: {e}", flush=True)
        for computer in group.both:
            print(f"   {computer.name}: {json.dumps(computer.view)}")
    finally:
        # The processes first, and nothing gets in the way of that.
        handlers = {sig: signal.signal(sig, signal.SIG_IGN) for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)}
        try:
            # Raises if a process is left, which ends everything.
            group.stop()
        finally:
            group.typing.stop()
            lab.site.close()
            for computer in group.both:
                # The system keeps a list of apps, also of some without a window.
                run(LSREGISTER, "-u", computer.app, check=False)
            for sig, handler in handlers.items():
                signal.signal(sig, handler)
    if passed:
        print(f"   passed: {name}", flush=True)
    return passed


if __name__ == "__main__":
    sys.exit(main())
