"""Download the GTK runtime libraries that ship inside the installers.

  gtk_libs.py macos <cache> <formula>...   Homebrew bottles built for macOS 15
  gtk_libs.py windows <cache>              MSYS2 (ucrt64) packages

Every download is checked against the SHA-256 published by its package index.
Results: <cache>/x (macOS), <cache>/root/ucrt64 and <cache>/packages.txt (Windows).
Delete the cache directory to pick up newer library versions.
"""

import concurrent.futures
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import urllib.parse

MACOS_BOTTLE = "arm64_sequoia"
MSYS2 = "https://repo.msys2.org/mingw/ucrt64/"
PREFIX = "mingw-w64-ucrt-x86_64-"
WINDOWS_ROOTS = ["gtk4", "libadwaita", "librsvg"]
# Build-time only dependencies.
WINDOWS_SKIP = {PREFIX + "python", PREFIX + "glib2-devel"}


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def fetch(url, path, digest=None, headers=()):
    if not os.path.exists(path) or (digest and sha256(path) != digest):
        args = ["curl", "-fsSL", "--retry", "3", "-o", path + ".part"]
        for h in headers:
            args += ["-H", h]
        subprocess.run([*args, url], check=True)
        os.replace(path + ".part", path)
    if digest and sha256(path) != digest:
        raise SystemExit(f"checksum mismatch: {url}")


def in_parallel(fn, items):
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        return list(pool.map(fn, items))


def macos(cache, formulae):
    os.makedirs(f"{cache}/dl", exist_ok=True)
    # Start empty, or files of an older version could be picked up.
    shutil.rmtree(f"{cache}/x", ignore_errors=True)
    os.makedirs(f"{cache}/x")

    def one(name):
        index = f"{cache}/dl/{name}.json"
        fetch(f"https://formulae.brew.sh/api/formula/{name}.json", index)
        with open(index) as f:
            files = json.load(f)["bottle"]["stable"]["files"]
        bottle = files.get(MACOS_BOTTLE) or files.get("all")
        if not bottle:
            raise SystemExit(f"{name}: no {MACOS_BOTTLE} bottle")
        path = f"{cache}/dl/{name}.tgz"
        # Homebrew's registry hands out bottles to this fixed anonymous token.
        fetch(bottle["url"], path, bottle["sha256"], ["Authorization: Bearer QQ=="])
        subprocess.run(["tar", "-xzf", path, "-C", f"{cache}/x"], check=True)

    in_parallel(one, formulae)
    print(f"{len(formulae)} formulae ready in {cache}/x")


def windows(cache):
    os.makedirs(f"{cache}/dl", exist_ok=True)
    shutil.rmtree(f"{cache}/root", ignore_errors=True)
    os.makedirs(f"{cache}/root")
    fetch(MSYS2 + "ucrt64.db", f"{cache}/ucrt64.db")
    raw = b""
    for tool in ("zstd", "gzip"):
        out = subprocess.run([tool, "-dc", f"{cache}/ucrt64.db"], capture_output=True)
        if out.returncode == 0:
            raw = out.stdout
            break
    packages, provides = {}, {}
    for member in (tar := tarfile.open(fileobj=io.BytesIO(raw))):
        if not member.name.endswith("/desc"):
            continue
        text = tar.extractfile(member).read().decode()
        fields = {
            k: v.strip().split("\n")
            for k, v in re.findall(r"%(\w+)%\n(.*?)(?:\n\n|\Z)", text, re.S)
        }
        name = fields["NAME"][0]
        packages[name] = fields
        for p in fields.get("PROVIDES", []):
            provides.setdefault(re.split("[<>=]", p)[0], name)
    todo, needed = [PREFIX + r for r in WINDOWS_ROOTS], []
    while todo:
        name = re.split("[<>=]", todo.pop())[0]
        name = name if name in packages else provides.get(name)
        if not name or name in needed or name in WINDOWS_SKIP:
            continue
        needed.append(name)
        todo += packages[name].get("DEPENDS", [])

    def one(name):
        filename = packages[name]["FILENAME"][0]
        path = f"{cache}/dl/{filename}"
        url = MSYS2 + urllib.parse.quote(filename)
        fetch(url, path, packages[name]["SHA256SUM"][0])
        subprocess.run(
            ["tar", "-xf", path, "-C", f"{cache}/root", "--exclude", ".*"], check=True
        )

    in_parallel(one, needed)
    with open(f"{cache}/packages.txt", "w") as f:
        for name in sorted(needed):
            fields = packages[name]
            licenses = "/".join(fields.get("LICENSE", ["?"]))
            f.write(f"{name[len(PREFIX):]} {fields['VERSION'][0]} {licenses}\n")
    print(f"{len(needed)} packages ready in {cache}/root")


if __name__ == "__main__":
    if sys.argv[1:2] == ["macos"] and len(sys.argv) > 3:
        macos(sys.argv[2], sys.argv[3:])
    elif sys.argv[1:2] == ["windows"] and len(sys.argv) == 3:
        windows(sys.argv[2])
    else:
        raise SystemExit(__doc__)
