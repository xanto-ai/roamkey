#!/usr/bin/env bash
# Roll back the RoamKey website: point current at the previous release or at a named one, or just list the existing releases.
# Only the current symlink changes; no release is deleted. The directory layout and the way the target is chosen are the same as in deploy.sh. See usage() for the options.
#
# Works with the bash 3.2 and BSD tools that ship with macOS. The snippets that run on the target are POSIX sh and work with GNU and BSD tools.
set -euo pipefail

usage() {
    cat <<'USAGE'
Usage:
  website/scripts/rollback.sh                 Point current at the previous release (the one immediately before the current one in time)
  website/scripts/rollback.sh <release-name>  Point current at the named release; names look like 20261224T031500Z
  website/scripts/rollback.sh --list          List the existing releases and mark the one current points to
  website/scripts/rollback.sh --help          Show this help

Target (choose one; if both are set, the local rehearsal directory wins):
  ROAMKEY_DEPLOY_LOCAL=<dir>    Local rehearsal directory (absolute path)
  ROAMKEY_DEPLOY_HOST=<user@host> together with ROAMKEY_DEPLOY_PATH=<dir>
                                The server and the roamkey-site directory on it (absolute path on the host). Log in with an SSH key.

Optional environment variables:
  ROAMKEY_DEPLOY_SSH_OPTS   Extra options for ssh, for example "-p 2222 -o BatchMode=yes"

Exit codes: 0 success (including "already the current release"); 1 failure with current unchanged (for example, there is no earlier release); 2 usage error.
USAGE
}

say() { printf '[rollback] %s\n' "$*"; }
die() {
    printf '[rollback] error: %s\n' "$*" >&2
    exit 1
}
die_usage() {
    printf '[rollback] error: %s\n\n' "$*" >&2
    usage >&2
    exit 2
}

ACTION="previous"
WANT=""
while [ $# -gt 0 ]; do
    case "$1" in
        --list) ACTION="list" ;;
        -h | --help)
            usage
            exit 0
            ;;
        -*) die_usage "unknown argument: $1" ;;
        *)
            [ -z "$WANT" ] || die_usage "only one release name may be given"
            WANT="$1"
            ;;
    esac
    shift
done
if [ -n "$WANT" ]; then
    [ "$ACTION" = "previous" ] || die_usage "--list cannot be combined with a release name"
    ACTION="named"
    case "$WANT" in
        [0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]T[0-9][0-9][0-9][0-9][0-9][0-9]Z) ;;
        *) die_usage "invalid release name (expected something like 20261224T031500Z): $WANT" ;;
    esac
fi

# ---------- Target ----------

MODE=""
TARGET_ROOT=""
TARGET_DESC=""
if [ -n "${ROAMKEY_DEPLOY_LOCAL:-}" ]; then
    MODE="local"
    TARGET_ROOT="${ROAMKEY_DEPLOY_LOCAL%/}"
    TARGET_DESC="local directory $TARGET_ROOT"
elif [ -n "${ROAMKEY_DEPLOY_HOST:-}" ] && [ -n "${ROAMKEY_DEPLOY_PATH:-}" ]; then
    MODE="remote"
    TARGET_ROOT="${ROAMKEY_DEPLOY_PATH%/}"
    TARGET_DESC="remote $ROAMKEY_DEPLOY_HOST:$TARGET_ROOT"
else
    die_usage "no target given: set ROAMKEY_DEPLOY_LOCAL, or set both ROAMKEY_DEPLOY_HOST and ROAMKEY_DEPLOY_PATH"
fi

case "$TARGET_ROOT" in
    /?*) ;;
    *) die_usage "the target directory must be an absolute path and must not be the root directory: ${TARGET_ROOT:-/}" ;;
esac
if [ "$MODE" = "remote" ]; then
    case "$ROAMKEY_DEPLOY_HOST" in
        -*) die_usage "ROAMKEY_DEPLOY_HOST must not start with -" ;;
    esac
fi

SSH_OPTS=()
if [ -n "${ROAMKEY_DEPLOY_SSH_OPTS:-}" ]; then
    # Splitting on whitespace into several arguments is intended.
    # shellcheck disable=SC2206
    SSH_OPTS=($ROAMKEY_DEPLOY_SSH_OPTS)
fi

# ---------- Running scripts on the target ----------
# The section below (up to "end of the target-side script") is identical to the one in deploy.sh; keep the two in sync when editing.

# Turn any string into a single-quoted literal that is safe to embed in an sh script.
shq() {
    printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

# Turn "name value name value ..." into sh assignments, one per line.
target_vars() {
    while [ $# -ge 2 ]; do
        printf '%s=%s\n' "$1" "$(shq "$2")"
        shift 2
    done
}

# Run a POSIX sh script on the target (the script is read from standard input).
target_sh() {
    if [ "$MODE" = "local" ]; then
        sh -s
    else
        ssh ${SSH_OPTS[@]+"${SSH_OPTS[@]}"} "$ROAMKEY_DEPLOY_HOST" sh -s
    fi
}

# Usage: run_target <assignments> <body>. The variables are injected first, then the shared functions, then the body to run.
# The whole script is wrapped in a pair of braces so that sh reads all of it before running anything;
# a command in the middle then cannot swallow the rest of the script as its input.
run_target() {
    printf '{\n%s\n%s\n%s\n%s\n}\n' "$(target_vars ROOT "$TARGET_ROOT")" "$1" "$TARGET_LIB" "$2" | target_sh
}

TARGET_LIB=""
IFS= read -r -d '' TARGET_LIB <<'TARGET_LIB_END' || true
set -eu
LC_ALL=C
export LC_ALL

fail() {
    echo "error: $*" >&2
    exit 1
}

cd "$ROOT" 2>/dev/null || fail "the target directory does not exist or cannot be entered: $ROOT"

# A release name is a UTC timestamp such as 20261224T031500Z.
is_release_name() {
    case "$1" in
        [0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]T[0-9][0-9][0-9][0-9][0-9][0-9]Z) return 0 ;;
        *) return 1 ;;
    esac
}

# List the existing releases from oldest to newest, one name per line.
list_releases() {
    [ -d releases ] || return 0
    for d in releases/*/; do
        [ -d "$d" ] || continue
        n=${d#releases/}
        n=${n%/}
        if is_release_name "$n"; then
            echo "$n"
        fi
    done | sort
}

# Print the name of the release that current points to; print nothing when current does not exist; fail when it points elsewhere.
current_release() {
    if [ ! -L current ]; then
        [ ! -e current ] || fail "$ROOT/current exists but is not a symlink; please fix it by hand"
        return 0
    fi
    t=$(readlink current)
    n=${t#releases/}
    if [ "releases/$n" = "$t" ] && is_release_name "$n"; then
        echo "$n"
    else
        fail "$ROOT/current points to an unexpected location: $t"
    fi
}

# Atomically point current at releases/<name>: create a temporary link, then replace current with a single rename,
# so that at any moment reading current gives either the old release or the new one.
switch_current() {
    [ -d "releases/$1" ] || fail "release does not exist: releases/$1"
    if [ -e current ] && [ ! -L current ]; then
        fail "$ROOT/current exists but is not a symlink; please fix it by hand"
    fi
    tmp="current.new.$$"
    rm -f "$tmp"
    ln -s "releases/$1" "$tmp"
    if mv --version >/dev/null 2>&1; then
        # GNU: -T treats the destination as a plain name, so the link is not moved into the directory it points to.
        if ! mv -T "$tmp" current; then
            rm -f "$tmp"
            fail "failed to switch current"
        fi
    elif mv -h "$tmp" current 2>/dev/null; then
        # BSD and macOS: -h does the same as GNU -T.
        :
    elif perl -e 'rename($ARGV[0], $ARGV[1]) or exit 1' "$tmp" current 2>/dev/null; then
        :
    else
        rm -f "$tmp"
        fail "failed to switch current (none of mv -T, mv -h and perl rename worked)"
    fi
}

# Mutual exclusion lock: only one deploy or rollback may run at a time.
lock_acquire() {
    if mkdir .deploy-lock 2>/dev/null; then
        printf '%s\n' "$1" >.deploy-lock/owner
    else
        echo "error: another deploy or rollback is running, or a previous one was interrupted and left its lock behind: $ROOT/.deploy-lock" >&2
        echo "      Lock owner: $(cat .deploy-lock/owner 2>/dev/null || echo unknown)" >&2
        echo "      Once you are sure nothing is in progress, delete that directory and try again." >&2
        exit 1
    fi
}

lock_release() {
    if [ -f .deploy-lock/owner ] && [ "$(cat .deploy-lock/owner)" = "$1" ]; then
        rm -rf .deploy-lock
    fi
}
TARGET_LIB_END
# ---------- End of the target-side script ----------

# List the existing releases. One line each: a marker, the release name, and details such as the commit from RELEASE.
BODY_LIST=""
IFS= read -r -d '' BODY_LIST <<'BODY_END' || true
cur=$(current_release)
count=0
for n in $(list_releases); do
    count=$((count + 1))
    if [ "$n" = "$cur" ]; then
        mark="*"
    else
        mark=" "
    fi
    info="(no RELEASE file)"
    if [ -f "releases/$n/RELEASE" ]; then
        commit=$(sed -n 's/^commit=//p' "releases/$n/RELEASE" | cut -c1-12)
        dirty=$(sed -n 's/^website_dirty=//p' "releases/$n/RELEASE")
        files=$(sed -n 's/^files=//p' "releases/$n/RELEASE")
        info="commit ${commit:-unknown}  uncommitted changes ${dirty:-unknown}  files ${files:-unknown}"
    fi
    echo "$mark $n  $info"
done
if [ "$count" -eq 0 ]; then
    echo "(no releases yet)"
elif [ -z "$cur" ]; then
    echo "(current does not point to any release yet)"
else
    echo "The one marked with * is the release current points to: releases/$cur"
fi
BODY_END

# Switch. Variables: want (empty means the previous release) and token.
BODY_SWITCH=""
IFS= read -r -d '' BODY_SWITCH <<'BODY_END' || true
lock_acquire "$token"
trap 'lock_release "$token"' EXIT
cur=$(current_release)
[ -n "$cur" ] || fail "current does not point to any release yet, so there is nothing to roll back from"
if [ -z "$want" ]; then
    # The previous release: the one immediately before the current one in time.
    for n in $(list_releases); do
        if [ "$n" = "$cur" ]; then
            break
        fi
        want=$n
    done
    [ -n "$want" ] || fail "there is no release earlier than the current one ($cur), so it cannot roll back; current is unchanged"
    echo "  Current is $cur; the previous one is $want"
else
    [ -d "releases/$want" ] || fail "release does not exist: releases/$want (use --list to see the existing releases); current is unchanged"
    if [ "$want" = "$cur" ]; then
        echo "  $want is already the current release; nothing to switch"
        echo "  current -> $(readlink current)"
        exit 0
    fi
    echo "  Current is $cur; switching to $want"
fi
switch_current "$want"
echo "  current -> $(readlink current)"
BODY_END

LOCK_TOKEN="rollback $(date -u +%Y-%m-%dT%H:%M:%SZ) pid=$$"

case "$ACTION" in
    list)
        say "Existing releases ($TARGET_DESC), oldest first:"
        run_target "" "$BODY_LIST" || die "failed to list the releases"
        ;;
    previous)
        say "Pointing current at the previous release ($TARGET_DESC)"
        run_target "$(target_vars want "" token "$LOCK_TOKEN")" "$BODY_SWITCH" || die "rollback failed; current is unchanged"
        say "Done"
        ;;
    named)
        say "Pointing current at $WANT ($TARGET_DESC)"
        run_target "$(target_vars want "$WANT" token "$LOCK_TOKEN")" "$BODY_SWITCH" || die "switch failed; current is unchanged"
        say "Done"
        ;;
esac
