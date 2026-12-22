"""Collect third-party license texts for the installers.

  licenses.py rust <cargo target triple> <output file>
  licenses.py macos <cache dir> <output dir>

rust:  every crate linked into roamkey for that target (normal dependencies only,
       with roamkey's default features), with its license files. Identical texts
       are written once. Run from the repository root.
macos: copies the license files of each Homebrew bottle unpacked by
       gtk_libs.py into <output dir>/<formula>/ and writes <output dir>/PACKAGES.txt.
"""

import glob
import json
import os
import re
import shutil
import subprocess
import sys

CRATE_LICENSE = re.compile(r"(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)", re.I)
# Top-level files of a bottle: COPYING*, LICENSE*, NOTICE*, or an SPDX-named text
# such as LGPL-2.1-or-later.txt.
BOTTLE_LICENSE = re.compile(r"(COPYING|LICEN[CS]E|NOTICE).*|[A-Z][A-Za-z0-9.+]*-\d[A-Za-z0-9.+-]*\.txt")


def rust(triple, out):
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", triple],
            check=True, capture_output=True, text=True,
        ).stdout
    )
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = next(p["id"] for p in meta["packages"] if p["name"] == "roamkey" and p["source"] is None)

    seen, todo = {root}, [root]
    while todo:
        for dep in nodes[todo.pop()]["deps"]:
            # kind None is a normal dependency; "dev" and "build" are not linked in.
            if dep["pkg"] not in seen and any(k["kind"] is None for k in dep["dep_kinds"]):
                seen.add(dep["pkg"])
                todo.append(dep["pkg"])

    crates = sorted(
        (pkgs[i] for i in seen if pkgs[i]["source"] is not None),
        key=lambda p: (p["name"], p["version"]),
    )
    texts = {}  # text -> crates it applies to
    lines = []
    for p in crates:
        label = f"{p['name']} {p['version']}"
        lines.append(f"{label}\n  license: {p['license'] or p['license_file'] or 'unknown'}")
        if p["repository"]:
            lines.append(f"  repository: {p['repository']}")
        folder = os.path.dirname(p["manifest_path"])
        for name in sorted(os.listdir(folder)):
            path = os.path.join(folder, name)
            if CRATE_LICENSE.match(name) and os.path.isfile(path):
                with open(path, encoding="utf-8", errors="replace") as f:
                    text = f.read().replace("\r\n", "\n").strip()
                if text:
                    texts.setdefault(text, []).append(label)
        lines.append("")

    with open(out, "w", encoding="utf-8") as f:
        f.write(f"Third-party Rust crates linked into RoamKey ({triple})\n\n")
        f.write("\n".join(lines))
        f.write("\n" + "=" * 78 + "\nLicense texts\n" + "=" * 78 + "\n")
        for text, users in sorted(texts.items(), key=lambda t: t[1][0]):
            f.write("\n" + "-" * 78 + "\nApplies to: " + ", ".join(sorted(set(users))) + "\n")
            f.write("-" * 78 + "\n" + text + "\n")
    missing = [f"{p['name']} {p['version']}" for p in crates if not any(f"{p['name']} {p['version']}" in u for u in texts.values())]
    print(f"{len(crates)} crates, {len(texts)} distinct texts; without a license file: {', '.join(missing) or 'none'}")


def macos(cache, out):
    rows = []
    for folder in sorted(glob.glob(f"{cache}/x/*/")):
        formula = os.path.basename(os.path.dirname(folder))
        (version,) = os.listdir(folder)
        top = os.path.join(folder, version)
        with open(f"{cache}/dl/{formula}.json", encoding="utf-8") as f:
            info = json.load(f)
        found = [n for n in sorted(os.listdir(top)) if BOTTLE_LICENSE.fullmatch(n) and os.path.isfile(os.path.join(top, n))]
        if not found:
            raise SystemExit(f"error: no license file in {top}")
        os.makedirs(f"{out}/{formula}", exist_ok=True)
        for n in found:
            shutil.copy(os.path.join(top, n), f"{out}/{formula}/{n}")
        rows.append(f"{formula} {version} {info.get('license') or 'unknown'} {info['urls']['stable']['url']}")
    with open(f"{out}/PACKAGES.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} formulae")


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("rust", "macos"):
        raise SystemExit(__doc__)
    {"rust": rust, "macos": macos}[sys.argv[1]](sys.argv[2], sys.argv[3])
