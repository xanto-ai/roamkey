#!/usr/bin/env bash
# Deploy the RoamKey website: sync the demo images -> build -> check -> sync to a new release directory -> write RELEASE -> switch current -> prune old releases.
# Any failing step ends the script with a non-zero status. current is switched only after all the steps before it
# have succeeded, and on failure the half-finished directory from this run is removed. See usage() for the options.
#
# Layout on the target (<target> is the roamkey-site directory on the server, or the local rehearsal directory):
#   <target>/releases/<UTC timestamp>/   one per deploy; the RELEASE file in it is the deploy record
#   <target>/current                     relative symlink pointing to releases/<one of them>
#   <target>/.deploy-lock/               mutual exclusion lock held while a deploy or rollback runs; removed automatically at the end
# Files are first synced into releases/.incoming-<timestamp>/ and the directory is renamed to releases/<timestamp>/
# only when everything is in place, so a directory named with a timestamp is always a complete release.
#
# Works with the bash 3.2 and BSD tools that ship with macOS. The snippets that run on the target are POSIX sh and work with GNU and BSD tools.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
KEEP_RELEASES=5

usage() {
    cat <<'USAGE'
Usage:
  website/scripts/deploy.sh [--skip-build] [--dry-run]

Options:
  --skip-build  Do not sync the demo images or build; publish the existing build output (the check still runs)
  --dry-run     Only print the steps that would run: no build, no check, no connection to the target, nothing is changed
  -h, --help    Show this help

Target (choose one; if both are set, the local rehearsal directory wins):
  ROAMKEY_DEPLOY_LOCAL=<dir>    Local rehearsal: publish to this directory on this machine (absolute path, must already exist)
  ROAMKEY_DEPLOY_HOST=<user@host> together with ROAMKEY_DEPLOY_PATH=<dir>
                                Remote: publish over ssh and rsync to the roamkey-site directory on the server
                                (absolute path on the host, must already exist). Log in with an SSH key.

Optional environment variables:
  ROAMKEY_DEPLOY_SSH_OPTS   Extra options for ssh, for example "-p 2222 -o BatchMode=yes"
  ROAMKEY_DIST_DIR          Build output directory, default website/dist (a relative path is resolved against the repository root)
  ROAMKEY_CHECK_CMD         Check command, default node website/scripts/check.mjs
                            (if ROAMKEY_DIST_DIR is set but the check command is not, the default command gets --dist <output directory>)
  ROAMKEY_SYNC_MEDIA_CMD    Command that syncs the demo images, default node website/scripts/sync-media.mjs
  ROAMKEY_BUILD_CMD         Build command, default pnpm --dir website build
  All of these commands run from the repository root; the check command can read the absolute path of the output directory from the environment variable ROAMKEY_DIST_DIR.

Exit codes: 0 success; 1 failure with current unchanged; 2 usage error;
            3 current was switched to the new release, but pruning old releases or releasing the lock failed afterwards (look at it by hand).
USAGE
}

say() { printf '[deploy] %s\n' "$*"; }
warn() { printf '[deploy] warning: %s\n' "$*" >&2; }
die() {
    printf '[deploy] error: %s\n' "$*" >&2
    exit 1
}
die_usage() {
    printf '[deploy] error: %s\n\n' "$*" >&2
    usage >&2
    exit 2
}

SKIP_BUILD=0
DRY_RUN=0
while [ $# -gt 0 ]; do
    case "$1" in
        --skip-build) SKIP_BUILD=1 ;;
        --dry-run) DRY_RUN=1 ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die_usage "unknown argument: $1" ;;
    esac
    shift
done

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
    die_usage "no deploy target given: set ROAMKEY_DEPLOY_LOCAL, or set both ROAMKEY_DEPLOY_HOST and ROAMKEY_DEPLOY_PATH"
fi

case "$TARGET_ROOT" in
    /?*) ;;
    *) die_usage "the target directory must be an absolute path and must not be the root directory: ${TARGET_ROOT:-/}" ;;
esac
if [ "$MODE" = "remote" ]; then
    case "$ROAMKEY_DEPLOY_HOST" in
        -*) die_usage "ROAMKEY_DEPLOY_HOST must not start with -" ;;
    esac
    # rsync hands the remote path to the remote shell, which parses it once more, so only characters that need no escaping are accepted.
    case "$TARGET_ROOT" in
        *[!A-Za-z0-9._/-]*) die_usage "ROAMKEY_DEPLOY_PATH may only contain letters, digits and . _ - /" ;;
    esac
fi

SSH_OPTS=()
if [ -n "${ROAMKEY_DEPLOY_SSH_OPTS:-}" ]; then
    # Splitting on whitespace into several arguments is intended.
    # shellcheck disable=SC2206
    SSH_OPTS=($ROAMKEY_DEPLOY_SSH_OPTS)
fi

# ---------- Running scripts on the target ----------
# The section below (up to "end of the target-side script") is identical to the one in rollback.sh; keep the two in sync when editing.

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

# Step 4: take the lock and create the receiving directory. Variables: token, need_rsync.
BODY_PREPARE=""
IFS= read -r -d '' BODY_PREPARE <<'BODY_END' || true
if [ "$need_rsync" = 1 ] && ! command -v rsync >/dev/null 2>&1; then
    fail "rsync is not installed on the target; please install it first"
fi
before=$(current_release)
lock_acquire "$token"
trap 'lock_release "$token"' EXIT
mkdir -p releases
# The release name is the UTC time on the target; if a directory with that name already exists, wait for the next second.
name=$(date -u +%Y%m%dT%H%M%SZ)
while [ -e "releases/$name" ] || [ -e "releases/.incoming-$name" ]; do
    sleep 1
    name=$(date -u +%Y%m%dT%H%M%SZ)
done
mkdir "releases/.incoming-$name"
trap - EXIT
echo "CURRENT_BEFORE=$before"
echo "RELEASE_NAME=$name"
BODY_END

# Step 6: verify, write the release record, rename, switch. Variables: name, expect, commit, dirty, published, build.
BODY_FINALIZE=""
IFS= read -r -d '' BODY_FINALIZE <<'BODY_END' || true
incoming="releases/.incoming-$name"
got=$(find "$incoming" -type f | wc -l | tr -d '[:space:]')
[ "$got" = "$expect" ] || fail "wrong number of files after the sync: expected $expect, got $got"
# Do not keep the owner and permissions from the build machine: the files belong to the current user, readable by everyone, writable only by the owner.
chown -R "$(id -u):$(id -g)" "$incoming" 2>/dev/null || true
chmod -R u=rwX,go=rX "$incoming"
cat >"$incoming/RELEASE" <<RELEASE_END
release=$name
commit=$commit
website_dirty=$dirty
published_at_utc=$published
build=$build
check=passed
files=$expect
RELEASE_END
mv "$incoming" "releases/$name"
switch_current "$name"
echo "  current -> $(readlink current)"
BODY_END

# Step 7: prune old releases and release the lock. Variables: keep, token.
BODY_PRUNE=""
IFS= read -r -d '' BODY_PRUNE <<'BODY_END' || true
cur=$(current_release)
total=$(list_releases | wc -l | tr -d '[:space:]')
excess=$((total - keep))
if [ "$excess" -gt 0 ]; then
    list_releases | head -n "$excess" | while IFS= read -r old; do
        if [ "$old" = "$cur" ]; then
            echo "  keeping $old (current points to it)"
        else
            rm -rf "releases/$old"
            echo "  removing old release $old"
        fi
    done
fi
# Half-finished directories left behind by earlier interrupted runs (we hold the lock now, so no other deploy is running).
for d in releases/.incoming-*/; do
    [ -d "$d" ] || continue
    rm -rf "$d"
    echo "  removing leftover half-finished directory $d"
done
echo "  existing releases: $(list_releases | tr '\n' ' ')"
lock_release "$token"
BODY_END

# On failure or interruption: remove this run's half-finished directory (a release that has already become current is left alone) and release the lock. Variables: name, token.
BODY_CLEANUP=""
IFS= read -r -d '' BODY_CLEANUP <<'BODY_END' || true
if [ -n "$name" ]; then
    rm -rf "releases/.incoming-$name"
    if [ -d "releases/$name" ] && [ "$(current_release)" != "$name" ]; then
        rm -rf "releases/$name"
    fi
fi
lock_release "$token"
BODY_END

# ---------- Inputs on this machine ----------

DIST_DIR="${ROAMKEY_DIST_DIR:-website/dist}"
case "$DIST_DIR" in
    /*) ;;
    *) DIST_DIR="$REPO_ROOT/$DIST_DIR" ;;
esac
DIST_DIR="${DIST_DIR%/}"
if [ -n "${ROAMKEY_CHECK_CMD:-}" ]; then
    CHECK_CMD="$ROAMKEY_CHECK_CMD"
elif [ -n "${ROAMKEY_DIST_DIR:-}" ]; then
    # The output directory was changed but the check command was not: make the default check look at the directory that is actually being published.
    # The single quotes are intended: the variable is left for the shell that runs the check to expand.
    # shellcheck disable=SC2016
    CHECK_CMD='node website/scripts/check.mjs --dist "$ROAMKEY_DIST_DIR"'
else
    CHECK_CMD="node website/scripts/check.mjs"
fi
SYNC_MEDIA_CMD="${ROAMKEY_SYNC_MEDIA_CMD:-node website/scripts/sync-media.mjs}"
BUILD_CMD="${ROAMKEY_BUILD_CMD:-pnpm --dir website build}"

say "repository root: $REPO_ROOT"
say "build output:    $DIST_DIR"
say "deploy target:   $TARGET_DESC"
if [ -n "${ROAMKEY_DIST_DIR:-}" ] && [ -z "${ROAMKEY_BUILD_CMD:-}" ] && [ "$SKIP_BUILD" -eq 0 ]; then
    warn "ROAMKEY_DIST_DIR is set but the build command is still the default: the default build writes to website/dist, yet the directory above is the one being published"
fi

if [ "$DRY_RUN" -eq 1 ]; then
    say "dry run (--dry-run): the steps below are only printed, not executed"
    if [ "$SKIP_BUILD" -eq 1 ]; then
        say "  1. sync demo images: skipped (--skip-build)"
        say "  2. build: skipped (--skip-build)"
    else
        say "  1. sync demo images: $SYNC_MEDIA_CMD"
        say "  2. build: $BUILD_CMD"
    fi
    say "  3. check: $CHECK_CMD"
    say "  4. take the lock on the target and create $TARGET_ROOT/releases/.incoming-<UTC timestamp>/"
    say "  5. rsync -az --delete $DIST_DIR/ -> the new directory from the previous step"
    say "  6. verify the file count, write RELEASE, rename to $TARGET_ROOT/releases/<UTC timestamp>/, atomically switch $TARGET_ROOT/current"
    say "  7. keep only the latest $KEEP_RELEASES releases (never the one current points to), release the lock"
    say "dry run finished; nothing was changed"
    exit 0
fi

cd "$REPO_ROOT"

# ---------- Build and check ----------

BUILD_NOTE="skipped"
if [ "$SKIP_BUILD" -eq 1 ]; then
    say "step 1/7 sync demo images: skipped (--skip-build)"
    say "step 2/7 build: skipped (--skip-build)"
else
    say "step 1/7 sync demo images: $SYNC_MEDIA_CMD"
    bash -c "$SYNC_MEDIA_CMD" || die "syncing the demo images failed; deploy aborted, current is unchanged"
    say "step 2/7 build: $BUILD_CMD"
    bash -c "$BUILD_CMD" || die "build failed; deploy aborted, current is unchanged"
    BUILD_NOTE="ran"
fi

[ -d "$DIST_DIR" ] || die "build output directory does not exist: $DIST_DIR"
[ -s "$DIST_DIR/index.html" ] || die "no index.html in the build output: $DIST_DIR"

say "step 3/7 check: $CHECK_CMD"
ROAMKEY_DIST_DIR="$DIST_DIR" bash -c "$CHECK_CMD" || die "check failed; deploy aborted, current is unchanged"

FILE_COUNT="$(find "$DIST_DIR" -type f | wc -l | tr -d '[:space:]')"

COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
if [ "$COMMIT" = "unknown" ]; then
    DIRTY="unknown"
elif [ -n "$(git -C "$REPO_ROOT" status --porcelain -- website 2>/dev/null)" ]; then
    DIRTY="yes"
else
    DIRTY="no"
fi
say "  commit $COMMIT; uncommitted changes in website/: $DIRTY; files $FILE_COUNT"

# ---------- Operations on the target ----------

LOCK_TOKEN="deploy $(date -u +%Y-%m-%dT%H:%M:%SZ) pid=$$"
LOCK_HELD=0
RELEASE_NAME=""
SWITCHED=0

cleanup() {
    status=$?
    trap - EXIT
    if [ "$LOCK_HELD" -eq 1 ]; then
        if [ "$SWITCHED" -eq 0 ]; then
            say "deploy did not finish: removing this run's half-finished directory and releasing the lock"
        fi
        run_target "$(target_vars name "$RELEASE_NAME" token "$LOCK_TOKEN")" "$BODY_CLEANUP" ||
            warn "cleanup failed; please check releases/ and .deploy-lock under $TARGET_DESC by hand"
    fi
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

say "step 4/7 take the lock on the target and create the receiving directory"
NEED_RSYNC=0
if [ "$MODE" = "remote" ]; then
    NEED_RSYNC=1
fi
PREPARE_OUT="$(run_target "$(target_vars token "$LOCK_TOKEN" need_rsync "$NEED_RSYNC")" "$BODY_PREPARE")" ||
    die "preparing the target failed; deploy aborted, current is unchanged"
RELEASE_NAME="$(printf '%s\n' "$PREPARE_OUT" | sed -n 's/^RELEASE_NAME=//p')"
CURRENT_BEFORE="$(printf '%s\n' "$PREPARE_OUT" | sed -n 's/^CURRENT_BEFORE=//p')"
case "$RELEASE_NAME" in
    [0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]T[0-9][0-9][0-9][0-9][0-9][0-9]Z) ;;
    *)
        RELEASE_NAME=""
        die "the target did not return a valid release name (it returned: $PREPARE_OUT)"
        ;;
esac
LOCK_HELD=1
INCOMING="$TARGET_ROOT/releases/.incoming-$RELEASE_NAME"
say "  release name $RELEASE_NAME; current pointed to before: ${CURRENT_BEFORE:-(nothing yet)}"

say "step 5/7 sync files to $INCOMING/"
if [ "$MODE" = "local" ]; then
    rsync -az --delete "$DIST_DIR/" "$INCOMING/" || die "sync failed; deploy aborted, current is unchanged"
else
    rsync -az --delete -e "ssh ${ROAMKEY_DEPLOY_SSH_OPTS:-}" \
        "$DIST_DIR/" "$ROAMKEY_DEPLOY_HOST:$INCOMING/" || die "sync failed; deploy aborted, current is unchanged"
fi

# The time in RELEASE is the same moment as the release name, just written in the usual format.
PUBLISHED_AT="$(printf '%s' "$RELEASE_NAME" | sed 's/^\(....\)\(..\)\(..\)T\(..\)\(..\)\(..\)Z$/\1-\2-\3T\4:\5:\6Z/')"

say "step 6/7 verify the file count, write RELEASE, switch current"
run_target "$(target_vars name "$RELEASE_NAME" expect "$FILE_COUNT" commit "$COMMIT" dirty "$DIRTY" \
    published "$PUBLISHED_AT" build "$BUILD_NOTE")" "$BODY_FINALIZE" ||
    die "writing the release record or switching failed; deploy aborted"
SWITCHED=1

say "step 7/7 keep only the latest $KEEP_RELEASES releases, release the lock"
if run_target "$(target_vars keep "$KEEP_RELEASES" token "$LOCK_TOKEN")" "$BODY_PRUNE"; then
    LOCK_HELD=0
else
    warn "current now points to releases/$RELEASE_NAME, but pruning old releases or releasing the lock failed; please check $TARGET_DESC by hand"
    exit 3
fi

say "deploy finished: current -> releases/$RELEASE_NAME ($TARGET_DESC)"
say "to roll back, run: website/scripts/rollback.sh"
