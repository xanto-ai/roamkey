#!/usr/bin/env python3
"""Tests of release-update.py: nothing leaves this computer.

    python3 -I scripts/test-release-update.py

GitHub, the website and Gitee are played by an https server on this computer and
a stand-in for `gh`; everything is in a temporary folder. Signatures are made by
the real tool: RELEASE_UPDATE_TOOL if it is set, otherwise it is built first.
Needs `openssl` for the certificate of the server, and a Python that uses OpenSSL,
such as Homebrew's; the one that comes with macOS ignores that certificate.
"""

import base64
import email
import email.policy
import hashlib
import http.server
import json
import os
import re
import shutil
import socketserver
import ssl
import stat
import subprocess
import sys
import tempfile
import threading
import unittest
import urllib.parse
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
SCRIPT = REPO / "scripts/release-update.py"
CHANNELS = REPO / "scripts/packaging/update-channels.json"
TOKEN = "gitee+secret/token=0123456789"
FEED = "roamkey-update.json"
MACOS, WINDOWS = "RoamKey-{}-macos-arm64.dmg", "RoamKey-{}-windows-x64-setup.exe"

# Records its arguments and whether it can see the token, then does its work.
FAKE_GH = r'''
import json, os, pathlib, shutil, sys
root = pathlib.Path(os.environ["FAKE_ROOT"])
args = sys.argv[1:]
with (root / "commands").open("a") as log:
    log.write(json.dumps(["gh", *args]) + "\n")
if "RELEASE_GITEE_TOKEN" in os.environ:
    sys.exit("the token was inherited")
assert args[0] == "release" and args[args.index("--repo") + 1] == "example/roamkey", args
folder = root / "github" / args[2]
if args[1] == "view":
    if not folder.is_dir():
        sys.exit("release not found")
    draft = (root / "draft").exists()
    print(json.dumps({"isDraft": draft, "isPrerelease": args[2] == "update-feed",
                      "assets": [{"name": p.name} for p in folder.iterdir()]}))
    sys.exit()
file = pathlib.Path(args[3])
if (root / ("fail-" + file.name)).exists():
    sys.exit("HTTP 502: upload failed")
if args[1] == "create":
    assert "--prerelease" in args and "--latest=false" in args, args
    folder.mkdir()
elif (folder / file.name).exists() and "--clobber" not in args:
    sys.exit("asset under the same name already exists")
shutil.copyfile(file, folder / file.name)
'''

SITE = r'''
import json, os, pathlib, shutil, sys
root = pathlib.Path(os.environ["FAKE_ROOT"])
with (root / "commands").open("a") as log:
    log.write(json.dumps(["site", *sys.argv[1:]]) + "\n")
if "RELEASE_GITEE_TOKEN" in os.environ:
    sys.exit("the token was inherited")
if (root / "fail-site").exists():
    sys.exit(7)
shutil.copyfile(sys.argv[-1], root / "site" / "roamkey-update.json")
'''

# In front of a real program: records the arguments, then becomes the program.
RECORD = r'''
import json, os, pathlib, sys
with (pathlib.Path(os.environ["FAKE_ROOT"]) / "commands").open("a") as log:
    log.write(json.dumps([{name!r}, *sys.argv[1:]]) + "\n")
if "RELEASE_GITEE_TOKEN" in os.environ:
    sys.exit("the token was inherited")
os.execv({program!r}, [{program!r}, *sys.argv[1:]])
'''


def signing_tool():
    if os.environ.get("RELEASE_UPDATE_TOOL"):
        return os.environ["RELEASE_UPDATE_TOOL"]
    built = subprocess.run(["cargo", "build", "-q", "-p", "roamkey", "--example", "update_feed",
                            "--message-format=json"], cwd=REPO, stdout=subprocess.PIPE, check=True).stdout
    paths = [json.loads(line).get("executable") for line in built.splitlines()]
    return [path for path in paths if path][-1]


class Server(http.server.ThreadingHTTPServer):
    def server_bind(self):
        # Without the name lookup of HTTPServer, which can take seconds.
        socketserver.TCPServer.server_bind(self)
        self.server_name, self.server_port = "localhost", self.server_address[1]


class Handler(http.server.BaseHTTPRequestHandler):
    """/github, /site, /gitee are the public addresses; /api is Gitee's API."""

    def log_message(self, *_):
        pass

    def answer(self, status, body=b"", **headers):
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        root, url = self.server.root, urllib.parse.urlparse(self.path)
        if url.path.startswith("/api/"):
            return self.api("GET", url, dict(urllib.parse.parse_qsl(url.query)))
        self.server.requests.append((self.path, dict(self.headers)))
        fault = self.server.faults.get(url.path)
        if isinstance(fault, int):
            return self.answer(fault)
        if isinstance(fault, str):
            return self.answer(302, Location=fault)
        path = root / url.path.lstrip("/")
        if not path.is_file():
            return self.answer(404)
        body = path.read_bytes()
        self.answer(200, fault(body) if fault else body)

    def do_DELETE(self):
        url = urllib.parse.urlparse(self.path)
        self.api("DELETE", url, dict(urllib.parse.parse_qsl(url.query)))

    def do_PUT(self):
        self.do_POST()

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        kind = self.headers["Content-Type"]
        if kind.startswith("multipart/"):
            message = email.message_from_bytes(f"Content-Type: {kind}\r\n\r\n".encode() + body,
                                               policy=email.policy.HTTP)
            fields = {part.get_param("name", header="content-disposition"):
                      (part.get_filename(), part.get_payload(decode=True)) for part in message.iter_parts()}
            fields["access_token"] = fields["access_token"][1].decode()
        else:
            fields = dict(urllib.parse.parse_qsl(body.decode()))
        self.api(self.command, urllib.parse.urlparse(self.path), fields)

    def api(self, method, url, fields):
        gitee, token = self.server.gitee, fields.get("access_token")
        self.server.api_calls.append((method, url.path))
        if token != TOKEN or self.server.faults.get("api"):
            # A server that repeats the token in its error message.
            return self.answer(500 if token == TOKEN else 401, f"refused {token}".encode())
        reply = lambda value, status=200: self.answer(status, json.dumps(value).encode())
        page = lambda items: items[(int(fields["page"]) - 1) * int(fields["per_page"]):][:int(fields["per_page"])]
        if not url.path.startswith("/api/repos/example/mirror"):
            return self.answer(404, b'{"message":"Not Found Project"}')
        if url.path == "/api/repos/example/mirror":
            return reply({"full_name": "example/mirror"})
        if url.path == "/api/repos/example/mirror/branches":
            return reply(page([{"name": name} for name in self.server.gitee_branches]))
        if url.path == f"/api/repos/example/mirror/contents/{FEED}":
            return self.contents(method, fields, reply)
        if url.path == "/api/repos/example/mirror/tags":
            return reply(page([{"name": tag} for tag in self.server.gitee_tags]))
        path = url.path[len("/api/repos/example/mirror/releases"):]
        if path == "" and method == "GET":
            return reply(page([{"id": id, "tag_name": tag} for id, (tag, _) in gitee.items()]))
        if path == "":
            assert fields["target_commitish"] == "main" and fields["name"] and fields["body"]
            assert fields["tag_name"] in self.server.gitee_tags, "Gitee would make this tag from its branch"
            gitee[len(gitee) + 1] = (fields["tag_name"], [])
            return reply({"id": len(gitee)}, 201)
        match = re.fullmatch(r"/(\d+)/attach_files(?:/(\d+))?", path)
        tag, files = gitee[int(match[1])]
        folder = self.server.root / "gitee" / tag
        if method == "GET":
            return reply(page(files))
        if method == "DELETE":
            gone = next(file for file in files if file["id"] == int(match[2]))
            files.remove(gone)
            (folder / gone["name"]).unlink(missing_ok=True)
            return self.answer(204)
        name, content = fields["file"]
        folder.mkdir(parents=True, exist_ok=True)
        (folder / name).write_bytes(content)
        files.append({"id": sum(len(files) for _, files in gitee.values()) + 100, "name": name, "size": len(content)})
        reply(files[-1], 201)


    def contents(self, method, fields, reply):
        """One file on a branch, with the answers Gitee gave when it was tried."""
        path = self.server.root / "gitee" / FEED
        content = path.read_bytes() if path.exists() else None
        sha = hashlib.sha1(content or b"").hexdigest()
        if method == "GET":
            assert fields["ref"] == "update-info", fields
            return reply([] if content is None else {"sha": sha, "content": base64.b64encode(content).decode()})
        assert fields["branch"] == "update-info" and fields["message"], fields
        if self.server.faults.get("contents"):
            return self.answer(500, b"no")
        if method == "PUT" and fields["sha"] != sha:
            return self.answer(400, b'{"message":"Blob SHA does not match"}')
        assert (method == "POST") == (content is None), method
        path.write_bytes(base64.b64decode(fields["content"], validate=True))
        reply({"content": {}, "commit": {}}, 201 if method == "POST" else 200)


class ReleaseUpdateTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shared = Path(tempfile.mkdtemp(prefix="release-update-test-")).resolve()
        cls.addClassCleanup(shutil.rmtree, cls.shared)
        cls.tool = signing_tool()
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2",
                        "-subj", "/CN=localhost", "-addext", "subjectAltName=DNS:localhost",
                        "-keyout", cls.shared / "server.key", "-out", cls.shared / "server.pem"],
                       check=True, stderr=subprocess.DEVNULL)
        cls.main_key, cls.reserve_key, cls.other_key = (cls.make_key() for _ in range(3))

    @classmethod
    def make_key(cls):
        return json.loads(subprocess.run([cls.tool, "keygen"], stdout=subprocess.PIPE, check=True).stdout)

    def setUp(self):
        self.root = self.shared / self.id().rsplit(".", 1)[-1]
        for folder in ("github/v1.0.0", "site", "gitee", "bin", "notes", "packages", "folder"):
            (self.root / folder).mkdir(parents=True)
        self.server = Server(("127.0.0.1", 0), Handler)
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(self.shared / "server.pem", self.shared / "server.key")
        self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
        self.server.root, self.server.faults, self.server.requests = self.root, {}, []
        self.server.gitee, self.server.gitee_tags, self.server.api_calls = {}, [], []
        self.server.gitee_branches = ["main", "update-info"]
        threading.Thread(target=self.server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.address = f"https://localhost:{self.server.server_port}"

        self.program("gh", FAKE_GH)
        self.program("site-command", SITE)
        self.program("tool", RECORD.format(name="tool", program=str(self.tool)))
        self.program("security", RECORD.format(name="security", program="/usr/bin/security"))
        (self.root / "main.key").write_text(self.main_key["private"] + "\n")
        (self.root / "reserve.key").write_text(self.reserve_key["private"] + "\n")
        self.write_keys(self.main_key, self.reserve_key)
        self.write_channels()
        (self.root / "notes/en.md").write_text("Fixes.\n")
        (self.root / "notes/fr.md").write_text("Corrigé.\n", encoding="utf-8")
        self.env = {
            "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}",
            "HOME": str(self.root),
            "FAKE_ROOT": str(self.root),
            "SSL_CERT_FILE": str(self.shared / "server.pem"),
            "no_proxy": "*",
            "RELEASE_UPDATE_TOOL": str(self.root / "bin/tool"),
            "RELEASE_SITE_FEED_COMMAND": f"'{self.root / 'bin/site-command'}' --to site",
        }

    def program(self, name, source):
        path = self.root / "bin" / name
        path.write_text(f"#!{sys.executable} -I\n{source}")
        path.chmod(0o755)

    def write_keys(self, *keys):
        lines = "".join(f'    "{key["public"]}",\n' for key in keys)
        (self.root / "keys.rs").write_text(f"const RELEASE_KEYS: &[&str] = &[\n{lines}];\n")

    def write_channels(self, **gitee):
        """The real file, with addresses on this computer, and Gitee only when a test wants it."""
        on = gitee.get("enabled", False)
        content = json.loads(CHANNELS.read_text())
        content["channels"][0].update(repo="example/roamkey", url=self.address + "/github/v{version}/{file}")
        content["channels"][1].update({"api": self.address + "/api", "url": self.address + "/gitee/v{version}/{file}",
                                       "enabled": False, "repo": "", **gitee})
        content["feed"][0].update(repo="example/roamkey", url=f"{self.address}/github/update-feed/{FEED}")
        content["feed"][1].update(api=self.address + "/api", url=f"{self.address}/gitee/{FEED}",
                                  repo=gitee.get("repo", ""))
        content["feed"][2]["url"] = f"{self.address}/site/{FEED}"
        if not on:
            del content["feed"][1]
        (self.root / "channels.json").write_text(json.dumps(content))
        return content

    def enable_gitee(self):
        self.write_channels(enabled=True, repo="example/mirror")
        self.env["RELEASE_GITEE_TOKEN"] = TOKEN

    # --- running the script ---

    def run_script(self, *args, ok=True):
        done = subprocess.run([sys.executable, "-I", SCRIPT, "--channels-file", self.root / "channels.json",
                               "--keys-file", self.root / "keys.rs", *args],
                              env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=300)
        output = done.stdout.decode()
        self.assertNotIn("Traceback", output)
        self.assertEqual(done.returncode, 0 if ok else 1, output)
        return output

    def package(self, version, content="content"):
        for name in (MACOS, WINDOWS):
            (self.root / "packages" / name.format(version)).write_text(f"{name} {version} {content}")

    def publish(self, version, *args, ok=True, key="main.key", wait="0", gitee_tag=True):
        if not (self.root / "packages" / MACOS.format(version)).exists():
            self.package(version)
        (self.root / "github" / f"v{version}").mkdir(exist_ok=True)
        if gitee_tag and f"v{version}" not in self.server.gitee_tags:
            self.server.gitee_tags.append(f"v{version}")
        return self.run_script("publish", *self.input(version), "--key-file", self.root / key, "--wait", wait, *args,
                               ok=ok)

    def input(self, version):
        return ("--version", version, "--macos", self.root / "packages" / MACOS.format(version),
                "--windows", self.root / "packages" / WINDOWS.format(version), "--notes", self.root / "notes")

    def withdraw(self, version, *args, ok=True):
        return self.run_script("withdraw", "--version", version, "--key-file", self.root / "main.key",
                               "--wait", "0", *args, ok=ok)

    # --- looking at the result ---

    def place(self, name):
        return self.root / {"github": "github/update-feed"}.get(name, name) / FEED

    def feed(self, name="site"):
        path = self.place(name)
        return json.loads(json.loads(path.read_text())["payload"]) if path.exists() else None

    def offered(self, name="site"):
        return [release["version"] for release in self.feed(name)["releases"]]

    def commands(self):
        path = self.root / "commands"
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def changes(self):
        """Commands that change something outside."""
        return [command for command in self.commands()
                if command[0] == "site" or command[:3] in (["gh", "release", "upload"], ["gh", "release", "create"])]

    def snapshot(self):
        return {path: path.read_bytes() for folder in ("github", "site", "gitee")
                for path in (self.root / folder).rglob("*") if path.is_file()}

    def assert_same_feed(self, sequence):
        for place in json.loads((self.root / "channels.json").read_text())["feed"]:
            name = "site" if place["name"] == "roamkey.ai" else place["name"]
            self.assertEqual(self.place(name).read_bytes(), self.place("github").read_bytes(), name)
        self.assertEqual(self.feed()["sequence"], sequence)

    # --- publishing ---

    def test_first_release(self):
        output = self.publish("1.0.0", "--first")
        self.assertIn("in effect at every place", output)
        self.assert_same_feed(1)
        feed = self.feed()
        self.assertRegex(feed["published"], r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$")
        self.assertEqual(feed["withdrawn"], [])
        release = feed["releases"][0]
        self.assertRegex(release["published"], r"^\d{4}-\d\d-\d\d$")
        self.assertEqual(release["notes"], {"en": "Fixes.", "fr": "Corrigé."})
        self.assertEqual(release["page"], "https://github.com/xanto-ai/roamkey/releases/tag/v1.0.0")
        for platform, name, system in (("macos-arm64", MACOS, "15.0"), ("windows-x64", WINDOWS, "10.0")):
            content = (self.root / "packages" / name.format("1.0.0")).read_bytes()
            self.assertEqual(release["packages"][platform], {
                "name": name.format("1.0.0"), "size": len(content), "sha256": hashlib.sha256(content).hexdigest(),
                "min_os": system, "urls": [f"{self.address}/github/v1.0.0/{name.format('1.0.0')}"]})
        created = [command for command in self.commands() if command[:3] == ["gh", "release", "create"]]
        self.assertEqual(len(created), 1)
        self.assertEqual(self.server.api_calls, [], "Gitee is off")
        for path, headers in self.server.requests:
            self.assertFalse({"authorization", "cookie"} & {name.lower() for name in headers}, path)
            self.assertNotIn("access_token", path)

    def test_the_real_tool_refuses_a_changed_feed(self):
        self.publish("1.0.0", "--first")
        text = self.place("site").read_bytes()
        verify = lambda data, key=self.main_key, *more: subprocess.run(
            [self.tool, "verify", "--key", key["public"], *more], input=data, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE)
        good = verify(text)
        self.assertEqual((good.returncode, json.loads(good.stdout)["sequence"]), (0, 1))
        self.assertEqual(verify(text.replace(b"Fixes", b"Fixed")).returncode, 1)
        self.assertEqual(verify(text, self.other_key).returncode, 1)
        self.assertEqual(verify(text, self.main_key, "--seen", "1").returncode, 0)
        self.assertEqual(verify(text, self.main_key, "--seen", "2").returncode, 1)

    def test_next_releases_count_up_and_at_most_five_stay(self):
        self.publish("1.0.0", "--first")
        for count, version in enumerate(["1.1.0", "1.2.0", "1.9.0", "1.10.0", "2.0.0"], 2):
            self.publish(version)
            self.assert_same_feed(count)
        self.assertEqual(self.offered(), ["2.0.0", "1.10.0", "1.9.0", "1.2.0", "1.1.0"])

    def test_publishing_again_changes_nothing(self):
        self.publish("1.0.0", "--first")
        before, changes = self.snapshot(), self.changes()
        self.assertIn("already says this at every place", self.publish("1.0.0"))
        self.assertEqual((self.snapshot(), self.changes()), (before, changes))

    def test_installers_already_on_github_are_compared_not_uploaded(self):
        self.package("1.0.0")
        for name in (MACOS, WINDOWS):
            shutil.copy(self.root / "packages" / name.format("1.0.0"), self.root / "github/v1.0.0")
        self.publish("1.0.0", "--first")
        self.assertEqual([command[0] for command in self.changes()], ["site", "gh"])
        fetched = [path for path, _ in self.server.requests]
        for name in (MACOS, WINDOWS):
            self.assertIn(f"/github/v1.0.0/{name.format('1.0.0')}", fetched)

    def test_different_content_at_one_point_stops(self):
        self.enable_gitee()
        self.publish("1.0.0", "--first")
        before = self.place("site").read_bytes(), self.place("github").read_bytes()
        name = MACOS.format("1.1.0")
        self.server.faults[f"/gitee/v1.1.0/{name}"] = lambda body: body[:-1] + b"X"
        output = self.publish("1.1.0", ok=False)
        self.assertIn(f"gitee: {name} has SHA-256", output)
        self.assertNotIn("github: RoamKey", output)
        self.assertIn("was not changed. Users do not see 1.1.0", output)
        self.assertEqual((self.place("site").read_bytes(), self.place("github").read_bytes()), before)
        self.server.faults[f"/gitee/v1.1.0/{name}"] = lambda body: body + b"more"
        self.assertRegex(self.publish("1.1.0", ok=False), rf"gitee: {re.escape(name)} has more than \d+ bytes")
        self.server.faults.clear()
        self.publish("1.1.0")
        self.assert_same_feed(2)

    def test_a_different_file_already_on_github_is_not_overwritten(self):
        wrong = self.root / "github/v1.0.0" / WINDOWS.format("1.0.0")
        wrong.write_text("another build")
        output = self.publish("1.0.0", "--first", ok=False)
        self.assertIn(f"github: {wrong.name} has 13 bytes", output)
        self.assertEqual(wrong.read_text(), "another build")
        self.assertIsNone(self.feed())

    def test_failed_upload(self):
        flag = self.root / f"fail-{WINDOWS.format('1.0.0')}"
        flag.touch()
        output = self.publish("1.0.0", "--first", ok=False)
        self.assertIn("HTTP 502: upload failed", output)
        self.assertIn("was not changed. Users do not see 1.0.0", output)
        self.assertIsNone(self.feed())
        flag.unlink()
        self.publish("1.0.0", "--first")
        uploads = [Path(command[4]).name for command in self.changes()
                   if command[:3] == ["gh", "release", "upload"]]
        self.assertEqual(uploads.count(MACOS.format("1.0.0")), 1, "what is there is not uploaded again")

    def test_failed_gitee_upload_does_not_show_the_token(self):
        self.enable_gitee()
        self.server.faults["api"] = True
        output = self.publish("1.0.0", "--first", ok=False)
        self.assertIn("HTTP 500 refused [hidden]", output)
        self.assertNotIn(TOKEN, output)
        self.assertNotIn(urllib.parse.quote_plus(TOKEN), output)
        self.assertEqual(self.changes(), [])

    def test_a_missing_download_is_named(self):
        self.server.faults[f"/github/v1.0.0/{MACOS.format('1.0.0')}"] = 404
        self.assertIn("nothing at this address", self.publish("1.0.0", "--first", ok=False))
        self.assertIsNone(self.feed())

    def test_downloads_never_leave_https(self):
        self.server.faults[f"/github/v1.0.0/{MACOS.format('1.0.0')}"] = "http://localhost/file"
        self.assertIn("without https", self.publish("1.0.0", "--first", ok=False))
        self.assertIsNone(self.feed())

    # --- between the places ---

    def test_website_fails_before_anything_changed(self):
        self.publish("1.0.0", "--first")
        (self.root / "fail-site").touch()
        output = self.publish("1.1.0", ok=False)
        self.assertIn("ended with status 7", output)
        self.assertIn("Number 2 is not visible at any place", output)
        self.assert_same_feed(1)

    def test_one_place_only_then_continued(self):
        self.publish("1.0.0", "--first")
        flag = self.root / f"fail-{FEED}"
        flag.touch()
        output = self.publish("1.1.0", ok=False)
        self.assertIn("Number 2 is in effect at roamkey.ai, but not at github", output)
        self.assertIn("run the same command again", output)
        self.assertEqual((self.feed("site")["sequence"], self.feed("github")["sequence"]), (2, 1))
        flag.unlink()
        self.assertIn("missing at github", self.publish("1.1.0"))
        self.assert_same_feed(2)

    def test_gitee_gets_the_update_information_too(self):
        self.publish("1.0.0", "--first")
        self.enable_gitee()
        self.server.gitee_branches.remove("update-info")
        self.assertIn("no branch update-info on Gitee", self.publish("1.0.0", ok=False))
        self.assertIn("nothing there", self.run_script("verify", ok=False))
        self.server.gitee_branches.append("update-info")
        self.publish("1.0.0")
        self.publish("1.1.0")
        self.assert_same_feed(3)
        self.assertEqual(self.offered("gitee"), ["1.1.0", "1.0.0"])

        # Gitee fails before GitHub changes; continuing brings all to the same state.
        self.server.faults["contents"] = True
        output = self.publish("1.2.0", ok=False)
        self.assertIn("Gitee refused PUT", output)
        self.assertNotIn(TOKEN, output)
        self.assertEqual((self.feed("github")["sequence"], self.feed("gitee")["sequence"]), (3, 3))
        self.server.faults.clear()
        self.publish("1.2.0")
        self.assert_same_feed(4)

        # Gitee shows a replaced file only after a while.
        old = self.place("gitee").read_bytes()
        late = lambda answers: lambda body: answers.pop() if answers else body
        self.server.faults[f"/gitee/{FEED}"] = late([old, old])
        self.withdraw("1.2.0", "--wait", "10")
        self.assert_same_feed(5)
        self.server.faults[f"/gitee/{FEED}"] = late([old, old])
        writes = lambda: sum(method == "PUT" for method, _ in self.server.api_calls)
        before = writes()
        self.assertIn("missing at gitee", self.withdraw("1.2.0", "--wait", "10"))
        self.assertEqual(writes(), before, "what is there is not written again")
        self.assertEqual(self.offered("gitee"), ["1.1.0", "1.0.0"])
        self.run_script("verify")

    def test_a_cache_that_keeps_the_old_file(self):
        self.publish("1.0.0", "--first")
        old = self.place("github").read_bytes()
        self.server.faults[f"/github/update-feed/{FEED}"] = lambda _: old
        output = self.publish("1.1.0", ok=False)
        self.assertIn("still does not serve number 2", output)
        self.assertIn("in effect at roamkey.ai, but not at github", output)
        answers = [old, old]
        self.server.faults[f"/github/update-feed/{FEED}"] = lambda body: answers.pop() if answers else body
        self.publish("1.1.0", wait="10")
        self.assert_same_feed(2)

    # --- numbering ---

    def test_no_new_numbering_without_the_old_information(self):
        self.assertIn("If none was ever published, add --first", self.publish("1.0.0", ok=False))
        self.assertEqual(self.changes(), [])
        self.publish("1.0.0", "--first")
        self.assertIn("only for the very first time", self.publish("1.1.0", "--first", ok=False))

        path = f"/site/{FEED}"
        for fault in (503, lambda body: body.replace(b"Fixes", b"Fixed"), lambda _: b"<html>maintenance</html>"):
            self.server.faults[path] = fault
            for first in ([], ["--first"]):
                output = self.publish("1.1.0", *first, ok=False)
                self.assertIn("roamkey.ai could not be read", output)
                self.assertNotIn("1.1.0", self.offered("github"))
        self.server.faults.clear()
        self.publish("1.1.0")
        self.assert_same_feed(2)

    def test_the_highest_number_counts(self):
        self.publish("1.0.0", "--first")
        old = self.place("github").read_bytes()
        self.publish("1.1.0")
        self.place("site").write_bytes(old)
        self.publish("1.2.0")
        self.assert_same_feed(3)
        self.assertEqual(self.offered(), ["1.2.0", "1.1.0", "1.0.0"])

    # --- what is refused before anything happens ---

    def test_wrong_input_is_refused(self):
        def refused(expected, *args):
            self.assertIn(expected, self.publish("1.0.0", "--first", *args, ok=False))
            self.assertEqual(self.changes(), [])

        packages = self.root / "packages"
        self.package("1.0.0")
        unsigned = packages / "RoamKey-1.0.0-macos-arm64-unsigned.dmg"
        unsigned.write_text("x")
        refused("is not signed", "--macos", unsigned)
        self.package("1.0.1")
        refused("has to be named", "--macos", packages / MACOS.format("1.0.1"))
        refused("does not exist", "--macos", self.root / MACOS.format("1.0.0"))
        for notes, expected in (({"de": "x"}, "English"), ({"en": "x" * 4001}, "4001 characters"),
                                ({"en": "x", "zh-CN": "x"}, "no language zh-CN"), ({"en": 1}, "language codes")):
            (self.root / "notes.json").write_text(json.dumps(notes))
            refused(expected, "--notes", self.root / "notes.json")
        refused("not one of RELEASE_KEYS", "--key-file", self.key_file(self.other_key))
        refused("not an enabled download point: gitee", "--channel", "gitee")
        (self.root / "draft").touch()
        refused("still a draft", "--first")
        (self.root / "draft").unlink()
        self.write_keys()
        refused("no release keys yet")
        self.write_keys(self.main_key, self.reserve_key)
        del self.env["RELEASE_SITE_FEED_COMMAND"]
        refused("RELEASE_SITE_FEED_COMMAND is not set")
        shutil.rmtree(self.root / "github/v1.0.0")
        self.env["RELEASE_SITE_FEED_COMMAND"] = "false"
        output = self.run_script("publish", *self.input("1.0.0"), "--key-file", self.root / "main.key", "--first",
                                 ok=False)
        self.assertIn("has no release v1.0.0", output)

    def key_file(self, key):
        path = self.root / "another.key"
        path.write_text(key["private"])
        return path

    def test_a_version_number_is_used_once_and_only_upwards(self):
        self.publish("1.1.0", "--first")
        self.assertIn("older than a version", self.publish("1.0.0", ok=False))
        self.package("1.1.0", "another build")
        self.assertIn("different macos-arm64 installer", self.publish("1.1.0", ok=False))
        self.assert_same_feed(1)

    def test_dry_run_changes_nothing(self):
        self.enable_gitee()
        before = self.snapshot()
        output = self.publish("1.0.0", "--first", "--dry-run")
        self.assertIn(f"gitee: would upload {MACOS.format('1.0.0')}", output)
        self.assertIn("roamkey.ai: would replace", output)
        self.publish("1.0.0", "--first")
        self.publish("1.1.0")
        self.assertNotEqual(self.snapshot(), before)
        before, changes = self.snapshot(), self.changes()
        self.publish("1.2.0", "--dry-run")
        self.assertIn("Dry run", self.withdraw("1.1.0", "--dry-run"))
        self.run_script("gitee-prune", "--keep", "1", "--dry-run")
        self.assertEqual((self.snapshot(), self.changes()), (before, changes))
        self.assertFalse([call for call in self.server.api_calls if call[0] == "DELETE"])

    # --- a second download point ---

    def test_gitee_is_switched_on_and_off_in_the_configuration(self):
        self.publish("1.0.0", "--first")
        self.assertEqual(len(self.feed()["releases"][0]["packages"]["macos-arm64"]["urls"]), 1)

        self.enable_gitee()
        self.publish("1.1.0")
        self.publish("1.0.0")
        self.assert_same_feed(3)
        for release in self.feed()["releases"]:
            name = MACOS.format(release["version"])
            self.assertEqual(release["packages"]["macos-arm64"]["urls"],
                             [f"{self.address}/{point}/v{release['version']}/{name}" for point in ("github", "gitee")])
        self.assertEqual((self.root / "gitee/v1.1.0" / MACOS.format("1.1.0")).read_bytes(),
                         (self.root / "packages" / MACOS.format("1.1.0")).read_bytes())

        self.write_channels(enabled=False, repo="example/mirror")
        self.publish("1.1.0")
        self.assertNotIn("/gitee/", self.place("site").read_text())

    def test_one_release_without_gitee(self):
        self.enable_gitee()
        self.publish("1.0.0", "--first", "--channel", "github")
        self.assertNotIn("/gitee/", self.place("site").read_text())
        self.assertIn("first download point must be GitHub", self.publish("1.1.0", "--channel", "gitee", ok=False))

    def test_gitee_needs_repository_token_and_room(self):
        self.write_channels(enabled=True)
        self.assertIn("repository is not set", self.publish("1.0.0", "--first", ok=False))
        self.write_channels(enabled=True, repo="example/mirror")
        self.assertIn("RELEASE_GITEE_TOKEN is not set", self.publish("1.0.0", "--first", ok=False))
        self.enable_gitee()
        self.write_channels(enabled=True, repo="example/other")
        self.assertIn("has no repository example/other", self.publish("1.0.0", "--first", ok=False))
        self.assertIn("has no repository example/other", self.run_script("gitee-prune", "--keep", "1", ok=False))
        self.enable_gitee()
        self.server.gitee[1] = ("v0.9.0", [{"id": 1, "name": MACOS.format("0.9.0"), "size": 999_999_990}])
        self.assertIn("Free space with `gitee-prune`", self.publish("1.0.0", "--first", ok=False))
        self.assertEqual(self.changes(), [])

    def test_gitee_needs_the_tag_before_anything_is_uploaded(self):
        self.enable_gitee()
        self.server.gitee_tags += [f"v0.0.{i}" for i in range(100)]
        output = self.publish("1.0.0", "--first", gitee_tag=False, ok=False)
        self.assertIn("example/mirror has no tag v1.0.0 on Gitee; push the source", output)
        self.assertEqual((self.changes(), self.server.gitee), ([], {}))
        self.publish("1.0.0", "--first")

    def test_a_folder_as_second_download_point(self):
        content = self.write_channels()
        content["channels"][1] = {"name": "folder", "type": "directory", "enabled": True,
                                  "path": str(self.root / "folder"), "url": self.address + "/folder/v{version}/{file}"}
        (self.root / "channels.json").write_text(json.dumps(content))
        self.publish("1.0.0", "--first")
        self.assertIn(f"{self.address}/folder/v1.0.0/{MACOS.format('1.0.0')}", self.place("site").read_text())

    # --- withdrawing ---

    def test_withdraw(self):
        self.publish("1.0.0", "--first")
        self.publish("1.1.0")
        output = self.withdraw("1.1.0")
        self.assertIn("installers were not deleted", output)
        self.assert_same_feed(3)
        self.assertEqual((self.offered(), self.feed()["withdrawn"]), (["1.0.0"], ["1.1.0"]))
        self.assertTrue((self.root / "github/v1.1.0" / MACOS.format("1.1.0")).exists())
        self.assertIn("cannot be used again", self.publish("1.1.0", ok=False))
        self.withdraw("1.1.0")
        self.assert_same_feed(3)
        self.assertIn("is not offered", self.withdraw("3.0.0", ok=False))
        self.publish("1.2.0")
        self.assertEqual((self.offered(), self.feed()["withdrawn"]), (["1.2.0", "1.0.0"], ["1.1.0"]))

    def test_withdraw_continues_after_a_failure(self):
        self.publish("1.0.0", "--first")
        self.publish("1.1.0")
        flag = self.root / f"fail-{FEED}"
        flag.touch()
        output = self.withdraw("1.1.0", ok=False)
        self.assertIn("roamkey.ai: number 3, does not offer 1.1.0", output)
        self.assertIn("github: number 2, offers 1.1.0", output)
        flag.unlink()
        self.withdraw("1.1.0")
        self.assert_same_feed(3)

    def test_the_only_version_cannot_be_withdrawn(self):
        self.publish("1.0.0", "--first")
        output = self.withdraw("1.0.0", ok=False)
        self.assertIn("Publish a fixed version with a higher number first", output)
        self.assertIn("1.0.0 is offered by", output)
        self.assert_same_feed(1)

    # --- keys and secrets ---

    def test_secrets_stay_out_of_output_and_arguments(self):
        self.enable_gitee()
        output = self.publish("1.0.0", "--first") + self.publish("1.1.0") + self.withdraw("1.1.0")
        everything = output + json.dumps(self.commands())
        for secret in (self.main_key["private"], TOKEN, urllib.parse.quote_plus(TOKEN)):
            self.assertNotIn(secret, everything)
        self.assertIn("tool", {command[0] for command in self.commands()})
        self.assertNotIn(self.main_key["private"].encode(), b"".join(self.snapshot().values()))

    def test_the_reserve_key_takes_over(self):
        self.publish("1.0.0", "--first")
        self.publish("1.0.0", key="reserve.key")
        self.assert_same_feed(2)
        # keys.rs of the next version: the reserve key and a new one.
        self.write_keys(self.reserve_key, self.other_key)
        self.publish("1.1.0", key="reserve.key")
        self.assert_same_feed(3)

    @unittest.skipUnless(sys.platform == "darwin", "the keychain of macOS")
    def test_keygen_in_a_temporary_keychain(self):
        def lists():
            return [subprocess.run(["/usr/bin/security", command], stdout=subprocess.PIPE).stdout
                    for command in ("list-keychains", "default-keychain")]

        before = lists()
        keychain = self.root / "test.keychain-db"
        self.env["RELEASE_UPDATE_KEYCHAIN"] = str(keychain)
        security = lambda *args: subprocess.run(["/usr/bin/security", *args, keychain], env=self.env, check=True,
                                                stdout=subprocess.PIPE).stdout.decode().strip()
        security("create-keychain", "-p", "test")
        self.addCleanup(security, "delete-keychain")
        stored = lambda: security("find-generic-password", "-s", "RoamKey update signing key", "-w")

        self.write_keys()
        backup = self.root / "reserve-new.key"
        output = self.run_script("keygen", "--backup", backup)
        main, reserve = stored(), backup.read_text().strip()
        self.assertEqual(len(base64.b64decode(main, validate=True)), len(base64.b64decode(self.main_key["private"])))
        self.assertNotEqual(main, reserve)
        self.assertEqual(stat.S_IMODE(backup.stat().st_mode), 0o600)
        for secret in (main, reserve):
            self.assertNotIn(secret, output + json.dumps(self.commands()))
        block = output[output.index("const RELEASE_KEYS"):]
        self.assertEqual(len(re.findall(r'^    "[0-9a-f]{64}", // in ', block, re.M)), 2)
        (self.root / "keys.rs").write_text(block)

        self.assertIn("already has release keys", self.run_script("keygen", "--backup", self.root / "2.key", ok=False))
        # Without --key-file, the key from the keychain signs.
        self.package("1.0.0")
        output = self.run_script("publish", *self.input("1.0.0"), "--first")
        self.assertNotIn(main, output)
        self.assert_same_feed(1)

        # The main key is lost: the reserve key becomes the main one.
        again = ("keygen", "--from-backup", backup, "--backup", self.root / "reserve-2.key")
        self.assertIn("never overwritten", self.run_script(*again, ok=False))
        self.assertFalse((self.root / "reserve-2.key").exists())
        security("delete-generic-password", "-s", "RoamKey update signing key")
        self.assertIn("RELEASE_KEYS", self.run_script(*again))
        self.assertEqual(stored(), reserve)
        self.assertNotIn((self.root / "reserve-2.key").read_text().strip(), (main, reserve))
        self.assertEqual(lists(), before, "the keychain settings of the user stay as they were")

    @unittest.skipUnless(sys.platform == "darwin", "the keychain of macOS")
    def test_keygen_refuses_bad_places_for_the_reserve_key(self):
        self.write_keys()
        # A keychain that cannot be written to.
        self.env["RELEASE_UPDATE_KEYCHAIN"] = str(self.root / "main.key")
        self.program("security", "import sys\nsys.exit(44 if sys.argv[1] == 'find-generic-password' else 1)")
        existing = self.root / "existing.key"
        existing.write_text("mine")
        for path in (REPO / "target/reserve.key", existing, self.root / "nowhere/reserve.key"):
            output = self.run_script("keygen", "--backup", path, ok=False)
            self.assertNotIn("Writing", output)
        self.assertEqual(existing.read_text(), "mine")
        # The reserve key does not stay behind alone.
        self.assertIn("could not be stored", self.run_script("keygen", "--backup", self.root / "new.key", ok=False))
        self.assertFalse((self.root / "new.key").exists())
        self.env["RELEASE_UPDATE_KEYCHAIN"] = str(self.root / "missing.keychain-db")
        self.assertIn("does not exist", self.run_script("keygen", "--backup", self.root / "new.key", ok=False))

    # --- verify and gitee-prune ---

    def test_verify(self):
        self.enable_gitee()
        self.publish("1.0.0", "--first")
        self.publish("1.1.0")
        changes = self.changes()
        output = self.run_script("verify")
        self.assertEqual((output.count("ok   "), output.count("BAD")), (3 + 8, 0))
        path = f"/gitee/v1.0.0/{WINDOWS.format('1.0.0')}"
        self.server.faults[path] = lambda body: body.upper()
        old = self.place("github").read_bytes()
        self.publish("1.2.0")
        self.place("github").write_bytes(old)
        output = self.run_script("verify", ok=False)
        self.assertRegex(output, rf"BAD  \S+{re.escape(path)}: has SHA-256")
        self.assertRegex(output, r"BAD  github: .*has number 2, another place has 3")
        self.assertGreater(len(self.changes()), len(changes))

    def test_prune_keeps_what_is_offered(self):
        self.enable_gitee()
        self.publish("1.0.0", "--first")
        for version in ("1.1.0", "1.2.0", "1.3.0", "1.4.0", "1.5.0"):
            self.publish(version)
        self.withdraw("1.5.0")
        left = lambda: {tag for tag, files in self.server.gitee.values() if files}
        self.assertEqual(len(left()), 6)

        # Offered by one place only is still offered.
        current = self.place("github").read_bytes()
        self.server.faults[f"/github/update-feed/{FEED}"] = 503
        self.assertIn("Nothing was deleted", self.run_script("gitee-prune", "--keep", "1", ok=False))
        self.assertEqual(len(left()), 6)
        self.server.faults.clear()

        output = self.run_script("gitee-prune", "--keep", "1")
        self.assertIn(f"1.0.0: deleting {MACOS.format('1.0.0')}", output)
        self.assertIn("1.1.0: kept, still offered", output)
        self.assertIn("1.5.0: kept, one of the newest", output)
        self.assertEqual(left(), {"v1.1.0", "v1.2.0", "v1.3.0", "v1.4.0", "v1.5.0"})
        self.assertEqual(self.place("github").read_bytes(), current)
        self.run_script("verify")
        self.run_script("gitee-prune", "--keep", "0", ok=False)

    # --- agreement with the rest of the repository ---

    def test_configuration_matches_the_app(self):
        content = json.loads(CHANNELS.read_text())
        places = [entry["url"].format(repo=entry.get("repo", "")) for entry in content["feed"]]
        keys = (REPO / "roamkey/src/update/keys.rs").read_text()
        sources = re.search(r"const SOURCES: &\[&str\] = &\[(.*?)\];", keys, re.S)[1]
        self.assertEqual(places, re.findall(r'"(https://[^"]+)"', sources))
        minimum = re.search(r"^MIN_MACOS=(\S+)$", (REPO / "scripts/package-macos.sh").read_text(), re.M)[1]
        self.assertIn(f'("RoamKey-{{}}-macos-arm64.dmg", "{minimum}")', SCRIPT.read_text())


if __name__ == "__main__":
    unittest.main()
