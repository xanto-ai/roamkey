#!/usr/bin/env bash
#
# Build the RoamKey installer for macOS 15 or later (Apple silicon):
#   target/packages/RoamKey-<version>-macos-arm64.dmg
#
# With both variables set, the app and the DMG are signed, notarized and stapled.
# Without them the app gets an ad-hoc signature, good for local testing only.
#   RELEASE_MAC_CODESIGN_IDENTITY         "Developer ID Application: ..." or its SHA-1
#   RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE   profile saved by `notarytool store-credentials`
#   RELEASE_MAC_NOTARY_APPLE_ID           Apple ID used for direct notarization
#   RELEASE_MAC_NOTARY_TEAM_ID            Apple Developer team ID for direct notarization
#   RELEASE_MAC_NOTARY_PASSWORD           app-specific password for direct notarization
#
# Needs: brew install gtk4 libadwaita imagemagick librsvg create-dmg
#        cargo install cargo-bundle

set -euo pipefail
cd "$(dirname "$0")/.."

IDENTITY="${RELEASE_MAC_CODESIGN_IDENTITY:-}"
PROFILE="${RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE:-}"
APPLE_ID="${RELEASE_MAC_NOTARY_APPLE_ID:-}"
TEAM_ID="${RELEASE_MAC_NOTARY_TEAM_ID:-}"
APPLE_PASSWORD="${RELEASE_MAC_NOTARY_PASSWORD:-}"
DIRECT_NOTARY=false
if [[ -n "$APPLE_ID" || -n "$TEAM_ID" || -n "$APPLE_PASSWORD" ]]; then
    if [[ -n "$PROFILE" || -z "$APPLE_ID" || -z "$TEAM_ID" || -z "$APPLE_PASSWORD" ]]; then
        echo "error: set RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE or all RELEASE_MAC_NOTARY_* direct credentials" >&2
        exit 2
    fi
    DIRECT_NOTARY=true
fi
if [[ -n "$IDENTITY" && -z "$PROFILE" && "$DIRECT_NOTARY" != true ]] || [[ -z "$IDENTITY" && ( -n "$PROFILE" || "$DIRECT_NOTARY" == true ) ]]; then
    echo "error: set both RELEASE_MAC_* variables, or neither" >&2
    exit 2
fi
# Without a release key RoamKey cannot check, and so never offers, new versions:
# whoever installs such a package has to update it by hand. Test keys and
# addresses must not be possible in a package at all.
if [[ -n "$IDENTITY" ]] && ! sed -n '/^const RELEASE_KEYS/,/\];/p' roamkey/src/update/keys.rs | grep -E '"[0-9a-f]{64}"' >/dev/null; then
    echo "error: RELEASE_KEYS in roamkey/src/update/keys.rs is empty; see RELEASING.md" >&2
    exit 2
fi
if cargo metadata --no-deps --format-version 1 |
    jq -e '.packages[] | select(.name == "roamkey").features.default | index("update-test")' >/dev/null; then
    echo "error: the update-test feature must not be on by default" >&2
    exit 2
fi

VERSION="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "roamkey").version')"
APP=target/release/bundle/osx/RoamKey.app
LIBS="$APP/Contents/Frameworks"
CACHE=target/packaging/macos
NAME="RoamKey-$VERSION-macos-arm64"
[[ -n "$IDENTITY" ]] || NAME="$NAME-unsigned"
DMG="target/packages/$NAME.dmg"
MIN_MACOS=15.0
mkdir -p "$CACHE" target/packages
rm -f "$DMG"

# The paths above assume it; the environment may point it elsewhere.
export CARGO_TARGET_DIR="$PWD/target"

# Keep this machine's paths out of the binary.
export RUSTFLAGS="--remap-path-prefix=$PWD=/src --remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$PWD=/src -ffile-prefix-map=$HOME=/build"
export OBJCFLAGS="$CFLAGS" CXXFLAGS="$CFLAGS" MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS"

cargo build --release --locked
scripts/makeicns.sh
rm -rf "$APP"
(cd roamkey && cargo bundle --release)
scripts/copy-macos-dylib.sh "$APP/Contents/MacOS/roamkey"
# The updater compares this with the version it was asked to install.
[[ "$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist")" == "$VERSION" ]] ||
    { echo "error: Info.plist does not say version $VERSION" >&2; exit 1; }
/usr/libexec/PlistBuddy -c "Delete :LSMinimumSystemVersion" "$APP/Contents/Info.plist" 2>/dev/null || true
/usr/libexec/PlistBuddy -c "Add :LSMinimumSystemVersion string $MIN_MACOS" "$APP/Contents/Info.plist"

# The libraries installed by Homebrew here only run on this macOS version or
# later. Replace them with Homebrew's builds of the same libraries for macOS 15.
formulae=()
for lib in "$LIBS"/*.dylib; do
    real="$(realpath "$(brew --prefix)/lib/$(basename "$lib")")"
    formula="${real#*/Cellar/}"
    formulae+=("${formula%%/*}")
done
# shellcheck disable=SC2207
formulae=($(printf '%s\n' "${formulae[@]}" | sort -u))
python3 -I scripts/packaging/gtk_libs.py macos "$CACHE" "${formulae[@]}"
for lib in "$LIBS"/*.dylib; do
    name="$(basename "$lib")"
    found=("$CACHE"/x/*/*/lib/"$name")
    [[ -e "${found[0]}" ]] || { echo "error: no macOS $MIN_MACOS build of $name" >&2; exit 1; }
    cp -fL "${found[0]}" "$lib"
    chmod 644 "$lib"
    install_name_tool -id "@rpath/$name" "$lib"
    while read -r dep; do
        case "$dep" in
            /usr/lib/* | /System/*) continue ;;
        esac
        [[ -e "$LIBS/$(basename "$dep")" ]] || { echo "error: $name also needs $dep" >&2; exit 1; }
        install_name_tool -change "$dep" "@rpath/$(basename "$dep")" "$lib"
    done < <(otool -L "$lib" | awk 'NR > 2 { print $1 }')
done

# The Rust crates are linked into the binary and the libraries were just replaced,
# so both license sets are written here, before signing seals the bundle.
LICENSES="$APP/Contents/Resources/licenses"
rm -rf "$LICENSES"
mkdir -p "$LICENSES"
cp LICENSE NOTICE "$LICENSES/"
python3 -I scripts/packaging/licenses.py rust aarch64-apple-darwin "$LICENSES/rust-crates.txt"
python3 -I scripts/packaging/licenses.py macos "$CACHE" "$LICENSES"

# --- sign, inside out ----------------------------------------------
if [[ -n "$IDENTITY" ]]; then
    # Every signature needs its own answer from Apple's timestamp server, which
    # fails now and then. One of dozens failing must not cost the whole build.
    sign() {
        local attempt
        for attempt in 1 2 3 4 5; do
            codesign --force --timestamp --sign "$IDENTITY" "$@" && return
            echo "warning: signing attempt $attempt of 5 failed: ${!#}" >&2
            [[ "$attempt" == 5 ]] || sleep "$((attempt * ${SIGN_RETRY_DELAY:-5}))"
        done
        return 1
    }
    for lib in "$LIBS"/*.dylib; do
        sign --options runtime "$lib"
    done
    # The clipboard privacy list asks System Events which app is in front. With
    # the hardened runtime, macOS refuses that without this entitlement.
    sign --options runtime --entitlements build-aux/macos-entitlements.plist "$APP/Contents/MacOS/roamkey"
    sign --options runtime --entitlements build-aux/macos-entitlements.plist "$APP"
else
    echo "==> RELEASE_MAC_CODESIGN_IDENTITY unset: ad-hoc signature, for local testing only"
    codesign --force --deep --sign - "$APP"
fi
codesign --verify --deep --strict "$APP"
"$APP/Contents/MacOS/roamkey" --version

notarize() {
    local result status id attempt
    local -a auth_args
    if [[ "$DIRECT_NOTARY" == true ]]; then
        auth_args=(--apple-id "$APPLE_ID" --team-id "$TEAM_ID" --password "$APPLE_PASSWORD")
    else
        auth_args=(--keychain-profile "$PROFILE")
    fi
    # Without a status Apple was not reached, or the connection broke while
    # uploading or waiting: submit again. A verdict other than Accepted is final.
    for attempt in 1 2 3 4 5; do
        result="$(xcrun notarytool submit "$1" "${auth_args[@]}" --wait --timeout 60m --output-format json)" || true
        status="$(jq -r '.status // empty' <<<"$result" 2>/dev/null || true)"
        [[ "$status" != Accepted ]] || return 0
        [[ -z "$status" && "$attempt" != 5 ]] || break
        echo "warning: notarization attempt $attempt of 5 did not get through: $1" >&2
        sleep "$((attempt * ${NOTARY_RETRY_DELAY:-15}))"
    done
    echo "error: notarization of $1 failed: ${status:-no answer from Apple}" >&2
    id="$(jq -r '.id // empty' <<<"$result" 2>/dev/null || true)"
    [[ -z "$id" ]] || xcrun notarytool log "$id" "${auth_args[@]}" >&2 || true
    exit 1
}

# Fetches the ticket from Apple, so it needs the network as well.
staple() {
    local attempt
    for attempt in 1 2 3 4 5; do
        xcrun stapler staple "$1" && return
        echo "warning: stapling attempt $attempt of 5 failed: $1" >&2
        [[ "$attempt" == 5 ]] || sleep "$((attempt * ${NOTARY_RETRY_DELAY:-15}))"
    done
    return 1
}

# The app carries its own ticket, so its first launch also works offline.
if [[ -n "$IDENTITY" ]]; then
    ditto -c -k --keepParent "$APP" "$CACHE/RoamKey.zip"
    notarize "$CACHE/RoamKey.zip"
    rm "$CACHE/RoamKey.zip"
    staple "$APP"
fi

# --skip-jenkins: no Finder window layout, which would need control of Finder.
NEW="$CACHE/RoamKey.dmg"
rm -f "$NEW"
create-dmg --volname RoamKey --app-drop-link 450 200 --no-internet-enable --skip-jenkins "$NEW" "$APP"

if [[ -n "$IDENTITY" ]]; then
    sign "$NEW"
    notarize "$NEW"
    staple "$NEW"
    xcrun stapler validate "$NEW"
    spctl --assess --type open --context context:primary-signature "$NEW"
    spctl --assess --type execute "$APP"
fi
mv "$NEW" "$DMG"
shasum -a 256 "$DMG"
