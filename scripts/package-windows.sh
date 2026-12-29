#!/usr/bin/env bash
#
# Cross-build the RoamKey installer for 64-bit Windows 10 or later, on macOS:
#   target/packages/RoamKey-<version>-windows-x64-setup.exe
#
# RELEASE_WIN_SIGN_COMMAND is a command that signs the file given as its last
# argument in place, with a timestamp (scripts/packaging/sign-windows.ps1 does
# this on the Windows machine that has the certificate). It is used for the
# program, the uninstaller and the installer. Without it nothing is signed.
#
# Where no such command can reach the certificate, sign in two steps, as
# ci/jenkins/Jenkinsfile.roamkey-release does. A run without the variable leaves
# the program and the uninstaller in target/packaging/windows:
#   RoamKey/roamkey.exe  uninstall.exe
# Sign both in place, then pack them with
#   scripts/package-windows.sh --repack
# and sign the installer that this writes, still named ...-unsigned.exe.
#
# Needs: brew install mingw-w64 makensis glib librsvg imagemagick zstd
#        rustup target add x86_64-pc-windows-gnu

set -euo pipefail
cd "$(dirname "$0")/.."

REPACK=false
case "${1:-}" in
    "") ;;
    --repack) REPACK=true ;;
    *) echo "usage: $0 [--repack]" >&2; exit 2 ;;
esac
if [[ "$REPACK" == true && -n "${RELEASE_WIN_SIGN_COMMAND:-}" ]]; then
    echo "error: --repack is for programs signed elsewhere; unset RELEASE_WIN_SIGN_COMMAND" >&2
    exit 2
fi

# Without a release key RoamKey cannot check, and so never offers, new versions:
# whoever installs such a package has to update it by hand. Test keys and
# addresses must not be possible in a package at all.
if [[ -n "${RELEASE_WIN_SIGN_COMMAND:-}" ]] && ! sed -n '/^const RELEASE_KEYS/,/\];/p' roamkey/src/update/keys.rs | grep -E '"[0-9a-f]{64}"' >/dev/null; then
    echo "error: RELEASE_KEYS in roamkey/src/update/keys.rs is empty; see RELEASING.md" >&2
    exit 2
fi
if cargo metadata --no-deps --format-version 1 |
    jq -e '.packages[] | select(.name == "roamkey").features.default | index("update-test")' >/dev/null; then
    echo "error: the update-test feature must not be on by default" >&2
    exit 2
fi

TARGET=x86_64-pc-windows-gnu
VERSION="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "roamkey").version')"
CACHE="$PWD/target/packaging/windows"
NAME="RoamKey-$VERSION-windows-x64-setup"
[[ -n "${RELEASE_WIN_SIGN_COMMAND:-}" ]] || NAME="$NAME-unsigned"
OUT="$PWD/target/packages/$NAME.exe"
mkdir -p "$CACHE/implib" target/packages
rm -f "$OUT"

# pack <command>: write $CACHE/$NAME.exe. The command gets the uninstaller
# before it goes into the installer and may change it.
pack() {
    # Without a UTF-8 locale makensis crashes on the installer texts.
    LC_ALL=en_US.UTF-8 makensis -V2 -WX -INPUTCHARSET UTF8 -DVERSION="$VERSION" -DOUT="$CACHE/$NAME.exe" -DICON="$CACHE/roamkey.ico" \
        -DFILES_NSH="$CACHE/files.nsh" -DSIZE_KB="$(du -sk "$CACHE/RoamKey" | cut -f1)" \
        -DSIGN="$1" scripts/packaging/windows-installer.nsi
}

if [[ "$REPACK" == true ]]; then
    # An installed copy whose program is not signed can never update itself.
    for program in "$CACHE/RoamKey/roamkey.exe" "$CACHE/uninstall.exe"; do
        python3 -I scripts/packaging/pe_signed.py "$program"
    done
    printf '#!/bin/sh\nexec cp "%s" "$1"\n' "$CACHE/uninstall.exe" >"$CACHE/put-uninstaller.sh"
    chmod 700 "$CACHE/put-uninstaller.sh"
    pack "$CACHE/put-uninstaller.sh"
    mv "$CACHE/$NAME.exe" "$OUT"
    shasum -a 256 "$OUT"
    exit 0
fi

python3 -I scripts/packaging/gtk_libs.py windows "$CACHE"
GTK="$CACHE/root/ucrt64"

SIGN=""
if [[ -n "${RELEASE_WIN_SIGN_COMMAND:-}" ]]; then
    SIGN="$CACHE/sign.sh"
    # Do not take the command's word for it: check that the file here is signed.
    printf '#!/bin/sh\nset -e\n%s "$1"\nexec python3 -I "%s/scripts/packaging/pe_signed.py" "$1"\n' \
        "$RELEASE_WIN_SIGN_COMMAND" "$PWD" >"$SIGN"
    chmod 700 "$SIGN"
else
    echo "==> RELEASE_WIN_SIGN_COMMAND unset: nothing will be signed, for local testing only"
fi

# --- icon and version information ----------------------------------
icons=()
for size in 16 24 32 48 64 128 256; do
    rsvg-convert -w $size -h $size roamkey-gtk/resources/com.roamkey.RoamKey.svg -o "$CACHE/icon-$size.png"
    icons+=("$CACHE/icon-$size.png")
done
magick "${icons[@]}" "$CACHE/roamkey.ico"
cat >"$CACHE/roamkey.rc" <<EOF
#include <winver.h>
1 ICON "$CACHE/roamkey.ico"
1 VERSIONINFO
FILEVERSION ${VERSION//./,},0
PRODUCTVERSION ${VERSION//./,},0
FILEOS VOS_NT_WINDOWS32
FILETYPE VFT_APP
{
  BLOCK "StringFileInfo" {
    BLOCK "040904B0" {
      VALUE "FileDescription", "RoamKey"
      VALUE "FileVersion", "$VERSION"
      VALUE "InternalName", "roamkey"
      VALUE "LegalCopyright", "GPL-3.0-or-later"
      VALUE "OriginalFilename", "roamkey.exe"
      VALUE "ProductName", "RoamKey"
      VALUE "ProductVersion", "$VERSION"
    }
  }
  BLOCK "VarFileInfo" { VALUE "Translation", 0x409, 1200 }
}
EOF
x86_64-w64-mingw32-windres "$CACHE/roamkey.rc" -O coff -o "$CACHE/roamkey-res.o"

# --- build ----------------------------------------------------------
# Only the import libraries GTK needs; the rest of MSYS2's would shadow the
# toolchain's own.
for lib in adwaita-1 cairo cairo-gobject gdk_pixbuf-2.0 gio-2.0 glib-2.0 gmodule-2.0 \
    gobject-2.0 graphene-1.0 gtk-4 harfbuzz pango-1.0 pangocairo-1.0; do
    cp "$GTK/lib/lib$lib.dll.a" "$CACHE/implib/"
done
# The -sys crates would ask pkg-config, which only knows this machine's own
# libraries. Name the libraries instead. The search path is for build scripts,
# which link the host's glib.
while read -r name lib; do
    export "SYSTEM_DEPS_${name}_NO_PKG_CONFIG=1" "SYSTEM_DEPS_${name}_LIB=$lib" \
        "SYSTEM_DEPS_${name}_SEARCH_NATIVE=$(brew --prefix glib)/lib"
done <<'EOF'
CAIRO cairo
CAIRO_GOBJECT cairo-gobject
GDK_PIXBUF_2_0 gdk_pixbuf-2.0
GIO_2_0 gio-2.0
GLIB_2_0 glib-2.0
GOBJECT_2_0 gobject-2.0
GRAPHENE_GOBJECT_1_0 graphene-1.0
GTK4 gtk-4
LIBADWAITA_1 adwaita-1
PANGO pango-1.0
EOF
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$CACHE/implib -C link-arg=$CACHE/roamkey-res.o --remap-path-prefix=$PWD=/src --remap-path-prefix=$HOME=/build"
export CFLAGS_x86_64_pc_windows_gnu="-ffile-prefix-map=$PWD=/src -ffile-prefix-map=$HOME=/build"
cargo build --release --locked -p roamkey --target $TARGET --target-dir "$CACHE/build"

# --- installer ------------------------------------------------------
python3 -I scripts/packaging/windows_layout.py "$CACHE/build/$TARGET/release/roamkey.exe" \
    "$GTK" "$CACHE/packages.txt" "$PWD" "$CACHE/RoamKey" "$CACHE/files.nsh"
[[ -z "$SIGN" ]] || "$SIGN" "$CACHE/RoamKey/roamkey.exe"
if [[ -z "$SIGN" ]]; then
    # The uninstaller exists only while makensis runs; keep a copy to be signed.
    printf '#!/bin/sh\nexec cp "$1" "%s"\n' "$CACHE/uninstall.exe" >"$CACHE/keep-uninstaller.sh"
    chmod 700 "$CACHE/keep-uninstaller.sh"
fi
pack "${SIGN:-$CACHE/keep-uninstaller.sh}"
[[ -z "$SIGN" ]] || "$SIGN" "$CACHE/$NAME.exe"
mv "$CACHE/$NAME.exe" "$OUT"
shasum -a 256 "$OUT"
