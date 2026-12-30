#!/usr/bin/env python3
"""Offer a RoamKey version to the update check in the app, or take it back.

    scripts/release-update.py keygen --backup /Volumes/STICK/roamkey-reserve.key
    scripts/release-update.py publish --version X.Y.Z --macos RoamKey-X.Y.Z-macos-arm64.dmg \\
        --windows RoamKey-X.Y.Z-windows-x64-setup.exe --notes notes/ [--dry-run]
    scripts/release-update.py withdraw --version X.Y.Z [--dry-run]
    scripts/release-update.py verify
    scripts/release-update.py gitee-prune --keep N [--dry-run]

RoamKey reads a small signed file, the update information, from several places. A
version is offered as soon as that file lists it, so `publish` replaces the file
last: after the installers are at every download point and were downloaded again
from their public addresses and compared. RELEASING.md describes the procedure,
the environment variables and what to do when a key is lost.

scripts/packaging/update-channels.json lists the download points and those
places. Only the Python standard library is used; `python3 -I` works too.
"""

import argparse
import base64
import datetime
import hashlib
import http.client
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
FEED_NAME = "roamkey-update.json"
MAX_FEED_BYTES = 256 * 1024
MAX_RELEASES = 5
MAX_NOTE = 4000
MAX_URLS = 4
MAX_PACKAGE = 1 << 30
# Platform: file name and oldest system. MIN_MACOS in package-macos.sh is the same.
PLATFORMS = {
    "macos-arm64": ("RoamKey-{}-macos-arm64.dmg", "15.0"),
    "windows-x64": ("RoamKey-{}-windows-x64-setup.exe", "10.0"),
}
KEY_SERVICE = "RoamKey update signing key"
KEY_ACCOUNT = "roamkey-update"
# Attachments of Gitee releases.
GITEE_MAX_FILE = 100 * 1000 * 1000
GITEE_MAX_TOTAL = 1000 * 1000 * 1000
VERSION = re.compile(r"(0|[1-9]\d{0,8})\.(0|[1-9]\d{0,8})\.(0|[1-9]\d{0,8})", re.ASCII)

SECRETS = set()


class Stop(Exception):
    """Something is not as it has to be; the message says what."""


class BadFeed(Exception):
    """Update information that is not signed by a release key, or not valid."""


class Missing(Exception):
    """The address answered that there is nothing."""


class Unreachable(Exception):
    """No usable answer from the address."""


def hide(text):
    for secret in SECRETS:
        text = text.replace(secret, "[hidden]")
        text = text.replace(urllib.parse.quote_plus(secret), "[hidden]")
    return text


def say(text=""):
    print(hide(text), flush=True)


def now_utc():
    return datetime.datetime.now(datetime.timezone.utc)


def number(version):
    return tuple(int(part) for part in version.split("."))


def megabytes(size):
    return f"{size / 1e6:.1f} MB"


# --- commands ---------------------------------------------------------------


def run(args, data=None):
    """Run a command without a shell; returns (exit status, output, errors)."""
    try:
        done = subprocess.run(args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, cwd=REPO,
                              **({"stdin": subprocess.DEVNULL} if data is None else {}))
    except FileNotFoundError:
        raise Stop(f"{args[0]} was not found; install it or check the path")
    return done.returncode, done.stdout, done.stderr.decode(errors="replace").strip()


def tool(*args, data=None):
    """The signing tool, roamkey/examples/update_feed.rs."""
    path = os.environ.get("RELEASE_UPDATE_TOOL")
    command = [path] if path else ["cargo", "run", "-q", "-p", "roamkey", "--example", "update_feed", "--"]
    return run([*command, *args], data)


def tool_json(*args, data=None):
    status, out, err = tool(*args, data=data)
    if status != 0:
        raise Stop(f"the signing tool failed at `{args[0]}`: {err or 'no message'}")
    try:
        return json.loads(out)
    except ValueError:
        # Not shown: the output of `keygen` holds a private key.
        raise Stop(f"the signing tool answered `{args[0]}` with something that is not JSON")


# --- keys -------------------------------------------------------------------


def release_keys(path):
    """The public keys built into RoamKey."""
    block = re.search(r"const RELEASE_KEYS: &\[&str\] = &\[(.*?)\];", path.read_text(), re.S)
    if not block:
        raise Stop(f"RELEASE_KEYS was not found in {path}")
    return re.findall(r'"([0-9a-f]{64})"', block[1])


def keychain():
    path = os.environ.get("RELEASE_UPDATE_KEYCHAIN")
    if not path:
        _, out, _ = run(["security", "login-keychain"])
        path = out.decode().strip().strip('"')
    if not Path(path).is_file():
        # `security` would open a dialog and wait.
        raise Stop(f"the keychain {path} does not exist")
    return path


def read_keychain():
    status, out, err = run(["security", "find-generic-password", "-a", KEY_ACCOUNT, "-s", KEY_SERVICE, "-w",
                            keychain()])
    if status == 44:
        return None
    if status != 0:
        raise Stop(f"the keychain could not be read: {err}")
    return out.decode().strip()


def write_keychain(private):
    # An argument would be visible to every process on this computer, so the
    # command goes to `security -i` through standard input.
    words = ["add-generic-password", "-a", KEY_ACCOUNT, "-s", KEY_SERVICE, "-w", private, keychain()]
    if any('"' in word or "\\" in word or "\n" in word for word in words):
        raise Stop("the path of the keychain has a character that `security` cannot take")
    status, _, err = run(["security", "-i"], (" ".join(f'"{word}"' for word in words) + "\n").encode())
    if status != 0 or read_keychain() != private:
        raise Stop(f"the key could not be stored in the keychain: {err or 'reading it back gave something else'}")


def read_key_file(path):
    try:
        lines = Path(path).read_text().splitlines()
    except (OSError, UnicodeDecodeError) as error:
        raise Stop(f"the key file cannot be read: {error}")
    if not lines or not lines[0].strip():
        raise Stop(f"{path} is empty")
    return lines[0].strip()


class Signer:
    def __init__(self, options, keys):
        if options.key_file:
            private = read_key_file(options.key_file)
        else:
            private = read_keychain()
            if private is None:
                raise Stop("there is no signing key in the keychain; run `keygen` once, or name a key with --key-file")
        SECRETS.add(private)
        self.private = private
        public = tool_json("public", data=private.encode() + b"\n")
        self.id = public["id"]
        if public["public"] not in keys:
            raise Stop("this signing key is not one of RELEASE_KEYS in roamkey/src/update/keys.rs; "
                       "RoamKey would refuse what it signs")

    def sign(self, payload):
        status, out, err = tool("sign", data=self.private.encode() + b"\n" + payload.encode())
        if status != 0:
            raise Stop(f"signing failed: {err or 'no message'}")
        return out


def keygen(options):
    known = release_keys(options.keys_file)
    if options.from_backup:
        private = read_key_file(options.from_backup)
        SECRETS.add(private)
        main = dict(tool_json("public", data=private.encode() + b"\n"), private=private)
        if main["public"] not in known:
            raise Stop(f"{options.from_backup} is not one of RELEASE_KEYS in keys.rs, so installed copies refuse it")
    elif known:
        raise Stop("keys.rs already has release keys. Installed copies accept only those, so new ones would lock them "
                   "out. If the main key is lost, see RELEASING.md for --from-backup.")
    if read_keychain() is not None:
        raise Stop(f"the keychain already has an item named “{KEY_SERVICE}”; it is never overwritten")

    backup = Path(options.backup).expanduser()
    if backup.exists() or backup.is_symlink():
        raise Stop(f"{backup} already exists; it is never overwritten")
    folder = backup.parent.resolve()
    if not folder.is_dir():
        raise Stop(f"{folder} is not a folder")
    if any((parent / ".git").exists() for parent in [folder, *folder.parents]) or REPO in [folder, *folder.parents]:
        raise Stop("the reserve key must not be inside a repository; choose removable storage")

    if not options.from_backup:
        main = tool_json("keygen")
    reserve = tool_json("keygen")
    SECRETS.update([main["private"], reserve["private"]])

    say(f"Writing the reserve key to {backup}")
    handle = os.open(backup, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(handle, "w") as file:
        file.write(reserve["private"] + "\n")
        file.flush()
        os.fsync(file.fileno())
    try:
        if tool_json("public", data=(read_key_file(backup) + "\n").encode())["public"] != reserve["public"]:
            raise Stop("the reserve key reads back differently")
        say(f"Storing the main key in the keychain as “{KEY_SERVICE}”")
        write_keychain(main["private"])
    except BaseException:
        backup.unlink()
        say("The reserve key was removed again: without the main key it is of no use.")
        raise

    say(f"\nmain key     {main['public']}  (id {main['id']})")
    say(f"reserve key  {reserve['public']}  (id {reserve['id']})")
    say("\nPut this into roamkey/src/update/keys.rs and commit it. These are public keys:\n")
    say("const RELEASE_KEYS: &[&str] = &[")
    say(f'    "{main["public"]}", // in use')
    say(f'    "{reserve["public"]}", // in reserve')
    say("];")
    say(f"\nNow take the storage with {backup.name} away from this computer. Without both keys,")
    say("copies that are already installed can never be updated from within the app again.")


# --- reading public addresses -----------------------------------------------


class HttpsOnly(urllib.request.HTTPRedirectHandler):
    max_redirections = 5

    def redirect_request(self, request, fp, code, msg, headers, newurl):
        if not newurl.startswith("https://"):
            raise urllib.error.URLError("redirected to an address without https")
        return super().redirect_request(request, fp, code, msg, headers, newurl)


def fetch(url, limit):
    """Read a public address as anyone would, without credentials.

    Returns (size, SHA-256, content), reading at most one byte more than `limit`.
    Content is only kept when it is as small as update information.
    """
    opener = urllib.request.build_opener(HttpsOnly)
    request = urllib.request.Request(url, headers={"User-Agent": "RoamKey", "Cache-Control": "no-cache"})
    for attempt in range(3):
        if attempt:
            time.sleep(attempt)
        try:
            with opener.open(request, timeout=30) as response:
                digest, size, kept = hashlib.sha256(), 0, []
                while size <= limit:
                    block = response.read(min(1 << 20, limit + 1 - size))
                    if not block:
                        break
                    size += len(block)
                    digest.update(block)
                    if limit <= MAX_FEED_BYTES:
                        kept.append(block)
                length = response.headers.get("Content-Length", "")
                if size <= limit and length.isdigit() and size < int(length):
                    raise http.client.IncompleteRead(b"", int(length) - size)
                return size, digest.hexdigest(), b"".join(kept)
        except urllib.error.HTTPError as error:
            error.close()
            if error.code in (404, 410):
                raise Missing("there is nothing at this address")
            problem = f"HTTP {error.code}"
        except http.client.IncompleteRead:
            problem = "the connection ended early"
        # HTTPException is not an OSError.
        except (OSError, http.client.HTTPException) as error:
            problem = str(getattr(error, "reason", error))
    raise Unreachable(problem)


def compare(url, package, wait=0):
    """What is wrong with the file at `url`, or None. A new file may take a moment to appear."""
    deadline = time.monotonic() + wait
    while True:
        try:
            size, digest, _ = fetch(url, package["size"])
            break
        except Missing as problem:
            if time.monotonic() >= deadline:
                return str(problem)
            pause(deadline)
        except Unreachable as problem:
            return f"cannot be downloaded: {problem}"
    if size != package["size"]:
        more = "more than " if size > package["size"] else ""
        return f"has {more}{min(size, package['size'])} bytes instead of {package['size']}"
    if digest != package["sha256"]:
        return f"has SHA-256 {digest} instead of {package['sha256']}"
    return None


def pause(deadline):
    time.sleep(max(0.05, min(10, deadline - time.monotonic())))


# --- download points --------------------------------------------------------


def github_release(repo, tag):
    """The GitHub release of a tag as a dictionary, or None."""
    status, out, err = run(["gh", "release", "view", tag, "--repo", repo, "--json", "isDraft,isPrerelease,assets"])
    if status == 0:
        return json.loads(out)
    if "release not found" in err:
        return None
    raise Stop(f"gh could not look up release {tag} of {repo}: {err}")


def gh(*args):
    status, _, err = run(["gh", *args])
    if status != 0:
        raise Stop(f"`gh {args[0]} {args[1]}` failed: {err}")


class Channel:
    """A place that holds the installers."""

    def __init__(self, entry):
        self.name = entry["name"]
        self.enabled = entry["enabled"]
        self.repo = entry.get("repo", "")
        self.template = entry["url"]
        self.entry = entry

    def url(self, version, file):
        return self.template.format(repo=self.repo, version=version, file=file)

    def check(self):
        """Before anything else: is what this channel needs there?"""

    def present(self, version):
        """Names of the files of this version; None if the release has to be made first."""
        raise NotImplementedError

    def upload(self, version, paths):
        raise NotImplementedError


class GitHubChannel(Channel):
    def present(self, version):
        release = github_release(self.repo, f"v{version}")
        if release is None:
            raise Stop(f"{self.repo} has no release v{version} on GitHub; push the tag and create the release first")
        if release["isDraft"]:
            raise Stop(f"release v{version} on GitHub is still a draft, so nobody can download from it")
        return {asset["name"] for asset in release["assets"]}

    def upload(self, version, paths):
        for path in paths:
            say(f"Uploading {path.name} to release v{version} of {self.repo} on GitHub")
            gh("release", "upload", f"v{version}", str(path), "--repo", self.repo)


class DirectoryChannel(Channel):
    """A local folder, for tests."""

    def folder(self, version):
        return Path(self.entry["path"]) / f"v{version}"

    def present(self, version):
        folder = self.folder(version)
        return {path.name for path in folder.iterdir()} if folder.is_dir() else None

    def upload(self, version, paths):
        self.folder(version).mkdir(parents=True, exist_ok=True)
        for path in paths:
            say(f"Copying {path.name} to {self.folder(version)}")
            shutil.copyfile(path, self.folder(version) / path.name)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """The API never redirects; following one could hand the token to someone else."""

    def redirect_request(self, *_):
        return None


class GiteeApi:
    """What the download point and the place of the update information share."""

    def check_access(self):
        if not re.fullmatch(r"[\w.-]+/[\w.-]+", self.repo):
            raise Stop("the Gitee repository is not set; fill in `repo` in update-channels.json")
        if not GITEE_TOKEN:
            raise Stop("RELEASE_GITEE_TOKEN is not set; Gitee needs a personal access token")
        if self.call("GET", "") is None:
            raise Stop(f"Gitee has no repository {self.repo}; check `repo` in update-channels.json")

    def call(self, method, path, fields=None, file=None):
        """One API request; returns the decoded answer, None for “not found”."""
        fields = dict(fields or {}, access_token=GITEE_TOKEN)
        url = f"{self.entry['api']}/repos/{self.repo}{path}"
        headers, data = {"User-Agent": "RoamKey"}, None
        if method not in ("POST", "PUT"):
            url += "?" + urllib.parse.urlencode(fields)
        elif file is None:
            data = urllib.parse.urlencode(fields).encode()
        else:
            mark = uuid.uuid4().hex
            headers["Content-Type"] = f"multipart/form-data; boundary={mark}"
            parts = [f'--{mark}\r\nContent-Disposition: form-data; name="{key}"\r\n\r\n{value}\r\n'.encode()
                     for key, value in fields.items()]
            parts += [f'--{mark}\r\nContent-Disposition: form-data; name="file"; filename="{file.name}"\r\n'
                      "Content-Type: application/octet-stream\r\n\r\n".encode(),
                      file.read_bytes(), f"\r\n--{mark}--\r\n".encode()]
            data = b"".join(parts)
        request = urllib.request.Request(url, data=data, headers=headers, method=method)
        try:
            with urllib.request.build_opener(NoRedirect).open(request, timeout=120) as response:
                body = response.read()
            return json.loads(body) if body else {}
        except urllib.error.HTTPError as error:
            answer = error.read(500).decode(errors="replace")
            if error.code == 404 and method == "GET":
                return None
            raise Stop(f"Gitee refused {method} {path}: HTTP {error.code} {answer}")
        except (OSError, http.client.HTTPException, ValueError) as error:
            raise Stop(f"Gitee did not answer {method} {path} properly: {getattr(error, 'reason', error)}")

    def pages(self, path):
        page = 1
        while True:
            found = self.call("GET", path, {"per_page": 100, "page": page}) or []
            yield from found
            if len(found) < 100:
                return
            page += 1


class GiteeChannel(GiteeApi, Channel):
    def __init__(self, entry):
        super().__init__(entry)
        self.releases = None

    def check(self):
        self.check_access()

    def stock(self):
        """Every release with its attachments: [(tag, release id, [attachment])]."""
        if self.releases is None:
            self.releases = [(release["tag_name"], release["id"],
                              list(self.pages(f"/releases/{release['id']}/attach_files")))
                             for release in self.pages("/releases")]
        return self.releases

    def used(self):
        return sum(file["size"] for _, _, files in self.stock() for file in files)

    def present(self, version):
        for tag, _, files in self.stock():
            if tag == f"v{version}":
                return {file["name"] for file in files}
        # Gitee would make a missing tag itself, from whatever its branch has.
        if not any(tag["name"] == f"v{version}" for tag in self.pages("/tags")):
            raise Stop(f"{self.repo} has no tag v{version} on Gitee; push the source and the tag there first")
        return None

    def room(self, paths):
        for path in paths:
            if path.stat().st_size > GITEE_MAX_FILE:
                raise Stop(f"{path.name} is larger than {megabytes(GITEE_MAX_FILE)}, the most Gitee takes for one file")
        needed = sum(path.stat().st_size for path in paths)
        if self.used() + needed > GITEE_MAX_TOTAL:
            raise Stop(f"Gitee has {megabytes(self.used())} of attachments; {megabytes(needed)} more would exceed the "
                       f"limit of {megabytes(GITEE_MAX_TOTAL)}. Free space with `gitee-prune`.")

    def upload(self, version, paths):
        tag = f"v{version}"
        release = next((id for name, id, _ in self.stock() if name == tag), None)
        if release is None:
            say(f"Creating release {tag} of {self.repo} on Gitee")
            made = self.call("POST", "/releases", {
                "tag_name": tag, "name": f"RoamKey {version}", "prerelease": "false",
                "body": f"Installers of RoamKey {version}, the same files as on GitHub.",
                "target_commitish": self.entry["branch"]})
            if not isinstance(made, dict) or "id" not in made:
                raise Stop("Gitee did not confirm the new release")
            release = made["id"]
        for path in paths:
            say(f"Uploading {path.name} to release {tag} of {self.repo} on Gitee")
            self.call("POST", f"/releases/{release}/attach_files", file=path)


# --- the places of the update information -----------------------------------


class Place:
    def __init__(self, entry):
        self.name = entry["name"]
        self.url = entry["url"].format(repo=entry.get("repo", ""))
        self.entry = entry

    def check(self, dry_run):
        pass

    def put(self, path):
        raise NotImplementedError


class GitHubPlace(Place):
    def check(self, dry_run):
        self.release = github_release(self.entry["repo"], self.entry["tag"])
        if self.release and (self.release["isDraft"] or not self.release["isPrerelease"]):
            raise Stop(f"release {self.entry['tag']} on GitHub must be a published pre-release; otherwise GitHub may "
                       "show it as the latest version. Correct that on GitHub.")

    def put(self, path):
        repo, tag = self.entry["repo"], self.entry["tag"]
        if self.release is None:
            say(f"Creating the pre-release {tag} of {repo} on GitHub with {path.name}")
            gh("release", "create", tag, str(path), "--repo", repo, "--prerelease", "--latest=false",
               "--title", "Update information",
               "--notes", "RoamKey reads this file to find new versions. Get the installers from the latest release.")
        else:
            say(f"Replacing {path.name} in release {tag} of {repo} on GitHub")
            gh("release", "upload", tag, str(path), "--repo", repo, "--clobber")


class GiteePlace(GiteeApi, Place):
    """A file on a branch of its own: replacing it is one step, so it is never missing in between."""

    def __init__(self, entry):
        super().__init__(entry)
        self.repo, self.branch = entry["repo"], entry["branch"]

    def check(self, dry_run):
        self.check_access()
        if not any(branch["name"] == self.branch for branch in self.pages("/branches")):
            raise Stop(f"{self.repo} has no branch {self.branch} on Gitee; see “The copy on Gitee” in RELEASING.md")

    def put(self, path):
        say(f"Replacing {path.name} on branch {self.branch} of {self.repo} on Gitee")
        # An empty list means that the file does not exist.
        old = self.call("GET", f"/contents/{path.name}", {"ref": self.branch})
        if old and base64.b64decode(old["content"]) == path.read_bytes():
            # Put there by a run that ended before the public address showed it.
            return
        fields = {"content": base64.b64encode(path.read_bytes()).decode(), "branch": self.branch,
                  "message": "Replace the update information"}
        if old:
            self.call("PUT", f"/contents/{path.name}", dict(fields, sha=old["sha"]))
        else:
            self.call("POST", f"/contents/{path.name}", fields)


class CommandPlace(Place):
    def check(self, dry_run):
        self.command = shlex.split(os.environ.get(self.entry["command"], ""))
        if not self.command:
            problem = (f"{self.entry['command']} is not set. It names the command that puts the file given as its last "
                       f"argument at {self.url}; see RELEASING.md.")
            if not dry_run:
                raise Stop(problem)
            say(f"Note: {problem}")

    def put(self, path):
        say(f"Running {self.entry['command']} to replace {self.url}")
        try:
            status = subprocess.run([*self.command, str(path)], cwd=REPO).returncode
        except OSError as error:
            raise Stop(f"{self.entry['command']} could not be started: {error}")
        if status != 0:
            raise Stop(f"{self.entry['command']} ended with status {status}")


class Found:
    """What a place serves at the moment."""

    def __init__(self, place, keys):
        self.place, self.text, self.payload, self.problem = place, None, None, None
        try:
            size, _, text = fetch(place.url, MAX_FEED_BYTES)
            if size > MAX_FEED_BYTES:
                raise BadFeed("larger than 256 KiB")
            self.payload = open_feed(text, keys)
            self.text = text
        except Missing:
            pass
        except (Unreachable, BadFeed) as problem:
            self.problem = str(problem)

    def offers(self, version):
        return self.payload is not None and version in listed(self.payload)


def listed(payload):
    return [release["version"] for release in payload["releases"]]


def open_feed(text, keys, seen=0):
    """Check update information with the code RoamKey itself uses, then return its content."""
    arguments = [word for key in keys for word in ("--key", key)]
    status, out, err = tool("verify", *arguments, "--seen", str(seen), data=text)
    if status == 1:
        raise BadFeed(err or "refused by the signing tool")
    if status != 0:
        raise Stop(f"the signing tool failed at `verify`: {err}")
    payload = json.loads(json.loads(text)["payload"])
    if json.loads(out)["sequence"] != payload["sequence"]:
        raise Stop("the signing tool and this script read different sequence numbers")
    payload.setdefault("withdrawn", [])
    return payload


# --- configuration ----------------------------------------------------------


CHANNELS = {"github": GitHubChannel, "gitee": GiteeChannel, "directory": DirectoryChannel}
PLACES = {"github": GitHubPlace, "gitee": GiteePlace, "command": CommandPlace}


class Config:
    def __init__(self, path):
        try:
            content = json.loads(path.read_text())
            self.page = content["page"]
            self.channels = [CHANNELS[entry["type"]](entry) for entry in content["channels"]]
            # GitHub last: its step is short and rarely fails. When the command
            # for the website fails, no place has changed yet.
            self.places = [PLACES[entry["type"]](entry)
                           for entry in sorted(content["feed"], key=lambda entry: entry["type"] == "github")]
        except (OSError, ValueError, KeyError, TypeError) as error:
            raise Stop(f"{path} is not usable: {error!r}")
        for url in [self.page, *(c.template for c in self.channels), *(p.url for p in self.places),
                    *(c.entry["api"] for c in self.channels if "api" in c.entry)]:
            if not url.startswith("https://"):
                raise Stop(f"{path}: {url} does not start with https://")
        for channel in self.channels:
            if not isinstance(channel.enabled, bool):
                raise Stop(f"{path}: `enabled` of {channel.name} must be true or false")
        names = [channel.name for channel in self.channels]
        if len(set(names)) != len(names) or not self.places:
            raise Stop(f"{path}: download points need different names, and `feed` at least one place")

    def chosen(self, names):
        """The download points to use, GitHub first."""
        enabled = [channel for channel in self.channels if channel.enabled]
        unknown = set(names or []) - {channel.name for channel in enabled}
        if unknown:
            raise Stop(f"not an enabled download point: {', '.join(sorted(unknown))}")
        chosen = [channel for channel in enabled if not names or channel.name in names]
        if not chosen or not isinstance(chosen[0], GitHubChannel) or len(chosen) > MAX_URLS:
            raise Stop(f"the first download point must be GitHub, and there can be at most {MAX_URLS}")
        return chosen


# --- changing the update information ----------------------------------------


class Change:
    """One `publish` or `withdraw`, and what is known about its effect."""

    def __init__(self, options):
        self.options = options
        self.version = options.version
        self.config = Config(options.channels_file)
        self.keys = release_keys(options.keys_file)
        if not self.keys:
            raise Stop("keys.rs has no release keys yet; run `keygen` and put them in")
        self.found = None
        self.replacing = False

    def read_current(self, first=False):
        """The information in effect: what the place with the highest number serves."""
        say("Reading the update information in effect")
        self.found = [Found(place, self.keys) for place in self.config.places]
        for found in self.found:
            say(f"  {self.describe(found)}")
        broken = [found.place.name for found in self.found if found.problem]
        if broken:
            raise Stop(f"the information at {', '.join(broken)} could not be read, so the last sequence number is not "
                       "certain. RoamKey ignores information with a lower number than it has seen; try again later.")
        current = [found for found in self.found if found.payload]
        if not current:
            if first:
                return None
            raise Stop("no place has update information. If none was ever published, add --first. Otherwise put the "
                       "last published file back first; starting again at 1 would be ignored by installed copies.")
        if first:
            raise Stop("--first is only for the very first time, and there is update information already")
        best = max(current, key=lambda found: found.payload["sequence"])
        for found in current:
            if found.payload["sequence"] == best.payload["sequence"] and found.text != best.text:
                raise Stop("the places serve different information with the same sequence number; compare the files "
                           "and put the right one at every place before continuing")
        return best

    def describe(self, found):
        if found.problem:
            return f"{found.place.name}: cannot be read ({found.problem})"
        if found.payload is None:
            return f"{found.place.name}: nothing there"
        offer = "offers" if found.offers(self.version) else "does not offer"
        return f"{found.place.name}: number {found.payload['sequence']}, {offer} {self.version}"

    def settle(self, signer, base, releases, withdrawn):
        """Prepare the new content, or none if `base` says it already and only has to be copied."""
        if base and releases == base.payload["releases"] and withdrawn == base.payload["withdrawn"] and signer.id in [
                signature["key"] for signature in json.loads(base.text)["signatures"]]:
            self.payload = None
            self.sequence = base.payload["sequence"]
            behind = [found.place.name for found in self.found if found.text != base.text]
            say(f"Number {self.sequence} already says this" + (f"; it is missing at {', '.join(behind)}" if behind else
                                                                " at every place"))
            return
        self.sequence = base.payload["sequence"] + 1 if base else 1
        self.payload = json.dumps({
            "sequence": self.sequence,
            "published": now_utc().strftime("%Y-%m-%dT%H:%M:%SZ"),
            "releases": releases,
            "withdrawn": withdrawn,
        }, ensure_ascii=False)
        # The signature and the frame around the payload take less than 1000 bytes.
        if len(json.dumps(self.payload, ensure_ascii=False).encode()) + 1000 > MAX_FEED_BYTES:
            raise Stop("the update information would exceed 256 KiB; shorten the notes")
        say(f"New update information, number {self.sequence}: offers {', '.join(r['version'] for r in releases)}"
            + (f"; withdrawn {', '.join(withdrawn)}" if withdrawn else ""))

    def preview(self, base):
        for found in self.found:
            if self.payload is not None or found.text != base.text:
                say(f"{found.place.name}: would replace {found.place.url}")
        say("Dry run: nothing was changed.")

    def replace(self, signer, base):
        """Sign, replace at each place, and check each from its public address."""
        if self.payload is None:
            text = base.text
        else:
            text = signer.sign(self.payload)
            try:
                if json.loads(text)["payload"] != self.payload:
                    raise Stop("the signing tool changed the content")
                open_feed(text, self.keys, base.payload["sequence"] if base else 0)
            except (BadFeed, ValueError) as problem:
                raise Stop(f"the signed information does not pass RoamKey's own check: {problem}")
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / FEED_NAME
            path.write_bytes(text)
            for found in self.found:
                if found.text == text:
                    continue
                self.replacing = True
                found.place.put(path)
                self.confirm(found.place, text)
        say(f"Number {self.sequence} is in effect at every place.")

    def confirm(self, place, text):
        deadline = time.monotonic() + self.options.wait
        while True:
            now = Found(place, self.keys)
            if now.text == text:
                say(f"  {self.describe(now)}")
                return
            if time.monotonic() >= deadline:
                raise Stop(f"{place.url} still does not serve number {self.sequence} after {self.options.wait:g} "
                           "seconds. A cache may be holding the old file.")
            pause(deadline)

    def outcome(self):
        """What users see now, after this run stopped early."""
        version = self.version
        if not self.replacing:
            offering = [found.place.name for found in self.found or [] if found.offers(version)]
            if offering:
                return f"The update information was not changed. {version} is offered by {', '.join(offering)}."
            if self.found is None or any(found.problem for found in self.found):
                return "The update information was not changed."
            return f"The update information was not changed. Users do not see {version}."
        now = [Found(found.place, self.keys) for found in self.found]
        new = [found.place.name for found in now if found.payload and found.payload["sequence"] == self.sequence]
        old = [found.place.name for found in now if found.place.name not in new]
        lines = ["What the places serve now:", *(f"  {self.describe(found)}" for found in now)]
        if not old:
            lines.append(f"Number {self.sequence} is in effect at every place after all.")
        elif new:
            lines.append(f"Number {self.sequence} is in effect at {', '.join(new)}, but not at {', '.join(old)}. "
                         "RoamKey takes the first answer, so some users get the new information and some do not.")
        else:
            lines.append(f"Number {self.sequence} is not visible at any place yet.")
        lines.append("To continue, run the same command again; it only does what is missing.")
        return "\n".join(lines)


def package_facts(version, files):
    packages = {}
    for platform, path in files.items():
        name = PLATFORMS[platform][0].format(version)
        if "unsigned" in path.name:
            raise Stop(f"{path.name} is not signed; RoamKey would refuse to install it")
        if path.name != name:
            raise Stop(f"the {platform} installer of {version} has to be named {name}, not {path.name}")
        if not path.is_file():
            raise Stop(f"{path} does not exist")
        digest, size = hashlib.sha256(), 0
        with path.open("rb") as file:
            for block in iter(lambda: file.read(1 << 20), b""):
                digest.update(block)
                size += len(block)
        if not 0 < size <= MAX_PACKAGE:
            raise Stop(f"{path.name} has {size} bytes")
        packages[platform] = {"name": name, "size": size, "sha256": digest.hexdigest(),
                              "min_os": PLATFORMS[platform][1]}
    return packages


def read_notes(path):
    """Notes by language: a JSON file, or a folder with one <language>.md or .txt each."""
    try:
        if path.is_dir():
            files = sorted(file for file in path.iterdir() if file.suffix in (".md", ".txt"))
            if len({file.stem for file in files}) != len(files):
                raise Stop(f"{path} has two files for the same language")
            notes = {file.stem: file.read_text(encoding="utf-8") for file in files}
        else:
            notes = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Stop(f"the notes cannot be read: {error}")
    if not isinstance(notes, dict) or not all(isinstance(text, str) for text in notes.values()):
        raise Stop("the notes have to map language codes to texts")
    notes = {language: text.strip() for language, text in notes.items()}
    languages = {folder.name for folder in (REPO / "roamkey-i18n/locales").iterdir() if folder.is_dir()}
    if set(notes) - languages:
        raise Stop(f"RoamKey has no language {', '.join(sorted(set(notes) - languages))}; "
                   f"it has {', '.join(sorted(languages))}")
    if not notes.get("en"):
        raise Stop("the notes need an English text (en)")
    for language, text in notes.items():
        if not text or len(text) > MAX_NOTE:
            raise Stop(f"the notes in {language} have {len(text)} characters; 1 to {MAX_NOTE} are possible")
    if languages - set(notes):
        say(f"No notes in {', '.join(sorted(languages - set(notes)))}; those users see the English text")
    return notes


def publish(change):
    options, version = change.options, change.version
    files = {"macos-arm64": options.macos, "windows-x64": options.windows}
    packages = package_facts(version, files)
    notes = read_notes(options.notes)
    channels = change.config.chosen(options.channel)
    for part in channels:
        part.check()
    for place in change.config.places:
        place.check(options.dry_run)
    signer = Signer(options, change.keys)
    missing = {}
    for channel in channels:
        present = channel.present(version)
        missing[channel.name] = [path for path in files.values() if path.name not in (present or ())]
        if isinstance(channel, GiteeChannel):
            channel.room(missing[channel.name])

    base = change.read_current(options.first)
    old, withdrawn = (base.payload["releases"], base.payload["withdrawn"]) if base else ([], [])
    if version in withdrawn:
        raise Stop(f"{version} was withdrawn; its number cannot be used again")
    before = next((release for release in old if release["version"] == version), None)
    if before:
        for platform, package in packages.items():
            if before["packages"].get(platform, {}).get("sha256") != package["sha256"]:
                raise Stop(f"{version} is already offered with a different {platform} installer. "
                           "Never reuse a version number; build a new version.")
    elif old and number(version) < max(map(number, listed(base.payload))):
        raise Stop(f"{version} is older than a version that is already offered")

    for package in packages.values():
        package["urls"] = [channel.url(version, package["name"]) for channel in channels]
    entry = {
        "version": version,
        "published": before["published"] if before else now_utc().strftime("%Y-%m-%d"),
        "notes": notes,
        "page": change.config.page.format(version=version),
        "packages": packages,
    }
    others = [without_disabled(release, change.config) for release in old if release["version"] != version]
    releases = sorted([entry, *others], key=lambda release: number(release["version"]), reverse=True)[:MAX_RELEASES]
    change.settle(signer, base, releases, withdrawn)

    if options.dry_run:
        for channel in channels:
            for path in files.values():
                act = "would upload" if path in missing[channel.name] else "already has, would compare"
                say(f"{channel.name}: {act} {path.name}")
        change.preview(base)
        return

    for channel in channels:
        for path in files.values():
            if path not in missing[channel.name]:
                say(f"{channel.name} already has {path.name}; it is compared below")
        if missing[channel.name]:
            channel.upload(version, missing[channel.name])

    problems = []
    for channel in channels:
        for package in packages.values():
            url = channel.url(version, package["name"])
            say(f"Downloading {url}")
            problem = compare(url, package, options.wait)
            say(f"  {problem or 'the same as the local file'}")
            if problem:
                problems.append(f"{channel.name}: {package['name']} {problem}")
    if problems:
        raise Stop("a download point does not have the same installers:\n  " + "\n  ".join(problems)
                   + "\nNothing is overwritten automatically. Find out why, delete the wrong or incomplete file "
                     "there by hand, and run the same command again.")
    change.replace(signer, base)
    say(f"RoamKey {version} is published.")


def without_disabled(release, config):
    """A release carried over, without the addresses of download points that were switched off."""
    release = json.loads(json.dumps(release))
    for package in release["packages"].values():
        off = {channel.url(release["version"], package["name"]) for channel in config.channels if not channel.enabled}
        package["urls"] = [url for url in package["urls"] if url not in off] or package["urls"]
    return release


def withdraw(change):
    options, version = change.options, change.version
    for place in change.config.places:
        place.check(options.dry_run)
    signer = Signer(options, change.keys)
    base = change.read_current()
    old, withdrawn = base.payload["releases"], base.payload["withdrawn"]
    if version not in withdrawn:
        if version not in listed(base.payload):
            raise Stop(f"{version} is not offered; the update information lists {', '.join(listed(base.payload))}")
        withdrawn = [*withdrawn, version]
    releases = [release for release in old if release["version"] != version]
    if not releases:
        raise Stop(f"{version} is the only version offered, and the update information must list at least one. "
                   "Publish a fixed version with a higher number first; users are then offered that one. "
                   f"After that, withdraw {version}.")
    change.settle(signer, base, releases, withdrawn)
    if options.dry_run:
        change.preview(base)
        return
    change.replace(signer, base)
    say(f"RoamKey {version} is withdrawn. Its installers were not deleted.")


# --- looking and cleaning up ------------------------------------------------


def verify(options):
    config, keys = Config(options.channels_file), release_keys(options.keys_file)
    if not keys:
        raise Stop("keys.rs has no release keys yet, so there is nothing to compare with")
    good = True

    def result(problem, what):
        nonlocal good
        good = good and problem is None
        say(f"{'ok ' if problem is None else 'BAD'}  {what}" + (f": {problem}" if problem else ""))

    found = [Found(place, keys) for place in config.places]
    numbers = [each.payload["sequence"] for each in found if each.payload]
    packages = {}
    for each in found:
        what = f"{each.place.name}: {each.place.url}"
        if each.payload is None:
            result(each.problem or "nothing there", what)
            continue
        same = each.payload["sequence"] == max(numbers)
        result(None if same else f"has number {each.payload['sequence']}, another place has {max(numbers)}",
               f"{what} (number {each.payload['sequence']}, offers {', '.join(listed(each.payload))}"
               + (f", withdrawn {', '.join(each.payload['withdrawn'])}" if each.payload["withdrawn"] else "") + ")")
        for release in each.payload["releases"]:
            for package in release["packages"].values():
                for url in package["urls"]:
                    packages[url, package["size"], package["sha256"]] = package
    if len({each.text for each in found if each.payload and each.payload["sequence"] == max(numbers)}) > 1:
        result("different content with the same number", "the places")
    for (url, _, _), package in packages.items():
        result(compare(url, package), url)
    if not good:
        raise Stop("not everything is as it should be; see the lines marked BAD")


def gitee_prune(options):
    if options.keep < 1:
        raise Stop("--keep needs at least 1")
    config, keys = Config(options.channels_file), release_keys(options.keys_file)
    gitee = next((channel for channel in config.channels if isinstance(channel, GiteeChannel)), None)
    if gitee is None:
        raise Stop("update-channels.json has no Gitee download point")
    gitee.check()
    found = [Found(place, keys) for place in config.places]
    unknown = [f"{each.place.name}: {each.problem or 'nothing there'}" for each in found if not each.payload]
    if unknown:
        # Without knowing what is offered, any deletion could break an update.
        raise Stop(f"the update information cannot be read at every place ({'; '.join(unknown)}). Nothing was deleted.")
    offered = {version for each in found for version in listed(each.payload)}
    stock = {tag[1:]: (id, files) for tag, id, files in gitee.stock() if tag[:1] == "v" and VERSION.fullmatch(tag[1:])}
    newest = sorted(stock, key=number, reverse=True)
    say(f"Gitee has {megabytes(gitee.used())} of attachments; the limit is {megabytes(GITEE_MAX_TOTAL)}")
    freed = 0
    for index, version in enumerate(newest):
        id, files = stock[version]
        names = {name.format(version) for name, _ in PLATFORMS.values()}
        files = [file for file in files if file["name"] in names]
        if version in offered or index < options.keep:
            say(f"{version}: kept, {'still offered to users' if version in offered else 'one of the newest'}")
            continue
        for file in files:
            act = "would delete" if options.dry_run else "deleting"
            say(f"{version}: {act} {file['name']} ({megabytes(file['size'])})")
            if not options.dry_run:
                gitee.call("DELETE", f"/releases/{id}/attach_files/{file['id']}")
            freed += file["size"]
    say(f"{'Dry run: nothing was deleted; this would free' if options.dry_run else 'Freed'} {megabytes(freed)}")


# --- command line -----------------------------------------------------------


def version_argument(text):
    if not VERSION.fullmatch(text):
        raise argparse.ArgumentTypeError("a version is three numbers, such as 0.20.0")
    return text


def arguments():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--channels-file", type=Path, default=REPO / "scripts/packaging/update-channels.json",
                        help="download points and places (default: scripts/packaging/update-channels.json)")
    parser.add_argument("--keys-file", type=Path, default=REPO / "roamkey/src/update/keys.rs",
                        help="source file with the public keys (default: roamkey/src/update/keys.rs)")
    commands = parser.add_subparsers(dest="command", required=True)

    command = commands.add_parser("keygen", help="make the main and the reserve key, once")
    command.add_argument("--backup", required=True, help="new file for the reserve key, on removable storage")
    command.add_argument("--from-backup", help="the main key is lost: make this reserve key the main one")

    for name, text in [("publish", "upload the installers and offer the version"),
                       ("withdraw", "stop offering a version")]:
        command = commands.add_parser(name, help=text)
        command.add_argument("--version", required=True, type=version_argument)
        command.add_argument("--key-file", help="sign with this key instead of the one in the keychain")
        command.add_argument("--wait", type=float, default=300,
                             help="seconds to wait until a new file is visible to the public (default: 300)")
        command.add_argument("--dry-run", action="store_true", help="only look and say what would happen")
        if name == "publish":
            command.add_argument("--macos", required=True, type=Path, help="the signed DMG")
            command.add_argument("--windows", required=True, type=Path, help="the signed installer")
            command.add_argument("--notes", required=True, type=Path,
                                 help="folder with <language>.md files, or a JSON file: language code to text")
            command.add_argument("--channel", action="append", help="use only this enabled download point (repeatable)")
            command.add_argument("--first", action="store_true", help="no update information was ever published")

    commands.add_parser("verify", help="check everything that is public; changes nothing")
    command = commands.add_parser("gitee-prune", help="delete old installers from Gitee")
    command.add_argument("--keep", type=int, required=True, help="how many of the newest versions to keep")
    command.add_argument("--dry-run", action="store_true")
    return parser.parse_args()


def main():
    options = arguments()
    change = None
    try:
        if options.command in ("publish", "withdraw"):
            change = Change(options)
            (publish if options.command == "publish" else withdraw)(change)
        else:
            {"keygen": keygen, "verify": verify, "gitee-prune": gitee_prune}[options.command](options)
    except (Stop, KeyboardInterrupt, OSError, ValueError, KeyError) as problem:
        expected = isinstance(problem, (Stop, OSError))
        say(f"\nStopped: {problem if expected else repr(problem)}")
        if change:
            try:
                say(change.outcome())
            except Stop as problem:
                say(f"What users see now could not be checked: {problem}\nRun `verify` to find out.")
        elif options.command in ("publish", "withdraw"):
            say("The update information was not changed.")
        return 1
    return 0


# Taken out of the environment so that no command started from here inherits it.
GITEE_TOKEN = os.environ.pop("RELEASE_GITEE_TOKEN", "")
if GITEE_TOKEN:
    SECRETS.add(GITEE_TOKEN)

if __name__ == "__main__":
    sys.exit(main())
