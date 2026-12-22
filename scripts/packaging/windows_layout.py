"""Lay out the Windows program folder and list its files for the installer.

  windows_layout.py <roamkey.exe> <ucrt64 dir> <packages.txt> <repo> <out dir> <files.nsh>

The folder gets the exe, every DLL it needs (directly or not), GTK's schemas
and icons, and the licenses. files.nsh defines two NSIS macros: ADD_FILES, and
REMOVE_FILES which deletes exactly these files and then only empty folders.
"""

import os
import re
import shutil
import subprocess
import sys


def imported_dlls(path):
    out = subprocess.run(
        ["x86_64-w64-mingw32-objdump", "-p", path],
        check=True, capture_output=True, text=True,
    ).stdout
    return [d.lower() for d in re.findall(r"DLL Name: (\S+)", out)]


def layout(exe, gtk, packages, repo, out):
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    shutil.copy(exe, f"{out}/roamkey.exe")
    available = {
        f.lower(): f"{gtk}/bin/{f}"
        for f in os.listdir(f"{gtk}/bin")
        if f.lower().endswith(".dll")
    }
    todo, bundled = [exe], set()
    while todo:
        for dll in imported_dlls(todo.pop()):
            if dll in available and dll not in bundled:
                bundled.add(dll)
                shutil.copy(available[dll], out)
                todo.append(available[dll])

    schemas = f"{out}/share/glib-2.0/schemas"
    os.makedirs(schemas)
    subprocess.run(
        ["glib-compile-schemas", f"--targetdir={schemas}", f"{gtk}/share/glib-2.0/schemas"],
        check=True,
    )
    for theme in ("hicolor", "Adwaita"):
        if os.path.isdir(f"{gtk}/share/icons/{theme}"):
            shutil.copytree(f"{gtk}/share/icons/{theme}", f"{out}/share/icons/{theme}")
    for name in ("LICENSE", "NOTICE"):
        shutil.copy(f"{repo}/{name}", out)
    shutil.copytree(f"{gtk}/share/licenses", f"{out}/licenses")
    shutil.copy(packages, f"{out}/licenses/PACKAGES.txt")
    # Rust crates are statically linked; this must run before write_nsh lists the files.
    subprocess.run(
        [sys.executable, "-I", f"{repo}/scripts/packaging/licenses.py", "rust",
         "x86_64-pc-windows-gnu", f"{out}/licenses/rust-crates.txt"],
        check=True, cwd=repo,
    )
    print(f"{len(bundled)} DLLs bundled")


def write_nsh(out, nsh):
    def win(path):
        # "$" starts an NSIS variable; "$$" is a literal dollar sign.
        return path.replace("$", "$$").replace("/", "\\")

    add, remove, folders = [], [], []
    for folder, _, files in sorted(os.walk(out)):
        rel = os.path.relpath(folder, out)
        target = "$INSTDIR" if rel == "." else f"$INSTDIR\\{win(rel)}"
        folders.append(target)
        if files:
            add.append(f'SetOutPath "{target}"')
        for name in sorted(files):
            source = os.path.join(folder, name).replace("$", "$$")
            add.append(f'File "{source}"')
            remove.append(f'Delete "{target}\\{win(name)}"')
    # Deepest first. RMDir without /r leaves folders that hold anything else.
    remove += [f'RMDir "{f}"' for f in sorted(folders, key=lambda f: -f.count("\\")) if f != "$INSTDIR"]
    with open(nsh, "w", encoding="utf-8") as f:
        for name, lines in (("ADD_FILES", add), ("REMOVE_FILES", remove)):
            f.write(f"!macro {name}\n  " + "\n  ".join(lines) + "\n!macroend\n")


if __name__ == "__main__":
    if len(sys.argv) != 7:
        raise SystemExit(__doc__)
    exe, gtk, packages, repo, out, nsh = sys.argv[1:]
    layout(exe, gtk, packages, repo, os.path.abspath(out))
    write_nsh(os.path.abspath(out), nsh)
